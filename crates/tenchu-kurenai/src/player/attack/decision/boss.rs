mod bs04;
use super::{Enemy, Mission};
use crate::{math::wrap, random::Random};
use std::f32::consts::{FRAC_PI_2, PI};

struct Rolls<'a> {
    random: &'a mut Random,
    timer: &'a mut dyn FnMut() -> u16,
}

impl Rolls<'_> {
    fn roll(&mut self) -> i32 {
        self.random.integer(100, (self.timer)())
    }

    fn chance(&mut self, threshold: i32, buttons: u32) -> u32 {
        if self.roll() < threshold { buttons } else { 0 }
    }

    fn side(&mut self) -> u32 {
        if self.random.draw((self.timer)()) & 1 != 0 {
            0x8040
        } else {
            0x2040
        }
    }

    fn step(&mut self) -> u32 {
        match self.roll() {
            ..30 => 0x8040,
            30..60 => 0x2040,
            _ => 0x4040,
        }
    }

    fn bs00(&mut self, long: bool, i: usize, hits: i16, near: bool) -> Option<u32> {
        let damage = hits & 2 != 0;
        if hits & 6 == 0 && !near && (i == 1 || long && i == 9) {
            // The following selection overwrites the out-of-range stop.
            self.roll();
        }
        Some(match (long, i) {
            (false, 0) => self.chance(60, 0x80),
            (false, 1) => match self.roll() {
                ..30 => {
                    if self.roll() < 30 {
                        self.side()
                    } else {
                        0x4040
                    }
                }
                30..70 => 0x80,
                70..90 => 0x4080,
                _ => 0,
            },
            (false, 2) if damage && self.roll() < 80 => 0x80,
            (false, 2) => match self.roll() {
                ..30 => 0x80,
                30..70 => self.step(),
                _ => 0,
            },
            (false, 3) | (true, 7) => self.chance(70, 0x80),
            (false, 7) => self.chance(80, 0x4080),
            (true, 0 | 1) => 0x80,
            (true, 2) => self.step(),
            (true, 8) => match self.roll() {
                ..50 => 0x80,
                50..70 => 0x4080,
                _ => self.side(),
            },
            (true, 9) => match self.roll() {
                ..40 => 0x80,
                40..60 => 0x4080,
                60..90 => 0x4040,
                _ => 0,
            },
            (true, 10) => {
                if damage && self.roll() < 80 || self.roll() < 40 {
                    0x80
                } else {
                    0
                }
            }
            (true, 11) => self.chance(70, 0x40),
            (true, 12) => match self.roll() {
                ..50 => 0x80,
                50..80 => 0x4080,
                _ => 0,
            },
            _ => return None,
        })
    }

    fn bs03(&mut self, long: bool, i: usize, hits: i16) -> Option<u32> {
        let damage = hits & 2 != 0;
        Some(match (long, i) {
            (_, 0) | (true, 1 | 11) => 0x80,
            (false, 1) => {
                if self.roll() < 70 {
                    0x80
                } else {
                    0x40
                }
            }
            (false, 2 | 6) if damage && self.roll() < 80 => 0x4080,
            (false, 2) => match self.roll() {
                ..30 => 0x4080,
                30..90 => 0x80,
                _ => 0,
            },
            (false, 4) if damage && self.roll() < 80 => 0x80,
            (false, 4) => match self.roll() {
                ..60 => 0x80,
                60..90 => self.step(),
                _ => 0,
            },
            (false, 6) if !damage && hits & 4 != 0 && self.roll() < 70 => 0x80,
            (false, 5 | 6) => match self.roll() {
                ..30 => 0x4080,
                30..80 => 0x80,
                _ => 0,
            },
            // The preceding test in Bs03_ComboThink ORs in 4 and never rolls.
            (true, 2) => {
                if self.roll() < 50 {
                    0x80
                } else {
                    self.step()
                }
            }
            (true, 6) => self.step(),
            (true, 10) => self.chance(80, 0x80),
            (true, 12) => {
                let previous = if damage && self.roll() < 70 {
                    self.step()
                } else {
                    0
                };
                match self.roll() {
                    ..30 => 0x4080,
                    30..60 => 0x80,
                    60..90 => self.step(),
                    _ => previous,
                }
            }
            (true, 14) => match self.roll() {
                ..40 => 0x4080,
                40..80 => 0x80,
                _ => 0,
            },
            _ => return None,
        })
    }
}

impl Enemy {
    fn combo_reach(&self, m: &Mission, range: f32) -> bool {
        let c = &self.unit.actor;
        let Some(t) = c.target.and_then(|id| m.combat.partner(id)) else {
            return false;
        };
        let d = c.stage_position - t.stage_position;
        d.x * d.x + d.y * d.y + d.z * d.z < range
            && wrap((wrap(crate::math::atan2(d.x, d.z)) - c.rotation.y) + PI).abs() > FRAC_PI_2
    }

    pub(super) fn boss_combo_decision(&mut self, m: &mut Mission, timer: &mut impl FnMut() -> u16) {
        let mode = self.unit.actor.guard.mode;
        let phase = match (mode, self.state.think_step) {
            (5, 0) => {
                self.state.investigation_frames = 0;
                0
            }
            (46, 0) => 1,
            (_, phase) => phase,
        };
        let variant = self.unit.attack.combo.variant;
        let open = self.unit.actor.flags & 0x20000 == 0;
        if mode != 5 && matches!(phase, 1 | 10 | 20) {
            self.state.investigation_frames = 0;
            self.unit.attack.hit_target = None;
            self.unit.attack.hit_step = 0;
        }
        match phase {
            0 | 10 | 11 | 20..=22 => self.state.think_step += 1,
            1 | 2 if mode == 5 => self.state.think_step += 1,
            1 | 2 if mode == 46 => {
                self.state.think_step = match m.random.integer(100, timer()) {
                    ..33 => 3,
                    33..66 => 10,
                    _ => 20,
                }
            }
            1 | 2 => {
                self.state.think_step = if m.random.integer(100, timer()) < 50 {
                    3
                } else {
                    10
                }
            }
            12 if mode != 1 => self.state.think_step = 13,
            3 | 12 | 13 | 23 => {
                self.state.investigation_frames |= self.unit.branch_contact(&m.combat);
                if !open {
                    return;
                }
                self.state.movement_buttons = 0;
                self.state.patrol.counter = variant as i16;
                let long = phase != 3;
                let hits = self.state.investigation_frames;
                let near = mode == 1 && self.combo_reach(m, 40000.);
                let mut rolls = Rolls {
                    random: &mut m.random,
                    timer,
                };
                let buttons = match mode {
                    1 => rolls.bs00(long, variant, hits, near),
                    4 => rolls.bs03(long, variant, hits),
                    5 => rolls.paired(
                        variant,
                        hits,
                        m.master.communication,
                        &mut self.unit.actor.communication_move,
                    ),
                    46 => rolls.solo(phase, variant, hits, self.unit.actor.motion),
                    _ => unreachable!(),
                };
                if let Some(buttons) = buttons {
                    self.state.movement_buttons = buttons;
                    self.state.think_step = phase / 10 * 10 + 4 + i16::from(buttons != 0);
                }
            }
            5 | 15 | 25 if self.state.patrol.counter != variant as i16 => {
                self.state.think_step = if phase == 5 { 1 } else { phase - 5 }
            }
            5 | 15 | 25 if open => self.state.buttons = self.state.movement_buttons,
            _ => (),
        }
    }
}
