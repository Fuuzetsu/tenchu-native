//! Progress records shared by the title, loadout and results screens.
//! The on-disc record has 32 stock entries per hero and three layout ranks
//! per mission. The portable file prepends a SHA-256 of the entire payload.
use bytemuck::{Pod, Zeroable};
use sha2::{Digest, Sha256};

mod bridge;
mod settings;
mod transfer;
pub(crate) use settings::{default_layout, settings};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub struct Item {
    pub id: i8,
    pub count: u8,
}

impl Item {
    pub const EMPTY: Self = Self { id: -1, count: 0 };
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub struct Stock {
    pub items: [Item; 32],
    pub funds: i32,
}

impl Stock {
    fn initial(items: &[(i8, u8)], funds: i32) -> Self {
        let mut stock = Self {
            items: [Item::EMPTY; 32],
            funds,
        };
        for (slot, &(id, count)) in stock.items.iter_mut().zip(items) {
            *slot = Item { id, count };
        }
        stock
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub struct Record {
    pub cleared: i8,
    pub rank: [i8; 3],
    pub score: i32,
    pub time: i32,
    pub skill: i8,
    reserved: [u8; 3],
}

impl Record {
    fn initial(open: bool, skill: i8) -> Self {
        Self {
            cleared: 0,
            rank: [if open { 0 } else { -1 }, -1, -1],
            score: 0,
            time: 359994,
            skill,
            reserved: [if skill < 0 { 255 } else { 0 }, 0, 0],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub struct Progress {
    pub flags: [i8; 8],
    pub unlocks: u32,
    pub inventory: [Stock; 3],
    pub missions: [[Record; 14]; 3],
    pub extra: [Record; 6],
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            flags: [0; 8],
            unlocks: 3,
            inventory: [
                Stock::initial(&[(0, 1), (3, 2), (5, 5), (8, 5), (13, 6), (2, 1)], 0),
                Stock::initial(&[(0, 1), (3, 2), (5, 5), (8, 5), (13, 6), (30, 1)], 0),
                Stock::initial(
                    &[
                        (0, 1),
                        (3, 2),
                        (4, 0),
                        (6, 5),
                        (7, 0),
                        (9, 2),
                        (11, 3),
                        (14, 0),
                    ],
                    1000,
                ),
            ],
            missions: std::array::from_fn(|hero| {
                std::array::from_fn(|mission| {
                    if mission == 13 {
                        Record::zeroed()
                    } else {
                        Record::initial(mission == 0, i8::from(hero == 2 && mission < 8))
                    }
                })
            }),
            extra: std::array::from_fn(|mission| Record::initial(mission == 0, -1)),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub struct SaveData {
    version: i32,
    pub difficulty: i8,
    pub effects_volume: i8,
    pub music_volume: i8,
    pub voice: i8,
    pub controls: [[i8; 16]; 4],
    pub vibration: [i8; 4],
    pub settings: [i8; 4],
    pub flags: u16,
    setting_52: i8,
    pub manual_camera: [i8; 4],
    padding: u8,
    pub progress: Progress,
    reserved: u32,
}
const _: () = assert!(size_of::<SaveData>() == 0x434);

impl Default for SaveData {
    fn default() -> Self {
        Self {
            version: 10,
            difficulty: 1,
            effects_volume: 100,
            music_volume: 100,
            voice: 0,
            controls: [[0, 1, 2, 3, 4, 5, 6, 7, -1, -1, -1, -1, -1, -1, -1, -1]; 4],
            vibration: [1; 4],
            settings: [1; 4],
            flags: 0,
            setting_52: 1,
            manual_camera: [0; 4],
            padding: 0,
            progress: Progress::default(),
            reserved: 0,
        }
    }
}

pub fn valid_save(data: &[u8]) -> bool {
    data.len() == 32 + size_of::<SaveData>() && data[..32] == Sha256::digest(&data[32..])[..]
}

impl SaveData {
    pub fn encode(&self) -> Vec<u8> {
        let bytes = bytemuck::bytes_of(self);
        let mut out = Vec::with_capacity(32 + bytes.len());
        out.extend_from_slice(&Sha256::digest(bytes));
        out.extend_from_slice(bytes);
        out
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        valid_save(bytes).then(|| bytemuck::pod_read_unaligned(&bytes[32..]))
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Slot {
    pub bytes: Option<Vec<u8>>,
    pub changed: bool,
    auto_load: i32,
    active: Option<transfer::Transfer>,
}

impl Slot {
    pub fn new(bytes: Option<Vec<u8>>) -> Self {
        Self {
            bytes,
            ..Default::default()
        }
    }

    fn load(&self, current: &mut SaveData) -> bool {
        let Some(file) = self.bytes.as_deref() else {
            return false;
        };
        if file.len() != 32 + size_of::<SaveData>() {
            return false;
        }
        // The payload is read before the signature is checked. Only a
        // successful read puts the local voice choice back.
        let voice = current.voice;
        *current = bytemuck::pod_read_unaligned(&file[32..]);
        if !valid_save(file) {
            return false;
        }
        current.voice = voice;
        true
    }

    fn write(&mut self, save: &SaveData) {
        self.bytes = Some(save.encode());
        self.changed = true;
    }
}
