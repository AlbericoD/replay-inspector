use std::io::{Read, Seek, SeekFrom};

use aes::cipher::{BlockModeDecrypt, KeyInit, block_padding::Pkcs7};

use crate::{
    ChestReport, ReplayError, Result,
    binary::{Bytes, Wire, capped},
    network::Network,
};

const FILE_MAGIC: u32 = 0x1ca2_e27f;
const DEMO_MAGIC: u32 = 0x2cf5_a13d;
const MAX_FILE: u64 = 1 << 30;
const MAX_CHUNK: usize = 64 << 20;

struct Input<R>(R);

impl<R: Read> Wire for Input<R> {
    fn byte(&mut self) -> Result<u8> {
        Ok(self.array::<1>()?[0])
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        let mut output = [0; N];
        self.0.read_exact(&mut output)?;
        Ok(output)
    }

    fn bytes(&mut self, len: usize) -> Result<Vec<u8>> {
        let mut output = vec![0; len];
        self.0.read_exact(&mut output)?;
        Ok(output)
    }
}

struct Info {
    duration: u32,
    compressed: bool,
    key: Option<Vec<u8>>,
}

impl Info {
    fn read(input: &mut impl Wire) -> Result<Self> {
        if input.u32()? != FILE_MAGIC {
            return Err(ReplayError::Invalid("unrecognized file signature"));
        }
        if input.u32()? != 7 {
            return Err(ReplayError::Unsupported("file format version (expected 7)"));
        }
        skip_versions(input)?;
        let duration = input.u32()?;
        input.skip(8)?;
        input.string()?;
        if input.u32()? != 0 {
            return Err(ReplayError::Invalid("recording is still in progress"));
        }
        input.u64()?;
        let compressed = input.u32()? != 0;
        let encrypted = input.u32()? != 0;
        let key_length = capped(input.u32()?, 32, "embedded key length")?;
        let key = match (encrypted, key_length) {
            (false, 0) => None,
            (true, 16 | 24 | 32) => Some(input.bytes(key_length)?),
            _ => return Err(ReplayError::Invalid("embedded replay key length")),
        };
        Ok(Self {
            duration,
            compressed,
            key,
        })
    }

    fn plain<'a>(&self, payload: &'a mut [u8]) -> Result<&'a [u8]> {
        let Some(key) = self.key.as_deref() else {
            return Ok(payload);
        };
        let decrypted = match key.len() {
            16 => ecb::Decryptor::<aes::Aes128>::new_from_slice(key)
                .map_err(|_| ReplayError::Invalid("AES key size"))?
                .decrypt_padded::<Pkcs7>(payload),
            24 => ecb::Decryptor::<aes::Aes192>::new_from_slice(key)
                .map_err(|_| ReplayError::Invalid("AES key size"))?
                .decrypt_padded::<Pkcs7>(payload),
            32 => ecb::Decryptor::<aes::Aes256>::new_from_slice(key)
                .map_err(|_| ReplayError::Invalid("AES key size"))?
                .decrypt_padded::<Pkcs7>(payload),
            _ => return Err(ReplayError::Invalid("AES key size")),
        };
        decrypted.map_err(|_| ReplayError::Invalid("encrypted chunk padding"))
    }
}

impl Drop for Info {
    fn drop(&mut self) {
        if let Some(key) = self.key.as_mut() {
            key.fill(0);
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Header {
    pub engine: u32,
    pub flags: u32,
}

impl Header {
    fn read(input: &mut Bytes<'_>) -> Result<Self> {
        if input.u32()? != DEMO_MAGIC {
            return Err(ReplayError::Invalid("network demo header signature"));
        }
        let version = input.u32()?;
        if !(17..=19).contains(&version) {
            return Err(ReplayError::Unsupported("network demo header version"));
        }
        if version >= 19 {
            skip_versions(input)?;
        }
        input.u32()?;
        let engine = input.u32()?;
        if engine != 45 {
            return Err(ReplayError::Unsupported(
                "engine network serialization version",
            ));
        }
        input.skip(4 + 16 + 6 + 4)?;
        let branch = input.string()?;
        if !branch.ends_with("Release-43.10") {
            return Err(ReplayError::Unsupported("Fortnite branch (expected 43.10)"));
        }
        if version >= 18 {
            input.skip(12)?;
        }
        for _ in 0..capped(input.u32()?, 4096, "level count")? {
            input.string()?;
            input.u32()?;
        }
        let flags = input.u32()?;
        Ok(Self { engine, flags })
    }
}

fn skip_versions(input: &mut impl Wire) -> Result<()> {
    let count = capped(input.u32()?, 2048, "custom version count")?;
    input.skip(count * 20)
}

pub(crate) fn analyze<R: Read + Seek>(input: R) -> Result<ChestReport> {
    let mut input = Input(input);
    let end = input.0.seek(SeekFrom::End(0))?;
    if end > MAX_FILE {
        return Err(ReplayError::Limit("file exceeds 1 GiB"));
    }
    input.0.seek(SeekFrom::Start(0))?;
    let info = Info::read(&mut input)?;
    let mut network = None;
    let mut received_data = false;

    loop {
        let offset = input.0.stream_position()?;
        if offset == end {
            break;
        }
        let kind = input.u32()?;
        let size = capped(input.u32()?, MAX_CHUNK, "chunk length")?;
        let next = offset + 8 + size as u64;
        if next > end {
            return Err(ReplayError::Invalid("chunk extends past end of replay"));
        }
        match kind {
            0 => {
                if network.is_some() {
                    return Err(ReplayError::Invalid("duplicate network header"));
                }
                let contents = input.bytes(size)?;
                network = Some(Network::new(
                    Header::read(&mut Bytes::new(&contents))?,
                    info.duration,
                ));
            }
            1 => {
                let network = network
                    .as_mut()
                    .ok_or(ReplayError::Invalid("stream precedes network header"))?;
                let contents = input.bytes(size)?;
                read_data(network, &info, &contents).map_err(|source| ReplayError::Stream {
                    offset,
                    source: Box::new(source),
                })?;
                received_data = true;
            }
            _ => {
                input.0.seek(SeekFrom::Start(next))?;
            }
        }
    }
    if !received_data {
        return Err(ReplayError::Invalid("replay contains no network stream"));
    }
    network
        .ok_or(ReplayError::Invalid("missing network header"))?
        .finish()
}

fn read_data(network: &mut Network, info: &Info, chunk: &[u8]) -> Result<()> {
    let mut input = Bytes::new(chunk);
    let start = input.u32()?;
    let end = input.u32()?;
    if end < start {
        return Err(ReplayError::Invalid("chunk time range"));
    }
    let size = capped(input.u32()?, MAX_CHUNK, "stored chunk payload")?;
    input.u32()?;
    let mut data = input.bytes(size)?;
    let data = info.plain(&mut data)?;
    if !info.compressed {
        return network.frames(data);
    }
    let mut data = Bytes::new(data);
    let output_size = capped(data.u32()?, MAX_CHUNK, "decompressed chunk payload")?;
    let packed_size = capped(data.u32()?, MAX_CHUNK, "compressed chunk payload")?;
    let packed = data.take(packed_size)?;
    let mut output = vec![0; output_size];
    let consumed = lztans::decode(packed, &mut output).map_err(|error| {
        if matches!(error, lztans::Error::Unsupported(_)) {
            ReplayError::Unsupported("Oodle stream features")
        } else {
            ReplayError::Invalid("Oodle compressed payload")
        }
    })?;
    if consumed != packed.len() {
        return Err(ReplayError::Invalid("Oodle payload size mismatch"));
    }
    network.frames(&output)
}
