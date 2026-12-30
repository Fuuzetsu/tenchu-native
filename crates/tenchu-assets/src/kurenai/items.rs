//! Static inventory rules and scenario loadouts from SLPS-25384.
use super::{Assets, vector};
use crate::{ReadAt, Result, i16_le, u16_le};

mod placement;
pub use placement::{ItemMap, Placement};

pub const BASE: i16 = 10000;

// SLPS-25384 items that call Loop_SE_Request, including the first bee.
pub const LOOP_SOURCES: [i16; 7] = [0x2715, 0x271e, 0x2721, 0x2723, 0x2736, 0x2768, 0x2769];

#[derive(Clone, Copy, Debug, Default)]
pub struct Item {
    pub flags: u16,
    pub initial_count: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Stack {
    pub item: i16,
    pub count: u8,
}

pub type Loadout = [Stack; 6];

#[derive(Clone, Copy, Debug, Default)]
pub struct WorldItem {
    pub body_offset: f32,
    pub model: i32,
    /// NinguInit's (TgKP bank, model number), including WeaponTable redirects.
    pub legacy: Option<(u16, u16)>,
    /// KMDv corners for the camera distance used by Loop_SE_Request.
    pub loop_bounds: Option<[[f32; 3]; 2]>,
}

pub struct SpearTrap {
    pub start: [f32; 3],
    pub ready: [f32; 3],
    pub angles: [f32; 3],
    pub end: [f32; 3],
    pub anchor: [f32; 3],
    pub direction: [f32; 3],
    pub thrust: f32,
    pub shadow_y: f32,
    pub slide: f32,
    pub bounds: [[f32; 3]; 2],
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
    pub(super) fn spear_trap(&self) -> Result<SpearTrap> {
        use crate::darkness::float;
        let data = self.table(0x3776a0, 112)?;
        let (slot, index) = self
            .world_item(0x2781)?
            .legacy
            .ok_or("Missing Kurenai spear trap weapon")?;
        Ok(SpearTrap {
            start: vector(data, 0)?,
            ready: vector(data, 16)?,
            angles: vector(data, 32)?,
            end: vector(data, 48)?,
            anchor: vector(data, 64)?,
            direction: vector(data, 80)?,
            thrust: float(data, 96)?,
            shadow_y: float(data, 100)?,
            slide: float(data, 104)?,
            bounds: self.legacy_bounds(slot, index)?,
        })
    }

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

    fn world_item(&self, code: i16) -> Result<WorldItem> {
        let row = self.table(0x357540 + (code - BASE) as usize * 12, 12)?;
        let model = crate::u32_le(row, 8)? as i32;
        let legacy = match code {
            0x274d | 0x2760 | 0x2764..=0x2767 | 0x276c..=0x276f | 0x2772 | 0x2781 => {
                // The retail decoder even indexes WeaponTable with 0x2774
                // for categories 0x2764/66/67. Read that word from the ELF.
                let kind = u16::try_from(model).map_err(|_| "Invalid Kurenai item weapon")?;
                let index = self.pointer(0x34ff80 + usize::from(kind) * 48)?;
                u16::try_from(index).ok().map(|index| (77, index))
            }
            _ => model
                .checked_sub(i32::from(BASE))
                .and_then(|n| u16::try_from(n).ok())
                .map(|index| (78, index)),
        };
        Ok(WorldItem {
            body_offset: crate::darkness::float(row, 4)?,
            model,
            legacy,
            loop_bounds: None,
        })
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
        for (i, item) in world.iter_mut().enumerate() {
            *item = self.world_item(BASE + i as i16)?;
        }
        let data = self
            .character_file(78, 0)?
            .ok_or("Missing Kurenai item models")?;
        for code in LOOP_SOURCES {
            let item = &mut world[(code - BASE) as usize];
            let Some((78, index)) = item.legacy else {
                return Err(format!("Missing Kurenai loop item {code}"));
            };
            item.loop_bounds = Some(super::skin::item_loop_bounds(&data, index)?);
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
