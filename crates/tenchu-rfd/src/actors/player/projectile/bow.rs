//! The equipped bow is drawn before aiming. Fire arrows and darts
//! appear at release and use separate frame tracks for the follow-through.
use super::*;
use crate::{
    math, model,
    pool::Pool,
    tasks::{Spec, Tasks},
    terrain::normalize,
};
use glam::Vec3;

const SHOT: u32 = WORK + 76;
const RENDER: u32 = MODEL + 212;
const ARROW_FLAGS: u32 = 588;
const ARROW_TARGET: u32 = 620;
pub(in crate::actors::player) const ALLOCATE: u32 = 66;
pub(in crate::actors::player) const EQUIP: u32 = 67;
pub(in crate::actors::player) const UNREGISTER: u32 = 68;

pub(crate) fn restore(ram: &mut Memory<'_>, task: u32, ending: bool, profile: u32) -> Result<u32> {
    if ending {
        Tasks::destroy(ram, task)?;
        return Ok(0);
    }
    let actor = ram.read::<u32>(task + 32)?;
    let action = if profile == 0 {
        84
    } else {
        ram.read::<u32>(task + 36)?
    };
    if ram.read::<u32>(actor + 808)? == action {
        return Ok(0);
    }
    if profile != 0 {
        let model = if ram.read::<u32>(actor + 1172)? != profile {
            17
        } else {
            ram.read::<u16>(ram.read::<u32>(actor + 816)? + 4)?
        };
        return Ok(u32::from(model) + 1);
    }
    let model = match ram.read::<i32>(actor + 1856)? {
        10032 => 17,
        10035 => 4,
        10036 => 5,
        10037 => 20,
        10038 => 6,
        10039 => 7,
        10040 => 3,
        10047 => 21,
        _ => ram.read::<u16>(ram.read::<u32>(actor + 816)? + 4)?,
    };
    Ok(u32::from(model) + 1)
}

pub(crate) fn restored(ram: &mut Memory<'_>, task: u32, actor: u32, visible: bool) -> Result<()> {
    if visible {
        strikes::visibility(ram, actor + MODEL, true, false)?;
    }
    flags(ram, actor + RENDER, 0, 0x40000000)?;
    Tasks::destroy(ram, task)
}

pub(crate) fn cancel(ram: &mut Memory<'_>, arrow: u32) -> Result<bool> {
    let state = ram.read::<u32>(arrow + ARROW_FLAGS)?;
    let registered = state & 1 != 0;
    if registered {
        ram.write(arrow + ARROW_FLAGS, bytes_of(&(state & !1)))?;
    }
    ram.write(arrow + ARROW_FLAGS + 4, &[0; 4])?;
    Ok(registered)
}

impl Player<'_, '_> {
    pub(super) fn weapon_shot(
        &mut self,
        action: &Throw,
        tools: &Tools,
        resume: u32,
        tasks: &mut Tasks,
        pool: &mut Pool,
    ) -> Result<u32> {
        let item = self.scene.args[1];
        let low = match action.stance {
            0 => {
                let low = self.has(STATE, LOW)?;
                if resume == 0 {
                    let handlers = action.fire[usize::from(item == 18)];
                    self.write(780, handlers[usize::from(low)])?;
                }
                low
            }
            stance => stance == 2,
        };
        if low {
            let shot = Shot {
                item,
                fire_sound: 12,
                ..Shot::zeroed()
            };
            return self.low_shot(action, tools, shot, resume);
        }
        if item != 33 {
            return self.draw_shot(action, tools, item == 18, resume);
        }
        if resume == 0 && self.read::<i16>(PHASE)? == 0 {
            self.change(STATE, 0, 16)?;
            view::reset(self.ram, self.actor, self.scene.binding, action.controller)?;
            self.change(FLAGS, 0, 32)?;
            self.change(MOTION, 0, 1)?;
            let task = tasks.schedule(
                self.ram,
                pool,
                Spec {
                    callback: action.restore,
                    priority: 0x238d,
                    alternate: 0,
                    group: 2,
                    size: 36,
                    label: *b"WepC",
                },
            )?;
            self.ram.write(task + 32, bytes_of(&self.actor))?;
            return Ok(EQUIP);
        }
        self.bow(action, tools, resume)
    }

    fn straight_target(&self, from: [f32; 4], range: f32) -> Result<[f32; 4]> {
        let yaw = self.read::<f32>(HEADING)?;
        Ok([
            -yaw.sin() * range + from[0],
            from[1],
            -yaw.cos() * range + from[2],
            from[3],
        ])
    }

    fn sight_target(&self, origin: Option<[f32; 4]>, range: f32) -> Result<[f32; 4]> {
        let (eye, target) = items::aim::camera(self.ram, self.actor)?;
        let direction = normalize(Vec3::from_slice(&target) - Vec3::from_slice(&eye));
        let p = origin.unwrap_or(eye);
        Ok((direction * range + Vec3::from_slice(&p))
            .extend(p[3])
            .to_array())
    }

    fn arrow_target(&mut self, low: bool) -> Result<[f32; 4]> {
        let origin = model::joint_point(self.ram, self.actor + MODEL, if low { 1 } else { 9 })?;
        let mode = self.read::<i32>(CAMERA)?;
        if low {
            return if mode == 41 {
                self.sight_target(Some(origin), 2000.)
            } else {
                self.straight_target(origin, 2000.)
            };
        }
        if mode == 39 {
            return self.sight_target(Some(origin), 1000.);
        }
        let target = self.read::<u32>(1268)?;
        if !crate::arena::is_player(self.read::<u8>(915)?) && target != 0 {
            return model::joint_point(self.ram, target + MODEL, 20);
        }
        let basis = math::multiply(
            math::rotation_x(0.06981317),
            math::rotation_y(self.read(HEADING)?),
        );
        self.ram.write(self.scene.projection, bytes_of(&basis))?;
        let [x, y, z, _] = math::transform(&basis, [0., 0., -1000., 0.]);
        Ok([x + origin[0], y + origin[1], z + origin[2], origin[3]])
    }

    pub(super) fn loose_arrow(&mut self, low: bool) -> Result<()> {
        let arrow = self.read::<u32>(SHOT)?;
        flags(self.ram, arrow + ARROW_FLAGS, 0, 2)?;
        let target = self.arrow_target(low)?;
        self.ram.write(arrow + ARROW_TARGET, bytes_of(&target))
    }

    fn bow_motion(&mut self, action: &Throw, clip: u32, blend: u32) -> Result<()> {
        // Only bank 33 contains the bow draw and release. Several of the
        // extra fighters point both slots at a placeholder instead.
        if self.kind::<u8>(0)? > 2 && motion::clip(self.ram, self.actor, false, clip)?[1] != 33 {
            self.write(820, action.bow)?;
            self.shared(clip, blend)
        } else {
            self.play(clip, blend)
        }
    }

    fn bow(&mut self, action: &Throw, tools: &Tools, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        match (phase, resume) {
            (0, EQUIP) => {
                self.bow_motion(action, 132, self.read::<i16>(BLEND)? as u32)?;
                self.phase(1)?;
                return Ok(0);
            }
            (1, 0) => return self.allocate_arrow(23, 7),
            (1, ALLOCATE) => {
                self.write(AIM_TIME, 0i32)?;
                self.phase(2)?;
                self.write(FRAMES, 0i16)?;
                return Ok(0);
            }
            (2 | 3, _) => self.ready_shot(phase, 2, 40)?,
            (4, 0) if !self.has(HELD, Y)? || self.read::<i32>(CAMERA)? != 40 => {
                return self.call_out(SOUND, 3003);
            }
            (4, SOUND) => {
                self.bow_motion(action, 133, 0)?;
                if self.read::<i32>(CAMERA)? == 40 {
                    view::lock(self.ram, self.scene.binding, action.controller, true)?;
                }
                self.remember_heading()?;
                self.aim_at_camera(action)?;
                self.phase(5)?;
                return Ok(0);
            }
            (5, 0) if self.read::<i32>(FRAME)? >= 30 => {
                let arrow = self.read::<u32>(SHOT)?;
                if arrow != 0 {
                    let target = if self.read::<i32>(CAMERA)? == 40 {
                        self.sight_target(None, 2000.)?
                    } else {
                        self.straight_target(self.read(32)?, 2000.)?
                    };
                    self.ram.write(arrow + ARROW_TARGET, bytes_of(&target))?;
                    flags(self.ram, arrow + ARROW_FLAGS, 0, 2)?;
                }
                self.change(RENDER, 0, 0x20000000)?;
                self.phase(6)?;
            }
            (5 | 6, 0) => {
                if self.has(FLAGS, ENDED)? {
                    self.finish(34)?;
                }
                return Ok(0);
            }
            _ => {}
        }
        if self.has(RECENT, X | LEFT)? {
            if resume != UNREGISTER {
                self.change(MOTION, 1, 0)?;
                let arrow = self.read::<u32>(SHOT)?;
                if cancel(self.ram, arrow)? {
                    return self.call_out(UNREGISTER, arrow);
                }
            }
            self.refund(action, tools, 33)?;
            self.finish(34)?;
            if self.read::<i32>(CAMERA)? == 40 && self.has(HELD, WHITE)? {
                view::lock(self.ram, self.scene.binding, action.controller, true)?;
            }
        } else if self.read::<i32>(CAMERA)? == 40 {
            return Ok(MARKER);
        }
        Ok(0)
    }

    pub(in crate::actors::player) fn allocate_arrow(
        &mut self,
        preset: u32,
        joint: u32,
    ) -> Result<u32> {
        self.call_out(ALLOCATE, (preset << 16) | joint)
    }

    pub(super) fn ready_shot(&mut self, phase: i16, first: i16, mode: i32) -> Result<()> {
        if phase == first {
            if self.aim_timer()? > if self.scene.pal != 0 { 4 } else { 5 } {
                self.write(CAMERA, mode)?;
                return self.phase(first + 1);
            }
            if !self.has(HELD, Y)? {
                self.phase(first + 1)?;
            }
        }
        if self.has(FLAGS, ENDED)? {
            self.phase(first + 2)?;
        }
        Ok(())
    }

    pub(super) fn aim_at_camera(&mut self, action: &Throw) -> Result<()> {
        if crate::arena::is_player(self.read::<u8>(915)?)
            && view::state(self.ram, action.controller)? == 2
        {
            let angle = self.throw_heading()?;
            target::start_aim(self.ram, self.actor, angle, action.turns)?;
        }
        Ok(())
    }
    fn draw_shot(&mut self, action: &Throw, tools: &Tools, fire: bool, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        let mode = if fire { 39 } else { 38 };
        match (phase, resume) {
            (0, _) => {
                self.prepare_throw(action, false, if fire { 202 } else { 200 })?;
                if !fire {
                    self.hold_projectile(action, 7, 0)?;
                }
                self.write(FRAMES, 0i16)?;
                self.phase(1)?;
                self.write(AIM_TIME, 0i32)?;
                return Ok(0);
            }
            (1 | 2, _) => self.ready_shot(phase, 1, mode)?,
            (3, _) if !self.has(HELD, Y)? || self.read::<i32>(CAMERA)? != mode => {
                if !fire {
                    if resume == 0 {
                        return self.call_out(SOUND, 12);
                    }
                    let dart = action.factory.spawn(self.ram, self.actor, 10055, 0)?;
                    self.write(SHOT, dart)?;
                }
                self.play(if fire { 203 } else { 201 }, 0)?;
                self.change(MOTION, 1, 0)?;
                self.phase(4)?;
                self.remember_heading()?;
                if crate::arena::is_player(self.read::<u8>(915)?) {
                    if self.read::<i32>(CAMERA)? == mode {
                        view::lock(self.ram, self.scene.binding, action.controller, true)?;
                    }
                    self.aim_at_camera(action)?;
                } else if fire {
                    let target = self.read::<u32>(1268)?;
                    if target != 0 {
                        let goal = target::bearing(self.ram, self.actor + 600, target + 32)?;
                        target::start_aim(self.ram, self.actor, goal, action.turns)?;
                    }
                }
                let model = self.throw_model(self.read(ANIMATION)?)?;
                let frame = match (fire, model) {
                    (true, 6) => 0u16,
                    (true, _) => 10,
                    (false, 6) => 25,
                    (false, _) => 12,
                };
                self.write(RELEASE, frame)?;
                return Ok(0);
            }
            (4 | 5, PLAY) => {
                if self.has(FLAGS, ENDED)? {
                    if !fire {
                        world::retire_held(self.ram, self.actor)?;
                    }
                    self.finish(if fire { 33 } else { 35 })?;
                }
                return Ok(0);
            }
            (4 | 5, _) => {
                if phase == 4 && self.read::<i32>(FRAME)? >= i32::from(self.read::<u16>(RELEASE)?) {
                    if fire {
                        if resume == 0 {
                            return self.allocate_arrow(25, 9);
                        }
                        self.loose_arrow(false)?;
                        view::lock(self.ram, self.scene.binding, action.controller, true)?;
                        self.change(RENDER, 0, 0x20000000)?;
                    } else {
                        let dart = self.read(SHOT)?;
                        spawn::release(self.ram, dart, action.factory.definitions)?;
                        let held = self.read::<u32>(HELD_ITEM)?;
                        flags(self.ram, held + world::FLAGS, 0, world::CONSUMED)?;
                    }
                    self.phase(5)?;
                }
                return self.events(self.scene.scripts[if fire { 40 } else { 39 }]);
            }
            (6, _) if fire => {
                if self.has(FLAGS, ENDED)? {
                    self.finish(34)?;
                }
                return Ok(0);
            }
            (6 | 7, _) if !fire && (phase == 7 || self.has(FLAGS, ENDED)?) => {
                self.phase(7)?;
                self.finish(36)?;
                return Ok(0);
            }
            _ => {}
        }
        let aiming = self.read::<i32>(CAMERA)? == mode;
        if self.has(RECENT, X | LEFT)? {
            self.change(MOTION, 1, 0)?;
            self.refund(action, tools, if fire { 18 } else { 7 })?;
            world::retire_held(self.ram, self.actor)?;
            self.phase(if fire { 6 } else { 7 })?;
            if aiming && self.has(HELD, WHITE)? {
                view::lock(self.ram, self.scene.binding, action.controller, true)?;
            }
        }
        Ok(if aiming { MARKER } else { 0 })
    }
}
