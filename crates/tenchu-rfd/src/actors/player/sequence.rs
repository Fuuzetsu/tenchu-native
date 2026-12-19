//! The current window governs the opening, closing and blend of a
//! swing. Its input reader can replace the *next* window before it opens.
use super::*;
use std::f32::consts::PI;

pub(super) const CLIP: u32 = WORK + 8;
pub(super) const READER: u32 = WORK + 16;
pub(super) const NEXT_READER: u32 = WORK + 20;
pub(super) const NEXT_PHASE: u32 = WORK + 26;
pub(super) const AIM: u32 = WORK + 28;
pub(super) const BLEND: u32 = WORK + 32;
pub(super) const FOLLOWUP: u32 = WORK + 61;
pub(super) const NEXT_WINDOW: u32 = WORK + 64;
pub(super) const CONTINUE: u8 = 1;
pub(super) const HIT_PLAYER: u32 = WORK + 80;
pub(super) const DELAY: u32 = WORK + 24;
pub(super) const COUNTERS: u32 = WORK + 48;
pub(super) const START_BLEND: u32 = WORK + 44;
const TIMER: u32 = WORK + 52;
pub(super) const HOLD: u32 = WORK + 62;
const WINDOW: u32 = WORK + 68;
const EXIT_TURN: u32 = WORK + 72;
const ATTACK_PHASE: u32 = WORK + 82;
const POST: u32 = 784;
const QUEUED: u32 = 1196;
const EFFECT_PHASE: u32 = 1375;
const GRACE: u32 = 1410;
const INPUT: u32 = 96;

#[derive(Copy, Clone, PartialEq)]
enum Chain {
    Player,
    Enemy,
    Guard,
}

fn queued_action(command: u32) -> Option<u32> {
    match command {
        1 => Some(57),
        2 => Some(58),
        4 => Some(59),
        0x10000 => Some(19),
        0x20000 => Some(20),
        0x40000 => Some(21),
        0x80000 => Some(22),
        _ => None,
    }
}

fn protection(phase: i16, active: bool, accepting: bool) -> i16 {
    match phase {
        0 if active => 1,
        1 if !active => {
            if accepting {
                2
            } else {
                3
            }
        }
        2 if !accepting => 3,
        _ => phase,
    }
}

impl Player<'_, '_> {
    pub(super) fn initial_combo(&mut self, reader: u32, window: u32, blend: i32) -> Result<()> {
        self.write(CLIP, 116i32)?;
        self.write(READER, reader)?;
        self.write(NEXT_WINDOW, [window; 2])?;
        self.write(COUNTERS, [0u32; 4])?;
        self.write(DELAY, 0u16)?;
        self.write(AIM, 1u16)?;
        self.write(HIT_PLAYER, 0i16)?;
        self.write(BLEND, blend)?;
        Ok(())
    }

    fn begin_chain(&mut self, kind: Chain, turn: [u32; 2]) -> Result<()> {
        actions::behavior(self.ram, self.actor, 4)?;
        let state = self.read::<u32>(STATE)?;
        if (kind != Chain::Guard || state & 0x400002 != 0) && self.has(FLAGS, 0x10)? {
            actions::release(self.ram, self.actor, false)?;
        }
        let blend = if kind != Chain::Guard && state & 16 != 0 {
            3
        } else if state & 0x400002 != 0 {
            4
        } else {
            0
        };
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.play(self.read(CLIP)?, blend)?;
        self.write(STATE, 0x100u32)?;
        self.change(FLAGS, 0, 32)?;
        self.write(CAMERA, 0u32)?;
        self.write(WORK, [0u32; 2])?;
        if kind != Chain::Guard {
            self.write(HOLD, 0i16)?;
            self.write(WINDOW, self.read::<u32>(NEXT_WINDOW)?)?;
        }
        self.write(EXIT_TURN, 0f32)?;
        self.write(ATTACK_PHASE, 0i16)?;
        self.change(MOTION, 0, 1)?;
        self.phase(1)?;
        self.write(FRAMES, 0i16)?;
        if kind != Chain::Guard && self.read::<u16>(AIM)? != 0 {
            self.change(FLAGS, 0, 0x200)?;
            if self.assist.is_none() {
                target::request(
                    self.ram,
                    self.bodies,
                    op::AttackTarget,
                    [self.actor, self.scene.stage, turn[0], turn[1]],
                )?;
            }
        }
        if kind == Chain::Player {
            actions::start(self.ram, self.actor)?;
        }
        Ok(())
    }

    fn end_swing(&mut self, kind: Chain) -> Result<()> {
        strikes::end(self.ram, self.actor)?;
        if kind == Chain::Guard {
            strikes::visibility(self.ram, self.actor + MODEL, true, false)
        } else {
            air::visibility(self.ram, self.actor)
        }
    }

    fn next_swing(&mut self, kind: Chain, turn: [u32; 2]) -> Result<()> {
        self.phase(self.read(NEXT_PHASE)?)?;
        self.write(READER, self.read::<u32>(NEXT_READER)?)?;
        actions::release(self.ram, self.actor, false)?;
        let window = self.read::<u32>(WINDOW)?;
        let blend = self.ram.read::<i16>(window + 4)?;
        self.play(self.read(CLIP)?, i32::from(blend) as u32)?;
        strikes::anchors(self.ram, self.actor)?;
        if self.assist.is_none() && self.read::<u32>(WORK)? != 0 {
            let callback = if self.read::<f32>(WORK + 4)? < 0. {
                turn[0]
            } else {
                turn[1]
            };
            self.write(POST, callback)?;
        }
        self.write(WINDOW, self.read::<u32>(NEXT_WINDOW)?)?;
        self.end_swing(kind)?;
        self.write(EFFECT_PHASE, 0u8)?;
        self.write(ATTACK_PHASE, 0i16)?;
        self.write(FRAMES, 0i16)
    }

    fn finish_chain(&mut self, kind: Chain) -> Result<bool> {
        if kind == Chain::Player {
            match self.swing_drop()? {
                0 => return Ok(false),
                2 => {
                    self.action(28)?;
                    return Ok(true);
                }
                _ => actions::finish(self.ram, self.actor)?,
            }
        } else if !self.has(FLAGS, ENDED)? {
            return Ok(false);
        }
        self.change(FLAGS, 0x220, 0)?;
        self.change(STATE, 0x100, 0)?;
        self.change(MOTION, 1, 0)?;
        actions::release(self.ram, self.actor, kind == Chain::Player)?;
        let blend = self.read(BLEND)?;
        if kind == Chain::Guard {
            self.play(0, blend)?;
            self.action(0)?;
        } else {
            self.rest(blend)?;
        }
        let exit = self.read::<f32>(EXIT_TURN)?;
        if exit != 0. {
            self.turn(exit)?;
        }
        self.end_swing(kind)?;
        Ok(true)
    }

    fn protect_chain(&mut self, kind: Chain, accepting: bool) -> Result<u32> {
        if kind == Chain::Guard {
            if self.read::<u16>(AIM)? != 0 {
                let target = self.read::<u32>(1268)?;
                target::request(
                    self.ram,
                    self.bodies,
                    op::AimEnemy,
                    [self.actor, target, 1.3962635f32.to_bits(), self.scene.pal],
                )?;
            }
        } else if let Some(assist) = self.assist {
            self.write(POST, self.scene.idle)?;
            if self.read::<i16>(ATTACK_PHASE)? == 0 && !self.has(FLAGS, 0x1000)? {
                let opening = self.read::<i16>(FRAMES)? == 0;
                assist.steer(self.ram, self.bodies, self.actor, opening)?;
            }
        } else if target::player(self.ram, self.actor)? {
            target::request(
                self.ram,
                self.bodies,
                op::AttackContact,
                [self.actor, 0, 0, 0],
            )?;
        }
        let current = self.read::<i16>(ATTACK_PHASE)?;
        let next = protection(current, self.has(FLAGS, 0x1000)?, accepting);
        if next != current {
            self.write(ATTACK_PHASE, next)?;
        }
        if next != 3 && self.read::<i16>(GRACE)? <= 1 {
            self.write(GRACE, 2i16)?;
        }
        Ok(0)
    }

    fn read_followup(&mut self, kind: Chain, turn: [u32; 2]) -> Result<u32> {
        let queued = self.read::<u32>(NEXT_WINDOW)? != 0;
        let window = self.read::<u32>(WINDOW)?;
        let frame = self.read::<i32>(MODEL + 96)?;
        let accepting = queued
            && (kind != Chain::Player || !self.has(STATE, 0x200)?)
            && frame >= i32::from(self.ram.read::<i16>(window)?);
        if accepting {
            let follow = self.read::<u8>(FOLLOWUP)?;
            if kind == Chain::Guard && follow != 0 {
                let command = self.read::<u32>(QUEUED)?;
                if command != 0 {
                    self.end_swing(kind)?;
                    if let Some(action) = queued_action(command) {
                        self.action(action)?;
                        return Ok(0);
                    }
                }
            } else if (2..=4).contains(&follow) && target::player(self.ram, self.actor)? {
                if kind == Chain::Player && follow == 3 {
                    actions::finish(self.ram, self.actor)?;
                }
                self.end_swing(kind)?;
                self.action([58, 19, 57][usize::from(follow - 2)])?;
                return Ok(0);
            }
            if follow == CONTINUE || (kind == Chain::Guard && follow != 0) {
                self.next_swing(kind, turn)?;
                return self.protect_chain(kind, true);
            }
        }
        if (kind != Chain::Guard || queued) && frame >= i32::from(self.ram.read::<i16>(window + 2)?)
        {
            self.write(FRAMES, 3i16)?;
        }
        if self.finish_chain(kind)? {
            return Ok(0);
        }
        self.protect_chain(kind, accepting)
    }

    pub(super) fn attack_chain(
        &mut self,
        service: u32,
        resume: u32,
        turn: [u32; 2],
    ) -> Result<u32> {
        let kind = match service {
            op::PlayerChain => Chain::Player,
            op::GuardChain => Chain::Guard,
            op::EnemyChain => Chain::Enemy,
            _ if target::player(self.ram, self.actor)? => Chain::Player,
            _ => Chain::Enemy,
        };
        if resume == INPUT {
            return self.read_followup(kind, turn);
        }
        if self.read::<i16>(PHASE)? == 0 {
            self.begin_chain(kind, turn)?;
        } else {
            match self.read::<i16>(FRAMES)? {
                tick @ (0 | 1) => {
                    if tick == 0 {
                        self.write(FOLLOWUP, 0u8)?;
                        self.write(FRAMES, 1i16)?;
                    }
                    if self.read::<i32>(MODEL + 96)? >= 5 {
                        self.write(FRAMES, 2i16)?;
                        return Ok(INPUT);
                    }
                }
                2 => return Ok(INPUT),
                3 if self.finish_chain(kind)? => return Ok(0),
                _ => {}
            }
        }
        self.protect_chain(kind, false)
    }

    fn swing_drop(&mut self) -> Result<u32> {
        actions::step(
            self.ram,
            self.actor,
            op::JumpDrop,
            10.,
            0.2,
            self.scene.pal != 0,
        )
    }

    fn combo_exit(&mut self, player: bool) -> Result<()> {
        self.change(STATE, 0x100, 0)?;
        self.change(FLAGS, 32, 0)?;
        if self.has(FLAGS, 0x10)? {
            actions::release(self.ram, self.actor, player)?;
        }
        if self.has(FLAGS, 0x400000)? {
            let [x, z] = motion::opposite(
                self.ram,
                self.actor,
                0,
                self.scene.bank[0],
                self.scene.projection,
            )?;
            self.turn(PI)?;
            self.write(MODEL + 112, self.read::<f32>(MODEL + 112)? - x)?;
            self.write(MODEL + 120, self.read::<f32>(MODEL + 120)? - z)?;
            self.write(CAMERA, 10i32)?;
            self.change(FLAGS, 0x400000, 0)?;
        }
        self.change(MOTION, 0, 0x300)?;
        self.finish(self.read(LANDING)?)
    }

    pub(super) fn attack_combo(&mut self, service: u32, resume: u32) -> Result<u32> {
        let player = service == op::PlayerCombo
            || (service == op::AttackCombo && target::player(self.ram, self.actor)?);
        if resume == PLAY {
            if player {
                match self.swing_drop()? {
                    1 => {
                        actions::finish(self.ram, self.actor)?;
                        self.combo_exit(true)?;
                    }
                    2 => self.action(28)?,
                    _ => {}
                }
            } else if self.has(FLAGS, ENDED)? {
                self.combo_exit(false)?;
            }
        } else {
            match self.read::<i16>(PHASE)? {
                0 => {
                    actions::behavior(self.ram, self.actor, 6)?;
                    self.change(STATE, 0, 0x100)?;
                    self.change(FLAGS, 0, 32)?;
                    self.play(self.read(CLIP)?, self.read(START_BLEND)?)?;
                    self.write(TIMER, [0i16; 2])?;
                    if player {
                        actions::start(self.ram, self.actor)?;
                    }
                    self.phase(1)?;
                }
                1 => return self.events(self.read(EVENTS)?),
                _ => {}
            }
        }
        Ok(0)
    }
}

#[test]
fn losing_contact_only_extends_grab_protection_with_an_open_window() {
    assert_eq!(protection(1, false, false), 3);
    let waiting = protection(1, false, true);
    assert_eq!(protection(waiting, true, true), 2);
    assert_eq!(protection(waiting, true, false), 3);
    assert_eq!(protection(3, true, true), 3);
}
