//! BS18's gun hold and wire throw. The wire victim switches clips
//! between two drops and uses the surface normal for the impact effect.
use super::*;

const NAK_SPARK: u32 = 146;
const WIRE: u32 = 147;
const GUN_FIRE: u32 = 148;

pub(in crate::actors::player) fn impact<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    scene: &Scene,
) -> Result<()> {
    if matches!(ram.read::<i16>(actor + PHASE)?, 2 | 3) {
        let holder = ram.read::<u32>(actor + PARTNER)?;
        if ram.read::<i16>(actor + PHASE)? == 2 && ram.read::<i16>(holder + PHASE)? != 2 {
            ram.write(actor + PHASE, bytes_of(&3i16))?;
        }
        if ram.read::<u32>(actor + FLAGS)? & ENDED != 0 {
            damage::request(
                host,
                ram,
                op::DamageActor,
                [actor, holder, 25f32.to_bits(), scene.args[1]],
            )?;
        }
    }
    Ok(())
}

impl Player<'_, '_> {
    pub(in crate::actors::player) fn bs18_grab(&mut self, resume: u32) -> Result<u32> {
        if resume != 0 {
            return Ok(0);
        }
        match self.read::<i16>(PHASE)? {
            0 => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.change(COMBAT, 0, 0x30000)?;
                self.write(STATE, 0x4000000u32)?;
                if self.has(FLAGS, 16)? {
                    actions::release(self.ram, self.actor, false)?;
                }
                strikes::end(self.ram, self.actor)?;
                self.change(FLAGS, 0, 32)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(189, 8)?;
                self.phase(1)?;
            }
            1 | 50 => {
                if self.read::<i16>(PHASE)? == 1
                    && grab::released(
                        self.ram,
                        op::GrabTargetReleased,
                        self.actor,
                        self.read(PARTNER)?,
                    )? != 0
                {
                    self.phase(if self.read::<i32>(FRAME)? >= 150 {
                        50
                    } else {
                        100
                    })?;
                } else if self.has(FLAGS, ENDED)? {
                    self.phase(100)?;
                }
            }
            100 => {
                self.change(COMBAT, 0x30040, 0)?;
                actions::release(self.ram, self.actor, false)?;
                self.finish(59)?;
            }
            _ => {}
        }
        self.motion_events(12)
    }

    fn bs18_pair(&mut self, holder: u32, wire: bool) -> Result<()> {
        self.write(CAMERA, [49i32, if wire { 26 } else { 27 }])?;
        if !wire {
            self.match_carrier(holder)?;
        }
        let yaw = self.ram.read::<f32>(holder + 52)?;
        self.write(HEADING, yaw)?;
        self.write(1188, wrap(yaw + PI))?;
        if wire {
            self.match_carrier(holder)?;
        }
        stealth::link(self.ram, holder, self.actor)?;
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        if wire {
            self.shared(88, 0)?;
        } else {
            self.shared(190, 8)?;
        }
        self.phase(2)
    }

    pub(in crate::actors::player) fn bs18_held(&mut self, resume: u32) -> Result<u32> {
        let holder = self.read::<u32>(PARTNER)?;
        match self.read::<i16>(PHASE)? {
            0 => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.write(STATE, 0x4000200u32)?;
                self.change(FLAGS, 0, 0x21a0)?;
                self.change(COMBAT, 0, 64)?;
                self.change(MOTION, 0, 1)?;
                strikes::end(self.ram, self.actor)?;
                self.phase(1)?;
            }
            1 => self.bs18_pair(holder, false)?,
            2 | 3 => {
                if resume == GUN_FIRE {
                    self.turn(PI)?;
                    hit::credit::apply(
                        self.ram,
                        self.actor,
                        holder,
                        16,
                        self.ram.read(self.scene.args[2])?,
                    )?;
                    return Ok(82);
                }
                if self.has(FLAGS, ENDED)? {
                    self.change(COMBAT, 64, 0)?;
                    let yaw = self.ram.read::<f32>(holder + HEADING)?;
                    let direction = [-yaw.sin(), 0., -yaw.cos(), 0.];
                    self.ram.write(
                        self.world + std::mem::offset_of!(Scene, point) as u32,
                        bytes_of(&direction),
                    )?;
                    return Ok(GUN_FIRE);
                }
                if grab::released(self.ram, op::GrabHolderReleased, self.actor, holder)? != 0 {
                    self.phase(13)?;
                }
            }
            13 => {
                self.change(FLAGS, 0x2000100, 0)?;
                self.change(COMBAT, 64, 0)?;
                self.turn(PI)?;
                self.change(MOTION, 0, 0x100)?;
                actions::release(self.ram, self.actor, true)?;
                self.rest(4)?;
            }
            _ => {}
        }
        if self.has(FLAGS, 0x2000000)? {
            self.write(872, self.ram.read::<f32>(holder + 604)?)?;
        }
        Ok(0)
    }

    fn wire_drop(&mut self, speed: f32) -> Result<bool> {
        let landed = actions::step(
            self.ram,
            self.actor,
            op::ActorDrop,
            speed,
            0.2,
            self.scene.pal != 0,
        )? != 0;
        if landed {
            actions::finish(self.ram, self.actor)?;
        }
        Ok(landed)
    }

    pub(in crate::actors::player) fn wire_throw(&mut self, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                if resume == 0 {
                    actions::behavior(self.ram, self.actor, 6)?;
                    self.write(MODEL + 380, 0u16)?;
                    self.write(STATE, 64u32)?;
                    self.change(COMBAT, 0, 64)?;
                    self.change(FLAGS, 0, 32)?;
                    self.change(MOTION, 0, 1)?;
                    self.play(87, 0)?;
                    strikes::end(self.ram, self.actor)?;
                    strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
                    return Ok(NAK_SPARK);
                }
                actions::start(self.ram, self.actor)?;
                self.phase(1)?;
            }
            1 => {
                if resume == 0 {
                    return self.motion_events(15);
                }
                if self.wire_drop(10.)? {
                    self.ram
                        .write(self.read::<u32>(SUBJECT)? + CAMERA, &[0; 4])?;
                    self.change(COMBAT, 64, 0)?;
                    self.turn(-1.4600203)?;
                    actions::release(self.ram, self.actor, false)?;
                    let [x, _, z, _] = self.read::<[f32; 4]>(MODEL + 144)?;
                    self.write(POSITION, x)?;
                    self.write(POSITION + 8, z)?;
                    self.change(MOTION, 1, 0)?;
                    self.change(COMBAT, 0, 8)?;
                    self.finish(12)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }

    pub(in crate::actors::player) fn wire_victim(&mut self, resume: u32) -> Result<u32> {
        let holder = self.read::<u32>(TARGET)?;
        if resume == 0 {
            self.write(MODEL + 380, 0u16)?;
        }
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.write(STATE, 0x80200u32)?;
                self.write(784, self.scene.idle)?;
                self.write(776, self.scene.idle)?;
                self.change(COMBAT, 0, 64)?;
                self.change(FLAGS, 0x20000, 0x40120)?;
                self.change(MOTION, 0, 1)?;
                strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
                strikes::end(self.ram, self.actor)?;
                self.phase(1)?;
            }
            1 => self.bs18_pair(holder, true)?,
            2 | 3 if phase == 3 || self.has(FLAGS, ENDED)? => {
                if phase == 2 {
                    actions::start(self.ram, self.actor)?;
                    self.phase(3)?;
                }
                if resume == WIRE {
                    self.phase(4)?;
                    return Ok(0);
                }
                if self.wire_drop(10.)? {
                    self.change(FLAGS, 0x60000, 0)?;
                    self.change(STATE, 0x200, 0)?;
                    self.change(COMBAT, 64, 0)?;
                    actions::start(self.ram, self.actor)?;
                    self.shared(89, 0)?;
                    return Ok(WIRE);
                }
            }
            4 => {
                if resume == 0 {
                    return self.events(self.scene.args[0]);
                }
                if resume == MATERIAL {
                    self.turn(FRAC_PI_2)?;
                    actions::release(self.ram, self.actor, false)?;
                    self.play(43, 0)?;
                    self.write(1820, [43i32, 44])?;
                    self.write(1788, 1i32)?;
                    self.write(1796, 0i32)?;
                    self.write(1212, 120i16)?;
                    self.phase(5)?;
                } else if self.wire_drop(1.)? {
                    return Ok(MATERIAL);
                }
            }
            5 => return self.knockdown(true, resume),
            _ => {}
        }
        if self.ram.read::<u32>(holder + STATE)? & 64 == 0 {
            self.write(CAMERA, 0i32)?;
        }
        Ok(0)
    }
}
