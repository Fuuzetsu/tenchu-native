use super::{Event, Fade, GameMode, Hero, Request, Result, Save, Tick};
use crate::input::{CIRCLE, CROSS, L1, LEFT, R1, RIGHT};
use std::f32::consts::PI;

mod draw;

const SURVIVAL: [u8; 7] = [34, 35, 36, 37, 38, 39, 33];
const REAR: f32 = 2.6179938;

fn index(r: &Request) -> Option<usize> {
    match (r.mode, r.episode) {
        (GameMode::Survival, 33..=39) => SURVIVAL.iter().position(|&e| e == r.episode),
        (GameMode::BossPractice, 21..=31) if (0..=2).contains(&r.difficulty) => {
            Some(usize::from(r.episode - 21))
        }
        _ => None,
    }
}

fn unlocked(r: &Request, save: &Save) -> bool {
    if r.mode == GameMode::BossPractice {
        save.game.bosses[usize::from(r.episode - 21)].status != -1
    } else {
        save.game.survival[usize::from(r.episode - 33)].status != -1
    }
}

#[derive(Default)]
pub(super) struct RoundSelector {
    pub fade: Fade,
    step: u8,
    play: bool,
    delay: u8,
    blink: [u8; 2],
    stamps: [Option<[f32; 2]>; 2],
    angle: [f32; 2],
    arrow: f32,
    difficulty: f32,
    scroll: f32,
    mist: [f32; 2],
}

impl RoundSelector {
    pub(super) fn new(hero: Hero) -> Self {
        let mut state = Self::default();
        state.angle[1 - hero as usize] = REAR;
        state
    }

    fn choose_hero(&mut self, r: &mut Request, tick: &mut Tick) {
        let buttons = tick.port.digital.pressed;
        if buttons & CIRCLE != 0 {
            tick.sound(22);
            self.step = 2;
            self.blink[0] = 16;
            self.stamps[0] = Some([252., -441.]);
        } else if tick.port.menu_repeat & (LEFT | RIGHT) != 0 {
            tick.sound(21);
            r.hero = if r.hero == Hero::Ayame {
                Hero::Rin
            } else {
                Hero::Ayame
            };
        } else if buttons & CROSS != 0 {
            self.fade.start(15, 0x40000000, 0);
            tick.sound(3);
            self.step = 100;
        }
    }

    fn choose_stage(&mut self, index: usize, r: &mut Request, tick: &mut Tick) {
        let buttons = tick.port.digital.pressed;
        let practice = r.mode == GameMode::BossPractice;
        if buttons & CIRCLE != 0 {
            if unlocked(r, tick.save) {
                tick.sound(22);
                tick.events.push(Event::StopMusic);
                self.play = true;
                self.step = 100;
                self.delay = 60;
                self.blink[1] = 16;
                self.stamps[1] = Some(if practice {
                    [180., -315.]
                } else {
                    [252., -441.]
                });
            } else {
                tick.sound(24);
            }
            return;
        }
        let repeat = tick.port.menu_repeat;
        if repeat & (LEFT | RIGHT) != 0 {
            tick.sound(21);
            let n = if practice { 11 } else { SURVIVAL.len() };
            let delta = if repeat & RIGHT != 0 { 1 } else { n - 1 };
            let next = (index + delta) % n;
            r.episode = if practice {
                21 + next as u8
            } else {
                SURVIVAL[next]
            };
        }
        if buttons & CROSS != 0 {
            tick.sound(3);
            self.stamps = [None; 2];
            self.step = 1;
        }
    }

    fn animate(&mut self, r: &Request) {
        if r.mode == GameMode::BossPractice {
            self.difficulty += 0.02617994;
            if self.difficulty > PI {
                self.difficulty -= PI;
            }
        }
        self.arrow += 0.034906585;
        if self.arrow > PI {
            self.arrow -= PI;
        }
        for offset in self.stamps.iter_mut().flatten() {
            offset[0] = (offset[0] - 54.).max(0.);
            offset[1] = (offset[1] + 94.5).min(0.);
        }
        self.scroll -= 0.2;
        if self.scroll < 0. {
            self.scroll += 512.;
        }
        for i in 0..2 {
            self.mist[i] -= [0.05, 0.12][i];
            if self.mist[i] < 0. {
                self.mist[i] += 256.;
            }
            let target = if i == r.hero as usize { 0. } else { REAR };
            self.angle[i] += 0.3 * (target - self.angle[i]);
            self.blink[i] = self.blink[i].saturating_sub(1);
        }
    }

    pub(super) fn tick(&mut self, r: &mut Request, tick: &mut Tick) -> Result<Option<bool>> {
        let index = index(r).ok_or("Invalid Kurenai timed round selector")?;
        if self.step == 0 {
            if r.mode == GameMode::Survival {
                tick.save.game.check_survival();
            }
            tick.events.push(Event::Music {
                id: 8,
                repeat: true,
            });
            self.fade.start(15, 0x20000000, 0);
            self.step = 1;
        }
        match self.step {
            1 => self.choose_hero(r, tick),
            2 => self.choose_stage(index, r, tick),
            100 if self.delay != 0 => self.delay -= 1,
            100 => {
                self.fade.start(15, 0x40000000, 0);
                self.step = 101;
            }
            101 if self.fade.finished() => {
                tick.events.push(Event::StopMusic);
                return Ok(Some(self.play));
            }
            _ => (),
        }
        if self.step < 100 && r.mode == GameMode::BossPractice {
            let repeat = tick.port.menu_repeat;
            let change = i16::from(repeat & R1 != 0) - i16::from(repeat & L1 != 0);
            if change != 0 {
                tick.sound(21);
                r.difficulty = (r.difficulty + change).rem_euclid(3);
            }
        }
        self.animate(r);
        self.fade.tick(false);
        Ok(None)
    }
}
