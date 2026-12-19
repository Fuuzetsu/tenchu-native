//! The actor directory indexes shared records, with independent aliases for
//! animations, attack handlers, behavior, voice, and frame-event tables.
use super::data_offset;
use crate::{Result, slice, u32_le};
use std::collections::{BTreeMap, btree_map::Entry};

pub const TYPES: usize = 113;
pub const EQUIPMENT: usize = 20;
pub const ANIMATION_BYTES: usize = 240 * 6;
pub const BLEND_BYTES: usize = 80 * 4;
pub const ALTERNATES: [(u32, u32); 3] = [
    (0x4ccc38, 0x4cd1d8),
    (0x4d0d88, 0x4d1328),
    (0x4d2e40, 0x4d33e0),
];

pub struct Actor {
    pub identity: [u8; 12],
    pub voices: u32,
    pub blends: u32,
    pub actions: u32,
    pub behaviors: u32,
    pub animations: u32,
    pub events: u32,
    pub stats: [u8; 68],
}

pub struct Profiles {
    pub directory: [u32; TYPES],
    pub actors: BTreeMap<u32, Actor>,
    pub equipment: [[u32; EQUIPMENT]; 4],
    pub actions: BTreeMap<u32, [u32; 105]>,
    pub behaviors: BTreeMap<u32, [u32; 10]>,
    pub voices: BTreeMap<u32, Vec<u8>>,
    pub animations: BTreeMap<u32, [u8; ANIMATION_BYTES]>,
    pub blends: BTreeMap<u32, [u8; BLEND_BYTES]>,
}

fn words<const N: usize>(exe: &[u8], address: u32) -> Result<[u32; N]> {
    let offset = data_offset(address)?;
    let mut out = [0; N];
    for (i, word) in out.iter_mut().enumerate() {
        *word = u32_le(exe, offset + i * 4)?;
    }
    Ok(out)
}

fn bytes<const N: usize>(exe: &[u8], address: u32) -> Result<[u8; N]> {
    Ok(slice(exe, data_offset(address)?, N)?.try_into().unwrap())
}

fn voice_bytes(address: u32) -> usize {
    // The extended banks include seven more groups of four variants.
    match address {
        0x45e928 | 0x45ea08 | 0x461468 | 0x461548 | 0x464ca8 | 0x464d88 | 0x464e68 | 0x465fa0
        | 0x466080 | 0x466f38 | 0x467018 | 0x468708 | 0x4687e8 | 0x469d18 | 0x469df8 | 0x46fc30
        | 0x46fd10 | 0x470ef8 | 0x470fd8 | 0x4721b8 | 0x472298 | 0x4cf4a0 => 28 * 4 * 2,
        _ => 21 * 4 * 2,
    }
}

impl Profiles {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let directory = words(exe, 0x49bdc8)?;
        let mut equipment = [[0; EQUIPMENT]; 4];
        for (i, list) in equipment.iter_mut().enumerate() {
            *list = words(exe, 0x474990 + (i * EQUIPMENT * 4) as u32)?;
        }
        let mut out = Self {
            directory,
            equipment,
            actors: BTreeMap::new(),
            actions: BTreeMap::new(),
            behaviors: BTreeMap::new(),
            voices: BTreeMap::new(),
            animations: BTreeMap::new(),
            blends: BTreeMap::new(),
        };
        for address in directory {
            let entry = match out.actors.entry(address) {
                Entry::Occupied(_) => continue,
                Entry::Vacant(entry) => entry,
            };
            data_offset(address)?;
            let [voices, blends, actions, behaviors, animations, events] =
                words(exe, address + 12)?;
            if let Entry::Vacant(slot) = out.voices.entry(voices) {
                slot.insert(slice(exe, data_offset(voices)?, voice_bytes(voices))?.to_vec());
            }
            if let Entry::Vacant(slot) = out.actions.entry(actions) {
                slot.insert(words(exe, actions)?);
            }
            if let Entry::Vacant(slot) = out.behaviors.entry(behaviors) {
                slot.insert(words(exe, behaviors)?);
            }
            entry.insert(Actor {
                identity: bytes(exe, address)?,
                voices,
                blends,
                actions,
                behaviors,
                animations,
                events,
                stats: bytes(exe, address + 36)?,
            });
        }
        let normal = out.actors.values().map(|a| (a.animations, a.blends));
        let weapons = equipment[0]
            .into_iter()
            .zip(equipment[1])
            .chain(equipment[2].into_iter().zip(equipment[3]));
        for (animations, blends) in normal.chain(ALTERNATES).chain(weapons) {
            if animations == 0 && blends == 0 {
                continue;
            }
            if let Entry::Vacant(slot) = out.animations.entry(animations) {
                slot.insert(bytes(exe, animations)?);
            }
            if let Entry::Vacant(slot) = out.blends.entry(blends) {
                slot.insert(bytes(exe, blends)?);
            }
        }
        Ok(out)
    }
}
