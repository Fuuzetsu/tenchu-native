//! Stage geometry streaming. A loaded mesh can back several draw slots.
use std::collections::VecDeque;
use tenchu_assets::{
    Result,
    darkness::areas::{Destination, Geometry, Stage},
};

mod bridge;
pub(crate) mod change;
mod loader;
pub(crate) mod rooms;
pub(crate) mod startup;

const READY: u8 = 0x80;
const EMPTY: u8 = 99;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Areas {
    change: change::Change,
    loaded: [u8; 8],
    modes: [u16; 8],
    queue: VecDeque<(usize, i8)>,
    pending: Option<i8>,
    load: Option<loader::Load>,
    step: u32,
    index: usize,
}

#[derive(Clone, Copy)]
enum Fade {
    ToHalfBlack = 4,
    FromHalfBlack = 5,
}

impl Areas {
    fn enqueue(&mut self, slot: usize, area: i8) {
        if let Some(i) = self.queue.iter().position(|&(s, _)| s == slot) {
            if self.queue[i].1 == area {
                return;
            }
            self.queue.remove(i);
        }
        if self.queue.len() < 14 {
            self.queue.push_back((slot, area));
        }
    }

    fn transition(
        &mut self,
        stage: &Stage,
        destination: i8,
        flags: &mut u32,
    ) -> Result<Option<Fade>> {
        if stage.destinations.is_empty() || destination < 100 {
            return Ok(None);
        }
        let &Destination { slot, mesh } = stage
            .destinations
            .get((destination - 100) as usize)
            .ok_or("Invalid RFD transition destination")?;
        let dimmed = *flags & 0x2000000 != 0;
        let loaded = self.loaded[slot];
        if loaded & READY == 0 || loaded & !READY != mesh {
            if !dimmed {
                *flags |= 0x83000000;
                let index = stage
                    .geometry
                    .iter()
                    .position(|g| g.mesh == mesh)
                    .ok_or("Missing RFD destination mesh")?;
                self.enqueue(slot, index as i8);
                return Ok(Some(Fade::ToHalfBlack));
            }
        } else if dimmed {
            *flags &= !0x83800000;
            return Ok(Some(Fade::FromHalfBlack));
        }
        Ok(None)
    }

    fn schedule(&mut self, stage: &Stage, area: i8) -> Result<()> {
        if (stage.first..=stage.last).contains(&area) && self.pending != Some(area) {
            let entry = stage
                .geometry
                .get(area as usize)
                .ok_or("Invalid RFD area request")?;
            self.enqueue(entry.slot, area);
        }
        Ok(())
    }

    fn dequeue(&mut self, stage: &Stage, id: u32, layout: u32, x: f32, display: u32) {
        if display & 0x400000 != 0 {
            return;
        }
        if let Some((_, area)) = self.queue.pop_front() {
            let geometry = stage.geometry[area as usize];
            if self.loaded[geometry.slot] & !READY != geometry.mesh {
                self.invalidate(id, layout, x, area, geometry.slot);
                self.pending = Some(area);
                self.load = Some(loader::Load::new(geometry));
            }
        }
    }

    fn invalidate(&mut self, stage: u32, layout: u32, x: f32, area: i8, slot: usize) {
        match (stage, area) {
            (4, 0) => self.loaded[3] = EMPTY,
            (5, 10) | (6, 8) => self.loaded[1] = EMPTY,
            (5, 8) if layout != 0 => self.loaded[0] = EMPTY,
            (6, 6) if self.loaded[0] & !READY == 8 => self.loaded[0] = EMPTY,
            _ => {}
        }
        let targets: &[usize] = match (stage, slot) {
            (0, _) if area == 0 => &[1, 2, 3, 4, 5],
            (1, 2) | (2, 1) | (6, 0) | (7, 3) => &[6],
            (2, 0) | (4, 2) | (6, 2) => &[7],
            (2, 2) => &[5, 4],
            (3, 1) if x < 10500. => &[3, 5],
            (3, 2) if x < 10500. => &[4],
            (4, 0) | (5, 0) | (7, 0) | (8, 1) => &[4],
            (4, 1) | (9, 1) => &[5, 6],
            (5, 1) | (7, 2) => &[5],
            (8, 0) => &[3],
            (9, 0) => &[3, 4],
            _ => &[],
        };
        for &target in targets {
            self.loaded[target] = EMPTY;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_preserves_position_but_replacement_moves_to_tail() {
        let mut areas = Areas::default();
        for (slot, id) in [(0, 3), (1, 4), (2, 5), (0, 3), (1, 7)] {
            areas.enqueue(slot, id);
        }
        assert_eq!(areas.queue, [(0, 3), (2, 5), (1, 7)]);
    }
    #[test]
    fn distant_room_keeps_old_bindings() {
        let mut areas = Areas {
            loaded: [READY; 8],
            ..Default::default()
        };
        areas.invalidate(3, 0, 10500., 3, 1);
        assert_eq!(areas.loaded, [READY; 8]);
        areas.invalidate(3, 0, 10499., 3, 1);
        assert_eq!(
            areas.loaded,
            [READY, READY, READY, EMPTY, READY, EMPTY, READY, READY]
        );
    }
}
