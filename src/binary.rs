use crate::{ReplayError, Result};

pub(crate) trait Wire {
    fn byte(&mut self) -> Result<u8>;
    fn bytes(&mut self, len: usize) -> Result<Vec<u8>>;

    fn skip(&mut self, len: usize) -> Result<()> {
        self.bytes(len).map(drop)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        let mut result = [0; N];
        for byte in &mut result {
            *byte = self.byte()?;
        }
        Ok(result)
    }

    fn u16(&mut self) -> Result<u16> {
        self.array().map(u16::from_le_bytes)
    }

    fn u32(&mut self) -> Result<u32> {
        self.array().map(u32::from_le_bytes)
    }

    fn u64(&mut self) -> Result<u64> {
        self.array().map(u64::from_le_bytes)
    }

    fn packed(&mut self) -> Result<u32> {
        let mut output = 0;
        for shift in (0..32).step_by(7) {
            let byte = self.byte()?;
            let value = u32::from(byte >> 1);
            if shift == 28 && value > 15 {
                return Err(ReplayError::Invalid("packed integer overflow"));
            }
            output |= value << shift;
            if byte & 1 == 0 {
                return Ok(output);
            }
        }
        Err(ReplayError::Invalid("unterminated packed integer"))
    }

    fn string(&mut self) -> Result<String> {
        let count = self.u32()? as i32;
        let units = capped(count.unsigned_abs(), 1 << 16, "string length")?;
        if units == 0 {
            return Ok(String::new());
        }
        if count > 0 {
            let mut data = self.bytes(units)?;
            if data.pop() != Some(0) {
                return Err(ReplayError::Invalid("unterminated byte string"));
            }
            Ok(String::from_utf8_lossy(&data).into_owned())
        } else {
            let mut data = Vec::with_capacity(units);
            for _ in 0..units {
                data.push(self.u16()?);
            }
            if data.pop() != Some(0) {
                return Err(ReplayError::Invalid("unterminated UTF-16 string"));
            }
            Ok(String::from_utf16_lossy(&data))
        }
    }
}

pub(crate) fn capped(value: u32, max: usize, label: &'static str) -> Result<usize> {
    let value = value as usize;
    if value > max {
        Err(ReplayError::Limit(label))
    } else {
        Ok(value)
    }
}

pub(crate) struct Bytes<'a> {
    remaining: &'a [u8],
}

impl<'a> Bytes<'a> {
    pub fn new(remaining: &'a [u8]) -> Self {
        Self { remaining }
    }

    pub fn take(&mut self, len: usize) -> Result<&'a [u8]> {
        let (head, rest) = self
            .remaining
            .split_at_checked(len)
            .ok_or(ReplayError::Invalid("truncated byte payload"))?;
        self.remaining = rest;
        Ok(head)
    }

    pub fn empty(&self) -> bool {
        self.remaining.is_empty()
    }
}

impl Wire for Bytes<'_> {
    fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    fn bytes(&mut self, len: usize) -> Result<Vec<u8>> {
        self.take(len).map(<[u8]>::to_vec)
    }

    fn skip(&mut self, len: usize) -> Result<()> {
        self.take(len).map(|_| ())
    }
}

#[derive(Clone)]
pub(crate) struct Bits<'a> {
    source: &'a [u8],
    next: usize,
    end: usize,
}

impl<'a> Bits<'a> {
    pub fn sized(source: &'a [u8], len: usize) -> Result<Self> {
        if len > source.len().saturating_mul(8) {
            return Err(ReplayError::Invalid("truncated bit buffer"));
        }
        Ok(Self {
            source,
            next: 0,
            end: len,
        })
    }

    pub fn packet(source: &'a [u8]) -> Result<Self> {
        let marker = source
            .last()
            .copied()
            .filter(|last| *last != 0)
            .ok_or(ReplayError::Invalid("missing packet terminator"))?;
        Self::sized(
            source,
            source.len() * 8 - 1 - marker.leading_zeros() as usize,
        )
    }

    pub fn remaining(&self) -> usize {
        self.end - self.next
    }

    pub fn sub(&mut self, len: usize) -> Result<Self> {
        if len > self.remaining() {
            return Err(ReplayError::Invalid("truncated bit payload"));
        }
        let start = self.next;
        self.next += len;
        Ok(Self {
            source: self.source,
            next: start,
            end: self.next,
        })
    }

    pub fn read(&mut self, count: usize) -> Result<u64> {
        if count > 64 || count > self.remaining() {
            return Err(ReplayError::Invalid("truncated bit value"));
        }
        let mut output = 0u64;
        let mut used = 0;
        while used < count {
            let shift = self.next % 8;
            let width = (8 - shift).min(count - used);
            let mask = (1u64 << width) - 1;
            output |= ((u64::from(self.source[self.next / 8]) >> shift) & mask) << used;
            self.next += width;
            used += width;
        }
        Ok(output)
    }

    pub fn bit(&mut self) -> Result<bool> {
        Ok(self.read(1)? != 0)
    }

    pub fn bounded(&mut self, range: u32) -> Result<u32> {
        let mut result = 0;
        let mut mask = 1;
        while result + mask < range {
            if self.bit()? {
                result |= mask;
            }
            mask <<= 1;
        }
        Ok(result)
    }

    pub fn append_to(mut self, output: &mut Vec<u8>, mut len: usize) -> Result<()> {
        while self.remaining() > 0 {
            let offset = len % 8;
            let width = self.remaining().min(8 - offset);
            if offset == 0 {
                output.push(0);
            }
            output[len / 8] |= (self.read(width)? as u8) << offset;
            len += width;
        }
        Ok(())
    }
}

impl Wire for Bits<'_> {
    fn byte(&mut self) -> Result<u8> {
        self.read(8).map(|value| value as u8)
    }

    fn bytes(&mut self, len: usize) -> Result<Vec<u8>> {
        if len > self.remaining() / 8 {
            return Err(ReplayError::Invalid(
                "truncated byte sequence in bit stream",
            ));
        }
        (0..len).map(|_| self.byte()).collect()
    }
}
