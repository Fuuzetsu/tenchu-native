//! Recovery for each side of a block or parry.
use super::{standing::SOUND, *};
use crate::{actors::health::Queue, math};

const PARRYING: u32 = 0x1000000;
const BLOCKING: u32 = 0x4000;
const MAGIC_GUARD: u32 = 83;

impl Player<'_, '_> {
    fn guard_stance(&mut self, state: u32) -> Result<()> {
        actions::behavior(self.ram, self.actor, 6)?;
        self.channel(1, 3, 1)?;
        self.write(STATE, state)?;
        self.write(CAMERA, 0i32)
    }

    fn show_weapon(&mut self) -> Result<()> {
        if self.read::<u16>(MODEL + 216)? != 15 {
            strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
        }
        Ok(())
    }

    pub(in crate::actors::player) fn parry(&mut self) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                self.guard_stance(PARRYING)?;
                self.play(66, 0)?;
                self.phase(1)?;
            }
            1 if self.has(FLAGS, ENDED)? => {
                self.change(STATE, PARRYING, 0)?;
                self.rest(4)?;
                self.channel(1, 2, 1)?;
            }
            _ => {}
        }
        Ok(0)
    }

    fn guard_slide(&mut self) -> Result<u32> {
        let speed = self.read::<f32>(SLIDE)?;
        strikes::movement(self.ram, self.actor, self.read(HEADING)?, speed)?;
        self.write(SLIDE, speed * 0.8)?;
        Ok(0)
    }

    pub(in crate::actors::player) fn deflected(&mut self, resume: u32) -> Result<u32> {
        match (self.read::<i16>(PHASE)?, resume) {
            (0, 0) => {
                self.guard_stance(0)?;
                if self.has(FLAGS, ANCHORED)? {
                    actions::release(self.ram, self.actor, false)?;
                }
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(67, 0)?;
                strikes::end(self.ram, self.actor)?;
                self.show_weapon()?;
                strikes::guard(self.ram, self.actor, false)?;
                self.write(SLIDE, -13f32)?;
                return self.call_out(SOUND, 27);
            }
            (0, SOUND) => self.phase(1)?,
            (1, _) if self.has(FLAGS, ENDED)? => {
                self.change(STATE, PARRYING, 0)?;
                actions::release(self.ram, self.actor, false)?;
                self.rest(8)?;
                self.channel(1, 2, 1)?;
            }
            _ => {}
        }
        self.guard_slide()
    }

    fn strong_hit(&self) -> Result<bool> {
        Ok(self.ram.read::<u32>(self.read::<u32>(SOURCE)? + 148)? & 1 != 0)
    }

    pub(in crate::actors::player) fn guard_break(&mut self, resume: u32) -> Result<u32> {
        match (self.read::<i16>(PHASE)?, resume) {
            (0, 0) => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.write(CAMERA, 0i32)?;
                self.change(FLAGS, 0, 32)?;
                self.write(STATE, 0x1000u32)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(67, 0)?;
                return self.call_out(SOUND, 27);
            }
            (0, SOUND) => {
                self.write(DECAY, if self.strong_hit()? { -20f32 } else { -16. })?;
                self.write(REACTION_DELAY, if self.scene.pal != 0 { 6i16 } else { 8 })?;
                self.phase(1)?;
            }
            (1, _) => {
                self.write(
                    REACTION_DELAY,
                    self.read::<i16>(REACTION_DELAY)?.wrapping_sub(1),
                )?;
                let mut speed = self.read::<f32>(DECAY)? + 2.;
                if speed > 0. {
                    speed = 0.;
                }
                self.write(DECAY, speed)?;
                strikes::movement(self.ram, self.actor, self.read(HEADING)?, speed)?;
                if self.has(FLAGS, ENDED)? {
                    actions::release(self.ram, self.actor, false)?;
                    self.finish(20)?;
                    self.change(STATE, BLOCKING, 0)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }

    fn shield_point(&mut self) -> Result<u32> {
        let yaw = math::multiply(math::IDENTITY, math::rotation_y(self.read(HEADING)?));
        let rotation = math::multiply(yaw, math::rotation_x(self.read(MODEL + 128)?));
        let [dx, dy, dz, _] = math::transform(&rotation, [0., -120., -45., 1.]);
        let [x, y, z, w] = self.read::<[f32; 4]>(32)?;
        self.ram.write(
            self.world + std::mem::offset_of!(Scene, point) as u32,
            bytes_of(&[dx + x, dy + y, dz + z, w]),
        )?;
        Ok(MAGIC_GUARD)
    }

    fn show_block_health(&mut self, source: u32) -> Result<()> {
        let display = if self.scene.online != 0 {
            source != 0 && crate::arena::is_player(self.ram.read::<u8>(source + 915)?)
        } else {
            !crate::arena::is_player(self.read::<u8>(915)?)
        };
        if display {
            credit::remember_health(self.ram, self.actor)?;
            let queue: Queue = self.ram.read(self.scene.args[1])?;
            let effect = u32::from(self.read::<u8>(1366)? & 3 != 0);
            queue.display(self.ram, self.actor, source, true, effect)?;
        }
        Ok(())
    }

    pub(in crate::actors::player) fn guard_hit(&mut self, resume: u32) -> Result<u32> {
        match (self.read::<i16>(PHASE)?, resume) {
            (0, 0) => {
                self.guard_stance(BLOCKING)?;
                self.change(FLAGS, 0, 32)?;
                self.play(64, 0)?;
                self.show_weapon()?;
                self.phase(1)?;
                self.write(SLIDE, if self.strong_hit()? { -15f32 } else { -7. })?;
                return self.call_out(SOUND, 27);
            }
            (_, SOUND) => {
                let source = self.read(SOURCE)?;
                self.show_block_health(source)?;
                delay(self.ram, 0, source)?;
                if matches!(self.read::<u16>(MODEL + 216)?, 12 | 21) {
                    return self.shield_point();
                }
            }
            (1, 0) => {
                // Recovery adds the same movement again after choosing the next action.
                strikes::movement(self.ram, self.actor, self.read(HEADING)?, self.read(SLIDE)?)?;
                if self.has(FLAGS, ENDED)? {
                    self.change(STATE, BLOCKING, 0)?;
                    self.channel(1, 2, 1)?;
                    if crate::arena::is_player(self.read::<u8>(915)?) && self.has(HELD, B)? {
                        self.action(1)?;
                    } else {
                        self.finish(20)?;
                    }
                }
            }
            _ => {}
        }
        self.guard_slide()
    }
}
