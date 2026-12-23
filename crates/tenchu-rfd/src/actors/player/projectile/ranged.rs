//! Camera-directed volleys, muzzle flashes and hand throws from cover.
mod recovery;
mod scroll;
mod setup;
use super::*;
use crate::model;

const FLASH: u32 = 69;
const ITEM: u32 = WORK + 68;
const SIDE: u32 = WORK + 70;
const CLIP: u32 = WORK + 80;
const RESUME_CLIP: u32 = WORK + 82;
const RESUME_ACTION: u32 = WORK + 84;
const SHOW: u32 = WORK + 86;
const RESUME_STATE: u32 = WORK + 92;

impl Player<'_, '_> {
    fn face_camera(&mut self, action: &Throw) -> Result<()> {
        self.remember_heading()?;
        if crate::arena::is_player(self.read::<u8>(915)?) {
            if view::state(self.ram, action.controller)? == 1 {
                view::lock(self.ram, self.scene.binding, action.controller, true)?;
            }
            if view::state(self.ram, action.controller)? != 0 {
                let angle = self.throw_heading()?;
                target::start_aim(self.ram, self.actor, angle, action.turns)?;
            }
        }
        Ok(())
    }

    fn held_flags(&mut self, clear: u32, set: u32) -> Result<()> {
        let held = self.read::<u32>(HELD_ITEM)?;
        flags(self.ram, held + world::FLAGS, clear, set)
    }

    fn muzzle_flash(&mut self) -> Result<u32> {
        let position = model::joint_point(self.ram, self.actor + MODEL, 4)?;
        self.ram.write(
            self.world + std::mem::offset_of!(Scene, point) as u32,
            bytes_of(&position),
        )?;
        Ok(FLASH)
    }

    pub(super) fn bamboo(&mut self, action: &Throw, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => {
                self.write(STATE, 16u32)?;
                self.write(CAMERA, 0i32)?;
                self.change(FLAGS, 0, 32)?;
                self.change(MOTION, 0, 1)?;
                self.play(219, self.read::<i16>(BLEND)? as u32)?;
                self.hold_projectile(action, 26, 0)?;
                self.phase(1)?;
                self.write(FRAMES, 0i16)?;
                self.write(AIM_TIME, 0i32)?;
            }
            1 | 2 => {
                if resume == 0 {
                    if phase == 1 && self.read::<i32>(FRAME)? > 20 {
                        self.held_flags(world::CULLED, 0)?;
                        self.face_camera(action)?;
                        self.phase(2)?;
                    }
                    return self.events(self.scene.scripts[41]);
                }
                if self.has(FLAGS, ENDED)? {
                    self.play(220, 0)?;
                    self.change(MOTION, 1, 0)?;
                    self.phase(3)?;
                }
            }
            3..=5 if resume == PLAY => {
                if self.has(FLAGS, ENDED)? {
                    world::retire_held(self.ram, self.actor)?;
                    self.finish(39)?;
                }
            }
            3..=5 => {
                let frame = self.read::<i32>(FRAME)?;
                if phase == 3 && frame >= 2 {
                    let [x, _, z] = self.read::<[f32; 3]>(600)?;
                    let [_, y, _, w] = model::joint_point(self.ram, self.actor + MODEL, 4)?;
                    items::contacts::shoot(
                        self.ram,
                        action.factory.manager,
                        self.actor,
                        action.shot,
                        [x, y, z, w],
                    )?;
                    self.held_flags(0, world::CONSUMED)?;
                    self.phase(4)?;
                }
                if phase <= 4 && frame >= 8 {
                    if resume != FLASH {
                        return self.muzzle_flash();
                    }
                    self.held_flags(0, world::RETIRE)?;
                    self.phase(5)?;
                }
                return self.events(self.scene.scripts[18]);
            }
            6 if self.has(FLAGS, ENDED)? => self.finish(40)?,
            _ => {}
        }
        Ok(0)
    }

    pub(super) fn spread(&mut self, action: &Throw, resume: u32) -> Result<u32> {
        match (self.read::<i16>(PHASE)?, resume) {
            (0, 0) => {
                self.write(CAMERA, 0i32)?;
                self.change(FLAGS, 0, 32)?;
                self.change(MOTION, 0, 1)?;
                self.play(103, self.read::<i16>(BLEND)? as u32)?;
                let code = u32::from(self.read::<u16>(1360)?);
                let group = items::flight::spread::create(
                    self.ram,
                    [action.factory.manager, self.actor, code, action.spread],
                )?;
                self.write(HELD_ITEM, group)?;
                return self.call_out(SOUND, 25);
            }
            (0, SOUND) => self.phase(1)?,
            (1, 0) if self.has(FLAGS, ENDED)? => return self.call_out(SOUND, 54),
            (1, SOUND) => {
                self.play(104, 0)?;
                self.face_camera(action)?;
                self.change(MOTION, 1, 0)?;
                self.phase(2)?;
                let release = match self.throw_model(self.read(ANIMATION)?)? {
                    6 => 12u16,
                    9 => 16,
                    _ => 14,
                };
                self.write(RELEASE, release)?;
            }
            (2, _) if self.read::<i32>(FRAME)? >= i32::from(self.read::<u16>(RELEASE)?) => {
                self.held_flags(0, world::TRIGGERED)?;
                self.phase(3)?;
            }
            (3, 0) => return self.events(self.scene.scripts[18]),
            (3, PLAY) if self.has(FLAGS, ENDED)? => {
                self.change(FLAGS, 0x100, 0)?;
                self.finish(37)?;
            }
            _ => {}
        }
        Ok(0)
    }

    fn start_hand_item(&mut self, action: &Throw, toss: bool) -> Result<()> {
        self.change(FLAGS, 0, 32)?;
        self.play(
            self.read::<i16>(CLIP)? as u32,
            self.read::<i16>(BLEND)? as u32,
        )?;
        let side = if toss {
            0
        } else {
            i32::from(self.read::<i16>(SIDE)?)
        };
        if !toss && self.has(HELD, WHITE)? && side == 0 {
            self.remember_heading()?;
            let angle = self.throw_heading()?;
            target::start_aim(self.ram, self.actor, angle, action.turns)?;
        }
        self.hold_projectile(action, u32::from(self.read::<u16>(ITEM)?), side)?;
        if !toss {
            self.held_flags(0, world::CULLED)?;
        }
        self.phase(1)
    }

    fn finish_hand_item(&mut self, toss: bool) -> Result<()> {
        let side = if toss { 0 } else { self.read::<i16>(SIDE)? };
        if matches!(side, 1 | 2 | 8) {
            if side != 8 {
                self.change(FLAGS, 32, 0)?;
            }
            self.play(
                self.read::<i16>(RESUME_CLIP)? as u32,
                if side == 8 { 0 } else { 16 },
            )?;
            self.action(if side == 8 {
                22
            } else {
                self.read::<i16>(RESUME_ACTION)? as u32
            })?;
            self.phase(self.read(RESUME_STATE)?)
        } else {
            self.finish(self.read(LANDING)?)
        }
    }

    pub(in crate::actors::player) fn hand_item(&mut self, toss: bool, resume: u32) -> Result<u32> {
        let action: Throw = self.ram.read(self.scene.args[2])?;
        let mut phase = self.read::<i16>(PHASE)?;
        let last = if toss { 2 } else { 3 };
        if phase == 0 {
            self.start_hand_item(&action, toss)?;
            return Ok(0);
        }
        if !(1..=last).contains(&phase) {
            return Ok(0);
        }
        if resume == PLAY {
            if self.has(FLAGS, ENDED)? {
                self.finish_hand_item(toss)?;
            }
            return Ok(0);
        }
        let frame = self.read::<i32>(FRAME)?;
        if !toss && phase == 1 && frame >= i32::from(self.read::<i16>(SHOW)?) {
            self.held_flags(world::CULLED, 0)?;
            self.phase(2)?;
            phase = 2;
        }
        if phase < last && frame >= i32::from(self.read::<u16>(RELEASE)?) {
            if resume == 0 {
                return self.call_out(SOUND, 40);
            }
            let item = self.read(HELD_ITEM)?;
            spawn::release(self.ram, item, action.factory.definitions)?;
            self.write(HELD_ITEM, 0u32)?;
            self.phase(phase + 1)?;
        }
        self.events(self.scene.scripts[if toss { 43 } else { 42 }])
    }
}
