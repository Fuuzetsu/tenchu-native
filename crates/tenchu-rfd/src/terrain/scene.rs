//! Install stage hooks once and let the existing room queue finish before
//! doors, glass, gates and fixed light sources can start.
use crate::host::{Host, Memory, op};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Selection {
    pub room: Option<u32>,
    pub alternate: bool,
    pub zone: bool,
    pub lighting: Option<u32>,
}

impl Selection {
    fn mount(&mut self, stage: u32) {
        self.room = Some(match stage {
            0..=9 | 17 | 18 | 26 | 29 | 30 => stage,
            16 | 28 => 16,
            _ => return,
        });
        self.alternate = false;
        if !matches!(stage, 1 | 6 | 8 | 9) {
            self.zone = stage == 7;
        }
        self.lighting = match stage {
            0..=7 | 17 | 26 | 29 | 30 => Some(stage),
            16 | 28 => Some(0),
            _ => self.lighting,
        };
    }
    pub(crate) fn fixed(&mut self, lights: bool) {
        self.room = Some(if lights { 12 } else { 10 });
        self.zone = false;
        self.alternate = false;
    }
    pub(crate) fn passage(&self) -> Option<u32> {
        self.room.filter(|id| matches!(id, 0..=4 | 6 | 17 | 29))
    }
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Hooks {
    fall: u32,
    enemy: u32,
    draw: u32,
    response: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Functions {
    falls: [u32; 8],
    enemies: [u32; 2],
    draw: u32,
    response: u32,
}

impl Hooks {
    fn select(&mut self, stage: usize, f: Functions) {
        if !matches!(stage,0..=9|16..=18|26|28..=30) {
            return;
        }
        self.fall = match stage {
            1 | 2 => f.falls[stage - 1],
            4 => f.falls[2],
            6..=9 => f.falls[stage - 3],
            30 => f.falls[7],
            _ => 0,
        };
        self.enemy = match stage {
            2 => f.enemies[0],
            9 => f.enemies[1],
            _ => 0,
        };
        if !matches!(stage, 4 | 7 | 18 | 26) {
            self.draw = f.draw;
        }
        match stage {
            1 | 6 | 8 | 9 => {}
            7 => {
                self.response = f.response;
            }
            _ => {
                self.response = 0;
            }
        }
    }
}

const DOORS: u32 = 1;
const SHARDS: u32 = 2;
const WALL: u32 = 4;
const GATE: u32 = 8;
const CANDLES: u32 = 16;
const TOWER: u32 = 32;
const BINDINGS: u32 = 64;
const CLEAR: u32 = 128;

fn finished(stage: u32, layout: u32) -> u32 {
    match stage {
        0 | 16 | 28 | 29 => DOORS | SHARDS,
        1 => SHARDS,
        2 | 3 | 17 => DOORS,
        4 => SHARDS | WALL,
        9 if layout == 0 => BINDINGS,
        9 => CLEAR,
        10 | 20 => CANDLES,
        12 | 22 => TOWER,
        30 => DOORS | SHARDS | GATE,
        _ => 0,
    }
}

pub(crate) fn request(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    operation: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    match operation {
        op::MountScene => {
            host.terrain.scene.mount(a);
            let mut hooks: Hooks = ram.read(b)?;
            hooks.select(a as usize, ram.read(c)?);
            ram.write(b, bytes_of(&hooks))?;
            if !matches!(a,10..=15|20..=25) {
                host.terrain.selector = Some(match a {
                    0 | 16 | 28 => 0,
                    1 | 3 | 9 | 17 | 30 => a as u8,
                    _ => 255,
                });
                match a {
                    0 | 16 | 28 => host.terrain.alternate = true,
                    17 | 26 | 29 | 30 => host.terrain.alternate = false,
                    _ => {}
                }
            }
            if a == 5 {
                let [layout, layer, masks]: [u32; 3] = ram.read(d)?;
                if layout <= 2 {
                    ram.write(layer, bytes_of(&if layout == 0 { 0u16 } else { 2u16 }))?;
                    ram.write(masks, bytes_of(&host.files.regions.garden_draw))?;
                    return Ok(1);
                }
            }
            Ok(0)
        }
        op::StageReady => Ok(finished(a, b)),
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alternate_maps_return_to_the_original_handler_on_remount() {
        let mut selection = Selection::default();
        selection.mount(2);
        selection.alternate = true;
        selection.mount(2);
        assert!(!selection.alternate);
        assert_eq!(selection.passage(), Some(2));
        selection.mount(28);
        assert_eq!(selection.room, Some(16));
        assert_eq!(selection.lighting, Some(0));
        assert_eq!(selection.passage(), None);
    }
    #[test]
    fn fixed_scenes_clear_the_zone_callback_at_startup() {
        let mut selection = Selection::default();
        selection.mount(7);
        selection.mount(12);
        assert!(selection.zone);
        selection.fixed(true);
        assert!(!selection.zone);
        assert_eq!(selection.room, Some(12));
    }
}
