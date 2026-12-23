//! Normal jumps and the rebound share the landing transition. The rebound
//! checks for new input before playing landing events, regular jumps after.
use super::{steer::*, *};
use std::f32::consts::PI;

const ANIM: u32 = 1744 + 32;
const HEIGHT: u32 = ANIM + 4;
const BLEND: u32 = 1744 + 56;
const TURN: u32 = 1744 + 64;
const WALL_EVENTS: u32 = 2;
const SOUND: u32 = 13;
const STEALTH: u32 = 14;

impl Air<'_, '_> {
    fn setup_jump(&mut self, scene: &Scene, a: u32, kind: u32, resume: u32) -> Result<u32> {
        let enemy = matches!(kind, op::EnemyStand..=op::EnemyFlip);
        let jump = match kind {
            op::PlayerStand | op::EnemyStand => 0,
            op::PlayerRun | op::EnemyRun => 1,
            op::PlayerDouble | op::EnemyDouble => 2,
            op::PlayerBack | op::EnemyBack => 3,
            op::PlayerFlip | op::EnemyFlip => 4,
            _ => unreachable!(),
        };
        let phase = self.ram.read::<i16>(a + PHASE)?;
        let mut index = jump as usize;
        if phase == 0 {
            let ram = &mut *self.ram;
            let heading = ram.read::<f32>(a + HEADING)?;
            let mut launch = heading;
            let (clip, blend, landing, events) = match jump {
                0 | 1 => {
                    if enemy {
                        if jump == 0 && ram.read::<u32>(a + 824)? & 1 != 0 {
                            index = 1;
                        }
                        if index != 0 {
                            ram.write(a + MODE, &[0; 4])?;
                        }
                    } else {
                        ram.write(a + MODE, bytes_of(&if jump == 0 { NO_DRIFT } else { 0 }))?;
                        if ram.read::<i16>(a + 844)? != 0 {
                            launch = ram.read(a + 836)?;
                        }
                    }
                    let clip = 68 + jump;
                    let ayame = motion::clip(ram, a, false, clip)?[2] == 6;
                    (
                        clip,
                        4u32,
                        if enemy { 0 } else { jump as u8 },
                        if ayame { 8 } else { 7 },
                    )
                }
                2 => {
                    // Player double jumps inherit the running or standing steering mode.
                    if enemy {
                        ram.write(a + MODE, &[0; 4])?;
                    }
                    (79, if enemy { 4 } else { 0 }, 5, if enemy { 10 } else { 9 })
                }
                3 => {
                    ram.write(a + MODE, &[0; 4])?;
                    launch = math::wrap(heading + PI);
                    (71, 4, 4, 11)
                }
                4 => {
                    ram.write(a + MODE, &[0; 8])?;
                    flags(ram, a + FLAGS, 0, 0x80)?;
                    (81, 0, 6, 12)
                }
                _ => unreachable!(),
            };
            ram.write(a + ANIM, bytes_of(&clip))?;
            ram.write(a + BLEND, bytes_of(&blend))?;
            ram.write(a + LAUNCH, bytes_of(&launch))?;
            if kind == op::PlayerDouble && resume == 0 {
                return Ok(SOUND);
            }
            ram.write(a + EVENTS, bytes_of(&scene.scripts[events]))?;
            ram.write(a + 913, &[landing])?;
        }
        if !enemy && matches!(jump, 0 | 1 | 4) && phase <= 2 && dual(self.ram, a, scene.skills)? {
            target::idle(self.ram, a, scene.idle)?;
            flags(self.ram, a + STATE, 0x200, 0)?;
            if jump == 4 {
                flags(self.ram, a + FLAGS, 0x400000, 0)?;
            }
            return Ok(0);
        }
        if phase == 0 {
            let profile = self.scripts.jumps[usize::from(enemy && jump != 4)][index];
            self.takeoff(scene, a, profile, false)?;
            if kind == op::PlayerDouble {
                let at = self.ram.read(a + 600)?;
                self.stage
                    .correct_ceiling(self.ram, a, at, false, scene.bounds)?;
            }
            if kind == op::PlayerBack {
                let height = height(self.ram, a)?;
                self.stage
                    .fall_ceiling(self.ram, a, -height * 0.5 + 30., scene.index)?;
            }
        } else {
            if resume == 0
                && jump == 4
                && phase <= 4
                && (enemy || phase >= 3)
                && self.ram.read::<u32>(a + TURN)? == 0
                && self.ram.read::<i32>(a + MODEL + 96)? > 38
            {
                let view = math::wrap(self.ram.read::<f32>(a + HEADING)? + PI);
                self.ram.write(a + 1188, bytes_of(&view))?;
                flags(self.ram, a + FLAGS, 0, 0x100)?;
                self.ram.write(a + TURN, bytes_of(&1u32))?;
            }
            let rc = self.jump_step(scene, a, phase, resume, false)?;
            if rc != 0 {
                return Ok(rc);
            }
            if kind == op::PlayerBack {
                back_view(self.ram, a)?;
            }
        }
        Ok(0)
    }

    fn takeoff(&mut self, scene: &Scene, a: u32, profile: [f32; 4], bounce: bool) -> Result<()> {
        let [mut lift, gravity, mut speed, drag] = profile;
        if bounce {
            flags(self.ram, a + FLAGS, 0x540100, 0x80)?;
            target::idle(self.ram, a, scene.idle)?;
            let yaw = self.ram.read::<f32>(a + WALL)?;
            self.ram.write(a + HEADING, bytes_of(&yaw))?;
            self.ram
                .write(a + LAUNCH, bytes_of(&math::wrap(yaw + PI)))?;
            self.ram.write(a + MODE, &[0; 4])?;
            self.play(scene, a, 56, 8)?;
            speed -= 4.5;
        } else {
            actions::behavior(self.ram, a, 1)?;
            self.ram.write(a + STATE, bytes_of(&0x200u32))?;
            let pos = self.ram.read::<[f32; 4]>(a + 600)?;
            self.ram.write(a + POSITION, bytes_of(&pos))?;
            self.ram.write(a + HEIGHT, bytes_of(&pos[1]))?;
            if self.ram.read::<u32>(a + FLAGS)? & 64 != 0 {
                fall::offset(self.ram, a, a + POSITION)?;
            }
            target::idle(self.ram, a, scene.idle)?;
            let clip = self.ram.read(a + ANIM)?;
            flags(
                self.ram,
                a + FLAGS,
                0x5600d0,
                if clip == 81 { 0xa0 } else { 0x20 },
            )?;
            self.play(scene, a, clip, self.ram.read(a + BLEND)?)?;
            if self.ram.read::<u32>(a + MODE)? & NO_DRIFT != 0 {
                speed = 0.;
            }
            if speed >= 3.6 {
                speed -= 3.6;
            }
        }
        flags(self.ram, a + MOTION, 0, 1)?;
        if equipment(self.ram, a)? == 5 {
            lift *= 0.8;
        }
        self.ram
            .write(a + 880, bytes_of(&[gravity, speed, lift, drag]))?;
        if bounce {
            let distance = height(self.ram, a)? * 0.5 - 30.;
            self.stage.actor_floor(
                self.ram,
                self.terrain,
                op::ClearFloor,
                [a, distance.to_bits(), scene.index, 0],
            )?;
        }
        let phase = if bounce || self.ram.read::<u32>(a + 808)? == 30 {
            1i16
        } else {
            2
        };
        self.ram.write(a + PHASE, bytes_of(&phase))
    }

    fn next(&mut self, scene: &Scene, a: u32) -> Result<()> {
        let next = self.ram.read::<u32>(a + ANIM)?.wrapping_add(1);
        self.ram.write(a + ANIM, bytes_of(&next))?;
        self.play(scene, a, next, 0)
    }

    fn touchdown(&mut self, scene: &Scene, a: u32, bounce: bool) -> Result<()> {
        target::idle(self.ram, a, scene.idle)?;
        flags(
            self.ram,
            a + FLAGS,
            if bounce { 0x60100 } else { 0x60110 },
            0,
        )?;
        flags(self.ram, a + STATE, 0x200, 0)?;
        flags(self.ram, a + MOTION, 1, 0)?;
        flags(self.ram, a + 1228, 0, 8)?;
        if bounce {
            self.play(scene, a, 70, 0)?;
        } else {
            if self.ram.read::<u32>(a + FLAGS)? & 0x400000 != 0 {
                let yaw = math::wrap(self.ram.read::<f32>(a + HEADING)? + PI);
                self.ram.write(a + HEADING, bytes_of(&yaw))?;
                flags(self.ram, a + FLAGS, 0x400000, 0)?;
            }
            self.next(scene, a)?;
        }
        let y = self.ram.read::<f32>(a + 684)?;
        self.ram.write(a + POSITION + 4, bytes_of(&y))?;
        let long =
            self.ram.read::<f32>(a + HEIGHT)? - y < -180. || self.ram.read::<u32>(a + 808)? == 35;
        self.ram
            .write(a + EVENTS, bytes_of(&scene.scripts[1 + usize::from(long)]))?;
        if !bounce {
            self.ram.write(a + 768, &[0; 4])?;
        }
        self.ram
            .write(a + PHASE, bytes_of(&if bounce { 3i16 } else { 5 }))
    }

    fn midair(&mut self, scene: &Scene, a: u32, bounce: bool) -> Result<u32> {
        let state = self.ram.read::<u32>(a + FLAGS)?;
        if state & LANDED != 0 {
            self.touchdown(scene, a, bounce)?;
            return Ok(0);
        }
        let player = crate::arena::is_player(self.ram.read::<u8>(a + 915)?);
        let frame = self.ram.read::<i32>(a + MODEL + 96)?;
        let can_kick = if bounce {
            state & DOWN != 0
        } else {
            player && frame >= 8
        };
        if can_kick
            && (crate::actors::kick::prepare(
                self.ram,
                self.bodies,
                [a, scene.skills, scene.stage, scene.idle],
            )? != 0
                || !bounce && rebound(self.ram, scene, a)?)
        {
            return Ok(0);
        }
        if state & DOWN != 0 && self.ram.read::<u32>(a + 824)? & 0x400 != 0 {
            if player {
                return Ok(STEALTH);
            }
            actions::set(self.ram, a, 54)?;
        } else if !bounce && frame >= 11 && self.ram.read::<u32>(a + 828)? & 0x100 != 0 {
            match self.ram.read::<u32>(a + 808)? {
                30 => {
                    flags(self.ram, a + MODE, 0, NO_DRIFT)?;
                    actions::set(self.ram, a, 35)?;
                }
                31 => actions::set(self.ram, a, 35)?,
                _ => {}
            }
        }
        Ok(0)
    }

    fn jump_step(
        &mut self,
        scene: &Scene,
        a: u32,
        phase: i16,
        resume: u32,
        bounce: bool,
    ) -> Result<u32> {
        let state = self.ram.read::<u32>(a + FLAGS)?;
        match (bounce, phase) {
            (true, 0) => self.takeoff(scene, a, self.scripts.jumps[0][5], true)?,
            (_, 1) if state & ENDED != 0 => {
                if bounce {
                    self.play(scene, a, 83, 0)?;
                    self.ram.write(a + 784, bytes_of(&scene.rebound))?;
                } else {
                    self.next(scene, a)?;
                }
                self.ram.write(a + PHASE, bytes_of(&2i16))?;
            }
            (false, 2..=4) | (true, 2) => {
                if resume == 0 {
                    if bounce {
                        return Ok(WALL_EVENTS);
                    }
                    if phase == 2 {
                        self.ram.write(a + 768, bytes_of(&14u32))?;
                        flags(self.ram, a + FLAGS, 0, 0x100000)?;
                        self.ram.write(a + 784, bytes_of(&scene.jump))?;
                        self.ram.write(a + PHASE, bytes_of(&3i16))?;
                    }
                    if phase <= 3
                        && self.ram.read::<f32>(a + POSITION + 4)?
                            - self.ram.read::<f32>(a + HEIGHT)?
                            < -100.
                    {
                        flags(self.ram, a + FLAGS, 0x100000, 0)?;
                        self.ram.write(a + PHASE, bytes_of(&4i16))?;
                    }
                    return Ok(PLAY_EVENTS);
                }
                return self.midair(scene, a, bounce);
            }
            (false, 5) | (true, 3) => {
                if resume == 0 {
                    if bounce && self.landing_input(scene, a)? {
                        return Ok(0);
                    }
                    return Ok(PLAY_EVENTS);
                }
                if !bounce && self.landing_input(scene, a)? {
                    return Ok(0);
                }
                if state & ENDED != 0 {
                    if !bounce {
                        flags(self.ram, a + MOTION, 0, 0x200)?;
                    }
                    self.finish(scene, a, self.ram.read(a + 913)?)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }

    pub(super) fn jump(
        &mut self,
        scene: &Scene,
        a: u32,
        kind: u32,
        resume: u32,
        success: bool,
    ) -> Result<u32> {
        if resume == STEALTH {
            if !success {
                actions::set(self.ram, a, 54)?;
            }
            if kind == op::PlayerBack {
                back_view(self.ram, a)?;
            }
            return Ok(0);
        }
        if kind == op::Rebound {
            let phase = self.ram.read(a + PHASE)?;
            self.jump_step(scene, a, phase, resume, true)
        } else {
            self.setup_jump(scene, a, kind, resume)
        }
    }
}

fn back_view(ram: &mut Memory<'_>, a: u32) -> Result<()> {
    ram.write(a + 768, bytes_of(&12u32))?;
    flags(ram, a + FLAGS, 0x100000, 0)
}

fn height(ram: &Memory<'_>, a: u32) -> Result<f32> {
    ram.read(ram.read::<u32>(a + 816)? + 40)
}
