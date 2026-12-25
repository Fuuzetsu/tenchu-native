//! Animation events for character profiles. Several slots share a track,
//! and three enter an earlier track partway through its command list.
use super::{checked_track, data_offset};
use crate::{Result, slice, u16_le, u32_le};
use std::{collections::BTreeMap, ops::Range};

pub const TABLES: [(u32, usize); 49] = [
    (0x45d720, 18), // bs00Events
    (0x45d768, 18), // bs16Events
    (0x45d7b0, 18), // bs17Events
    (0x45f348, 18), // bs01Events
    (0x461420, 18), // bs02Events
    (0x463888, 18), // bs04Events
    (0x465380, 18), // bs05Events
    (0x4653c8, 18), // bs05AlternateEvents
    (0x462940, 18), // bs03Events
    (0x4663c8, 18), // bs06Type31Events
    (0x4675f8, 18), // bs18Type32Events
    (0x468cc8, 19), // bs08Type33Events
    (0x468d18, 19), // bs08Type34Events
    (0x469f68, 18), // bs10Type36Events
    (0x46af50, 18), // bs11Type37Events
    (0x46d528, 18), // pl20Type83Events
    (0x46d920, 18), // pl01Type84Events
    (0x46dcb8, 18), // pl02Type85Events
    (0x46eb88, 18), // bs13Type39Events
    (0x470388, 18), // bs19Type45Events
    (0x471648, 18), // bs21Type104Events
    (0x472930, 18), // bs22Type105Events
    (0x484f38, 18), // em00Type46Events
    (0x484f80, 18), // em00Type47Events
    (0x484fc8, 18), // em00Type48Events
    (0x486ba8, 18), // bs09Type35Events
    (0x486bf0, 18), // em02Type53Events
    (0x4878f8, 18), // em03Type54Events
    (0x489618, 18), // em04Type55Events
    (0x489660, 18), // em04Type56Events
    (0x48aad8, 18), // em05Type57Events
    (0x48b620, 18), // em06Type60Events
    (0x48da50, 18), // em08Type62Events
    (0x48e518, 18), // em09Type63Events
    (0x48f168, 18), // em10Type64Events
    (0x491168, 18), // npc07Type10Events
    (0x493088, 18), // em28Type71Events
    (0x494e00, 18), // em18Type73Events
    (0x494e48, 18), // em18Type74Events
    (0x494e90, 18), // em18Type75Events
    (0x497768, 18), // em24Type81Events
    (0x498d40, 18), // em29Type108Events
    (0x499998, 18), // em30Type111Events
    (0x4c52e8, 8),  // npc00Type3Events
    (0x4c5e58, 8),  // npc01Type4Events
    (0x4c6a5c, 8),  // npc06Type9Events
    (0x4cf458, 18), // rikimaruFrameEvents
    (0x4d2410, 18), // ayameFrameEvents
    (0x4d3f60, 18), // tesshuFrameEvents
];

// Two BS03 attacks and two scripted scenes bypass the profile tables.
const DIRECT: [(u32, usize); 4] = [
    (0x4626d0, 10),
    (0x462748, 39),
    (0x491ea0, 52),
    (0x465338, 6),
];

pub struct Cues {
    pub windows: [u8; 36],
    pub records: Vec<u8>,
    pub tables: Vec<Vec<Option<u32>>>,
    pub direct: [Range<usize>; DIRECT.len()],
    pub hits: Vec<(usize, usize)>,
}

impl Cues {
    /// Stage sounds referenced directly by positional and global frame events.
    pub fn stage_sounds(&self, table: u32) -> impl Iterator<Item = u16> + '_ {
        TABLES
            .iter()
            .position(|t| t.0 == table)
            .into_iter()
            .flat_map(|i| self.tables[i].iter().flatten())
            .flat_map(|&start| {
                self.records[start as usize..]
                    .chunks_exact(12)
                    .take_while(|event| event[..2] != [255; 2])
            })
            .filter(|event| matches!(u16::from_le_bytes([event[2], event[3]]), 1 | 4))
            .map(|event| u16::from_le_bytes([event[4], event[5]]))
            .filter(|id| (3001..4000).contains(id))
    }

    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut windows = [0u8; 36];
        windows[..12].copy_from_slice(slice(exe, data_offset(0x473890)?, 12)?);
        for (index, window) in windows[12..].chunks_exact_mut(6).enumerate() {
            window.copy_from_slice(slice(exe, data_offset(0x472df0)? + index * 8, 6)?);
        }
        let mut cues = Self {
            windows,
            records: Vec::new(),
            tables: Vec::with_capacity(TABLES.len()),
            direct: std::array::from_fn(|_| 0..0),
            hits: Vec::new(),
        };
        let mut offsets = BTreeMap::new();
        for (table, count) in TABLES {
            let table = data_offset(table)?;
            let mut slots = Vec::with_capacity(count);
            for i in 0..count {
                let address = u32_le(exe, table + i * 4)?;
                if address == 0 {
                    slots.push(None);
                    continue;
                }
                if !address.is_multiple_of(4) {
                    return Err("Unaligned RFD event address".into());
                }
                if !offsets.contains_key(&address) {
                    let range = cues.append(exe, address, 64)?;
                    for (index, offset) in range.step_by(12).enumerate() {
                        offsets.insert(address + index as u32 * 12, offset as u32);
                    }
                }
                slots.push(Some(offsets[&address]));
            }
            cues.tables.push(slots);
        }
        for (index, (address, count)) in DIRECT.into_iter().enumerate() {
            let range = cues.append(exe, address, count)?;
            if range.len() != 12 * count {
                return Err("Invalid RFD scene event count".into());
            }
            cues.direct[index] = range;
        }
        Ok(cues)
    }

    fn append(&mut self, exe: &[u8], address: u32, capacity: usize) -> Result<Range<usize>> {
        // Limit each script to the original handler and signature. The
        // handler indexes follow the order of the local bindings.
        let callback = match address {
            0x45d648 | 0x462748 => Some((19, 0x6f700, 0, 4)), // damageShotSubject
            0x45efa8 => Some((18, 0x71ad0, 1, 21)),           // bs01CaptureHit
            0x465268 | 0x4715a0 => Some((19, 0x7d560, 2, 1)), // bs05CaptureHit
            0x4701e0 => Some((19, 0x7d560, 2, 5)),
            0x4674a8 => Some((18, 0x84250, 3, 5)), // shootHeldActor
            0x489210 => Some((19, 0x1b7c70, 4, 1)), // em04CaptureHit
            0x491098 | 0x4910c8 => Some((18, 0x1c73c0, 5, 1)), // em12GrabHit
            0x491ea0 => Some((19, 0x7ddb0, 6, 11)), // damageScenePlayer
            0x465338 => Some((19, 0x7ddb0, 6, 1)),
            _ => None,
        };
        let track = checked_track(
            exe,
            address,
            capacity,
            callback.map(|(kind, handler, ..)| (kind, handler)),
        )?;
        let start = self.records.len();
        self.records.extend_from_slice(track);
        if let Some((kind, _, handler, expected)) = callback {
            let before = self.hits.len();
            for (i, event) in track.chunks_exact(12).enumerate() {
                if u16_le(event, 2)? == kind {
                    self.hits.push((start + i * 12 + 4, handler));
                }
            }
            if self.hits.len() - before != expected {
                return Err(format!("Invalid RFD hit event count at {address:#x}"));
            }
        }
        Ok(start..self.records.len())
    }
}
