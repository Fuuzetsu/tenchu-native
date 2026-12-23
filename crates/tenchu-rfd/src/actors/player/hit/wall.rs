//! Hitting the ground before the wall enters a forward tumble. A wall
//! collision waits for the root of the impact clip to pass through it.
use super::*;
use crate::{model, terrain::normalize};
use glam::Vec3;
use std::f32::consts::FRAC_PI_4;

const NORMAL: u32 = 744;
const BLOCKED: u32 = 0x8000;
const FLIPPED: u32 = 0x400000;
const AFTER_IMPACT: u32 = 54;
const FLASH: u32 = 51;
const CAMERA_SHAKE: u32 = 52;
const SOUND: u32 = 28;
const WIRE: u32 = 53;

impl Player<'_, '_> {
    pub(in crate::actors::player) fn begin_wall_impact(&mut self) -> Result<()> {
        actions::behavior(self.ram, self.actor, 6)?;
        self.change(MODEL + 212, 0, 0x40000000)?;
        if self.has(FLAGS, ANCHORED)? {
            actions::release(self.ram, self.actor, false)?;
        }
        self.change(FLAGS, !0x7de160bf, 0x20a0)?;
        idle(self.ram, self.actor, self.scene.idle)?;
        end_attack(self.ram, self.actor)?;
        recover(self.ram, self.actor, self.scene.enemies)?;
        strikes::guard(self.ram, self.actor, false)
    }

    pub(in crate::actors::player) fn move_wall_impact(&mut self) -> Result<()> {
        let speed = self.read::<f32>(DECAY)?;
        strikes::movement(self.ram, self.actor, self.read(HEADING)?, speed)?;
        self.write(DECAY, speed * 0.98)?;
        let pal = self.scene.pal != 0;
        let mut acceleration = self.read::<f32>(DROP_ACCELERATION)?;
        let phase = self.read::<i32>(LANDING_PHASE)?;
        if phase == 0 || phase == 1 {
            let mut dy = if phase == 0 {
                acceleration -= if pal { 0.006 } else { 0.005 };
                self.write(LANDING_PHASE, 1i32)?;
                0.
            } else {
                self.read::<f32>(DROP_SPEED)?
            };
            acceleration *= 2.;
            self.write(DROP_ACCELERATION, acceleration)?;
            dy += acceleration;
            self.write(DROP_SPEED, dy)?;
            self.write(636, dy)?;
            if acceleration < -8. {
                self.write(LANDING_PHASE, 2i32)?;
            }
        } else if phase == 2 {
            acceleration += if pal { 0.4 * 1.2 } else { 0.4 };
            self.write(DROP_ACCELERATION, acceleration)?;
            self.write(636, acceleration)?;
        }
        if self.read::<f32>(636)? > 0. {
            self.change(FLAGS, 0, DESCENDING)?;
        }
        Ok(())
    }

    fn launch_at_wall(&mut self) -> Result<u32> {
        self.write(CAMERA, 0i32)?;
        self.change(MOTION, 1, 0)?;
        self.begin_wall_impact()?;
        let height = self.read::<f32>(STAGE + 4)?;
        self.write(POSITION + 4, height)?;
        self.write(STAGE + 20, height)?;
        let front = self.has(COMBAT, FRONT)?;
        let (clip, down) = if front { (208u32, 43u32) } else { (211, 41) };
        self.write(LAUNCH, [clip + 1, clip + 2, down, down + 1])?;
        self.write(KNOCKED_DOWN, u32::from(front))?;
        self.write(STATE, 0x821200u32)?;
        let angle = self.impact_angle(self.read(SOURCE)?)?;
        let yaw = wrap(if front { angle } else { angle + PI });
        self.write(HEADING, yaw)?;
        self.write(DRIFT, if front { wrap(yaw + PI) } else { yaw })?;
        self.write(DECAY, if front { -18f32 } else { 18. })?;
        self.write(LANDING_PHASE, 0i32)?;
        self.write(DROP_ACCELERATION, 0f32)?;
        self.react(
            AFTER_IMPACT,
            clip,
            8,
            if self.read::<i16>(132)? == 3400 {
                10
            } else {
                1
            },
            0,
        )
    }

    fn wall_contact(&mut self) -> Result<u32> {
        let clip = self.read::<u32>(ANIMATION)?;
        if self.has(FLAGS, LANDED)? {
            self.change(FLAGS, LANDED, 0)?;
            self.snap_contact()?;
            if clip == 208 {
                target::rotate(self.ram, self.actor, PI)?;
            }
            if self.ukemi_input(true, true)? {
                return Ok(0);
            }
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(214, 3)?;
            actions::start(self.ram, self.actor)?;
            self.phase(2)?;
            return Ok(landing::LOSE_AND_RETURN);
        }
        if self.has(FLAGS, BLOCKED)? {
            let [x, _, z] = self.read::<[f32; 3]>(NORMAL)?;
            let mut angle = target::heading(x, z);
            if clip == 211 {
                angle = wrap(angle + PI);
            }
            if wrap(angle - self.read::<f32>(HEADING)?).abs() < FRAC_PI_4 {
                self.write(HEADING, angle)?;
                return Ok(CAMERA_SHAKE);
            }
        }
        self.move_wall_impact()?;
        Ok(0)
    }

    fn wall_wire(&mut self) -> Result<u32> {
        let normal = normalize(Vec3::from_array(self.read(NORMAL)?));
        self.write(NORMAL, normal.extend(0.).to_array())?;
        let mut point = model::joint_point(self.ram, self.actor + MODEL, 1)?;
        let inset = 0. - self.read::<f32>(64)?;
        point[0] += inset * normal.x;
        point[2] += inset * normal.z;
        self.ram.write(
            self.world + std::mem::offset_of!(Scene, point) as u32,
            bytes_of(&point),
        )?;
        Ok(WIRE)
    }

    fn tumble_land(&mut self) -> Result<()> {
        self.change(FLAGS, IN_EVENT, 0)?;
        self.write(STATE, 0x801400u32)?;
        self.restore_heading()?;
        self.write(DRIFT, 0f32)?;
        actions::release(self.ram, self.actor, true)?;
        self.play(self.read(DOWN)?, 0)?;
        let frames = if crate::arena::is_player(self.read::<u8>(915)?) {
            30
        } else {
            60
        };
        knockdown_time(self.ram, self.actor, frames, self.scene.pal != 0)?;
        self.phase(4)
    }

    fn pinned_to_wall(&mut self, mut phase: i16) -> Result<()> {
        let clip = self.read::<u32>(ANIMATION)?;
        if phase == 10 {
            let frame = self.read::<i32>(MODEL + 96)?;
            if let Some([_, _, z, _]) =
                motion::actor_point(self.ram, self.actor, clip, self.scene.bank[0], frame)?
                && (if clip == 209 { z < 0. } else { z > 0. })
            {
                strikes::anchors(self.ram, self.actor)?;
                phase += 1;
                self.phase(phase)?;
            }
        }
        if self.read::<f32>(MODEL + 84)? > self.read::<f32>(MODEL + 88)? * 0.7 {
            self.change(FLAGS, 0, IN_EVENT)?;
        }
        if self.has(FLAGS, ENDED)? {
            let speeds = if clip == 209 { [0f32, 8.2] } else { [4., 8.] };
            self.write(DECAY, speeds)?;
            self.phase(phase + 1)?;
        }
        Ok(())
    }

    fn fall_off_wall(&mut self) -> Result<()> {
        if self.has(FLAGS, LANDED)? {
            self.change(FLAGS, LANDED | DESCENDING, 0)?;
            self.change(STATE, 0x200, 0)?;
            let height = self.read::<f32>(684)?;
            self.write(POSITION + 4, height)?;
            self.write(STAGE + 4, height)?;
            self.play(self.read(FALL)?, 0)?;
            actions::start(self.ram, self.actor)?;
            self.phase(14)?;
        } else {
            let dy =
                self.read::<f32>(DROP_SPEED)? + if self.scene.pal != 0 { 0.1 * 1.2 } else { 0.1 };
            self.write(DROP_SPEED, dy)?;
            self.write(636, dy)?;
            let speed = self.read::<f32>(DECAY)? * 0.98;
            self.write(DECAY, speed)?;
            strikes::movement(self.ram, self.actor, self.read(HEADING)?, 0. - speed)?;
        }
        Ok(())
    }

    pub(in crate::actors::player) fn wall_impact(&mut self, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        match resume {
            AFTER_IMPACT => {
                self.channel(0, 3, 1)?;
                self.channel(1, 5, 1)?;
                flame(self.ram, self.actor, self.read(SOURCE)?)?;
                self.phase(1)?;
                return Ok(FLASH);
            }
            CAMERA_SHAKE => {
                self.play(self.read(LAUNCH)?, 0)?;
                self.change(MOTION, 0, 1)?;
                self.change(FLAGS, IN_EVENT, DESCENDING)?;
                self.write(DROP_SPEED, 0f32)?;
                self.phase(10)?;
                return self.call_out(SOUND, 68);
            }
            SOUND => return self.wall_wire(),
            _ => {}
        }
        if matches!(phase, 4 | 5) {
            if phase == 4 {
                self.phase(5)?;
            }
            return self.knockdown(crate::arena::is_player(self.read::<u8>(915)?), resume);
        }
        match phase {
            0 => return self.launch_at_wall(),
            1 => return self.wall_contact(),
            2 | 14 => {
                if resume == 0 {
                    if phase == 2
                        && self.read::<f32>(MODEL + 84)? > self.read::<f32>(MODEL + 88)? * 0.5
                    {
                        self.change(FLAGS, 0, IN_EVENT)?;
                    }
                    return self.events(self.scene.scripts[if phase == 2 { 33 } else { 34 }]);
                }
                if actions::step(
                    self.ram,
                    self.actor,
                    op::ActorDrop,
                    5.,
                    0.2,
                    self.scene.pal != 0,
                )? != 0
                {
                    actions::finish(self.ram, self.actor)?;
                    self.phase(3)?;
                    if phase == 2 {
                        self.change(FLAGS, 0, FLIPPED)?;
                        self.write(DOWN, [43u32, 44])?;
                        self.write(KNOCKED_DOWN, 1u32)?;
                        self.tumble_land()?;
                    }
                }
            }
            3 => self.tumble_land()?,
            10 | 11 => self.pinned_to_wall(phase)?,
            12 if !self.has(FLAGS, ENDED)? => self.change(FLAGS, LANDED, 0)?,
            12 | 13 => {
                if phase == 12 {
                    self.phase(13)?;
                }
                self.fall_off_wall()?;
            }
            _ => {}
        }
        Ok(0)
    }
}
