//! The stand-in action accepts a turn even during a blend. Guards and
//! civilians use the same directional buttons with stance-specific priority.
use super::*;

const DELAY: u32 = 1212;
const COMBAT: u32 = 1228;
const CHANGING: u32 = 0x30000;
const INHIBIT: u32 = 0x10000;
const BLACK: u32 = 0x1000;
const THUMB: u32 = 0x40;
const RIPPLE_24: u32 = 14;
const RIPPLE_29: u32 = 26;
pub(super) const VOICE: u32 = 27;
pub(super) const SOUND: u32 = 28;

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Stance {
    Standing,
    Patrol,
    Alert,
    Walk,
    Civilian,
    Escape,
    Flee,
}
use Stance::*;

impl Player<'_, '_> {
    fn ripple(&mut self, foot: u32) -> Result<bool> {
        let timer = WORK + foot * 4;
        let active = timer + 8;
        if self.read::<i32>(active)? != 1 {
            self.write(active, 1i32)?;
            let time = self.rng.below(30) + 80;
            self.write(timer, time)?;
            return Ok(false);
        }
        let time = self.read::<i32>(timer)?;
        self.write(timer, time.wrapping_sub(1))?;
        if time >= 0 {
            return Ok(false);
        }
        self.write(active, 0i32)?;
        Ok(self.read::<u16>(910)? == 0)
    }

    fn standing_turn(&mut self, stance: Stance) -> Result<bool> {
        let buttons = self.read::<u32>(HELD)?;
        let (side, turn) = if buttons & 4 != 0 {
            (6, 9)
        } else if buttons & 8 != 0 {
            (7, 10)
        } else {
            return Ok(false);
        };
        if stance == Standing && crate::arena::is_player(self.read::<u8>(915)?) && buttons & B != 0
        {
            self.action(side)?;
        } else {
            self.write(DELAY, if stance == Patrol { 4i16 } else { 0 })?;
            self.action(turn)?;
        }
        Ok(true)
    }

    pub(super) fn standby(&mut self, resume: u32, success: bool) -> Result<u32> {
        if !matches!(resume, 0 | RIPPLE_24 | RIPPLE_29 | PLAY) {
            return self.standing_input(Standing, resume, success);
        }
        let player = crate::arena::is_player(self.read::<u8>(915)?);
        match self.read::<i16>(PHASE)? {
            0 => {
                self.write(STATE, 0u32)?;
                self.reset()?;
                self.write(WORK + 8, [0u32; 2])?;
                self.phase(1)?;
            }
            1 => {
                if player {
                    if resume == 0 && self.ripple(0)? {
                        return Ok(RIPPLE_24);
                    }
                    if resume != RIPPLE_29 && self.ripple(1)? {
                        return Ok(RIPPLE_29);
                    }
                }
                self.idle_shift(2)?;
            }
            2 => {
                if resume == 0 && player {
                    return self.events(self.scene.scripts[7]);
                }
                if self.has(FLAGS, ENDED)? {
                    self.play(0, 8)?;
                    self.phase(1)?;
                    self.write(FRAMES, 0i16)?;
                }
            }
            _ => {}
        }
        if self.standing_turn(Standing)? || self.has(FLAGS, BLENDING)? {
            return Ok(0);
        }
        self.standing_input(Standing, 0, false)
    }

    pub(super) fn directional_jump(&mut self) -> Result<bool> {
        if !self.has(RECENT, A)? {
            return Ok(false);
        }
        let buttons = self.read::<u32>(HELD)?;
        let jump = if buttons & LEFT != 0 {
            self.change(STATE, 2, 0)?;
            17
        } else if buttons & 1 != 0 {
            30
        } else if buttons & 4 != 0 {
            33
        } else if buttons & 8 != 0 {
            34
        } else if buttons & 2 != 0 {
            32
        } else {
            30
        };
        self.action(jump)?;
        Ok(true)
    }

    pub(super) fn standing_input(
        &mut self,
        stance: Stance,
        resume: u32,
        success: bool,
    ) -> Result<u32> {
        match resume {
            ATTACK => {
                if !success {
                    self.action(if self.has(HELD, LEFT)? { 18 } else { 60 })?;
                }
                return Ok(1);
            }
            TAKE if success => return Ok(1),
            CLING => {
                if !success {
                    self.crouch()?;
                }
                return Ok(1);
            }
            ITEM | ENEMY_ITEM => return Ok(success.into()),
            0 if matches!(stance, Standing | Alert) => {
                if self.has(RECENT, X)? {
                    return Ok(ATTACK);
                }
                if self.has(RECENT, B)? {
                    return Ok(TAKE);
                }
            }
            _ => {}
        }
        if !matches!(stance, Walk | Flee) && self.directional_jump()? {
            return Ok(1);
        }
        if self.has(HELD, 1)? {
            let sprint = self.has(HELD, BLACK)?;
            let run = match stance {
                Standing => true,
                Walk => false,
                Patrol | Civilian => sprint,
                Alert | Escape | Flee => !sprint,
            };
            self.action(if run { 5 } else { 4 })?;
            return Ok(1);
        }
        if self.standing_turn(stance)? {
            return Ok(1);
        }
        if matches!(stance, Standing | Alert | Escape | Flee) && self.has(HELD, 2)? {
            self.action(1)?;
            return Ok(1);
        }
        if matches!(stance, Standing | Alert | Patrol) {
            if self.has(HELD, LEFT)? {
                if stance == Standing {
                    return Ok(CLING);
                }
                self.crouch()?;
                return Ok(1);
            }
            if self.has(RECENT, Y)? {
                return Ok(if stance == Standing { ITEM } else { ENEMY_ITEM });
            }
        }
        Ok(0)
    }

    pub(super) fn call_out(&mut self, event: u32, id: u32) -> Result<u32> {
        self.ram.write(
            self.world + std::mem::offset_of!(Scene, args) as u32,
            bytes_of(&id),
        )?;
        Ok(event)
    }

    pub(super) fn gesture(&mut self, service: u32, resume: u32) -> Result<u32> {
        if resume != 0 {
            if service != op::AlertGesture {
                self.change(COMBAT, 0, INHIBIT)?;
            }
            self.phase(if service == op::CivilianRecovery {
                20
            } else {
                4
            })?;
            return Ok(1);
        }
        let buttons = self.read::<u32>(HELD)?;
        if buttons & THUMB != 0 {
            if matches!(service, op::PatrolGesture | op::CivilianAlarm) {
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.action(0)?;
            } else {
                self.action(3)?;
            }
            self.change(COMBAT, 0, CHANGING)?;
            return Ok(1);
        }
        match service {
            op::PatrolGesture if buttons & 0x8000000 != 0 => {
                self.action(3)?;
                self.play(1, 8)?;
                self.change(COMBAT, 0, INHIBIT)?;
                self.phase(4)?;
            }
            op::PatrolGesture if buttons & 0x10000000 != 0 => {
                self.action(3)?;
                self.play(165, 12)?;
                self.channel(0, 7, 0)?;
                self.channel(1, 6, 0)?;
                return self.call_out(VOICE, 6);
            }
            op::AlertGesture if buttons & 0x40000000 != 0 => {
                let model = self.read::<u16>(MODEL + 216)?;
                let clip = if model == 21 && self.rng.next() & 1 == 0 {
                    121
                } else {
                    11
                };
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.action(0)?;
                self.play(clip, 10)?;
                self.change(COMBAT, 0, CHANGING)?;
                self.channel(1, 4, 1)?;
                if clip == 121 || matches!(model, 12 | 15 | 18 | 27 | 102 | 103) {
                    self.phase(10)?;
                } else if model == 21 {
                    let voices = self.kind::<u32>(12)?;
                    let sound = self.ram.read::<u16>(voices + 32)?;
                    return self.call_out(SOUND, u32::from(sound));
                } else {
                    return self.call_out(VOICE, 4);
                }
            }
            op::CivilianRecovery if buttons & 0x2000000 != 0 => {
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.action(0)?;
                self.play(173, 20)?;
                return self.call_out(VOICE, 4);
            }
            _ => return Ok(0),
        }
        Ok(1)
    }
}
