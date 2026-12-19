//! The title menus repeat directions but only act on the edge of Start,
//! confirm and cancel. Confirm and cancel follow the active game settings.
pub(crate) mod loading;
pub(crate) mod title;
use crate::{Pad, campaign::Hero, host::Memory, save::Record};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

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

pub(crate) fn select(ram: &mut Memory<'_>, [a, b, c, d]: [u32; 4]) -> Result<u32> {
    let hero = *Hero::ALL
        .get(d as usize)
        .ok_or("Invalid RFD mission menu hero")?;
    let mut keys: Keys = ram.read(a)?;
    let mut current: Selection = ram.read(b)?;
    let mut list: [Record; 14] = ram.read(c)?;
    let missions = &mut list[..hero.story().len()];
    if current.mission as usize >= missions.len() || !(0..=2).contains(&current.layout) {
        return Err("Invalid RFD mission selection".into());
    }
    let choice = current.update(missions, &mut keys);
    ram.write(a, bytes_of(&keys))?;
    ram.write(b, bytes_of(&current))?;
    ram.write(c, bytes_of(&list))?;
    Ok(u32::from(choice.result) | (u32::from(choice.preview) << 8))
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
