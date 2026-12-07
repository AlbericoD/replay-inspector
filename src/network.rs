use std::collections::HashMap;

use crate::{
    ChestReport, Position, ReplayError, Result,
    binary::{Bits, Bytes, Wire, capped},
    container::Header,
    tracking::{Tracker, Update},
};

const STREAMING_FIXES: u32 = 2;
const GAME_FRAME_DATA: u32 = 8;
const MAX_EXPORTS: usize = 1_000_000;
const MAX_FIELDS: usize = 65_536;
const MAX_PARTIAL_BITS: usize = 8 << 20;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Chest,
    Pawn,
    Game,
}

#[derive(Clone, Copy)]
enum Field {
    Searched,
    Animation,
    Searcher,
    Destroyed,
    Recorder,
    PlayerState,
    Movement,
}

impl Field {
    fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "bAlreadySearched" => Self::Searched,
            "SearchAnimationCount" => Self::Animation,
            "SearchingPawn" => Self::Searcher,
            "bDestroyed" => Self::Destroyed,
            "RecorderPlayerState" => Self::Recorder,
            "PlayerState" => Self::PlayerState,
            "ReplicatedMovement" => Self::Movement,
            _ => return None,
        })
    }
}

struct Group {
    class: String,
    fields: HashMap<u32, Field>,
}

#[derive(Default)]
struct Exports {
    groups: HashMap<u32, Group>,
    by_class: HashMap<String, u32>,
    objects: HashMap<u32, String>,
}

impl Exports {
    fn declare(&mut self, index: u32, path: String, count: u32) -> Result<()> {
        capped(count, MAX_FIELDS, "fields per replication group")?;
        if self.groups.len() >= MAX_FIELDS {
            return Err(ReplayError::Limit("replication groups"));
        }
        let class = class_name(&path).to_owned();
        if let Some(prior) = self.groups.get(&index) {
            if prior.class != class {
                return Err(ReplayError::Invalid("replication group changed class"));
            }
        } else {
            self.groups.insert(
                index,
                Group {
                    class: class.clone(),
                    fields: HashMap::new(),
                },
            );
        }
        self.by_class.insert(class, index);
        Ok(())
    }

    fn field(&mut self, group: u32, stream: &mut impl Wire, exported: bool) -> Result<()> {
        if exported {
            let handle = stream.packed()?;
            stream.u32()?;
            let field = if stream.byte()? != 0 {
                stream.packed()?;
                None
            } else {
                let name = stream.string()?;
                stream.u32()?;
                Field::from_name(&name)
            };
            if let Some(group) = self.groups.get_mut(&group)
                && let Some(field) = field
            {
                capped(handle, MAX_FIELDS, "replication field handle")?;
                group.fields.insert(handle, field);
            }
        }
        Ok(())
    }

    fn resolve(&self, object: u32) -> Option<(Kind, &Group)> {
        let class = self.objects.get(&object)?;
        let placed_class = class
            .split_once("_C_")
            .map(|(prefix, _)| &class[..prefix.len() + 2]);
        let group = self
            .by_class
            .get(class)
            .or_else(|| placed_class.and_then(|name| self.by_class.get(name)))
            .and_then(|id| self.groups.get(id))?;
        let kind = if is_chest(&group.class) {
            Kind::Chest
        } else if group
            .fields
            .values()
            .any(|field| matches!(field, Field::Recorder))
        {
            Kind::Game
        } else if group.class.starts_with("PlayerPawn_Athena")
            && group
                .fields
                .values()
                .any(|field| matches!(field, Field::PlayerState))
        {
            Kind::Pawn
        } else {
            return None;
        };
        Some((kind, group))
    }

    fn object(&mut self, stream: &mut impl Wire, export: bool, depth: usize) -> Result<u32> {
        if depth > 16 {
            return Err(ReplayError::Limit("object path nesting"));
        }
        let id = stream.packed()?;
        if id != 0 && (id == 1 || export) {
            let flags = stream.byte()?;
            if flags & 1 != 0 {
                self.object(stream, true, depth + 1)?;
                let path = stream.string()?;
                if flags & 4 != 0 {
                    stream.u32()?;
                }
                if export {
                    if self.objects.len() >= MAX_EXPORTS {
                        return Err(ReplayError::Limit("exported object references"));
                    }
                    self.objects.insert(id, class_name(&path).into());
                }
            }
        }
        Ok(id)
    }

    fn frame(&mut self, stream: &mut Bytes<'_>) -> Result<()> {
        let fields = capped(stream.packed()?, MAX_EXPORTS, "frame field exports")?;
        for _ in 0..fields {
            let index = stream.packed()?;
            if stream.packed()? == 1 {
                let path = stream.string()?;
                self.declare(index, path, stream.packed()?)?;
            }
            let exported = stream.byte()? != 0;
            self.field(index, stream, exported)?;
        }
        self.frame_objects(stream)
    }

    fn frame_objects(&mut self, stream: &mut Bytes<'_>) -> Result<()> {
        let count = capped(stream.packed()?, MAX_EXPORTS, "frame object exports")?;
        for _ in 0..count {
            let size = capped(stream.u32()?, 1 << 20, "object export payload")?;
            let mut object = Bytes::new(stream.take(size)?);
            self.object(&mut object, true, 0)?;
        }
        Ok(())
    }

    fn bunch(&mut self, stream: &mut Bits<'_>) -> Result<()> {
        if stream.bit()? {
            let count = capped(stream.u32()?, MAX_FIELDS, "bunch field exports")?;
            for _ in 0..count {
                let index = stream.packed()?;
                if stream.bit()? {
                    let path = stream.string()?;
                    self.declare(index, path, stream.u32()?)?;
                }
                if stream.bit()? {
                    let handle = stream.packed()?;
                    stream.u32()?;
                    let name = read_name(stream)?;
                    if let Some(field) = name.as_deref().and_then(Field::from_name)
                        && let Some(group) = self.groups.get_mut(&index)
                    {
                        capped(handle, MAX_FIELDS, "replication field handle")?;
                        group.fields.insert(handle, field);
                    }
                }
            }
        } else {
            let count = capped(stream.u32()?, MAX_FIELDS, "bunch object exports")?;
            for _ in 0..count {
                self.object(stream, true, 0)?;
            }
        }
        Ok(())
    }
}

fn is_chest(name: &str) -> bool {
    matches!(
        name,
        "Tiered_Chest_Athena_C"
            | "Creative_Tiered_Chest_C"
            | "AlwaysSpawn_NormalChest_C"
            | "AlwaysSpawn_RareChest_C"
            | "AlwaysSpawn_Chest_C"
            | "Tiered_Chest_Athena_FactionChest_NoLocks_C"
    ) || name.starts_with("Tiered_Chest_Athena_")
}

fn class_name(path: &str) -> &str {
    let leaf = path
        .rsplit(['.', '/', ':'])
        .find(|part| !part.is_empty())
        .unwrap_or(path);
    leaf.strip_prefix("Default__").unwrap_or(leaf)
}

fn read_name(stream: &mut Bits<'_>) -> Result<Option<String>> {
    if stream.bit()? {
        stream.packed()?;
        Ok(None)
    } else {
        let name = stream.string()?;
        stream.u32()?;
        Ok(Some(name))
    }
}

#[derive(Clone, Copy)]
struct Actor {
    guid: u32,
    class: u32,
    position: Option<Position>,
    epoch: u64,
}

#[derive(Clone, Copy)]
struct Bunch {
    channel: u32,
    open: bool,
    close: bool,
    reliable: bool,
    exports: bool,
    required: bool,
    fragmented: bool,
    initial: bool,
    final_part: bool,
    custom_exports: bool,
}

impl Bunch {
    fn read(stream: &mut Bits<'_>, engine: u32) -> Result<Self> {
        let control = stream.bit()?;
        let open = control && stream.bit()?;
        let close = control && stream.bit()?;
        if close {
            stream.bounded(15)?;
        }
        stream.bit()?;
        let reliable = stream.bit()?;
        let channel = stream.packed()?;
        let exports = stream.bit()?;
        let required = stream.bit()?;
        let fragmented = stream.bit()?;
        let initial = fragmented && stream.bit()?;
        let custom_exports = fragmented && engine >= 36 && stream.bit()?;
        let final_part = fragmented && stream.bit()?;
        if reliable || open {
            read_name(stream)?;
        }
        Ok(Self {
            channel,
            open,
            close,
            reliable,
            exports,
            required,
            fragmented,
            initial,
            final_part,
            custom_exports,
        })
    }
}

struct Partial {
    first: Bunch,
    bytes: Vec<u8>,
    bits: usize,
    packet: u64,
}

pub(crate) struct Network {
    header: Header,
    duration_ms: u32,
    time: f64,
    epoch: u64,
    packet: u64,
    exports: Exports,
    channels: HashMap<u32, Actor>,
    partial: Option<Partial>,
    tracker: Tracker,
}

impl Network {
    pub fn new(header: Header, duration_ms: u32) -> Self {
        Self {
            header,
            duration_ms,
            time: 0.0,
            epoch: 0,
            packet: 0,
            exports: Exports::default(),
            channels: HashMap::new(),
            partial: None,
            tracker: Tracker::default(),
        }
    }

    pub fn frames(&mut self, data: &[u8]) -> Result<()> {
        let mut stream = Bytes::new(data);
        while !stream.empty() {
            self.frame(&mut stream)?;
        }
        Ok(())
    }

    fn frame(&mut self, stream: &mut Bytes<'_>) -> Result<()> {
        stream.u32()?;
        let time = f64::from(f32::from_bits(stream.u32()?)) * 1000.0;
        if !time.is_finite() || time < self.time || time > f64::from(self.duration_ms) + 1_000.0 {
            return Err(ReplayError::Invalid("frame timestamp"));
        }
        self.time = time;
        self.exports.frame(stream)?;
        let streaming_fixes = self.header.flags & STREAMING_FIXES != 0;
        let levels = capped(stream.packed()?, MAX_FIELDS, "streaming level count")?;
        for _ in 0..levels {
            stream.string()?;
            if !streaming_fixes {
                stream.string()?;
                stream.skip(40)?;
            }
        }
        if streaming_fixes {
            stream.u64()?;
        }
        loop {
            let bits = stream.packed()?;
            if bits == 0 {
                break;
            }
            stream.packed()?;
            stream.skip(capped(bits, 64 << 20, "external frame payload")?.div_ceil(8))?;
        }
        if self.header.flags & GAME_FRAME_DATA != 0 {
            let extra = stream.u64()?;
            stream.skip(
                usize::try_from(extra).map_err(|_| ReplayError::Limit("game frame payload"))?,
            )?;
        }
        loop {
            if streaming_fixes {
                stream.packed()?;
            }
            let size = capped(stream.u32()?, 2048, "network packet")?;
            if size == 0 {
                return Ok(());
            }
            self.packet(stream.take(size)?)?;
        }
    }

    fn packet(&mut self, packet: &[u8]) -> Result<()> {
        self.packet += 1;
        let mut stream = Bits::packet(packet)?;
        while stream.remaining() > 0 {
            let bunch = Bunch::read(&mut stream, self.header.engine)?;
            let size = stream.bounded(16_384)? as usize;
            let mut payload = stream.sub(size).map_err(|source| ReplayError::Network {
                section: "bunch payload",
                packet: self.packet,
                source: Box::new(source),
            })?;
            if bunch.exports {
                self.exports
                    .bunch(&mut payload)
                    .map_err(|source| ReplayError::Network {
                        section: "bunch exports",
                        packet: self.packet,
                        source: Box::new(source),
                    })?;
            }
            let result = if bunch.fragmented {
                self.fragment(bunch, payload)
            } else {
                self.actor_bunch(bunch, payload)
            };
            result.map_err(|source| ReplayError::Network {
                section: "actor bunch",
                packet: self.packet,
                source: Box::new(source),
            })?;
        }
        Ok(())
    }

    fn fragment(&mut self, bunch: Bunch, payload: Bits<'_>) -> Result<()> {
        if bunch.initial {
            self.partial = Some(Partial {
                first: bunch,
                bytes: Vec::new(),
                bits: 0,
                packet: self.packet,
            });
        } else if self.partial.as_ref().is_none_or(|prior| {
            prior.first.channel != bunch.channel
                || prior.first.reliable != bunch.reliable
                || (!bunch.reliable && self.packet.saturating_sub(prior.packet) > 1)
        }) {
            return Ok(());
        }
        let Some(partial) = self.partial.as_mut() else {
            return Ok(());
        };
        if !bunch.exports {
            let len = payload.remaining();
            if partial.bits + len > MAX_PARTIAL_BITS {
                return Err(ReplayError::Limit("fragmented network bunch"));
            }
            payload.append_to(&mut partial.bytes, partial.bits)?;
            partial.bits += len;
        }
        partial.packet = self.packet;
        if bunch.final_part
            && let Some(mut complete) = self.partial.take()
        {
            complete.first.close = bunch.close;
            complete.first.required = bunch.required;
            complete.first.custom_exports |= bunch.custom_exports;
            let data = Bits::sized(&complete.bytes, complete.bits)?;
            self.actor_bunch(complete.first, data)?;
        }
        Ok(())
    }

    fn actor_bunch(&mut self, bunch: Bunch, mut data: Bits<'_>) -> Result<()> {
        if bunch.custom_exports {
            if bunch.close {
                self.close(bunch.channel);
            }
            return Ok(());
        }
        if bunch.required {
            let count = data.u16()?;
            for _ in 0..count {
                data.packed()?;
            }
        }
        if bunch.open && bunch.channel != 0 && data.remaining() != 0 {
            self.close(bunch.channel);
            if let Some(actor) = self.spawn(&mut data)? {
                self.channels.insert(bunch.channel, actor);
            }
        }
        if let Some(actor) = self.channels.get(&bunch.channel).copied() {
            let class = self.exports.objects.get(&actor.class).map(String::as_str);
            if bunch.open
                && class.is_some_and(|name| name.contains("PlayerController"))
                && data.remaining() >= 8
            {
                data.byte()?;
            }
            if self.exports.resolve(actor.class).is_some() {
                self.actor_content(actor, &mut data)?;
            }
        }
        if bunch.close {
            self.close(bunch.channel);
        }
        Ok(())
    }

    fn spawn(&mut self, data: &mut Bits<'_>) -> Result<Option<Actor>> {
        let guid = self.exports.object(data, false, 0)?;
        if guid == 0 || (guid & 1 == 0 && data.remaining() == 0) {
            return Ok(None);
        }
        self.epoch += 1;
        let mut actor = Actor {
            guid,
            class: guid,
            position: None,
            epoch: self.epoch,
        };
        if guid & 1 == 0 {
            actor.class = self.exports.object(data, false, 0)?;
            self.exports.object(data, false, 0)?;
            actor.position = spawn_vector(data)?;
            if data.bit()? {
                for _ in 0..3 {
                    if data.bit()? {
                        data.read(16)?;
                    }
                }
            }
            spawn_vector(data)?;
            spawn_vector(data)?;
        }
        Ok(Some(actor))
    }

    fn actor_content(&mut self, actor: Actor, data: &mut Bits<'_>) -> Result<()> {
        while data.remaining() > 0 {
            let properties = data.bit()?;
            let root = data.bit()?;
            if !root {
                self.exports.object(data, false, 0)?;
                let stable = data.bit()?;
                if !stable {
                    if data.bit()? {
                        data.byte()?;
                        continue;
                    }
                    if self.exports.object(data, false, 0)? == 0 {
                        continue;
                    }
                    if data.remaining() > 0 && !data.bit()? {
                        self.exports.object(data, false, 0)?;
                    }
                }
            }
            let length = data.packed()? as usize;
            let mut block = data.sub(length)?;
            if root
                && properties
                && length > 0
                && let Some((kind, group)) = self.exports.resolve(actor.class)
            {
                let update = properties_update(&mut block, group)?;
                match kind {
                    Kind::Chest => self.tracker.chest(
                        actor.epoch,
                        self.time,
                        update.movement.or(actor.position),
                        update,
                    )?,
                    Kind::Pawn => {
                        if let Some(position) = update.movement {
                            self.tracker
                                .remember_location(actor.guid, self.time, position);
                        }
                        if let Some(state) = update.player_state {
                            self.tracker.remember_pawn(actor.guid, state);
                        }
                    }
                    Kind::Game => {
                        if let Some(recorder) = update.recorder {
                            self.tracker.remember_recorder(recorder);
                        }
                    }
                }
                return Ok(());
            }
        }
        Ok(())
    }

    fn close(&mut self, channel: u32) {
        if let Some(actor) = self.channels.remove(&channel) {
            self.tracker.close(actor.epoch);
        }
    }

    pub fn finish(self) -> Result<ChestReport> {
        Ok(self.tracker.finish())
    }
}

fn properties_update(data: &mut Bits<'_>, group: &Group) -> Result<Update> {
    data.bit()?;
    let mut update = Update::default();
    loop {
        let handle = data.packed()?;
        if handle == 0 {
            return Ok(update);
        }
        let size = data.packed()? as usize;
        let mut field = data.sub(size)?;
        if size == 0 {
            continue;
        }
        match group.fields.get(&(handle - 1)) {
            Some(Field::Searched) => update.searched = Some(field.bit()?),
            Some(Field::Animation) => update.animation = Some(field.u32()?),
            Some(Field::Searcher) => update.searcher = Some(field.packed()?),
            Some(Field::Destroyed) => update.destroyed = field.bit()?,
            Some(Field::Recorder) => update.recorder = Some(field.packed()?),
            Some(Field::PlayerState) => update.player_state = Some(field.packed()?),
            Some(Field::Movement) => {
                field.read(4)?;
                update.movement = quantized_vector(&mut field, 100.0)?;
            }
            None => (),
        }
    }
}

fn spawn_vector(data: &mut Bits<'_>) -> Result<Option<Position>> {
    if !data.bit()? {
        return Ok(None);
    }
    if data.bit()? {
        return quantized_vector(data, 10.0);
    }
    let mut values = [0.; 3];
    for value in &mut values {
        *value = f64::from_bits(data.u64()?);
    }
    Ok(Position::from_components(values))
}

fn quantized_vector(data: &mut Bits<'_>, scale: f64) -> Result<Option<Position>> {
    let mut values = [0.; 3];
    let descriptor = data.bounded(128)?;
    let width = (descriptor & 63) as usize;
    for value in &mut values {
        *value = if width == 0 {
            if descriptor & 64 == 0 {
                f64::from(f32::from_bits(data.u32()?))
            } else {
                f64::from_bits(data.u64()?)
            }
        } else {
            let encoded = data.read(width)?;
            let sign = 1u64 << (width - 1);
            let signed = ((encoded ^ sign) as i64 - sign as i64) as f64;
            if descriptor & 64 != 0 {
                signed / scale
            } else {
                signed
            }
        };
    }
    Ok(Position::from_components(values))
}
