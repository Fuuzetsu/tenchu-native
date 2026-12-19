//! Command playback. Branch and repeat counters live in the shared
//! placement data, while timers and animation phases belong to the guard.
use super::*;
use crate::{
    enemy::noise,
    host::op,
    items::manager,
    model::{channels, motion},
};
use tenchu_assets::ReadAt;

const MOTION: u32 = 240;
const BLOCKED: u32 = 1330;

fn advance(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    next(ram, actor)?;
    flags(ram, actor + FLAGS, STARTED, 0)
}

fn countdown(ram: &mut Memory<'_>, actor: u32) -> Result<bool> {
    let time = ram.read::<i16>(actor + TIME)?;
    ram.write(actor + TIME, bytes_of(&time.wrapping_sub(1)))?;
    Ok(time <= 0)
}

fn wait(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    if countdown(ram, actor)? {
        advance(ram, actor)?;
    }
    Ok(())
}

fn advance_counter(ram: &mut Memory<'_>, actor: u32) -> Result<i16> {
    let n = ram.read::<i16>(actor + COUNTER)?;
    ram.write(actor + COUNTER, bytes_of(&n.wrapping_add(1)))?;
    Ok(n)
}

fn set_expression(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    channels::request(ram, op::BlendChannel, [actor + MODEL, 0, 1, 5f32.to_bits()])?;
    channels::request(ram, op::PlayChannel, [actor + MODEL, 1, 2, 0])?;
    Ok(())
}

fn conditional(ram: &mut Memory<'_>, actor: u32, scene: Scene, id: u16) -> Result<()> {
    let ptr = current(ram, actor)?;
    let cmd = ram.read::<Command>(ptr)?;
    let jump = if id == 20 {
        let bit = 1u32.wrapping_shl(cmd.frames as u32);
        ram.read::<u32>(scene.stage + 0x294)? & bit != 0
    } else {
        ram.write(ptr + 12, bytes_of(&cmd.x.wrapping_add(1)))?;
        cmd.x >= cmd.frames
    };
    if id == 22 {
        if jump {
            next(ram, actor)?;
            ram.write(ptr + 12, bytes_of(&0i16))?;
        } else {
            ram.write(actor + INDEX, bytes_of(&cmd.angle))?;
        }
    } else if jump {
        branch(ram, actor, cmd)?;
        ram.write(ptr + 12, bytes_of(&0i16))?;
    } else {
        next(ram, actor)?;
    }
    flags(ram, actor + FLAGS, STARTED, 0)
}

impl<S: ReadAt> Host<S> {
    fn route_walk(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        run: bool,
        pal: bool,
    ) -> Result<u32> {
        let [x, z] = crate::actors::target::delta(ram, actor + POINT, actor + 32)?;
        if x * x + z * z < 1600. {
            wait(ram, actor)?;
            return Ok(0);
        }
        let height = ram.read::<f32>(actor + 36)? - self.ground_ahead(ram, actor, 120.)?[1];
        let mut buttons = if run { 0x1001 } else { 1 };
        let delta = x.atan2(z) - ram.read::<f32>(actor + HEADING)?;
        buttons |= steer(delta);
        if ram.read::<u32>(actor + 796)? & 0x8000 == 0 {
            ram.write(actor + BLOCKED, bytes_of(&0i16))?;
            return Ok(buttons);
        }
        let blocked = ram.read::<i16>(actor + BLOCKED)?;
        if ram.read::<u32>(actor + ENEMY)? & 1 != 0 {
            let elapsed = blocked.wrapping_add(1);
            ram.write(actor + BLOCKED, bytes_of(&elapsed))?;
            if elapsed <= 15 {
                return Ok(buttons);
            }
            if ram.read::<u32>(actor + COMBAT)? & 0x1000 == 0 && (50.0..=340.).contains(&height) {
                return Ok(buttons | 0x100);
            }
        } else {
            if (50.0..=110.).contains(&height) {
                return Ok(buttons | 0x100);
            }
            ram.write(actor + BLOCKED, bytes_of(&blocked.wrapping_add(1)))?;
            if blocked <= 90 {
                return Ok(buttons);
            }
        }
        ram.write(actor + BLOCKED, bytes_of(&0i16))?;
        flags(ram, actor + COMBAT, 0, 0x80000)?;
        ram.write(actor + 1332, bytes_of(&if pal { 300i16 } else { 360 }))?;
        Ok(buttons)
    }

    fn route_command(&mut self, ram: &mut Memory<'_>, actor: u32, scene: Scene) -> Result<u32> {
        if ram.read::<u32>(actor + FLAGS)? & STARTED == 0 {
            self.start_command(ram, actor, scene.stage + 0x294)?;
        }
        let id = ram.read::<u16>(actor + ID)?;
        let allowed = ram.read::<u32>(actor + COMBAT)? & 0x10000 == 0;
        match id {
            1 | 17 => wait(ram, actor)?,
            3 | 4 | 8 => {
                let goal = ram.read::<f32>(actor + ROUTE_HEADING)?;
                if wrap(ram.read::<f32>(actor + HEADING)? - goal).abs() > 0.05235988 {
                    return Ok(if ram.read::<u32>(actor + FLAGS)? & 1 != 0 {
                        8
                    } else {
                        4
                    });
                }
                ram.write(actor + HEADING, bytes_of(&goal))?;
                wait(ram, actor)?;
            }
            5 | 11 => {
                let settings = self.tools.tweaks.behavior;
                if settings.enabled
                    && settings.quick_turns
                    && scene.mission & 9 == 0
                    && ram.read::<u16>(actor + ALERT)? == 0
                    && ram.read::<u16>(actor + INDEX)? == 0
                    && self
                        .tools
                        .guards
                        .role(ram, actor, settings)?
                        .is_some_and(|role| role.idle == tenchu_core::ai::profiles::Idle::Patrol)
                {
                    let [x, z] = crate::actors::target::delta(ram, actor + POINT, actor + 32)?;
                    let yaw = x.atan2(z);
                    if x * x + z * z >= 1600.
                        && wrap(yaw - ram.read::<f32>(actor + HEADING)?).abs()
                            > std::f32::consts::FRAC_PI_2
                    {
                        ram.write(actor + HEADING, bytes_of(&wrap(yaw)))?;
                    }
                }
                return self.route_walk(ram, actor, id == 11, scene.pal != 0);
            }
            2 | 6 if allowed => {
                phase(ram, actor, 5)?;
                return Ok(if id == 2 { 0x8000000 } else { 0x10000000 });
            }
            12 if allowed => {
                ram.write(actor + 1196, bytes_of(&0x100u32))?;
                next(ram, actor)?;
            }
            13 | 21 if allowed => {
                advance(ram, actor)?;
                return Ok(if id == 13 { 0x102 } else { 0x101 });
            }
            7 => {
                motion::play_action(ram, &self.files.rig, scene.bank, actor, 166, 12)?;
                set_expression(ram, actor)?;
                phase(ram, actor, 70)?;
            }
            14 => {
                motion::play_action(ram, &self.files.rig, scene.bank, actor, 197, 10)?;
                phase(ram, actor, 50)?;
            }
            19 | 20 | 22 => conditional(ram, actor, scene, id)?,
            23 if allowed => {
                motion::play_action(ram, &self.files.rig, scene.bank, actor, 164, 10)?;
                phase(ram, actor, 60)?;
            }
            _ => {}
        }
        Ok(0)
    }

    fn wait_near_target(&mut self, ram: &mut Memory<'_>, actor: u32, scene: Scene) -> Result<()> {
        let mut time = ram.read::<i16>(actor + TIME)?;
        if time == 0 {
            motion::play_action(ram, &self.files.rig, scene.bank, actor, 196, 8)?;
            flags(ram, actor + MOTION, 0, 1)?;
            time = -1;
            phase(ram, actor, 52)?;
        } else if time < 0 {
            time = -1;
            if advance_counter(ram, actor)? > 1200 {
                time = self.rng.below(120) as i16;
                ram.write(actor + COUNTER, bytes_of(&0i16))?;
            }
        }
        if ram.read::<f32>(actor + 1264)? <= 300. {
            time = time.wrapping_sub(1);
        }
        ram.write(actor + TIME, bytes_of(&time))
    }

    fn route_animation(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        scene: Scene,
        state: u16,
    ) -> Result<u32> {
        let ended = ram.read::<u32>(actor + 796)? & 8 != 0;
        match state {
            5 if !ended => {}
            5 | 6 => {
                phase(ram, actor, 6)?;
                if countdown(ram, actor)? {
                    advance(ram, actor)?;
                    phase(ram, actor, 1)?;
                }
            }
            10 | 20 => {
                let time = ram.read::<i32>(actor + TIMER)?;
                ram.write(actor + TIMER, bytes_of(&time.wrapping_sub(1)))?;
                if state == 10 {
                    if time > 0 {
                        if ram.read::<u32>(actor + 796)? & 0x8000 != 0 {
                            ram.write(actor + TIMER, bytes_of(&time))?;
                        }
                        return ram.read(actor + 1292);
                    }
                    phase(ram, actor, 1)?;
                } else if time <= 0 {
                    ram.write(actor + TIMER, bytes_of(&(self.rng.below(20) + 45)))?;
                    channels::request(ram, op::PlayChannel, [actor + MODEL, 1, 2, 1])?;
                    phase(ram, actor, 10)?;
                }
            }
            50 if ended => {
                motion::play_action(ram, &self.files.rig, scene.bank, actor, 198, 0)?;
                set_expression(ram, actor)?;
                phase(ram, actor, 51)?;
            }
            51 => self.wait_near_target(ram, actor, scene)?,
            52 => {
                if ram.read::<i32>(actor + 256)? == 30 {
                    ram.write(scene.sound, bytes_of(&3888u32))?;
                }
                if ended {
                    flags(ram, actor + MOTION, 1, 0)?;
                    motion::play_action(ram, &self.files.rig, scene.bank, actor, 198, 0)?;
                    phase(ram, actor, 51)?;
                }
            }
            60..=62 if ended => {
                if state == 61 {
                    if advance_counter(ram, actor)? < 2 {
                        phase(ram, actor, 60)?;
                        return Ok(0);
                    }
                    ram.write(actor + COUNTER, bytes_of(&0i16))?;
                }
                let (clip, next) = if state == 60 { (205, 61) } else { (206, 63) };
                motion::play_action(ram, &self.files.rig, scene.bank, actor, clip, 0)?;
                flags(ram, actor + MOTION, 0, 1)?;
                phase(ram, actor, next)?;
            }
            63 if ended => {
                if advance_counter(ram, actor)? < 5 {
                    phase(ram, actor, 62)?;
                } else {
                    motion::play_action(ram, &self.files.rig, scene.bank, actor, 207, 0)?;
                    phase(ram, actor, 5)?;
                }
            }
            70 if countdown(ram, actor)? => phase(ram, actor, 5)?,
            _ => {}
        }
        Ok(0)
    }

    fn route_response(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        scene: Scene,
        mut input: u32,
    ) -> Result<u32> {
        let command = ram.read::<u16>(actor + ID)?;
        let interrupt = !matches!(command, 7 | 14);
        let combat = ram.read::<u32>(actor + COMBAT)?;
        if interrupt {
            let reason = if self.acquired(ram, actor)? {
                32
            } else if manager::effect_active(ram, scene.items)?
                && !(5100..=5300).contains(&ram.read::<i16>(actor + 132)?)
                && !matches!(ram.read::<u16>(actor + 376)?, 41 | 55..=57)
            {
                16
            } else {
                0
            };
            if reason != 0 {
                flags(ram, actor + COMBAT, 0, reason)?;
                phase(ram, actor, 0)?;
                return Ok(input);
            }
            if self.enemy_light(ram, actor, scene.map, scene.volumes)? {
                return Ok(input);
            }
            if combat & VISIBLE != 0 {
                crate::actors::target::turn_toward(ram, actor, scene.pal != 0)?;
                ram.write(actor + 1260, bytes_of(&800f32))?;
                ram.write(actor + ALERT, bytes_of(&4u16))?;
                flags(ram, actor + COMBAT, 0, SEARCH_POINT)?;
                phase(ram, actor, 0)?;
                ram.write(actor + TIMER, bytes_of(&0i32))?;
                return Ok(input);
            }
        }
        if combat & 0x1000000 != 0 {
            if interrupt {
                crate::actors::target::turn_toward(ram, actor, scene.pal != 0)?;
                ram.write(actor + 1260, bytes_of(&500f32))?;
                input = 64;
            } else {
                flags(ram, actor + COMBAT, 0, 0x8000)?;
                next(ram, actor)?;
            }
            ram.write(actor + ALERT, bytes_of(&2u16))?;
            ram.write(actor + TIMER, bytes_of(&0i32))?;
            phase(ram, actor, if command == 14 { 200 } else { 0 })?;
            noise::record(ram, scene.stage, scene.pal != 0, actor + 32, 2250000.)?;
            return Ok(input);
        }
        if combat & 0x2000000 != 0 {
            // The second duration overwrites the first after choosing a side.
            self.rng.below(45);
            let side = if self.rng.next() & 1 != 0 { 5u32 } else { 9 };
            ram.write(actor + 1292, bytes_of(&side))?;
            ram.write(actor + TIMER, bytes_of(&(self.rng.below(45) + 23)))?;
            phase(ram, actor, 10)?;
        }
        if ram.read::<u16>(scene.stage + 0x29a)? == 8 && ram.read::<f32>(actor + 1264)? < 2000. {
            input = 64;
            if combat & VISIBLE != 0 {
                ram.write(actor + ALERT, bytes_of(&8u16))?;
                flags(ram, actor + COMBAT, SEARCH_POINT, 0)?;
            } else {
                ram.write(actor + ALERT, bytes_of(&2u16))?;
            }
            ram.write(actor + TIMER, bytes_of(&0i32))?;
            phase(ram, actor, 0)?;
        }
        if interrupt {
            self.patrol_notice(ram, actor, scene.frame, scene.trace)?;
        }
        Ok(input)
    }

    pub(in crate::enemy) fn play_script(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        context: u32,
    ) -> Result<u32> {
        let scene = ram.read::<Scene>(context)?;
        let state = ram.read::<u16>(actor + PHASE)?;
        let input = if let Some(input) = self.idle_profile(ram, actor, scene, true)? {
            input
        } else if state <= 1 {
            if state == 0 {
                flags(ram, actor + FLAGS, STARTED, 0)?;
                ram.write(actor + PHASE, bytes_of(&[1u16, 0]))?;
            }
            self.route_command(ram, actor, scene)?
        } else {
            self.route_animation(ram, actor, scene, state)?
        };
        self.route_response(ram, actor, scene, input)
    }
}
