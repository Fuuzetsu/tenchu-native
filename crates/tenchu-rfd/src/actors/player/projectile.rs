//! Hold Y to aim. A quick throw can skip the camera change. A hook
//! keeps its view through the release and waits for contact before recovery.
pub(crate) mod bow;
mod ranged;
use super::{standing::SOUND, *};
use crate::{
    items::{self, grapple, spawn, world},
    tools::Tools,
};

const HELD_ITEM: u32 = 804;
const FRAME: u32 = 256;
const AIM_TIME: u32 = WORK + 52;
const CANCEL_BLEND: u32 = WORK + 64;
const BLEND: u32 = WORK + 66;
const RELEASE: u32 = WORK + 88;
const LOW: u32 = 0x20000000;
const MARKER: u32 = 29;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Throw {
    factory: spawn::Factory,
    turns: [u32; 2],
    shots: u32,
    primary: u32,
    controller: u32,
    fire: [[u32; 2]; 2],
    restore: u32,
    stance: u32,
    spread: u32,
    shot: u32,
    bow: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Shot {
    ready: u32,
    release: u32,
    item: u32,
    prepare_sound: u16,
    fire_sound: u16,
}

impl Player<'_, '_> {
    fn aim_timer(&mut self) -> Result<i32> {
        let timer = self.read::<i32>(AIM_TIME)?;
        self.write(AIM_TIME, timer.wrapping_add(1))?;
        Ok(timer)
    }

    fn throw_heading(&self) -> Result<f32> {
        let camera = self.ram.read::<u32>(self.read::<u32>(936)?)?;
        target::bearing(self.ram, camera, camera + 64)
    }

    fn hold_projectile(&mut self, action: &Throw, id: u32, mode: i32) -> Result<()> {
        let code = (items::BASE + id as i32) as i16;
        let item = action.factory.spawn(self.ram, self.actor, code, mode)?;
        self.write(HELD_ITEM, item)
    }

    fn refund(&mut self, action: &Throw, tools: &Tools, id: i16) -> Result<()> {
        if self.actor == action.primary && tools.keep_item(id) {
            return Ok(());
        }
        items::refund(self.ram, self.actor, id)
    }

    fn remember_heading(&mut self) -> Result<()> {
        self.change(FLAGS, 0, 0x100)?;
        self.write(1188, self.read::<f32>(HEADING)?)
    }

    fn release_projectile(&mut self, action: &Throw) -> Result<()> {
        if self.read::<i32>(FRAME)? >= i32::from(self.read::<u16>(RELEASE)?) {
            let item = self.read(HELD_ITEM)?;
            spawn::release(self.ram, item, action.factory.definitions)?;
            self.phase(5)?;
        }
        Ok(())
    }

    fn throw_model(&self, animation: u32) -> Result<u16> {
        let table = self.read::<u32>(1172)?;
        self.ram.read(table + animation * 6 + 4)
    }

    pub(super) fn projectile(
        &mut self,
        resume: u32,
        tools: &Tools,
        tasks: &mut crate::tasks::Tasks,
        pool: &mut crate::pool::Pool,
    ) -> Result<u32> {
        let [_, id, context] = self.scene.args;
        let action: Throw = self.ram.read(context)?;
        if matches!(id, 7 | 18 | 33) {
            return self.weapon_shot(&action, tools, resume, tasks, pool);
        }
        if id == 26 {
            return self.bamboo(&action, resume);
        }
        if id == 23 {
            return self.spread(&action, resume);
        }
        if id == 1 || id == 2 {
            return self.throw_hook(&action, tools, id, resume);
        }
        if self.read::<i16>(PHASE)? == 0 && resume == 0 {
            let row = match id {
                5 => 0,
                6 => 1,
                25 => 6,
                30 => 5,
                _ => return Err(format!("Invalid RFD projectile {id}")),
            };
            self.write(EVENTS, action.shots + row * 16)?;
            self.write(LANDING, 37u8)?;
            self.write(CANCEL_BLEND, 38i16)?;
        }
        let shot: Shot = self.ram.read(self.read(EVENTS)?)?;
        if self.has(STATE, LOW)? {
            self.low_shot(&action, tools, shot, resume)
        } else {
            self.standing_shot(&action, tools, shot, resume)
        }
    }

    fn prepare_throw(&mut self, action: &Throw, hook: bool, clip: u32) -> Result<()> {
        self.write(STATE, 16u32)?;
        if !hook {
            view::reset(self.ram, self.actor, self.scene.binding, action.controller)?;
        }
        self.change(FLAGS, 0, 32)?;
        self.change(MOTION, 0, 1)?;
        if hook {
            view::lock(self.ram, self.scene.binding, action.controller, false)?;
            self.write(CAMERA, 37i32)?;
        }
        self.play(clip, self.read::<i16>(BLEND)? as u32)
    }

    fn start_throw(&mut self, action: &Throw, hook: bool, clip: u32, item: u32) -> Result<()> {
        self.prepare_throw(action, hook, clip)?;
        self.hold_projectile(action, item, 0)
    }

    fn throw_hook(&mut self, action: &Throw, tools: &Tools, id: u32, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        match (phase, resume) {
            (0, 0) => {
                self.start_throw(action, true, 103, id)?;
                return self.call_out(SOUND, 25);
            }
            (0, SOUND) => {
                self.write(AIM_TIME, 0i32)?;
                self.phase(1)?;
                return Ok(0);
            }
            (1, 0) if self.has(FLAGS, ENDED)? => self.phase(2)?,
            (2, 0) if self.aim_timer()? >= 3 => self.phase(3)?,
            (3, 0) if !self.has(HELD, Y)? => return self.call_out(SOUND, 26),
            (3, SOUND) if self.scene.args[0] == 26 => return self.call_out(SOUND, 53),
            (3, SOUND) if self.scene.args[0] == 53 => {
                self.play(104, 0)?;
                self.remember_heading()?;
                if crate::arena::is_player(self.read::<u8>(915)?) {
                    view::lock(self.ram, self.scene.binding, action.controller, true)?;
                    let angle = self.throw_heading()?;
                    target::start_aim(self.ram, self.actor, angle, action.turns)?;
                }
                self.phase(4)?;
                let release = if id == 1 {
                    16
                } else {
                    13 + u16::from(self.throw_model(102)? != 6)
                };
                self.write(RELEASE, release)?;
                return Ok(0);
            }
            (4, _) => {
                self.release_projectile(action)?;
                return Ok(0);
            }
            (5 | 6, 0) => {
                if phase == 5 && self.read::<i32>(FRAME)? >= 22 {
                    self.play(207, 6)?;
                    self.phase(6)?;
                }
                return self.events(self.scene.scripts[18]);
            }
            (5 | 6, PLAY) => {
                let status = grapple::status(self.ram, self.read(HELD_ITEM)?)?;
                if status != 0 {
                    if !self.has(HELD, WHITE)? {
                        self.write(CAMERA, 0i32)?;
                    }
                    self.change(FLAGS, 0x100, 0)?;
                    self.play(204, 2)?;
                    self.phase(if status == 2 { 7 } else { 8 })?;
                }
                return Ok(0);
            }
            (7 | 8, _) => {
                if phase == 7 && self.read::<i32>(FRAME)? >= 20 {
                    if self.combo(58)? || self.combo(59)? {
                        self.change(STATE, 16, 2)?;
                        return Ok(0);
                    }
                    if self.has(HELD, X)? {
                        self.action(if self.has(HELD, LEFT)? { 18 } else { 60 })?;
                        return Ok(0);
                    }
                }
                if self.has(FLAGS, ENDED)? {
                    self.change(MOTION, 1, 0)?;
                    self.finish(31)?;
                }
                return Ok(0);
            }
            (9, _) => {
                self.change(MOTION, 1, 0)?;
                self.finish(32)?;
                return Ok(0);
            }
            _ => {}
        }
        if self.has(RECENT, X | LEFT)? {
            if resume == 0 {
                self.change(MOTION, 1, 0)?;
                self.refund(action, tools, id as i16)?;
                world::retire_held(self.ram, self.actor)?;
                return self.call_out(SOUND, 3007);
            }
            if self.has(HELD, WHITE)? {
                view::lock(self.ram, self.scene.binding, action.controller, true)?;
            }
            self.phase(9)?;
        }
        Ok(if self.read::<i32>(CAMERA)? == 37 {
            MARKER
        } else {
            0
        })
    }
    fn standing_shot(
        &mut self,
        action: &Throw,
        tools: &Tools,
        shot: Shot,
        resume: u32,
    ) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        match (phase, resume) {
            (0, 0) => {
                self.start_throw(action, false, shot.ready, shot.item)?;
                return self.call_out(SOUND, u32::from(shot.prepare_sound));
            }
            (0, SOUND) => {
                self.phase(1)?;
                self.write(FRAMES, 0i16)?;
                self.write(AIM_TIME, 0i32)?;
                return Ok(0);
            }
            (1 | 2, _) => self.ready_shot(phase, 1, 37)?,
            (3, 0) if !self.has(HELD, Y)? || self.read::<i32>(CAMERA)? != 37 => {
                return self.call_out(SOUND, u32::from(shot.fire_sound));
            }
            (3, SOUND) => {
                self.play(shot.release, 0)?;
                self.change(MOTION, 1, 0)?;
                self.phase(4)?;
                if crate::arena::is_player(self.read::<u8>(915)?) {
                    self.remember_heading()?;
                    if self.read::<i32>(CAMERA)? == 37 {
                        view::lock(self.ram, self.scene.binding, action.controller, true)?;
                    }
                    self.aim_at_camera(action)?;
                }
                let release = if shot.release == 220 {
                    2
                } else {
                    match self.throw_model(self.read(ANIMATION)?)? {
                        6 => 12,
                        9 => 15,
                        _ => 14,
                    }
                };
                self.write(RELEASE, release as u16)?;
                return Ok(0);
            }
            (4 | 5, 0) => {
                if phase == 4 {
                    self.release_projectile(action)?;
                }
                return self.events(self.scene.scripts[18]);
            }
            (4 | 5, PLAY) | (6, _) => {
                if self.has(FLAGS, ENDED)? {
                    self.finish(if phase == 6 {
                        self.read::<i16>(CANCEL_BLEND)? as u8
                    } else {
                        self.read(LANDING)?
                    })?;
                }
                return Ok(0);
            }
            _ => {}
        }
        let aiming = self.read::<i32>(CAMERA)? == 37;
        if self.has(RECENT, X | LEFT)? {
            self.change(MOTION, 1, 0)?;
            let item = self.read::<u32>(HELD_ITEM)?;
            let code = self.ram.read::<i16>(item + 132)?;
            self.refund(action, tools, code.wrapping_sub(items::BASE as i16))?;
            world::retire_held(self.ram, self.actor)?;
            self.phase(6)?;
            if aiming && self.has(HELD, WHITE)? {
                view::lock(self.ram, self.scene.binding, action.controller, true)?;
            }
        }
        Ok(if aiming { MARKER } else { 0 })
    }

    fn low_shot(&mut self, action: &Throw, tools: &Tools, shot: Shot, resume: u32) -> Result<u32> {
        let rate = if self.scene.pal != 0 { 50 } else { 60 };
        let phase = self.read::<i16>(PHASE)?;
        match (phase, resume) {
            (0, _) => {
                self.change(STATE, 0, 16)?;
                if !matches!(shot.item, 7 | 18 | 33) {
                    self.change(FLAGS, 0, 32)?;
                }
                self.write(CAMERA, 41i32)?;
                self.write(AIM_TIME, 0i32)?;
                self.phase(1)?;
            }
            (1, _) if self.aim_timer()? < rate / 6 => {}
            (1 | 2, _) => {
                if phase == 1 {
                    self.phase(2)?;
                }
                if !self.has(HELD, Y)? {
                    if self.read::<i32>(CAMERA)? == 41 {
                        view::lock(self.ram, self.scene.binding, action.controller, true)?;
                    }
                    self.write(AIM_TIME, 0i32)?;
                    self.phase(3)?;
                } else if self.has(RECENT, X | LEFT)? {
                    if matches!(shot.item, 7 | 18 | 33) {
                        self.change(MOTION, 1, 0)?;
                    }
                    self.refund(action, tools, shot.item as i16)?;
                    if shot.item == 18 {
                        world::retire_held(self.ram, self.actor)?;
                    }
                    self.write(AIM_TIME, rate / 6)?;
                    self.phase(4)?;
                }
            }
            (3, 0) => {
                if self.aim_timer()? > rate / 6 {
                    if matches!(shot.item, 18 | 33) {
                        return self.allocate_arrow(if shot.item == 18 { 25 } else { 23 }, 1);
                    }
                    return self.call_out(SOUND, u32::from(shot.fire_sound));
                }
                return Ok(0);
            }
            (3, SOUND | bow::ALLOCATE) => {
                if resume == bow::ALLOCATE {
                    self.loose_arrow(true)?;
                    self.change(MODEL + 212, 0, 0x20000000)?;
                } else {
                    self.hold_projectile(action, if shot.item == 7 { 55 } else { shot.item }, 3)?;
                }
                self.remember_heading()?;
                self.write(HEADING, self.throw_heading()?)?;
                self.write(AIM_TIME, 0i32)?;
                self.phase(4)?;
                return Ok(0);
            }
            (4, _) => {
                if self.aim_timer()? >= rate / 3 {
                    self.change(STATE, 16, 0)?;
                    self.change(FLAGS, 0x100, 0)?;
                    actions::resume_low(self.ram, self.actor)?;
                }
                return Ok(0);
            }
            _ => {}
        }
        Ok(if self.read::<i32>(CAMERA)? == 41 {
            MARKER
        } else {
            0
        })
    }
}
