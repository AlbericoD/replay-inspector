use aes::cipher::{BlockModeEncrypt, KeyInit, block_padding::Pkcs7};

const GAME: u32 = 101;
const PAWN: u32 = 103;
const CHEST: u32 = 105;
const LOCAL_PAWN: u32 = 200;
const OTHER_PAWN: u32 = 202;
const LOCAL_STATE: u32 = 20;
const OTHER_STATE: u32 = 22;

#[derive(Default)]
struct Bits {
    data: Vec<u8>,
    len: usize,
}

impl Bits {
    fn write(&mut self, value: u64, width: usize) {
        for bit in 0..width {
            if self.len.is_multiple_of(8) {
                self.data.push(0);
            }
            self.data[self.len / 8] |= (((value >> bit) & 1) as u8) << (self.len % 8);
            self.len += 1;
        }
    }

    fn bit(&mut self, value: bool) {
        self.write(u64::from(value), 1);
    }

    fn packed(&mut self, value: u32) {
        let mut bytes = Vec::new();
        packed(&mut bytes, value);
        for byte in bytes {
            self.write(u64::from(byte), 8);
        }
    }

    fn append(&mut self, other: &Self) {
        for index in 0..other.len {
            self.write(u64::from(other.data[index / 8] >> (index % 8) & 1), 1);
        }
    }
}

fn packed(output: &mut Vec<u8>, mut value: u32) {
    loop {
        let rest = value >> 7;
        output.push(((value & 127) << 1) as u8 | u8::from(rest != 0));
        if rest == 0 {
            break;
        }
        value = rest;
    }
}

fn word(output: &mut Vec<u8>, value: u32) {
    output.extend(value.to_le_bytes());
}

fn string(output: &mut Vec<u8>, value: &str) {
    word(output, (value.len() + 1) as u32);
    output.extend(value.as_bytes());
    output.push(0);
}

fn exports(output: &mut Vec<u8>) {
    let classes: [(u32, &str, &[&str]); 3] = [
        (GAME, "FixtureGameState_C", &["RecorderPlayerState"]),
        (PAWN, "PlayerPawn_Athena_Fixture_C", &["PlayerState"]),
        (
            CHEST,
            "Tiered_Chest_Athena_C",
            &["bAlreadySearched", "SearchingPawn", "bDestroyed"],
        ),
    ];
    let field_count = classes
        .iter()
        .map(|(_, _, fields)| fields.len() as u32)
        .sum();
    packed(output, field_count);
    for (id, class, fields) in classes {
        for (index, name) in fields.iter().enumerate() {
            packed(output, id);
            packed(output, u32::from(index == 0));
            if index == 0 {
                string(output, class);
                packed(output, fields.len() as u32);
            }
            output.push(1);
            packed(output, index as u32);
            word(output, 0);
            output.push(0);
            string(output, name);
            word(output, 0);
        }
    }
    packed(output, classes.len() as u32);
    for (id, class, _) in classes {
        let mut data = Vec::new();
        packed(&mut data, id);
        data.push(1);
        packed(&mut data, 0);
        string(&mut data, class);
        word(output, data.len() as u32);
        output.extend(data);
    }
}

enum Property {
    Flag(bool),
    Object(u32),
}

fn packet(
    channel: u32,
    actor: Option<(u32, u32, Option<[f64; 3]>)>,
    close: bool,
    properties: &[(u32, Property)],
) -> Vec<u8> {
    let mut data = Bits::default();
    if let Some((guid, class, position)) = actor {
        data.packed(guid);
        data.packed(class);
        data.packed(0);
        data.bit(position.is_some());
        if let Some(position) = position {
            data.bit(false);
            for value in position {
                data.write(value.to_bits(), 64);
            }
        }
        data.write(0, 3);
    }
    if !properties.is_empty() {
        let mut fields = Bits::default();
        fields.bit(false);
        for (handle, property) in properties {
            fields.packed(handle + 1);
            let mut field = Bits::default();
            match property {
                Property::Flag(value) => field.bit(*value),
                Property::Object(object) => field.packed(*object),
            }
            fields.packed(field.len as u32);
            fields.append(&field);
        }
        fields.packed(0);
        data.write(3, 2); // Property layout for the root actor.
        data.packed(fields.len as u32);
        data.append(&fields);
    }

    let mut result = Bits::default();
    result.bit(actor.is_some() || close);
    if actor.is_some() || close {
        result.bit(actor.is_some());
        result.bit(close);
        if close {
            result.write(0, 4);
        }
    }
    result.write(0, 2);
    result.packed(channel);
    result.write(0, 3);
    if actor.is_some() {
        result.bit(true);
        result.packed(0);
    }
    result.write(data.len as u64, 14);
    result.append(&data);
    result.bit(true);
    result.data
}

fn frame(output: &mut Vec<u8>, time: f32, initial: bool, packets: &[Vec<u8>]) {
    word(output, 0);
    word(output, time.to_bits());
    if initial {
        exports(output);
    } else {
        output.extend([0, 0]);
    }
    output.push(0); // Streamed level count.
    output.extend(0u64.to_le_bytes());
    output.push(0); // External data terminator.
    for packet in packets {
        output.push(0); // Packet level.
        word(output, packet.len() as u32);
        output.extend(packet);
    }
    output.push(0);
    word(output, 0);
}

fn chunk(file: &mut Vec<u8>, kind: u32, data: &[u8]) {
    word(file, kind);
    word(file, data.len() as u32);
    file.extend(data);
}

#[derive(Default)]
pub struct Options {
    pub omit_local_position: bool,
    pub conflict: bool,
    pub encrypted_compressed: bool,
}

pub fn sample(options: Options) -> Vec<u8> {
    use Property::{Flag, Object};

    let mut frames = Vec::new();
    let local_position = (!options.omit_local_position).then_some([100., 200., 300.]);
    frame(
        &mut frames,
        1.0,
        true,
        &[
            packet(
                1,
                Some((300, GAME, None)),
                false,
                &[(0, Object(LOCAL_STATE))],
            ),
            packet(
                2,
                Some((LOCAL_PAWN, PAWN, None)),
                false,
                &[(0, Object(LOCAL_STATE))],
            ),
            packet(
                3,
                Some((OTHER_PAWN, PAWN, None)),
                false,
                &[(0, Object(OTHER_STATE))],
            ),
            packet(
                4,
                Some((400, CHEST, local_position)),
                false,
                &[(0, Flag(false))],
            ),
            packet(
                5,
                Some((402, CHEST, Some([400., 500., 600.]))),
                false,
                &[(0, Flag(false))],
            ),
            packet(
                6,
                Some((404, CHEST, Some([700., 800., 900.]))),
                false,
                &[(0, Flag(false))],
            ),
            packet(
                7,
                Some((406, CHEST, Some([1000., 1100., 1200.]))),
                false,
                &[(0, Flag(false))],
            ),
            packet(8, Some((408, CHEST, None)), false, &[(0, Flag(false))]),
        ],
    );
    if options.conflict {
        frame(
            &mut frames,
            1.875,
            false,
            &[packet(4, None, false, &[(1, Object(OTHER_PAWN))])],
        );
    }
    frame(
        &mut frames,
        2.0,
        false,
        &[packet(
            4,
            None,
            false,
            &[(0, Flag(true)), (1, Object(LOCAL_PAWN))],
        )],
    );
    frame(
        &mut frames,
        3.0,
        false,
        &[packet(
            5,
            None,
            false,
            &[(0, Flag(true)), (1, Object(OTHER_PAWN))],
        )],
    );
    frame(
        &mut frames,
        4.0,
        false,
        &[
            packet(8, None, false, &[(1, Object(LOCAL_PAWN))]),
            packet(8, None, true, &[(2, Flag(true))]),
        ],
    );
    frame(
        &mut frames,
        5.0,
        false,
        &[packet(7, None, false, &[(0, Flag(true))])],
    );

    let mut file = Vec::new();
    for value in [0x1ca2_e27f, 7, 0, 6_000, 0, 0] {
        word(&mut file, value);
    }
    string(&mut file, "Synthetic recording");
    word(&mut file, 0);
    file.extend(0u64.to_le_bytes());
    let key = [0x42; 16];
    if options.encrypted_compressed {
        for value in [1, 1, key.len() as u32] {
            word(&mut file, value);
        }
        file.extend(key);
        let mut packed = Vec::new();
        word(&mut packed, frames.len() as u32);
        word(&mut packed, frames.len() as u32 + 2);
        packed.extend([0x4c, 0x0a]); // Synthetic stored Mermaid block.
        packed.extend(frames);
        let count = packed.len();
        packed.resize(count + 16, 0);
        let encrypted = ecb::Encryptor::<aes::Aes128>::new(&key.into())
            .encrypt_padded::<Pkcs7>(&mut packed, count)
            .unwrap();
        frames = encrypted.to_vec();
    } else {
        for _ in 0..3 {
            word(&mut file, 0);
        }
    }

    let mut header = Vec::new();
    for value in [0x2cf5_a13d, 19, 0, 0, 45, 0] {
        word(&mut header, value);
    }
    header.extend([0; 16 + 6 + 4]);
    string(&mut header, "Synthetic+Release-43.10");
    header.extend([0; 12]);
    word(&mut header, 0);
    word(&mut header, 2);
    word(&mut header, 0);
    chunk(&mut file, 0, &header);

    let mut stream = Vec::new();
    for value in [0, 6000, frames.len() as u32, 0] {
        word(&mut stream, value);
    }
    stream.extend(frames);
    chunk(&mut file, 1, &stream);
    file
}
