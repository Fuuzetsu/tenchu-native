//! Static inventory rules and scenario loadouts from SLPS-25384.
use super::Assets;
use crate::{ReadAt, Result, i16_le, u16_le};

mod placement;
pub use placement::{ItemMap, Placement};

pub const BASE: i16 = 10000;

#[derive(Clone, Copy, Debug, Default)]
pub struct Item {
    pub flags: u16,
    pub initial_count: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stack {
    pub item: i16,
    pub count: u8,
}

pub type Loadout = [Stack; 6];

#[derive(Clone, Copy, Debug, Default)]
pub struct WorldItem {
    pub body_offset: f32,
    pub model: i32,
}
pub struct Items {
    pub world: [WorldItem; 114],
    pub definitions: [Item; 111],
    pub boss_practice: Loadout,
    pub survival_start: Loadout,
    pub survival: [Loadout; 7],
    pub tutorial_start: Loadout,
    pub tutorial_third: Loadout,
    pub boss_start: Loadout,
}

impl Items {
    pub fn get(&self, code: i16) -> Option<&Item> {
        self.definitions.get(code.checked_sub(BASE)? as usize)
    }
}

impl<S: ReadAt> Assets<S> {
    fn loadout(&self, address: usize) -> Result<Loadout> {
        let mut out = Loadout::default();
        for i in 0..=out.len() {
            let row = self.table(address + 4 * i, 4)?;
            let item = i16_le(row, 0)?;
            if item == -1 {
                return Ok(out);
            }
            if !(BASE..BASE + 111).contains(&item) {
                return Err("Invalid Kurenai carry item".into());
            }
            let slot = out.get_mut(i).ok_or("Oversized Kurenai loadout")?;
            *slot = Stack {
                item,
                count: row[2],
            };
        }
        Err("Unterminated Kurenai loadout".into())
    }

    pub fn items(&self) -> Result<Items> {
        let mut definitions = [Item::default(); 111];
        let rows = self.table(0x3506b0, definitions.len() * 4)?;
        for (item, row) in definitions.iter_mut().zip(rows.chunks_exact(4)) {
            *item = Item {
                flags: u16_le(row, 0)?,
                initial_count: row[2],
            };
        }
        let mut survival = [Loadout::default(); 7];
        for (index, out) in survival.iter_mut().enumerate() {
            *out = self.loadout(self.pointer(0x37ee20 + 4 * index)?)?;
        }
        let mut world = [WorldItem::default(); 114];
        let rows = self.table(0x357540, world.len() * 12)?;
        for (item, row) in world.iter_mut().zip(rows.chunks_exact(12)) {
            *item = WorldItem {
                body_offset: crate::darkness::float(row, 4)?,
                model: crate::u32_le(row, 8)? as i32,
            };
        }
        Ok(Items {
            world,
            definitions,
            boss_practice: self.loadout(0x4626a0)?,
            survival_start: self.loadout(0x3506a0)?,
            survival,
            tutorial_start: self.loadout(0x4627b8)?,
            tutorial_third: self.loadout(0x375c00)?,
            boss_start: self.loadout(0x4641a8)?,
        })
    }
}
