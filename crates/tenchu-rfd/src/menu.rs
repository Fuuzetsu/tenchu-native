//! The title menus repeat directions but only act on the edge of Start,
//! confirm and cancel. Confirm and cancel follow the active game settings.
pub(crate) mod heroes;
pub(crate) mod loading;
pub(crate) mod mission;
pub(crate) mod multiplayer;
pub(crate) mod options;
pub(crate) mod paper;
pub(crate) mod title;
pub(crate) mod tutorial;
use crate::{Pad, campaign::Hero, save::Record};
use bytemuck::{Pod, Zeroable};

const PAL: u32 = 0x8000000;
const CLOSE: u32 = 1;
const OPEN: u32 = 2;
const ADVANCE: u32 = 4;

const ALL_MISSIONS: u32 = 0x4000;
const ALL_LAYOUTS: u32 = 0x8000;

#[repr(C)]
#[derive(Clone, Copy, Default, Pod, Zeroable)]
pub(crate) struct Keys {
    pub codes: u32,
    pub directions: u16,
    pub pressed: u16,
    pub confirm: u16,
    pub cancel: u16,
}

impl Keys {
    pub fn confirm(self) -> bool {
        self.pressed & self.confirm != 0
    }

    pub fn cancel(self) -> bool {
        self.pressed & self.cancel != 0
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug, PartialEq)]
struct Selection {
    mission: i16,
    layout: i16,
    old_mission: i16,
    old_layout: i16,
}

#[derive(Default, PartialEq, Debug)]
struct Choice {
    preview: bool,
    result: u8,
}

impl Selection {
    fn update(&mut self, list: &mut [Record], keys: &mut Keys) -> Choice {
        if keys.codes & ALL_MISSIONS != 0 {
            for record in &mut *list {
                record.rank[0] = record.rank[0].max(0);
            }
            keys.codes &= !ALL_MISSIONS;
        }
        if keys.codes & ALL_LAYOUTS != 0 {
            for rank in &mut list[self.mission as usize].rank[1..] {
                *rank = (*rank).max(0);
            }
            keys.codes &= !ALL_LAYOUTS;
        }
        self.old_mission = self.mission;
        self.old_layout = self.layout;
        let ranks = list[self.mission as usize].rank;
        for (key, step) in [(Pad::LEFT, -1), (Pad::RIGHT, 1)] {
            if keys.directions & key == 0 {
                continue;
            }
            loop {
                self.layout += step;
                match ranks.get(self.layout as usize) {
                    Some(&rank) if rank < 0 => continue,
                    None => self.layout = self.old_layout,
                    _ => {}
                }
                break;
            }
        }
        for (key, step) in [(Pad::UP, -1), (Pad::DOWN, 1)] {
            if keys.directions & key == 0 {
                continue;
            }
            self.mission += step;
            let Some(next) = list.get(self.mission as usize) else {
                // Crossing the edge of the map suppresses confirmation,
                // even after a successful horizontal move this tick.
                self.mission = self.old_mission;
                return Choice::default();
            };
            if let Some(layout) = next.rank[..=self.layout as usize]
                .iter()
                .rposition(|&r| r >= 0)
            {
                self.layout = layout as i16;
            } else {
                self.mission = self.old_mission;
                self.layout = self.old_layout;
            }
        }
        Choice {
            preview: self.mission != self.old_mission || self.layout != self.old_layout,
            result: if keys.confirm() {
                1
            } else if keys.cancel() {
                2
            } else {
                0
            },
        }
    }
}

use crate::{
    graphics::{packet::Sprite, queue::Queue},
    host::Memory,
};
use bytemuck::bytes_of;
use tenchu_assets::Result;
fn portrait_camera(ram: &mut Memory<'_>, camera: u32) -> Result<()> {
    ram.write(camera, bytes_of(&[0f32, -134.22202, -230.57549, 1.]))?;
    ram.write(camera + 64, bytes_of(&[0f32, -155.20221, -0.073035, 1.]))?;
    ram.write(camera + 80, bytes_of(&800f32))?;
    Ok(())
}
fn show(q: &mut Queue, tile: &Sprite) -> Result<()> {
    q.select(tile.texture as u32)?;
    q.sprite(tile);
    Ok(())
}

fn draw(q: &mut Queue, sprites: &[Sprite]) -> Result<()> {
    for tile in sprites {
        show(q, tile)?;
    }
    Ok(())
}

fn top(tile: &mut Sprite, y: i32) {
    tile.corners[0][1] = ((y >> 1) + 1936) << 4;
    tile.corners[1][1] = tile.corners[0][1] + tile.height;
}

fn left(tile: &mut Sprite, x: i32) {
    tile.corners[0][0] = x;
    tile.corners[1][0] = x + tile.width;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::Progress;

    #[test]
    fn map_boundaries_and_layout_gaps() {
        let mut records = Progress::default().missions[1];
        records[0].rank = [4, -1, 0];
        records[1].rank = [3, 0, -1];
        let mut selection = Selection::default();
        let mut keys = Keys {
            directions: Pad::UP | Pad::RIGHT,
            pressed: Pad::A,
            confirm: Pad::A,
            ..Default::default()
        };
        assert_eq!(selection.update(&mut records, &mut keys), Choice::default());
        assert_eq!((selection.mission, selection.layout), (0, 2));
        keys.directions = Pad::DOWN;
        assert_eq!(
            selection.update(&mut records, &mut keys),
            Choice {
                preview: true,
                result: 1
            }
        );
        assert_eq!((selection.mission, selection.layout), (1, 1));
        keys.directions = Pad::LEFT | Pad::DOWN;
        assert_eq!(
            selection.update(&mut records, &mut keys),
            Choice {
                preview: false,
                result: 1
            }
        );
        assert_eq!((selection.mission, selection.layout), (1, 1));
    }
}
