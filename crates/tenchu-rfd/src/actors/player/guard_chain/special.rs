//! Blocking and special moves for the guards shared with playable
//! multiplayer characters.
use super::super::sequence::{COUNTERS, HOLD};
use super::*;
use crate::actors::actor_damage_category;

const COMBAT: u32 = 1228;
const JUMP_SPEED: u32 = WORK + 36;
const DECAY: u32 = 884;

impl Player<'_, '_> {
    pub(in crate::actors::player) fn block_choice(&mut self, service: u32) -> Result<u32> {
        let attachment = self.kind::<u16>(4)?;
        let clear = matches!(
            service,
            op::Em02Block | op::Em10Block | op::Em23Block | op::Em11Block
        );
        if !clear && attachment == 24 {
            if service == op::Em00Block {
                self.write(HELD, 0u32)?;
            }
            return Ok(0);
        }
        if self.scene.enemies != 0 {
            return Ok(0);
        }
        if !self.has(COMBAT, 0x8000)? {
            if clear {
                self.write(HELD, 0u32)?;
            }
            return Ok(0);
        }
        let chance = match (service, attachment) {
            (op::Em02Block, _) => 80,
            (op::Em10Block, _) => 75,
            (op::Em23Block, _) => 90,
            (op::Em11Block, 21) => 30,
            (op::Em11Block, 22) => 70,
            (op::Em00Block | op::Em18Block, 15) | (op::Em05Block, 29) => 80,
            (op::Em00Block | op::Em18Block | op::Em05Block, 17) => 70,
            _ => 0,
        };
        let press = self.rng.below(100) < chance;
        self.write(HELD, if press { B } else { 0 })?;
        Ok(0)
    }

    pub(in crate::actors::player) fn guard_wall_jump(&mut self, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                self.write(EVENTS, self.scene.args[0])?;
                actions::behavior(self.ram, self.actor, 1)?;
                if self.has(FLAGS, 0x100)? {
                    self.write(HEADING, self.read::<f32>(1188)?)?;
                    self.change(FLAGS, 0x100, 0)?;
                }
                self.change(STATE, 8, 2)?;
                self.change(FLAGS, 0, 0x30)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(142, 0)?;
                self.write(JUMP_SPEED, 7f32)?;
                self.write(DECAY, 0.99f32)?;
                self.phase(1)?;
            }
            1 => {
                if resume == 0 {
                    return self.events(self.read(EVENTS)?);
                }
                let speed = self.read::<f32>(JUMP_SPEED)?;
                self.slide_forward(speed)?;
                self.write(JUMP_SPEED, speed * self.read::<f32>(DECAY)?)?;
                if self.has(FLAGS, ENDED)? {
                    actions::release(self.ram, self.actor, false)?;
                    self.change(FLAGS, 0x10, 0)?;
                    self.play(135, 0)?;
                    self.action(18)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }

    pub(in crate::actors::player) fn guard_rising_rush(&mut self, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                self.write(STATE, 0x100u32)?;
                self.change(FLAGS, 0x400, 32)?;
                self.change(COMBAT, 0, 0x10000)?;
                self.change(MOTION, 1, 0)?;
                self.write(HOLD, 0i16)?;
                self.unanchor()?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(126, 5)?;
                self.write(SLIDE, 6f32)?;
                self.phase(1)?;
                return Ok(0);
            }
            1 => {
                if !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
                self.play(127, 5)?;
                self.phase(2)?;
            }
            2 | 3 => {}
            _ => return Ok(0),
        }
        if self.read::<i16>(PHASE)? == 2 {
            if resume == 0 {
                return self.motion_events(13);
            }
            self.slide_forward(self.read(SLIDE)?)?;
            let held = self.read::<i16>(HOLD)?.wrapping_add(1);
            self.write(HOLD, held)?;
            if held < if self.scene.pal != 0 { 50 } else { 60 } {
                return Ok(0);
            }
            self.play(128, 5)?;
            self.phase(3)?;
        }
        // The release adds its own movement on the last held tick.
        let mut speed = self.read::<f32>(SLIDE)?;
        if self.read::<i32>(FRAME)? < 18 {
            speed -= 0.4;
            if speed <= 0. {
                speed = 0.;
            }
            self.write(SLIDE, speed)?;
        }
        self.slide_forward(speed)?;
        if self.has(FLAGS, ENDED)? {
            self.finish(69)?;
            strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
            self.change(FLAGS, 32, 0)?;
            self.change(COMBAT, 0x10000, 0)?;
        }
        Ok(0)
    }

    pub(in crate::actors::player) fn guard_special(
        &mut self,
        em23: bool,
        resume: u32,
    ) -> Result<u32> {
        if resume == 0 {
            if self.read::<i16>(PHASE)? == 0 {
                let [track, negative, positive] = self.scene.args;
                self.write(CAMERA, 0i32)?;
                self.strike_clip(141, 8, 54)?;
                self.write(EVENTS, track)?;
                self.write(FRAMES, 0i16)?;
                if em23 {
                    target::request(
                        self.ram,
                        self.bodies,
                        op::AttackTarget,
                        [self.actor, self.scene.stage, negative, positive],
                    )?;
                    self.unanchor()?;
                }
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
            }
            if em23 {
                let contact = self.read::<u32>(140)?;
                if contact != 0 && actor_damage_category(self.ram.read(contact + 132)?) {
                    self.write(COUNTERS, contact)?;
                    self.write(FRAMES, 1i16)?;
                }
                if self.read::<i32>(FRAME)? > 50 && self.read::<i16>(FRAMES)? != 0 {
                    self.change(STATE, 2, 0)?;
                    self.change(FLAGS, 32, 0)?;
                    if self.read::<u32>(RECENT)? & (A | B) == A | B {
                        self.action(57)?;
                        return Ok(0);
                    }
                    if self.has(RECENT, X)? {
                        self.action(60)?;
                        return Ok(0);
                    }
                }
            }
        }
        self.attack_combo(op::AttackCombo, resume)
    }

    pub(in crate::actors::player) fn em23_slide(&mut self, resume: u32) -> Result<u32> {
        if resume == 0 {
            match self.read::<i16>(PHASE)? {
                0 => {
                    self.unanchor()?;
                    actions::anchor(self.ram, self.actor, self.scene.projection)?;
                    self.strike_clip(115, 0, 53)?;
                    self.write(SLIDE, 13f32)?;
                    self.write(EVENTS, actions::handler(self.ram, self.actor, 32, 7)?)?;
                }
                1 => {
                    self.hero_slide(5, 56, 0.95)?;
                    if (39..=50).contains(&self.read::<i32>(FRAME)?) && self.combo(58)? {
                        return Ok(0);
                    }
                }
                _ => {}
            }
        }
        let event = self.attack_combo(op::AttackCombo, resume)?;
        if event == 0 && self.read::<i32>(ANIMATION)? == 0 {
            self.change(FLAGS, 0x40, 0)?;
            actions::release(self.ram, self.actor, false)?;
        }
        Ok(event)
    }
}
