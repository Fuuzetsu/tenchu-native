//! Stage-local batches keep their particles when an area hides them.
use super::{Flames, lists::CANDLES};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use tenchu_assets::darkness::lighting::rooms::Room;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Batch {
    pub count: i16,
    pub kind: i16,
    pub flags: i16,
    pub slot: u8,
    pub dynamic: u8,
    pub lit: u8,
    pub contact: u8,
}

impl Batch {
    pub fn dynamic(slot: u8, count: i16, kind: i16, flags: i16, lit: bool) -> Self {
        Self {
            count,
            kind,
            flags,
            slot,
            dynamic: 1,
            lit: lit as u8,
            contact: 0,
        }
    }
}

pub(super) fn batches(room: &Room, stage: u32, layout: u32) -> Vec<Batch> {
    let mut batches = Vec::new();
    for (index, sites) in room.flames.iter().enumerate() {
        if stage == 3 && index == 3 && layout != 0 {
            break;
        }
        let (kind, flags) = match (stage, index) {
            (2, _) | (3, 2) | (17, 0) => (0, 0x15),
            (3, 3) => (1, 0x15),
            (5, 0 | 1 | 6) => (0, 2),
            (5, 10 | 11) | (17, 1 | 2) => (2, 4),
            (5, 12) => (1, 16),
            (6, 0) => (0, 6),
            (6, 2) => (0, 0x21),
            (7, 0 | 2) => (0, 0x25),
            (7, 3 | 4) => (2, 0x24),
            (12, 1) => (1, 0x101),
            (5 | 6 | 10 | 12, _) => (0, 1),
            _ => (0, 5),
        };
        batches.push(Batch {
            count: sites.len() as i16,
            kind,
            flags,
            slot: index as u8,
            dynamic: 0,
            lit: 0,
            contact: 0,
        });
    }
    batches
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Visibility {
    pub stage: u32,
    pub areas: u32,
    pub layout: u32,
    pub mission: u32,
    pub event: i32,
    pub selector: i32,
}

impl Visibility {
    pub fn update(self, room: &Room, counts: &mut [i16; 13]) -> bool {
        let mask = self.areas;
        let masks: &[u32] = match self.stage {
            3 => &[0x9000000, 0x40, 0x400],
            5 => &[
                0x10, 0x20000, 0xc, 0x10, 0xe0, 0x600, 0x800, 0x3800, 0x4000, 0x18000, 0x10,
                0x20000, 2,
            ],
            6 => &[0x20000, 0x3000, 0x901c, 0x41e0, 0x110000],
            7 => &[0, 0, 0x1000, 0x104100, 0x50400],
            8 => &[0x102, 4, 0x200, 8, 0x70],
            9 => &[2, 0xc, 0x70, 0x80, 0x100],
            _ => &[],
        };
        for (i, sites) in room.flames.iter().enumerate() {
            let visible = match (self.stage, i) {
                (2, _) if self.selector != 0 => i == 2,
                (2, _) => i == usize::from(mask & 0x40200 != 0),
                (17, _) => (self.selector == 5) == (i != 1),
                (3, 3) if self.layout != 0 => continue,
                (3, 3) => self.mission & 1 != 0 && self.event == 0,
                (7, 0 | 1) => continue,
                (29, _) => mask == i as u32,
                (30, _) => true,
                _ => masks.get(i).is_some_and(|m| mask & m != 0),
            };
            counts[i] = if !visible {
                0
            } else if (self.stage, i) == (7, 4) {
                // Thirteen lanterns are created but this area only shows seven.
                7
            } else {
                sites.len() as i16
            };
        }
        self.stage == 6 && mask & 0x20000 != 0
    }
}

impl Flames {
    pub(super) fn place(&mut self, room: &Room, stage: u32, layout: u32) -> Vec<Batch> {
        let mut batches = batches(room, stage, layout);
        self.fixed.clear();
        for (i, batch) in batches.iter_mut().enumerate() {
            let sites = &room.flames[i];
            if matches!(stage, 10 | 12) {
                let torch = batch.kind == 1;
                let slot = if torch { 0 } else { CANDLES };
                let list = &mut self.lists.groups[slot];
                list.count = sites.len();
                for (i, &position) in sites.iter().enumerate() {
                    list.positions[i] = position.into();
                    if torch {
                        list.lights[i] = 10 + i as i16;
                    }
                }
                batch.slot = slot as u8;
                batch.dynamic = 1;
                batch.lit = torch as u8;
                batch.contact = torch as u8;
            } else {
                self.fixed
                    .push(sites.iter().copied().map(Vec3::from).collect());
                self.counts[i] = batch.count;
            }
        }
        batches
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_seven_keeps_the_first_two_lists_and_only_shows_seven_of_thirteen_lanterns() {
        let room = Room {
            flames: [11, 22, 22, 7, 13].map(|n| vec![[0.; 3]; n]).into(),
            ..Room::default()
        };
        let mut fire = Flames::default();
        fire.place(&room, 7, 0);
        assert_eq!(&fire.counts[..5], &[11, 22, 22, 7, 13]);
        let mut visible = Visibility {
            stage: 7,
            areas: 0x400,
            ..Visibility::zeroed()
        };
        visible.update(&room, &mut fire.counts);
        assert_eq!(&fire.counts[..5], &[11, 22, 0, 0, 7]);
        visible.areas = 0x1000;
        visible.update(&room, &mut fire.counts);
        assert_eq!(&fire.counts[..5], &[11, 22, 22, 0, 0]);
    }
}
