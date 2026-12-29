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
            && wrap((wrap(d.x.atan2(d.z)) - c.rotation.y) + PI).abs() > FRAC_PI_2
    }

    pub(super) fn boss_combo_decision(&mut self, m: &mut Mission, timer: &mut impl FnMut() -> u16) {
        let bs00 = self.unit.actor.guard.mode == 1;
        let phase = self.state.think_step;
        let variant = self.unit.attack.combo.variant;
        let open = self.unit.actor.flags & 0x20000 == 0;
        if phase == 1 || phase == 10 {
            self.state.investigation_frames = 0;
            self.unit.attack.hit_target = None;
            self.unit.attack.hit_step = 0;
        }
        match phase {
            0 | 10 | 11 => self.state.think_step += 1,
            1 | 2 => {
                self.state.think_step = if m.random.integer(100, timer()) < 50 {
                    3
                } else {
                    10
                }
            }
            12 if !bs00 => self.state.think_step = 13,
            3 | 12 | 13 => {
                self.state.investigation_frames |= self.unit.branch_contact(&m.combat);
                if !open {
                    return;
                }
                self.state.movement_buttons = 0;
                self.state.patrol.counter = variant as i16;
                let long = phase != 3;
                let hits = self.state.investigation_frames;
                let near = bs00 && self.combo_reach(m, 40000.);
                let mut rolls = Rolls {
                    random: &mut m.random,
                    timer,
                };
                let buttons = if bs00 {
                    rolls.bs00(long, variant, hits, near)
                } else {
                    rolls.bs03(long, variant, hits)
                };
                if let Some(buttons) = buttons {
                    self.state.movement_buttons = buttons;
                    self.state.think_step = if long { 14 } else { 4 } + i16::from(buttons != 0);
                }
            }
            5 | 15 if self.state.patrol.counter != variant as i16 => {
                self.state.think_step = if phase == 15 { 10 } else { 1 }
            }
            5 | 15 if open => self.state.buttons = self.state.movement_buttons,
            _ => (),
        }
    }
}
