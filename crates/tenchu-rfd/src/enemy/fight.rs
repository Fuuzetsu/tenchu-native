//! Guard, boss and duel combat. A response can skip a decision, queue an action, or press
//! buttons this tick. These have different effects on the next input update.
mod attacks;
mod boss;
mod follow;
mod movement;
mod profile;

use super::{
    attention, focus,
    tactics::{self, Weights},
};
use crate::{
    Pad,
    actors::{flags, target},
    host::{Host, Memory},
    math::wrap,
};
use bytemuck::{bytes_of, pod_read_unaligned};
use std::f32::consts::FRAC_PI_3;
use tenchu_assets::{
    ReadAt, Result,
    darkness::layout::combat::Guard::{self, *},
};

const X: u32 = Pad::X as u32;
const B: u32 = Pad::B as u32;
const UP: u32 = Pad::UP as u32;
const DOWN: u32 = Pad::DOWN as u32;
const JUMP: u32 = UP | Pad::A as u32;
const SPECIAL: u32 = X | Pad::LEFT_TRIGGER as u32;
const VISIBLE: u32 = 0x80000000;
const INHIBIT: u32 = 0x10000;
const CHANGING: u32 = 0x20000;
const QUEUE: u32 = 1196;
const PHASE: u32 = 1276;
const FRAME: u32 = 1278;
const TIMER: u32 = 1280;
const INPUT: u32 = 1292;
const COMBAT: u32 = 1228;
const DISTANCE: u32 = 1264;
const TARGET: u32 = 1268;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Style {
    Sentry,
    Combo,
    Melee,
    Contact,
    Ranged,
    Counter,
    Special,
}
use Style::*;

#[derive(Clone, Copy)]
struct Ranges {
    style: Style,
    pursue: f32,
    near: f32,
    far: f32,
    aim: f32,
}
fn ranges(kind: Guard) -> Ranges {
    let (style, pursue, near, far, aim) = match kind {
        Em00Sentry | Em05Type57 => (Sentry, 400., 350., 450., 1500.),
        Em00Variant => (Sentry, 400., 350., 550., 1500.),
        Em00Type49 => (Sentry, 400., 350., 450., 500.),
        Em18Type73 => (Sentry, 400., 250., 550., 500.),
        Em24 => (Sentry, 180., 300., 450., 1500.),
        Em29 => (Sentry, 180., 300., 400., 500.),
        Em30 => (Sentry, 250., 320., 550., 500.),
        Em00Type48 => (Combo, 400., 400., 500., 1500.),
        Em00Type51 | Em18Type75 => (Combo, 400., 400., 500., 500.),
        Em00Type110 => (Combo, 330., 400., 500., 500.),
        Em11Type65 => (Combo, 330., 400., 500., 1500.),
        Em02Type52 | Em02Variant52 | Em04Type55 | Em04Variant55 => (Melee, 340., 360., 450., 1500.),
        Em02Type53 | Em02Variant53 | Em04Type56 | Em04Variant56 => (Melee, 240., 200., 300., 1500.),
        Em03 | Em03Variant | Em28 | Em28Variant => (Melee, 340., 360., 500., 1500.),
        Em12Type67 | Em12Type68 | Em22 => (Contact, 400., 350., 450., 0.),
        Em00Type47 | Em11Type66 => (Ranged, 1500., 400., 1500., 1500.),
        Em00Type50 | Em00Type109 => (Ranged, 1500., 400., 1500., 500.),
        Em05Type58 | Em18Type74 => (Ranged, 1500., 400., 1500., 0.),
        Em06 => (Counter, 340., 360., 450., 1500.),
        Em07 | Em17 => (Counter, 400., 380., 600., 1500.),
        Em08 => (Special, 600., 400., 700., 500.),
        Em09 => (Special, 500., 400., 800., 0.),
        Em10 => (Special, 500., 400., 700., 1500.),
        Em23 => (Special, 400., 350., 450., 1500.),
        Em25 => (Special, 1500., 400., 1500., 1500.),
        Em15 => (Special, 300., 400., 800., 1500.),
    };
    Ranges {
        style,
        pursue,
        near,
        far,
        aim,
    }
}

fn restart(kind: Guard, ranges: Ranges, phase: u16, distance: f32) -> bool {
    if phase <= 5 || distance <= ranges.far || distance.is_nan() {
        return false;
    }
    match kind {
        Em15 => (10..=40).contains(&phase),
        Em00Variant | Em05Type57 | Em08 => phase != 41,
        Em06 | Em09 | Em12Type68 | Em22 => true,
        Em05Type58 => phase != 13,
        Em18Type74 => !matches!(phase, 13 | 20 | 30),
        _ => match ranges.style {
            Melee | Counter => phase != 30,
            Sentry | Special | Ranged if kind != Em11Type66 => !matches!(phase, 20 | 30 | 41),
            _ => !matches!(phase, 20 | 30),
        },
    }
}

struct Fight<'a, 'm, S, K = Guard, R = Ranges> {
    game: &'a mut Host<S>,
    ram: &'a mut Memory<'m>,
    actor: u32,
    target: u32,
    kind: K,
    ranges: R,
    weights: [[Weights; 3]; 3],
    pal: bool,
    combat: u32,
    flags: u32,
    distance: f32,
    phase: u16,
    timer: i32,
    input: u32,
    queued: u32,
    variant: i16,
    buttons: u32,
}

impl<S: ReadAt> Host<S> {
    pub(super) fn guard_fight(
        &mut self,
        ram: &mut Memory<'_>,
        [a, id, context, engaged]: [u32; 4],
    ) -> Result<u32> {
        let &(kind, rows) = self.files.guards.get(id as u16)?;
        let target = ram.read::<u32>(a + TARGET)?;
        let combat = ram.read::<u32>(a + COMBAT)?;
        let visible = combat & VISIBLE != 0;
        let pal = ram.read::<u32>(context)? != 0;
        let ranges = ranges(kind);
        // EM15 checks the scripted player state before claiming an attacker slot.
        if engaged == 2 {
            if ram.read::<u32>(context + 28)? & 4 != 0 {
                return Ok(1);
            }
            if ram.read::<u32>(target + 800)? & 0x80 != 0 {
                ram.write(a + PHASE, bytes_of(&0u16))?;
                ram.write(a + TIMER, bytes_of(&0i32))?;
                return Ok(1);
            }
            attention::save_visible(ram, a)?;
            return Ok(0);
        }
        if engaged == 0 {
            if ranges.style == Ranged && kind != Em18Type74 && ram.read::<u8>(a + 156)? == 0 {
                let timer = ram.read::<i32>(a + TIMER)?;
                ram.write(a + TIMER, bytes_of(&timer.wrapping_sub(1)))?;
                if timer < 0 && combat & INHIBIT == 0 {
                    ram.write(a + PHASE, bytes_of(&35u16))?;
                    ram.write(a + 766, bytes_of(&0i16))?;
                    ram.write(a + TIMER, bytes_of(&60i32))?;
                    return Ok(X);
                }
            }
            return Ok(0);
        }
        if (ranges.style != Ranged || kind == Em11Type66) && kind != Em15 {
            attention::save_visible(ram, a)?;
        }
        let phase = ram.read::<u16>(a + PHASE)?;
        if combat & INHIBIT != 0 {
            if phase == 35
                && combat & CHANGING == 0
                && matches!(
                    kind,
                    Em00Type49
                        | Em18Type73
                        | Em29
                        | Em30
                        | Em00Type51
                        | Em00Type110
                        | Em00Type50
                        | Em00Type109
                        | Em18Type74
                )
            {
                let timer = ram.read::<i32>(a + TIMER)?;
                ram.write(a + TIMER, bytes_of(&timer.wrapping_sub(1)))?;
                if timer > 0 {
                    return Ok(X);
                }
                ram.write(a + PHASE, bytes_of(&10u16))?;
            }
            return Ok(0);
        }
        if kind == Em04Type56 && wounded(ram, a, 0.3)? {
            ram.write(a + QUEUE, bytes_of(&2u32))?;
            face(ram, a, target)?;
            return Ok(0);
        }
        let role = if ram.read::<u32>(context + 24)? & 9 == 0 {
            self.tools
                .guards
                .role(ram, a, self.tools.tweaks.behavior)?
                .filter(|role| role.combat != tenchu_core::ai::profiles::Combat::Original)
        } else {
            None
        };
        if role.is_none() && kind == Em00Type47 {
            let response = self.guard_retreat(ram, a, pal, context)?;
            if response != 0 {
                return Ok(response);
            }
        }
        if !(ranges.style == Ranged && kind != Em11Type66 && phase == 13) {
            if matches!(kind, Em05Type58 | Em18Type74) {
                if !visible {
                    ram.write(a + PHASE, bytes_of(&0u16))?;
                    ram.write(a + 1224, bytes_of(&2u16))?;
                    ram.write(a + TIMER, bytes_of(&0i32))?;
                    ram.write(context + 36, bytes_of(&2u32))?;
                    return Ok(0);
                }
                target::turn_toward(ram, a, pal)?;
            } else {
                let timeout = match kind {
                    Em09 => 0,
                    Em12Type67 | Em12Type68 | Em22 => 60,
                    _ if pal => 50,
                    _ => 60,
                };
                if ranges.aim == 0. {
                    ram.write(context + 8, bytes_of(&0u32))?;
                }
                let evasion = self
                    .tools
                    .tweaks
                    .quick_shuriken_dodge
                    .then_some(&mut self.tools.guards);
                let response = tactics::react_to_aim(
                    ram,
                    a,
                    &mut self.rng,
                    ranges.aim,
                    timeout,
                    context,
                    evasion,
                )?;
                if response == u32::MAX {
                    ram.write(context + 36, bytes_of(&2u32))?;
                }
                if response != 0 {
                    return Ok(0);
                }
            }
        }
        let distance = ram.read::<f32>(a + DISTANCE)?;
        let mut phase = ram.read::<u16>(a + PHASE)?;
        if restart(kind, ranges, phase, distance) {
            phase = 0;
            ram.write(a + PHASE, bytes_of(&phase))?;
        }
        if role.is_none() && matches!(kind, Em00Sentry | Em00Type48 | Em18Type75) {
            let response = self.guard_retreat(ram, a, pal, context)?;
            if response != 0 {
                return Ok(response);
            }
        }
        let mut fight = Fight {
            game: self,
            actor: a,
            target,
            kind,
            ranges,
            weights: pod_read_unaligned(&rows),
            pal,
            combat,
            flags: ram.read(a + 796)?,
            distance,
            phase,
            timer: ram.read(a + TIMER)?,
            input: ram.read(a + INPUT)?,
            queued: ram.read(a + QUEUE)?,
            variant: ram.read(a + 766)?,
            buttons: 0,
            ram,
        };
        if let Some(role) = role
            && fight.profile(context, role)?
        {
            return fight.apply();
        }
        fight.step(context)?;
        fight.apply()
    }

    fn guard_retreat(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        pal: bool,
        context: u32,
    ) -> Result<u32> {
        let result = self.low_health(ram, actor, pal, ram.read(context + 24)?)?;
        ram.write(context + 32, bytes_of(&(result >> 16)))?;
        Ok(result & 0xffff)
    }
}

fn wounded(ram: &Memory<'_>, a: u32, fraction: f32) -> Result<bool> {
    Ok(ram.read::<f32>(a + 72)? < ram.read::<f32>(a + 80)? * fraction)
}

fn face(ram: &mut Memory<'_>, a: u32, target: u32) -> Result<()> {
    let [x, z] = target::delta(ram, target + 32, a + 32)?;
    ram.write(a + 292, bytes_of(&wrap(wrap(x.atan2(z)))))
}

impl<S: ReadAt, K, R> Fight<'_, '_, S, K, R> {
    fn apply(self) -> Result<u32> {
        let a = self.actor;
        self.ram.write(a + PHASE, bytes_of(&self.phase))?;
        self.ram.write(a + TIMER, bytes_of(&self.timer))?;
        self.ram.write(a + INPUT, bytes_of(&self.input))?;
        self.ram.write(a + QUEUE, bytes_of(&self.queued))?;
        self.ram.write(a + 766, bytes_of(&self.variant))?;
        Ok(self.buttons)
    }

    fn roll(&mut self, max: i32) -> i32 {
        self.game.rng.below(max)
    }
    fn select_range(&mut self, table: usize, near: f32, far: f32) -> Result<i32> {
        let range = if self.combat & 0x1000000 != 0 {
            0
        } else if self.distance < near {
            1
        } else if self.distance < far {
            2
        } else {
            return Ok(-1);
        };
        self.weights[table][range].choose(self.roll(100))
    }

    fn start_movement(&mut self, action: i32, duration: i32) {
        let (input, phase, queued) = tactics::movement(&mut self.game.rng, action);
        self.timer = tactics::ticks(duration, self.pal);
        self.input = input.unwrap_or(self.input);
        self.phase = phase.unwrap_or(self.phase);
        self.queued = queued.unwrap_or(self.queued);
    }
}
impl<S: ReadAt> Fight<'_, '_, S> {
    fn select(&mut self, table: usize) -> Result<i32> {
        self.select_range(table, self.ranges.near, self.ranges.far)
    }

    fn step(&mut self, context: u32) -> Result<()> {
        match self.phase {
            2 if self.ranges.style == Ranged && self.kind != Em11Type66 => {
                if self.count_down() > 0 {
                    return Ok(());
                }
                self.phase = 0;
            }
            10 => return self.choose(),
            12 => return self.move_choice(),
            13 if self.ranges.style == Ranged || matches!(self.kind, Em09 | Em25) => {
                if self.count_down() > 0 {
                    self.retreat()?;
                } else {
                    self.face()?;
                    self.phase = 0;
                }
                return Ok(());
            }
            20 | 30 => return self.moving(),
            40 => return self.attack(),
            0 | 1 => {}
            _ => return self.follow_up(),
        }
        if self.phase == 0 {
            if self.kind != Em15 {
                self.ram.write(self.actor + FRAME, bytes_of(&0i16))?;
            }
            self.phase = 1;
        }
        let jump = self.ranges.style != Contact && !matches!(self.kind, Em06 | Em08 | Em09);
        self.ram.write(
            context + 40,
            bytes_of(&[
                self.ranges.pursue.to_bits(),
                u32::from(jump),
                u32::from(self.kind == Em15),
            ]),
        )
    }

    fn choose(&mut self) -> Result<()> {
        if self.kind == Em15 && focus::attack_mask(self.ram, self.actor)? != 0 {
            self.buttons = B;
            return Ok(());
        }
        if !attention::facing(self.ram, self.actor, FRAC_PI_3)? {
            if self.kind == Em15 {
                return self.turn();
            }
            let long = self.ranges.style == Combo || self.kind == Em11Type66;
            self.timer = if long {
                self.roll(120) + 120
            } else {
                self.roll(100) + 20
            };
            self.phase = 20;
            let keep = matches!(
                self.kind,
                Em00Type49 | Em05Type57 | Em18Type73 | Em05Type58 | Em18Type74 | Em08
            );
            if !keep {
                self.input = 0;
                if !matches!(self.ranges.style, Melee | Counter) {
                    return Ok(());
                }
            }
        }
        if self.kind == Em15 && self.ram.read::<u32>(self.target + 800)? & 0x800000 != 0 {
            if self.roll(100) > 60 {
                self.buttons = 0x40000000;
            } else {
                self.input = tactics::sidestep(&mut self.game.rng);
                self.phase = 30;
                self.timer = 120;
            }
        } else {
            self.phase = if self.select(0)? != 0 { 40 } else { 12 };
        }
        Ok(())
    }
}
