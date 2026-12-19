use super::{Areas, EMPTY, Geometry, READY, Result, Stage};

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Load {
    geometry: Geometry,
    phase: Phase,
    reading: bool,
    count: i32,
    index: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Phase {
    Start = 0,
    Open = 1,
    Submit = 3,
    Read = 4,
    Bind = 5,
    Finish = 6,
}

impl Load {
    pub fn new(geometry: Geometry) -> Self {
        Self {
            geometry,
            phase: Phase::Start,
            reading: false,
            count: 0,
            index: 0,
        }
    }
    pub fn phase(&self) -> i32 {
        self.phase as i32
    }
}

pub(super) enum Action {
    Wait,
    Open { geometry: Geometry, close: bool },
    Read(Geometry),
    Bind { mesh: usize, draw: usize },
}

pub(super) struct Progress {
    pub complete: bool,
    pub action: Action,
}

impl Areas {
    pub(super) fn opened(&mut self) -> Result<()> {
        let load = self.load.as_mut().ok_or("No pending RFD mesh")?;
        self.loaded[load.geometry.slot] = EMPTY;
        load.phase = Phase::Submit;
        Ok(())
    }

    pub(super) fn initial(&mut self, stage: &Stage, layout: u32) -> Result<bool> {
        let layout = &stage.layouts[if layout < 3 { layout as usize } else { 0 }];
        if self.step == 200 {
            self.loaded[..layout.flags.len()].fill(EMPTY);
            self.index = 0;
            self.step = 201;
        }
        if self.step == 201 {
            let geometry = stage.geometry[layout.first + self.index];
            if layout.flags[self.index] & 0x10 != 0 {
                self.modes[geometry.slot] = 0;
                self.step = 204;
                return Ok(false);
            }
            self.load = Some(Load::new(geometry));
            self.step = 202;
        }
        match self.step {
            202 => {}
            204 => self.advance_slot(layout.flags.len()),
            205 if stage.extra == 0 => return Ok(true),
            205 => {
                self.index = 0;
                self.step = 208;
            }
            206 | 207 => self.step = 208,
            208 => self.step = 209,
            209 => {
                self.index += 1;
                if self.index >= stage.extra as usize {
                    return Ok(true);
                }
                self.step = 206;
            }
            _ => return Err(format!("Invalid initial area step {}", self.step)),
        }
        Ok(false)
    }

    pub(super) fn advance_slot(&mut self, count: usize) {
        self.index += 1;
        self.step = if self.index < count { 201 } else { 205 };
    }

    pub(super) fn transfer(
        &mut self,
        id: u32,
        ready: bool,
        mut binding: impl FnMut(usize, usize) -> Result<[u8; 8]>,
    ) -> Result<Progress> {
        let load = self.load.as_mut().ok_or("No RFD area to transfer")?;
        let geometry = load.geometry;
        let slot = geometry.slot;
        let previous = load.phase;
        let action = match load.phase {
            Phase::Start if self.loaded[slot] == geometry.mesh => {
                self.loaded[slot] |= READY;
                load.phase = Phase::Finish;
                Action::Wait
            }
            Phase::Start | Phase::Open => {
                let close = load.phase == Phase::Start;
                load.phase = Phase::Open;
                Action::Open { geometry, close }
            }
            Phase::Submit => {
                // The single outstanding area read is issued on its first poll.
                load.phase = Phase::Read;
                Action::Wait
            }
            Phase::Read if !matches!(id, 29 | 30) && !load.reading => {
                load.reading = true;
                Action::Read(geometry)
            }
            Phase::Read if load.reading && !ready => Action::Wait,
            Phase::Read | Phase::Bind => {
                if load.phase == Phase::Read {
                    let header = binding(slot, 0)?;
                    load.count = i32::from_le_bytes(header[..4].try_into().unwrap());
                    load.phase = Phase::Bind;
                }
                load.index += 1;
                let [_, _, _, _, draw, mesh, lo, hi] = binding(slot, load.index)?;
                let draw = usize::from(draw);
                if draw >= 8 {
                    return Err(format!("Invalid RFD mesh binding {draw}"));
                }
                self.loaded[draw] = mesh | READY;
                self.modes[draw] = u16::from_le_bytes([lo, hi]);
                if load.index as i32 >= load.count {
                    load.phase = Phase::Finish;
                }
                Action::Bind { mesh: slot, draw }
            }
            Phase::Finish => Action::Wait,
        };
        let complete = load.phase == Phase::Finish && previous != Phase::Start;
        if complete {
            self.load = None;
            self.pending = None;
        }
        Ok(Progress { complete, action })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuse_marks_ready_one_tick_before_checkpoint() {
        let mut areas = Areas {
            loaded: [4; 8],
            pending: Some(2),
            load: Some(Load::new(Geometry {
                slot: 3,
                mesh: 4,
                offset: 0,
            })),
            ..Default::default()
        };
        let unavailable = |_, _| panic!("an already loaded mesh must not read bindings");
        assert!(!areas.transfer(3, false, unavailable).unwrap().complete);
        assert_eq!(areas.loaded[3], READY | 4);
        assert_eq!(areas.pending, Some(2));
        assert!(areas.transfer(3, false, unavailable).unwrap().complete);
        assert_eq!(areas.pending, None);
    }

    #[test]
    fn read_waits_then_publishes_one_draw_slot_per_tick() {
        let mut areas = Areas {
            loaded: [EMPTY; 8],
            pending: Some(1),
            load: Some(Load::new(Geometry {
                slot: 0,
                mesh: 2,
                offset: 128,
            })),
            ..Default::default()
        };
        let unavailable = |_, _| panic!("read is pending");
        assert!(matches!(
            areas.transfer(1, false, unavailable).unwrap().action,
            Action::Open { close: true, .. }
        ));
        assert!(matches!(
            areas.transfer(1, false, unavailable).unwrap().action,
            Action::Open { close: false, .. }
        ));
        areas.opened().unwrap();
        assert!(matches!(
            areas.transfer(1, false, unavailable).unwrap().action,
            Action::Wait
        ));
        assert!(matches!(
            areas.transfer(1, false, unavailable).unwrap().action,
            Action::Read(_)
        ));
        assert!(matches!(
            areas.transfer(1, false, unavailable).unwrap().action,
            Action::Wait
        ));
        let binding = |_, i: usize| {
            Ok([
                [2, 0, 0, 0, 0, 0, 0, 0],
                [0, 0, 0, 0, 0, 2, 3, 0],
                [0, 0, 0, 0, 6, 5, 2, 0],
            ][i])
        };
        assert!(!areas.transfer(1, true, binding).unwrap().complete);
        assert_eq!((areas.loaded[0], areas.loaded[6]), (READY | 2, EMPTY));
        assert!(areas.transfer(1, false, binding).unwrap().complete);
        assert_eq!((areas.loaded[6], areas.modes[6]), (READY | 5, 2));
    }
}
