use super::Actors;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Deaths {
    actors: [u32; 16],
    next: usize,
}

impl Deaths {
    pub fn track(&mut self, id: u32) -> bool {
        if let Some(slot) = self.actors.iter_mut().find(|p| **p == 0) {
            *slot = id;
            true
        } else {
            false
        }
    }

    pub fn advance(&mut self) {
        self.next = (self.next + 1) % self.actors.len();
    }

    pub fn current(&self) -> u32 {
        self.actors[self.next]
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Negative {
    pub action: i32,
    pub frames: i32,
    pub active: bool,
    pub pause: bool,
    pub indefinite: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Ramp {
    None,
    Start,
    StartUnpaused,
    Stop,
}

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub(super) enum Suspension {
    None,
    Pause,
    Resume,
}

impl Actors {
    pub(super) fn pause(&mut self) -> Suspension {
        let was = self.pauses;
        self.pauses = self.pauses.wrapping_add(1);
        if was == 0 {
            Suspension::Pause
        } else {
            Suspension::None
        }
    }

    pub(super) fn resume(&mut self) -> Suspension {
        self.pauses = self.pauses.wrapping_sub(1);
        if self.pauses == 0 {
            Suspension::Resume
        } else {
            Suspension::None
        }
    }

    pub(super) fn start(
        &mut self,
        player: usize,
        action: i32,
        frames: i32,
        pause: bool,
        split: bool,
    ) -> (Ramp, Suspension) {
        if self.negative[player].active {
            return (Ramp::None, Suspension::None);
        }
        self.negative[player] = Negative {
            action,
            frames: if frames < 0 { 10000 } else { frames },
            active: true,
            pause,
            indefinite: frames < 0,
        };
        let ramp = if pause {
            Ramp::Start
        } else {
            Ramp::StartUnpaused
        };
        (
            ramp,
            if pause && !split {
                self.pause()
            } else {
                Suspension::None
            },
        )
    }

    pub(super) fn stop(&mut self, player: usize, split: bool) -> (Ramp, Suspension) {
        let slot = &mut self.negative[player];
        let resume = slot.pause && !split;
        slot.active = false;
        slot.pause = false;
        slot.indefinite = false;
        (
            Ramp::Stop,
            if resume {
                self.resume()
            } else {
                Suspension::None
            },
        )
    }

    pub(super) fn update(&mut self, player: usize, action: i32, split: bool) -> (Ramp, Suspension) {
        let slot = &self.negative[player];
        let mut change = (Ramp::None, Suspension::None);
        if slot.active {
            if slot.frames <= 0 || slot.action != action {
                change = self.stop(player, split);
            }
            let slot = &mut self.negative[player];
            if !slot.indefinite {
                slot.frames = slot.frames.wrapping_sub(1);
            }
        }
        change
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negative_expiry_only_releases_its_own_pause() {
        let mut actors = Actors::default();
        assert_eq!(actors.pause(), Suspension::Pause);
        assert_eq!(
            actors.start(0, 73, 1, true, false),
            (Ramp::Start, Suspension::None)
        );
        assert_eq!(actors.update(0, 73, false).0, Ramp::None);
        assert_eq!(actors.update(0, 73, false), (Ramp::Stop, Suspension::None));
        assert_eq!(actors.stop(0, false).1, Suspension::None);
        assert_eq!(actors.resume(), Suspension::Resume);
    }

    #[test]
    fn split_screen_indefinite_ramps_cancel_independently_on_action_change() {
        let mut actors = Actors::default();
        for player in 0..2 {
            assert_eq!(
                actors.start(player, 51, -1, true, true),
                (Ramp::Start, Suspension::None)
            );
        }
        assert_eq!(actors.start(1, 71, 0, true, true).0, Ramp::None);
        assert_eq!(actors.update(0, 52, true), (Ramp::Stop, Suspension::None));
        for _ in 0..10002 {
            assert_eq!(actors.update(1, 51, true).0, Ramp::None);
        }
        assert_eq!(actors.update(1, 52, true), (Ramp::Stop, Suspension::None));
        assert_eq!(actors.pauses, 0);
    }
}
