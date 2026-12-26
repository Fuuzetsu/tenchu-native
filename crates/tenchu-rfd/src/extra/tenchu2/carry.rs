use crate::{host::Memory, items::transition::Carried, results::Stats};
use serde::{Deserialize, Serialize};
use tenchu_assets::Result;

#[derive(Clone, Default, Serialize, Deserialize)]
pub(crate) struct Carry {
    pub players: Vec<Player>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Player {
    pub id: u32,
    health: f32,
    maximum: f32,
    items: Carried,
    statistics: Stats,
}

impl Carry {
    pub fn read(ram: &Memory<'_>, actors: u32, stats: u32) -> Result<Self> {
        let mut players = Vec::new();
        for slot in 0..crate::arena::MAX_PLAYERS {
            let id = crate::arena::id(slot) as u32;
            let actor = ram.read::<u32>(actors + id * 4)?;
            if actor == 0 {
                continue;
            }
            players.push(Player {
                id,
                health: ram.read(actor + 72)?,
                maximum: ram.read(actor + 80)?,
                items: Carried::read(ram, actor)?,
                statistics: ram.read(stats + id * size_of::<Stats>() as u32)?,
            });
        }
        Ok(Self { players })
    }
}

impl Player {
    pub fn restore_items(&self, ram: &mut Memory<'_>, actor: u32) -> Result<Option<i32>> {
        self.items.restore(ram, actor)
    }

    pub fn restore_vitals(&self, ram: &mut Memory<'_>, actor: u32, stats: u32) -> Result<()> {
        let maximum: f32 = ram.read(actor + 80)?;
        let health = if self.maximum > 0. && maximum != self.maximum {
            self.health * maximum / self.maximum
        } else {
            self.health
        }
        .clamp(0., maximum);
        ram.write(actor + 72, bytemuck::bytes_of(&health))?;
        ram.write(actor + 84, bytemuck::bytes_of(&health))?;
        let address = stats + self.id * size_of::<Stats>() as u32;
        let current: Stats = ram.read(address)?;
        let mut carried = self.statistics;
        carried.character = current.character;
        ram.write(address, bytemuck::bytes_of(&carried))
    }
}
