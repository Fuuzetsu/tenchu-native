use crate::Result;

pub(super) struct Bits<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Bits<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    pub fn remaining(&self) -> usize {
        self.bytes.len() * 8 - self.offset
    }

    // VLC lookup may peek into the zero padding, but may not consume it.
    pub fn peek(&self, length: usize) -> usize {
        let data = &self.bytes[self.offset >> 3..];
        let window = if let Some(word) = data.first_chunk::<4>() {
            u32::from_be_bytes(*word)
        } else {
            let mut word = [0; 4];
            word[..data.len()].copy_from_slice(data);
            u32::from_be_bytes(word)
        };
        ((window << (self.offset & 7)) >> (32 - length)) as usize
    }

    pub fn skip(&mut self, length: usize) -> Result<()> {
        if self.remaining() < length {
            return Err("Truncated Kurenai MPEG-2 data".into());
        }
        self.offset += length;
        Ok(())
    }

    pub fn get(&mut self, length: usize) -> Result<usize> {
        let value = self.peek(length);
        self.skip(length)?;
        Ok(value)
    }

    pub fn flag(&mut self) -> Result<bool> {
        Ok(self.get(1)? != 0)
    }
}
