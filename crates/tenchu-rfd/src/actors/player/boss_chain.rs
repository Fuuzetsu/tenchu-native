//! BS01, BS02 and BS05 attack windows, player and enemy chains.
mod heavy;

use super::sequence::{
    AIM, BLEND, CLIP, CONTINUE, COUNTERS, DELAY, FOLLOWUP, HIT_PLAYER, HOLD, NEXT_PHASE,
    NEXT_READER, NEXT_WINDOW, READER,
};
use super::*;
use crate::{Pad, actors::chain};

const COMBAT: u32 = 1228;
const DECISION: u32 = 1276;
const FRAME: u32 = MODEL + 96;
const SLIDE: u32 = 892;
const PRESSED: u32 = 832;
const UP: u32 = Pad::UP as u32;
const DOWN: u32 = Pad::DOWN as u32;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Hooks {
    turns: [u32; 2],
    poll_action: u32,
    readers: [u32; 19],
    windows: u32,
    bs02: u32,
    bs01: [u32; 2],
}

impl Hooks {
    fn track(&self, ram: &Memory<'_>, index: usize) -> Result<u32> {
        let slot = [9, 8, 11, 13, 10][index];
        ram.read(self.bs02 + 4 * slot)
    }

    fn input(&self, service: u32) -> u32 {
        self.readers[(service - op::Bs01Second) as usize]
    }
    fn window(&self, index: u32) -> u32 {
        self.windows + 6 * index
    }
}

impl Player<'_, '_> {
    fn choose_bs02(&mut self) -> Result<()> {
        let mut route = self.read::<u16>(DECISION)?;
        if route == 0 {
            route = self.read(766)?;
            self.write(DECISION, route)?;
        }
        let (phase, limit, button) = match route {
            1 => (0, 70, X),
            2 | 21 => (2, 30, X),
            10 => (0, 70, X | UP),
            11 | 41 => (2, 65, X),
            12 => (3, 50, X),
            20 | 40 => (0, 80, X),
            30 => (0, 80, X | UP),
            31 => (2, 40, X | UP),
            32 => (3, 70, X),
            3 | 13 | 22 | 33 | 42 => {
                let last = if matches!(route, 13 | 33) { 4 } else { 3 };
                if self.read::<i16>(PHASE)? > last {
                    self.write(DECISION, 100u16)?;
                }
                return Ok(());
            }
            100 => return self.change(COMBAT, 0x10000, 0),
            _ => return Ok(()),
        };
        if (phase != 0 && self.read::<i16>(PHASE)? < phase)
            || self.read::<i32>(FRAME)? < i32::from(self.ram.read::<i16>(self.read(NEXT_WINDOW)?)?)
        {
            return Ok(());
        }
        if self.rng.below(100) > limit {
            self.write(DECISION, 100u16)
        } else {
            self.write(HELD, button)?;
            self.write(DECISION, route + 1)
        }
    }

    fn boss_followup(&mut self, h: &Hooks, service: u32, japanese: bool) -> Result<()> {
        let first = matches!(service, op::Bs01Second..=op::Bs01Sixth);
        let slide = matches!(service, op::Bs02RepeatSlide | op::Bs02SlideFinish);
        let poll = matches!(
            service,
            op::Bs02Third..=op::Bs02AfterOpening | op::ReadBs05Chain
        );
        let idle = self.scene.idle;
        if (poll || first && target::player(self.ram, self.actor)?)
            && chain::accept(self.ram, self.actor, op::ChainAction, idle)?
        {
            return Ok(());
        }
        if slide
            && self.has(HELD, RIGHT)?
            && self.read::<i16>(STICK_SPEED)? > 0
            && self.has(HELD, A)?
        {
            self.write(FOLLOWUP, 3u8)?;
            return self.write(READER, [idle; 2]);
        }
        if !self.has(PRESSED, X)? {
            return Ok(());
        }
        if poll {
            self.write(READER, h.poll_action)?;
        } else if slide || matches!(service, op::Bs02GuardSecond | op::Bs02GuardSlide) {
            self.write(READER, idle)?;
        }
        if first || matches!(service, op::ReadBs05Chain | op::ReadBs05GuardChain) {
            let count = if matches!(service, op::Bs01Second | op::Bs01Third) {
                self.read::<i16>(HIT_PLAYER)?.wrapping_add(1)
            } else {
                0
            };
            self.write(HIT_PLAYER, count)?;
        }
        let (clip, reader, window, phase, blend) = match service {
            op::Bs01Second => (117, h.input(op::Bs01Third), 1, 2, 10),
            op::Bs01Third => (118, h.input(op::Bs01Fourth), 2, 3, 10),
            op::Bs01Fourth => (116, h.input(op::Bs01Fifth), 0, 4, 10),
            op::Bs01Fifth => (117, h.input(op::Bs01Sixth), 1, 5, 10),
            op::Bs01Sixth => (119, idle, 0, 6, 10),
            op::ReadBs05GuardChain | op::ReadBs05Chain => (117, idle, 7, 2, 10),
            op::Bs02GuardFinish => (119, idle, 5, 5, 16),
            op::Bs02GuardSlide => (121, h.input(op::Bs02GuardFinish), 5, 4, 10),
            op::Bs02GuardThird | op::Bs02Third => (116, idle, 4, 3, 10),
            op::Bs02GuardSecond if !self.has(HELD, UP)? => {
                (117, h.input(op::Bs02GuardThird), 3, 2, 8)
            }
            op::Bs02GuardSecond if self.read::<i16>(HOLD)? != 0 => {
                (116, h.input(op::Bs02GuardSlide), 4, 2, 10)
            }
            op::Bs02GuardSecond => (121, h.input(op::Bs02GuardSlide), 5, 2, 12),
            op::Bs02FinishChain | op::Bs02SlideFinish => (119, idle, 6, 4, 16),
            op::Bs02SlideChain => (121, h.input(op::Bs02FinishChain), 5, 3, 12),
            op::Bs02AfterForward if chain::directional(self.ram, self.actor, japanese)? => {
                (121, h.input(op::Bs02SlideChain), 5, 2, 12)
            }
            op::Bs02AfterForward => (117, h.input(op::Bs02Third), 3, 2, 8),
            op::Bs02RepeatForward => (116, idle, 4, 2, 10),
            op::Bs02AfterOpening if chain::directional(self.ram, self.actor, japanese)? => {
                (116, h.input(op::Bs02SlideChain), 4, 2, 10)
            }
            op::Bs02AfterOpening => (117, h.input(op::Bs02RepeatForward), 3, 2, 8),
            op::Bs02RepeatSlide => (121, h.input(op::Bs02SlideFinish), 5, 2, 10),
            _ => unreachable!(),
        };
        self.write(CLIP, clip)?;
        self.write(NEXT_READER, reader)?;
        self.write(NEXT_WINDOW, h.window(window))?;
        self.write(NEXT_PHASE, phase as u16)?;
        self.write(FOLLOWUP, CONTINUE)?;
        self.write(BLEND, blend)?;
        if clip == 121 {
            self.write(SLIDE, 6.5f32)?;
        }
        Ok(())
    }

    fn open_bs02(&mut self, h: &Hooks, service: u32, japanese: bool) -> Result<u32> {
        let (clip, reader, index, blend) = match service {
            op::Bs02GuardCombo if self.has(HELD, UP)? => (116, op::Bs02GuardSecond, 1, 10),
            op::Bs02GuardCombo if self.has(HELD, DOWN)? => (121, op::Bs02GuardSlide, 2, 12),
            op::Bs02GuardCombo => (117, op::Bs02GuardSecond, 0, 8),
            op::Bs02Attack58 => (121, op::Bs02RepeatSlide, 2, 12),
            _ if self.has(HELD, RIGHT)? && chain::directional(self.ram, self.actor, japanese)? => {
                (116, op::Bs02AfterForward, 1, 10)
            }
            _ => (117, op::Bs02AfterOpening, 0, 8),
        };
        self.write(CLIP, clip)?;
        self.write(READER, h.input(reader))?;
        self.write(NEXT_WINDOW, [h.window(3 + index as u32); 2])?;
        self.write(NEXT_PHASE, 1u16)?;
        if clip == 121 {
            self.write(SLIDE, 6.5f32)?;
        } else {
            self.write(HOLD, i16::from(clip == 117))?;
        }
        self.write(BLEND, blend)?;
        self.write(DELAY, 0u16)?;
        self.write(AIM, 1u16)?;
        self.write(COUNTERS, [0u32; 3])?;
        h.track(self.ram, index)
    }

    fn boss_string(&mut self, h: &Hooks, service: u32, resume: u32, japanese: bool) -> Result<u32> {
        let guard = matches!(service, op::Bs02GuardCombo | op::Bs05GuardCombo)
            || service == op::Bs01Combo && !target::player(self.ram, self.actor)?;
        if resume != 0 {
            return self.attack_chain(
                if guard {
                    op::GuardChain
                } else {
                    op::AttackChain
                },
                resume,
                h.turns,
            );
        }
        let phase = self.read::<i16>(PHASE)?;
        let clip = self.read::<i32>(ANIMATION)?;
        let script = match (service, phase) {
            (op::Bs01Combo, 0) => {
                self.initial_combo(h.input(op::Bs01Second), h.window(0), 0)?;
                self.write(HOLD, 0i16)?;
                self.write(SLIDE, 5f32)?;
                Some(actions::handler(self.ram, self.actor, 32, 8)?)
            }
            (op::Bs01Combo, 2..=6) if (116..=119).contains(&clip) => {
                if clip == 116 {
                    self.slide_hit(6, 23, 0.9)?;
                }
                Some(actions::handler(
                    self.ram,
                    self.actor,
                    32,
                    (clip - 108) as u32,
                )?)
            }
            (op::Bs05Combo | op::Bs05GuardCombo, 0) => {
                let reader = if guard {
                    op::ReadBs05GuardChain
                } else {
                    op::ReadBs05Chain
                };
                self.initial_combo(h.input(reader), h.window(7), 6)?;
                self.write(HOLD, 0i16)?;
                self.write(FOLLOWUP, CONTINUE)?;
                Some(actions::handler(self.ram, self.actor, 32, 8)?)
            }
            (op::Bs05Combo | op::Bs05GuardCombo, 2) if matches!(clip, 116 | 117) => Some(
                actions::handler(self.ram, self.actor, 32, (clip - 108) as u32)?,
            ),
            (_, 0) => Some(self.open_bs02(h, service, japanese)?),
            (op::Bs02GuardCombo | op::Bs02Combo | op::Bs02Attack58, 2..=5) => match clip {
                117 => Some(h.track(self.ram, 0)?),
                116 => Some(h.track(self.ram, 1)?),
                121 => {
                    self.slide_hit(i32::MIN, 16, 0.94)?;
                    Some(h.track(self.ram, 2)?)
                }
                119 => Some(h.track(self.ram, 3)?),
                _ => None,
            },
            _ => None,
        };
        if let Some(script) = script {
            self.write(EVENTS, script)?;
        }
        self.events(self.read(EVENTS)?)
    }

    fn bs02_special(&mut self, h: &Hooks, resume: u32) -> Result<u32> {
        if resume == 0 && self.read::<i16>(PHASE)? == 0 {
            self.write(CAMERA, 0i32)?;
            self.strike_clip(118, 8, 54)?;
            self.write(EVENTS, h.track(self.ram, 4)?)?;
            self.write(FRAMES, 0i16)?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            let [negative, positive] = h.turns;
            target::request(
                self.ram,
                self.bodies,
                op::AttackTarget,
                [self.actor, self.scene.stage, negative, positive],
            )?;
        }
        let event = self.attack_combo(op::AttackCombo, resume)?;
        if event == 0
            && target::player(self.ram, self.actor)?
            && self.read::<f32>(MODEL + 84)? > self.read::<f32>(MODEL + 88)? * 0.6
        {
            self.change(STATE, 2, 0)?;
            self.combo(58)?;
        }
        Ok(event)
    }

    fn start_boss_attack(&mut self) -> Result<()> {
        self.change(STATE, 0, 0x100)?;
        self.change(FLAGS, 0, 32)?;
        self.change(COMBAT, 0, 0x10000)
    }

    fn end_boss_attack(&mut self) -> Result<()> {
        self.change(STATE, 0x100, 0)?;
        self.change(FLAGS, 32, 0)?;
        self.change(COMBAT, 0x10000, 0)
    }

    fn boss_strike(&mut self, h: &Hooks, service: u32, resume: u32) -> Result<u32> {
        let mut phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            self.start_boss_attack()?;
            self.write(COUNTERS + 4, 0u32)?;
            self.write(FRAMES, 0i16)?;
            let clip = match service {
                op::Bs01DirectionalAttack => 85,
                op::Bs01Rush => {
                    self.write(SLIDE, 10f32)?;
                    self.unanchor()?;
                    88
                }
                _ => {
                    self.write(SLIDE, 25f32)?;
                    match service {
                        op::Bs05Strike => 119,
                        op::Bs05Rush => 191,
                        _ => 120,
                    }
                }
            };
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(clip, 6)?;
            self.phase(1)?;
            phase = 1;
        }
        match (service, phase) {
            (op::Bs01DirectionalAttack, 1) => {
                self.phase(2)?;
                return self.call_out(27, 24);
            }
            (op::Bs01DirectionalAttack, 2) => {
                if resume != PLAY {
                    return self.events(h.bs01[0]);
                }
            }
            (op::Bs01Rush, 1) => {
                if resume == 0 {
                    return self.events(h.bs01[1]);
                }
                self.slide_hit(6, 23, 0.94)?;
                if !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
                actions::release(self.ram, self.actor, false)?;
                self.play(91, 6)?;
                strikes::anchors(self.ram, self.actor)?;
                self.phase(2)?;
            }
            (op::Bs05Strike, 1) => {
                if resume == 0 {
                    return self.motion_events(11);
                }
            }
            (op::Bs05Rush | op::Bs05AlternateAttack, 1) => {
                target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
                if !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
                self.play(if service == op::Bs05Rush { 192 } else { 121 }, 0)?;
                self.phase(2)?;
                return self.motion_events(14);
            }
            (op::Bs05Rush | op::Bs05AlternateAttack, 2) => {
                if resume == 0 {
                    return self.motion_events(14);
                }
                if service == op::Bs05Rush {
                    self.slide_hit(i32::MIN, i32::MAX, 0.9)?;
                    if !self.has(FLAGS, ENDED)? {
                        return Ok(0);
                    }
                    self.play(193, 0)?;
                    self.phase(3)?;
                }
            }
            (op::Bs01Rush, 2) | (op::Bs05Rush, 3) => {}
            _ => return Ok(0),
        }
        if self.has(FLAGS, ENDED)? {
            self.end_boss_attack()?;
            actions::release(self.ram, self.actor, false)?;
            self.finish(52)?;
        }
        Ok(0)
    }

    pub(super) fn boss_chain(&mut self, service: u32, resume: u32) -> Result<u32> {
        let [_, address, language] = self.scene.args;
        let h: Hooks = self.ram.read(address)?;
        match service {
            op::ChooseBs02Chain => self.choose_bs02()?,
            op::ReadBs02Guard => {
                if self.scene.enemies == 0 && self.has(COMBAT, 0x8000)? {
                    self.write(HELD, B)?;
                }
            }
            op::Bs01Second..=op::ReadBs05Chain => self.boss_followup(&h, service, language != 0)?,
            op::Bs01Combo..=op::Bs05GuardCombo => {
                return self.boss_string(&h, service, resume, language != 0);
            }
            op::Bs02Special => return self.bs02_special(&h, resume),
            _ => return self.boss_strike(&h, service, resume),
        }
        Ok(0)
    }
}
