//! NPC and playable multi-hit attacks. The decision updates held
//! buttons. Individual input readers can check the recent or pressed
//! edge of X and queue a different window for the next swing.
mod decision;
mod duels;
mod special;

use super::sequence::{
    AIM, BLEND, CLIP, CONTINUE, COUNTERS, DELAY, FOLLOWUP, HIT_PLAYER, NEXT_PHASE, NEXT_READER,
    NEXT_WINDOW, READER, WINDOW,
};
use super::*;
use crate::{Pad, actors::chain};
use std::f32::consts::FRAC_PI_2;

const DECISION: u32 = 1276;
const FRAME: u32 = MODEL + 96;
const SLIDE: u32 = 892;
const PRESSED: u32 = 832;
const ENEMY: u32 = 1268;
const EXTRA: u32 = WORK + 12;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Hooks {
    turns: [u32; 2],
    poll_buttons: u32,
    read_buttons: u32,
    poll_action: u32,
    read_queued: u32,
    read_player: u32,
    player28: [u32; 2],
    windows: u32,
    tracks: u32,
    readers: u32,
}

impl Hooks {
    fn window(&self, style: u32) -> u32 {
        self.windows
            + 6 * match style {
                op::Bs08GuardCombo => 0,
                op::BasicGuardCombo => 2,
                op::Bs08Combo => 4,
                op::Bs21GuardCombo | op::Bs21Combo => 8,
                op::Em02Type52Combo => 11,
                op::Em02Type53Combo => 14,
                op::Em04Type98Combo => 17,
                op::Em04Type99Combo => 20,
                op::Em07Combo => 23,
                op::Em29Combo => 26,
                op::Em30Combo => 29,
                op::Em03Combo => 32,
                op::Em28Combo => 36,
                op::Em10Combo => 40,
                op::Em23GuardCombo | op::Em23Combo => 43,
                _ => unreachable!(),
            }
    }

    fn callbacks(&self, ram: &Memory<'_>, style: u32) -> Result<[u32; 3]> {
        ram.read(self.readers + 12 * (style - op::Bs08GuardCombo))
    }
}

fn guard_step(style: u32) -> bool {
    matches!(
        style,
        op::Bs08GuardCombo
            | op::BasicGuardCombo
            | op::Em02Type53Combo
            | op::Bs21GuardCombo
            | op::Em10Combo
            | op::Em23GuardCombo
    )
}

impl Player<'_, '_> {
    fn choose_variant(&mut self, em29: bool, phase: u16) -> Result<()> {
        let variant = self.read::<i16>(766)?;
        if em29 {
            let target = self.read(ENEMY)?;
            target::approach(self.ram, self.actor, target, FRAC_PI_2, self.scene.pal != 0)?;
        }
        let next = match phase {
            0 => {
                let press = if em29 {
                    variant != 0
                } else {
                    self.rng.below(3) != 0
                };
                if press { 1 } else { 2 }
            }
            1 | 4 => {
                let first = if em29 {
                    f32::from(self.ram.read::<i16>(self.read(WINDOW)?)?)
                } else {
                    self.read::<f32>(MODEL + 88)? / 2.
                };
                if self.read::<f32>(MODEL + 84)? >= first {
                    self.write(HELD, X)?;
                    phase + 1
                } else {
                    return Ok(());
                }
            }
            2 if self.read::<i32>(ANIMATION)? == 117 => 3,
            3 => {
                let press = if em29 {
                    variant == 2
                } else {
                    self.rng.below(5) <= 3
                };
                if press { 4 } else { 5 }
            }
            _ => return Ok(()),
        };
        self.write(DECISION, next)
    }

    fn choose_strike(&mut self, style: u32, window: u32) -> Result<()> {
        let phase = self.read::<u16>(DECISION)?;
        if matches!(style, op::Em07Combo | op::Em29Combo) {
            return self.choose_variant(style == op::Em29Combo, phase);
        }
        let long = matches!(style, op::Em03Combo | op::Em28Combo);
        if long {
            target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
        }
        let swing = phase / 4;
        let last = if long { 2 } else { 1 };
        if swing > last {
            return Ok(());
        }
        let base = swing * 4;
        match phase - base {
            0 | 1 => {
                let contact = phase == base + 1 || self.read::<u32>(140)? != 0;
                if contact && phase == base {
                    self.write(DECISION, base + 1)?;
                }
                let first = self.ram.read::<i16>(window + 6 * u32::from(swing))?;
                if self.read::<i32>(FRAME)? >= i32::from(first) {
                    let chance = match (contact, style, swing) {
                        (true, _, _) => 90,
                        (_, op::Em04Type99Combo, _) => 10,
                        (_, _, 0) => 50,
                        (_, op::Em02Type53Combo | op::Em10Combo | op::Em23Combo, _) => 50,
                        _ => 10,
                    };
                    let next = if self.rng.below(100) < chance {
                        base + 2
                    } else {
                        100
                    };
                    self.write(DECISION, next)?;
                }
            }
            2 => {
                // The guaranteed press still consumes its own draw.
                self.rng.below(100);
                self.write(HELD, X)?;
                self.write(DECISION, if swing == last { 100 } else { base + 3 })?;
            }
            3 if swing < last => {
                let clip =
                    if swing != 0 || matches!(style, op::Em02Type52Combo | op::Em04Type98Combo) {
                        118
                    } else {
                        117
                    };
                if self.read::<i32>(ANIMATION)? == clip {
                    self.write(DECISION, base + 4)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn read_strike(&mut self, h: &Hooks, style: u32, step: u32, japanese: bool) -> Result<()> {
        let player28 = step >= 5;
        let phase = if player28 { step - 3 } else { step };
        let priority = match style {
            op::Bs08Combo | op::Em29Combo | op::Em30Combo | op::Em23Combo => Some(op::ChainButtons),
            op::Bs21GuardCombo => Some(op::ChainQueued),
            op::Bs21Combo => Some(op::ChainAction),
            op::Em04Type98Combo | op::Em04Type99Combo if target::player(self.ram, self.actor)? => {
                Some(op::ChainAction)
            }
            _ if player28 => Some(op::ChainAction),
            _ => None,
        };
        if let Some(service) = priority
            && chain::accept(self.ram, self.actor, service, self.scene.idle)?
        {
            return Ok(());
        }
        let pressed = matches!(
            style,
            op::Em07Combo | op::Em10Combo | op::Em23Combo | op::Em23GuardCombo
        );
        if !self.has(if pressed { PRESSED } else { RECENT }, X)? {
            return Ok(());
        }
        let [_, third, end] = h.callbacks(self.ram, style)?;
        let idle = self.scene.idle;
        let mut reader = if phase == 2 { Some(idle) } else { None };
        let mut next = if phase == 2 { third } else { idle };
        let mut clip = 115 + phase;
        let mut index = phase - 1;
        let mut next_phase = phase;
        match style {
            op::Bs08GuardCombo | op::BasicGuardCombo => index = 1,
            op::Bs08Combo | op::Bs21GuardCombo | op::Bs21Combo | op::Em29Combo | op::Em30Combo => {
                if style == op::Bs08Combo {
                    clip += 9;
                }
                let action = style == op::Bs21Combo;
                reader = Some(if action {
                    h.poll_action
                } else {
                    h.poll_buttons
                });
                if phase == 3 {
                    next = if action {
                        h.read_queued
                    } else {
                        h.read_buttons
                    };
                }
            }
            op::Em02Type52Combo | op::Em04Type98Combo => {
                clip = 114 + phase * 2;
                if style == op::Em04Type98Combo && phase == 3 {
                    reader = Some(h.read_player);
                }
            }
            op::Em02Type53Combo | op::Em04Type99Combo if phase == 3 => {
                reader = Some(idle);
                self.write(EXTRA, 0i32)?;
            }
            op::Em03Combo | op::Em28Combo => {
                self.write(BLEND, 8i32)?;
                if player28 {
                    reader = Some(h.poll_action);
                    if phase == 2 {
                        next = h.player28[1];
                    } else if chain::directional(self.ram, self.actor, japanese)? {
                        clip = 120;
                        next_phase = 5;
                    }
                }
            }
            op::Em10Combo | op::Em23GuardCombo | op::Em23Combo => {
                let player = style == op::Em23Combo;
                if player {
                    reader = Some(h.poll_buttons);
                }
                index = 1;
                let mut blend = 2;
                if phase == 4 {
                    clip = 122;
                    index = 2;
                    self.write(SLIDE, 12f32)?;
                } else if phase == 3 {
                    if player && chain::directional(self.ram, self.actor, japanese)? {
                        clip = 121;
                        index = 2;
                        next = end;
                        blend = 0;
                        self.write(SLIDE, 12f32)?;
                    } else {
                        if player {
                            index = 3;
                            next = h.read_buttons;
                        }
                        self.write(SLIDE, 11f32)?;
                    }
                }
                self.write(BLEND, blend)?;
                self.write(HIT_PLAYER, 0i16)?;
            }
            _ => {}
        }
        self.write(CLIP, clip)?;
        if let Some(callback) = reader {
            self.write(READER, callback)?;
        }
        self.write(NEXT_READER, next)?;
        self.write(NEXT_PHASE, next_phase as u16)?;
        self.write(FOLLOWUP, CONTINUE)?;
        self.write(NEXT_WINDOW, h.window(style) + 6 * index)
    }

    fn begin_string(&mut self, h: &Hooks, style: u32, japanese: bool) -> Result<u32> {
        let [second, _, end] = h.callbacks(self.ram, style)?;
        let mut reader = second;
        let mut window = h.window(style);
        let mut clip = 116;
        let mut script = 8;
        let blend = match style {
            op::Bs08Combo => {
                clip = 125;
                8
            }
            op::Em03Combo | op::Em28Combo => {
                if style == op::Em28Combo && target::player(self.ram, self.actor)? {
                    reader = h.player28[0];
                }
                self.write(SLIDE, 8.5f32)?;
                8
            }
            op::Em10Combo | op::Em23GuardCombo | op::Em23Combo => {
                let player = style == op::Em23Combo;
                let lunge = if player {
                    self.has(HELD, RIGHT)? && chain::directional(self.ram, self.actor, japanese)?
                } else {
                    self.has(HELD, u32::from(Pad::UP))?
                };
                if lunge {
                    reader = end;
                    window += 12;
                    clip = 121;
                    script = 11;
                }
                if lunge || player {
                    self.write(SLIDE, 12f32)?;
                }
                self.write(HIT_PLAYER, 0i16)?;
                0
            }
            op::Bs21Combo | op::Bs21GuardCombo | op::Em29Combo | op::Em30Combo => 8,
            op::Em07Combo => {
                let other = self.read::<u32>(ENEMY)?;
                let [x, z] = target::delta(self.ram, other + 32, self.actor + 32)?;
                self.write(HEADING, wrap(x.atan2(z)))?;
                0
            }
            _ => 0,
        };
        self.write(CLIP, clip)?;
        self.write(READER, reader)?;
        if !matches!(style, op::Em10Combo | op::Em23GuardCombo) {
            self.write(NEXT_WINDOW, window)?;
        }
        if guard_step(style) || matches!(style, op::Bs21Combo | op::Em23Combo) {
            self.write(WINDOW, window)?;
        }
        self.write(COUNTERS, [0u32; 4])?;
        self.write(DELAY, 0u16)?;
        self.write(AIM, 1u16)?;
        self.write(BLEND, blend)?;
        Ok(script)
    }

    fn lunge_track(&mut self, player: bool) -> Result<Option<u32>> {
        match self.read::<i32>(ANIMATION)? {
            117 => Ok(Some(9)),
            118 if self.has(FLAGS, ENDED)? => {
                actions::release(self.ram, self.actor, false)?;
                let extra = !player && self.rng.below(100) > 70;
                self.play(if extra { 119 } else { 120 }, 2)?;
                let index = if extra { 16 } else { 10 };
                self.write(EVENTS, actions::handler(self.ram, self.actor, 32, index)?)?;
                strikes::anchors(self.ram, self.actor)?;
                self.free_weapon()?;
                Ok(None)
            }
            119 if self.has(FLAGS, ENDED)? => {
                strikes::end(self.ram, self.actor)?;
                if player {
                    actions::release(self.ram, self.actor, false)?;
                }
                self.play(120, 2)?;
                if player {
                    strikes::anchors(self.ram, self.actor)?;
                }
                Ok(Some(10))
            }
            120 => {
                self.slide_hit(i32::MIN, 17, 0.9)?;
                Ok(None)
            }
            121 => {
                self.slide_hit(i32::MIN, 11, 0.9)?;
                Ok(player.then_some(11))
            }
            122 => {
                self.slide_hit(i32::MIN, 11, 0.94)?;
                Ok(Some(12))
            }
            _ => Ok(None),
        }
    }

    pub(super) fn guard_string(&mut self, style: u32, resume: u32) -> Result<u32> {
        let [step, address, language] = self.scene.args;
        let h: Hooks = self.ram.read(address)?;
        if step == 1 {
            self.choose_strike(style, h.window(style))?;
            return Ok(0);
        }
        if step != 0 {
            self.read_strike(&h, style, step, language != 0)?;
            return Ok(0);
        }
        if resume != 0 {
            let kind = if guard_step(style) {
                op::GuardChain
            } else {
                op::AttackChain
            };
            return self.attack_chain(kind, resume, h.turns);
        }
        let phase = self.read::<i16>(PHASE)?;
        let script = match (style, phase) {
            (_, 0) => Some(self.begin_string(&h, style, language != 0)?),
            (op::Em10Combo | op::Em23GuardCombo | op::Em23Combo, 1..=5) => {
                self.lunge_track(style == op::Em23Combo)?
            }
            (op::Em03Combo | op::Em28Combo, 2) => {
                self.slide_hit(i32::MIN, 16, 0.94)?;
                Some(9)
            }
            (_, 2) => Some(9),
            (_, 3) => Some(10),
            (op::Bs08Combo | op::Em03Combo | op::Em28Combo, 4) => Some(11),
            (op::Em28Combo, 5) => Some(12),
            _ => None,
        };
        if let Some(index) = script {
            let track = if style == op::Em07Combo {
                self.ram.read::<u32>(h.tracks + 4 * (index - 8))?
            } else {
                actions::handler(self.ram, self.actor, 32, index)?
            };
            self.write(EVENTS, track)?;
        }
        self.events(self.read(EVENTS)?)
    }
}
