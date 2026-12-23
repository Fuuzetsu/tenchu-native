//! Normal launches, spins and drops share post-action movement. Only
//! the spinning landing realigns the model using the first pose.
use super::*;
use crate::{math, terrain::normalize};
use glam::Vec3;
use std::f32::consts::FRAC_PI_4;

pub(super) const LAUNCH_HEADING: u32 = 924;
const AFTER_HIT: u32 = 46;

pub(super) fn move_launched(ram: &mut Memory<'_>, a: u32, pal: bool) -> Result<()> {
    let [gravity, decay, speed, slide] = ram.read::<[f32; 4]>(a + DROP_ACCELERATION)?;
    if knockback::vertical(ram, a, speed, gravity, pal)? > 0. {
        flags(ram, a + FLAGS, 0, DESCENDING)?;
    }
    strikes::movement(ram, a, ram.read(a + LAUNCH_HEADING)?, decay)?;
    ram.write(a + DECAY, bytes_of(&(decay * slide)))
}

impl Player<'_, '_> {
    pub(in crate::actors::player) fn align_landing(&mut self, clip: u32) -> Result<()> {
        let point = motion::first_point(self.ram, self.actor, clip, self.scene.bank[0])?
            .ok_or("Missing RFD landing motion")?;
        let rotation = math::multiply(math::IDENTITY, math::rotation_y(self.read(HEADING)?));
        self.ram.write(self.scene.projection, bytes_of(&rotation))?;
        let [x, _, z, _] = math::transform(&rotation, point);
        let inset = normalize(Vec3::new(x, 0., z)) * 4.;
        let [lx, _, lz] = self.read::<[f32; 3]>(680)?;
        self.write(POSITION, lx - x + inset.x)?;
        self.write(POSITION + 8, lz - z + inset.z)
    }

    fn begin_launch(&mut self, spin: bool, source: u32) -> Result<u32> {
        let air = self.has(STATE, 0x200)?;
        self.phase(if air { 2 } else { 1 })?;
        let joint = if self.read::<i16>(132)? == 3400 {
            10
        } else {
            1
        };
        if spin {
            flame(self.ram, self.actor, source)?;
        }
        self.begin_hit(true)?;
        let front = self.has(COMBAT, FRONT)?;
        let light = spin || self.ram.read::<u32>(source + 148)? & 1 == 0;
        if !spin {
            flame(self.ram, self.actor, source)?;
        }
        let (clip, gravity, speed, vertical, slide) = if spin {
            (159, 0.73f32, 6f32, 12f32, 0.994f32)
        } else {
            match (front, light) {
                (false, false) => (38, 1., 24., 13.5, 0.9),
                (false, true) => (29, 1., 15., 13., 0.92),
                (true, true) => (26, 1., 24., 13.5, 0.9),
                (true, false) => (35, 1., 15., 13., 0.92),
            }
        };
        let down = if spin || !front { 43u32 } else { 41 };
        self.write(LAUNCH, [clip + 1, clip + 2, down, down + 1])?;
        self.write(KNOCKED_DOWN, u32::from(spin || !front))?;
        self.write(DRIFT, if spin { 1.2915437f32 } else { 0. })?;
        self.write(LANDING_ACTION, self.scene.args[0])?;
        self.write(
            DROP_ACCELERATION,
            [gravity, if front { -speed } else { speed }, vertical, slide],
        )?;
        let yaw = self.impact_angle(source)?;
        self.write(HEADING, wrap(if front { yaw } else { yaw + PI }))?;
        if !spin && self.has(FLAGS, ANCHORED)? {
            actions::release(self.ram, self.actor, false)?;
        }
        self.change(COMBAT, 0, 8)?;
        self.react(
            AFTER_HIT,
            clip + u32::from(air),
            if light { 10 } else { 11 },
            joint,
            0,
        )
    }

    fn begin_dropped(&mut self, source: u32) -> Result<u32> {
        flame(self.ram, self.actor, source)?;
        self.begin_hit(true)?;
        self.write(CAMERA, 17i32)?;
        let soft = self.ram.read::<u32>(source + 148)? & 1 == 0;
        self.write(FALL, [31u32, 43, 44])?;
        self.write(LANDING_ACTION, self.scene.args[0])?;
        self.write(KNOCKED_DOWN, 1u32)?;
        self.write(DRIFT, 0f32)?;
        self.write(LANDING_PHASE, 0i32)?;
        self.write(DROP_ACCELERATION, [1f32, 0., -6., 0.])?;
        self.change(MOTION, 0, 1)?;
        self.change(COMBAT, 0, 8)?;
        self.react(AFTER_HIT, 170, if soft { 10 } else { 11 }, 1, 10)
    }

    pub(in crate::actors::player) fn launch_hit(
        &mut self,
        service: u32,
        resume: u32,
    ) -> Result<u32> {
        let spin = service == op::SpinningHit;
        let dropped = service == op::DroppedHit;
        let phase = self.read::<i16>(PHASE)?;
        let source = self.read(SOURCE)?;
        match resume {
            AFTER_HIT => {
                if dropped {
                    self.write(POSITION + 4, self.read::<f32>(STAGE + 4)? + 40.)?;
                } else if phase == 2 {
                    self.write(POSITION + 4, self.read::<f32>(STAGE + 4)?)?;
                }
                return Ok(VIBRATE);
            }
            VIBRATE => {
                delay(self.ram, self.actor, source)?;
                self.write(POST, self.scene.args[1])?;
                let yaw = self.read::<f32>(HEADING)?;
                self.write(
                    LAUNCH_HEADING,
                    if spin { wrap(yaw + FRAC_PI_4) } else { yaw },
                )?;
                if dropped {
                    self.phase(1)?;
                } else {
                    self.write(LANDING_PHASE, 0i32)?;
                }
                return Ok(0);
            }
            _ => {}
        }
        match phase {
            0 if dropped => self.begin_dropped(source),
            0 => self.begin_launch(spin, source),
            1 if dropped => Ok(LAND),
            1 if self.has(FLAGS, ENDED)? => {
                if !spin {
                    actions::anchor(self.ram, self.actor, self.scene.projection)?;
                }
                self.play(self.read(LAUNCH)?, 0)?;
                self.phase(2)?;
                Ok(0)
            }
            2 if !dropped => Ok(LAND),
            _ => Ok(0),
        }
    }

    fn drift_turn(&mut self) -> Result<()> {
        target::rotate(self.ram, self.actor, self.read(DRIFT)?)?;
        self.write(DRIFT, 0f32)
    }

    fn launch_contact(&mut self, phase: i32, spin: bool) -> Result<u32> {
        if phase == 0 && self.read::<i32>(MODEL + 96)? >= if spin { 10 } else { 13 } {
            self.change(FLAGS, IN_EVENT, 0)?;
            self.write(LANDING_PHASE, 1i32)?;
        }
        if spin && phase < 2 {
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            self.write(LANDING_PHASE, 2i32)?;
        }
        if !self.has(FLAGS, LANDED)? {
            return Ok(0);
        }
        self.change(FLAGS, LANDED | DESCENDING, IN_EVENT)?;
        self.write(POSITION + 4, self.read::<f32>(684)?)?;
        idle(self.ram, self.actor, self.scene.idle)?;
        if !spin {
            self.drift_turn()?;
            if self.ukemi_input(true, true)? {
                return Ok(0);
            }
        }
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        if spin {
            self.play(161, 0)?;
            self.align_landing(161)?;
        } else {
            self.play(self.read(FALL)?, 0)?;
        }
        self.write(LANDING_PHASE, 3i32)?;
        actions::start(self.ram, self.actor)?;
        self.write(STATE, 0x801000u32)?;
        Ok(landing::LOSE_AND_RETURN)
    }

    pub(in crate::actors::player) fn land_launch(
        &mut self,
        spin: bool,
        resume: u32,
    ) -> Result<u32> {
        let phase = self.read::<i32>(LANDING_PHASE)?;
        let last = if spin { 6 } else { 5 };
        if phase < 0 || phase > last {
            return Ok(0);
        }
        if phase < 3 {
            return self.launch_contact(phase, spin);
        }
        let player = crate::arena::is_player(self.read::<u8>(915)?);
        if phase == last {
            return self.knockdown(player, resume);
        }
        if phase < last - 1 {
            if resume == 0 {
                if spin
                    && phase == 3
                    && self.read::<i32>(MODEL + 96)? >= 30
                    && !self.has(STATE, 0x200)?
                {
                    self.write(STATE, 0x1400u32)?;
                    self.change(FLAGS, 0x2080, 0)?;
                    self.write(LANDING_PHASE, 4i32)?;
                }
                return self.events(self.scene.args[0]);
            }
            let pal = self.scene.pal != 0;
            if actions::step(self.ram, self.actor, op::ActorDrop, 5., 0.2, pal)? == 0 {
                return Ok(0);
            }
            actions::finish(self.ram, self.actor)?;
            self.write(STATE, 0x801400u32)?;
            self.change(MOTION, 1, 0)?;
            if !spin {
                self.change(FLAGS, IN_EVENT | 0x80, 0)?;
            }
            actions::release(self.ram, self.actor, true)?;
            if spin {
                self.drift_turn()?;
            }
            self.play(self.read(DOWN)?, 0)?;
            knockdown_time(
                self.ram,
                self.actor,
                if spin || player { 60 } else { 90 },
                pal,
            )?;
        }
        // A spin may finish the drop before phase 4. The next tick
        // then re-enters the frame reset at phase 5.
        self.write(FRAMES, 0i16)?;
        self.write(
            LANDING_PHASE,
            if phase == last - 1 { last } else { phase + 2 },
        )?;
        self.knockdown(player, 0)
    }
}
