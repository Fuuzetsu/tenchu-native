//! Stage item definitions in the Xbox executable. The 60 items share
//! action lists. The last list only provides holding and release.
use super::data_offset;
use crate::{Result, u32_le};

const FIRST: u32 = 0x4d4070;
const DEFINITIONS: u32 = 0x4d4308;
const SLOTS: usize = ((DEFINITIONS - FIRST) / 4) as usize;
pub struct Items {
    pub callbacks: [u32; SLOTS],
    pub entries: [Entry; 60],
}

#[derive(Default, Clone, Copy)]
pub struct Entry {
    pub legacy_offset: u32,
    pub first_slot: usize,
}

fn first_slot(address: u32) -> Result<usize> {
    let offset = address.wrapping_sub(FIRST);
    if !offset.is_multiple_of(16) || !(FIRST..DEFINITIONS).contains(&address) {
        return Err("Invalid RFD item action list".into());
    }
    Ok((offset / 4) as usize)
}

impl Items {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut callbacks = [0; SLOTS];
        let base = data_offset(FIRST)?;
        for (i, slot) in callbacks.iter_mut().enumerate() {
            *slot = u32_le(exe, base + 4 * i)?;
        }
        let mut entries = [Entry::default(); 60];
        let base = data_offset(DEFINITIONS)?;
        for (i, entry) in entries.iter_mut().enumerate() {
            let row = base + 8 * i;
            entry.legacy_offset = u32_le(exe, row)?;
            entry.first_slot = first_slot(u32_le(exe, row + 4)?)?;
        }
        Ok(Self { callbacks, entries })
    }
}

#[test]
fn the_two_slot_list_ends_exactly_at_the_definition_table() {
    assert_eq!(first_slot(DEFINITIONS - 8).unwrap() + 2, SLOTS);
    assert!(first_slot(DEFINITIONS - 4).is_err());
    assert!(first_slot(DEFINITIONS).is_err());
    assert!(first_slot(FIRST - 16).is_err());
}
