//! The stage resource pool rounds up to a block and searches from the start.
//! Reallocation reserves both the old and new runs before releasing either.
use crate::host::{Memory, op};
use tenchu_assets::Result;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Span {
    first: u32,
    count: u32,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Pool {
    base: u32,
    unit: u32,
    capacity: u32,
    bits: Vec<u8>,
    entries: Vec<Option<Span>>,
}

impl Pool {
    fn new(base: u32, bytes: u32, unit: u32, slots: u32) -> Self {
        let capacity = bytes / unit;
        let slots = if slots == 0 { capacity } else { slots };
        Self {
            base,
            unit,
            capacity,
            bits: vec![0; capacity.div_ceil(8) as usize],
            entries: vec![None; slots as usize],
        }
    }

    fn find(&self, count: u32) -> Option<Span> {
        let mut consecutive = 0;
        let mut i = 0;
        while i < self.capacity && consecutive < count {
            let byte = self.bits[(i >> 3) as usize];
            if byte & (1 << (i & 7)) == 0 {
                consecutive += 1;
            } else {
                consecutive = 0;
            }
            i += 1;
        }
        // A run using the very last block fails even if long enough.
        (i < self.capacity).then_some(Span {
            first: i - consecutive,
            count,
        })
    }

    fn toggle(&mut self, span: Span) {
        for block in span.first..span.first + span.count {
            self.bits[(block >> 3) as usize] ^= 1 << (block & 7);
        }
    }

    fn address(&self, span: Span) -> u32 {
        self.base + span.first * self.unit
    }

    fn reserve(&mut self, size: u32) -> Option<Span> {
        if size == 0 {
            return None;
        }
        let slot = self.entries.iter().position(Option::is_none)?;
        let mask = self.unit - 1;
        let rounded = size.wrapping_add(mask) & !mask;
        let span = self.find(rounded / self.unit)?;
        self.toggle(span);
        self.entries[slot] = Some(span);
        Some(span)
    }

    fn lookup(&self, address: u32) -> Option<(usize, Span)> {
        self.entries.iter().enumerate().find_map(|(i, &entry)| {
            let span = entry?;
            (self.address(span) == address).then_some((i, span))
        })
    }

    pub fn release(&mut self, address: u32) -> bool {
        let Some((slot, span)) = self.lookup(address) else {
            return false;
        };
        self.entries[slot] = None;
        self.toggle(span);
        true
    }

    fn zero(&self, ram: &mut Memory<'_>, span: Span) -> Result<()> {
        ram.fill(
            self.address(span),
            (span.count * self.unit) as usize,
            |data| {
                data.fill(0);
                Ok(())
            },
        )
    }

    pub fn buffer(&mut self, ram: &mut Memory<'_>, size: u32) -> Result<u32> {
        let span = self.reserve(size).ok_or("RFD resource pool exhausted")?;
        self.zero(ram, span)?;
        Ok(self.address(span))
    }

    pub fn allocate(&mut self, ram: &mut Memory<'_>, handle: u32, size: u32) -> Result<()> {
        let Some(span) = self.reserve(size) else {
            // The game clears only the first byte on allocation failure.
            return ram.write(handle, &[0]);
        };
        ram.write(handle, &self.address(span).to_le_bytes())?;
        self.zero(ram, span)
    }

    pub(crate) fn free(&mut self, ram: &mut Memory<'_>, handle: u32) -> Result<()> {
        if self.release(ram.read(handle)?) {
            ram.write(handle, &[0; 4])?;
        }
        Ok(())
    }

    pub(crate) fn resize(&mut self, ram: &mut Memory<'_>, handle: u32, size: u32) -> Result<()> {
        if size == 0 {
            return self.free(ram, handle);
        }
        let address = ram.read(handle)?;
        if self.lookup(address).is_none() {
            return self.allocate(ram, handle, size);
        }
        let dest = self.resize_buffer(ram, address, size)?;
        ram.write(handle, &dest.to_le_bytes())
    }

    pub fn resize_buffer(&mut self, ram: &mut Memory<'_>, address: u32, size: u32) -> Result<u32> {
        let (_, old) = self.lookup(address).ok_or("RFD resize of missing buffer")?;
        let Some(new) = self.reserve(size) else {
            self.release(address);
            return Ok(0);
        };
        let bytes = old.count.min(new.count) * self.unit;
        let dest = self.address(new);
        let data = ram.bytes(address, bytes as usize)?.into_owned();
        ram.write(dest, &data)?;
        self.release(address);
        Ok(dest)
    }

    pub(crate) fn request(
        &mut self,
        ram: &mut Memory<'_>,
        op: u32,
        [a, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        match op {
            op::InitPool => {
                if !c.is_power_of_two() || a.checked_add(b).is_none() {
                    return Err("Invalid RFD resource pool".into());
                }
                *self = Self::new(a, b, c, d);
                return Ok(1);
            }
            op::PoolAllocate => self.allocate(ram, a, b)?,
            op::PoolRelease => self.free(ram, a)?,
            op::PoolResize => self.resize(ram, a, b)?,
            _ => unreachable!(),
        }
        Ok(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounded_run_rejects_the_end_and_reuses_the_first_gap() {
        let mut pool = Pool::new(0x1000, 0x800, 0x100, 8);
        let first = pool.reserve(0x101).unwrap();
        assert_eq!(pool.reserve(0x500).unwrap().first, 2);
        assert_eq!(pool.reserve(1), None);
        assert!(!pool.release(0x1100));
        assert!(pool.release(pool.address(first)));
        assert_eq!(pool.reserve(0x200), Some(first));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn resize_failure_discards_a_live_handle_but_empty_allocation_only_clears_one_byte() {
        let mut pool = Pool::new(0x100, 0x100, 0x20, 1);
        let mut bytes = [0xab; 0x200];
        let mut ram = Memory(&mut bytes);
        pool.allocate(&mut ram, 8, 0).unwrap();
        assert_eq!(ram.read::<u32>(8).unwrap(), 0xababab00);
        pool.allocate(&mut ram, 8, 1).unwrap();
        assert_eq!(ram.read::<u32>(8).unwrap(), 0x100);
        pool.resize(&mut ram, 8, 2).unwrap();
        assert_eq!(ram.read::<u32>(8).unwrap(), 0);
        assert!(pool.reserve(0x20).is_some());
    }
}
