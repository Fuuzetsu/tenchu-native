//! Install stage hooks once and let the existing room queue finish before
//! doors, glass, gates and fixed light sources can start.
use crate::host::{Host, Memory, op};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Hooks {
    room: u32,
    bounds: u32,
    fall: u32,
    enemy: u32,
    draw: u32,
    response: u32,
    zone: u32,
    lighting: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Functions {
    rooms: [u32; 16],
    bounds: [u32; 8],
    falls: [u32; 8],
    enemies: [u32; 2],
    draw: u32,
    response: u32,
    zone: u32,
    lights: [u32; 11],
}

impl Hooks {
    fn select(&mut self, stage: usize, f: Functions) {
        self.room = f.rooms[match stage {
            0..=9 => stage,
            16 | 28 => 10,
            17 => 11,
            18 => 12,
            26 => 13,
            29 => 14,
            30 => 15,
            _ => return,
        }];
        self.bounds = match stage {
            0..=4 => f.bounds[stage],
            6 => f.bounds[5],
            17 => f.bounds[6],
            29 => f.bounds[7],
            _ => 0,
        };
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
                self.zone = f.zone;
            }
            _ => {
                self.response = 0;
                self.zone = 0;
            }
        }
        self.lighting = match stage {
            0..=7 => f.lights[stage],
            16 | 28 => f.lights[0],
            17 => f.lights[8],
            26 => f.lights[9],
            29 | 30 => f.lights[10],
            _ => self.lighting,
        };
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
