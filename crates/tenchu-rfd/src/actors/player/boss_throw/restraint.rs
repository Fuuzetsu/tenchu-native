//! EM09 keeps a delay shared across the stage, while EM22 stores
//! the countdown on the captive. Both count four inputs per escape.
use super::*;
use crate::actors::Actors;

const ENEMY: u32 = 1268;
const TICKS: u32 = 1330;
const PRESSES: u32 = WORK + 60;
const TIMER: u32 = WORK + 52;
const SPEED: u32 = 892;
pub(in crate::actors::player) const CUT: u32 = 161;
pub(in crate::actors::player) const DRAIN: u32 = 164;

pub(in crate::actors::player) fn hit<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    world: u32,
    context: u32,
    event: u32,
) -> Result<()> {
    let damage_scene = ram.read(context)?;
    if event == DRAIN {
        let victim = ram.read(actor + ENEMY)?;
        let amount = captive_amount(host, ram, actor, victim, 3., 0)?;
        if damage::request(
            host,
            ram,
            op::DamageActor,
            [victim, actor, amount, damage_scene],
        )? != 0
        {
            actions::set(ram, victim, 23)?;
        }
        cut_between(ram, actor, victim, world)
    } else {
        damage_captive(
            host,
            ram,
            actor,
            ram.read(actor + SUBJECT)?,
            5.,
            0,
            damage_scene,
        )?;
        cut_vector(ram, actor, world)
    }
}

impl Player<'_, '_> {
    fn restraint_start(&mut self, large: bool) -> Result<()> {
        self.change(STATE, 0, 0x1000)?;
        self.change(FLAGS, 0, 0x2020)?;
        self.change(COMBAT, 0, 0x30040)?;
        self.write(TICKS, if large { 120i16 } else { 0 })?;
        self.write(TIMER, [0i16; 2])?;
        self.write(FRAMES, 0i16)?;
        self.write(PRESSES, 0u32)?;
        if large {
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.shared(192, 8)?;
        } else {
            self.write(SPEED, 7f32)?;
            self.change(MOTION, 1, 0)?;
            self.shared(193, 8)?;
        }
        self.phase(1)
    }

    fn struggle(&mut self, timer: u32) -> Result<bool> {
        let mut time = self.ram.read::<i16>(timer)?;
        let mut presses = self.read::<u32>(PRESSES)?;
        if self.has(832, 0xf00)? || self.scene.args[1] != 0 {
            presses = presses.wrapping_add(1);
        }
        if presses >= 4 {
            time = time.wrapping_sub(8);
            presses = 0;
        }
        self.write(PRESSES, presses)?;
        self.ram.write(timer, bytes_of(&time.wrapping_sub(1)))?;
        Ok(time < 0)
    }

    fn em09_approach(&mut self, actors: &mut Actors, target: u32, delay: u32) -> Result<()> {
        target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
        if self.ram.read::<u32>(target + STATE)? & 0x200 == 0 {
            let context: StrikeContext = self.ram.read(self.scene.args[1])?;
            actors.begin(
                self.ram,
                self.actor,
                strikes::Strike {
                    hit: strikes::Damage {
                        mask: 0x70000,
                        power: 1.,
                        flags: 0x2080,
                    },
                    impact: 100,
                    final_phase: context.final_phase as i16,
                    codes: context.codes,
                    gauge: context.gauge,
                },
            )?;
        }
        self.slide_forward(self.read(SPEED)?)?;
        if self.hit_player_body()?
            && (self.read::<f32>(36)? - self.ram.read::<f32>(target + 36)?).abs() < 20.
        {
            self.change(FLAGS, 0, 0x2000)?;
            self.write(POSITION, self.ram.read::<[f32; 4]>(target + POSITION)?)?;
            self.play(191, 4)?;
            strikes::end(self.ram, self.actor)?;
            self.ram.write(delay, bytes_of(&180i16))?;
            return self.phase(3);
        }
        if self.has(FLAGS, 0x8000)? {
            let blocked = self.read::<i16>(TICKS)?.wrapping_add(1);
            self.write(TICKS, blocked)?;
            if blocked > 10 {
                self.play(192, 0)?;
                strikes::end(self.ram, self.actor)?;
                return self.phase(50);
            }
        } else {
            self.write(TICKS, 0i16)?;
        }
        let timer = self.read::<i16>(TIMER)?;
        self.write(TIMER, timer.wrapping_add(1))?;
        if timer >= 90 {
            self.phase(50)?;
        }
        Ok(())
    }

    pub(in crate::actors::player) fn em09_capture(
        &mut self,
        actors: &mut Actors,
        resume: u32,
    ) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        let enemy = self.read::<u32>(ENEMY)?;
        let delay = self.ram.read::<u32>(self.scene.args[2] + 4)?;
        if phase > 1 && resume == 0 && self.ram.read::<u32>(enemy + ACTION)? != 39 {
            self.ram.write(delay, &[0; 2])?;
        }
        match phase {
            0 => {
                self.change(STATE, 0, 0x4000100)?;
                self.change(FLAGS, 0, 32)?;
                self.change(COMBAT, 0, 0x10040)?;
                self.write(TICKS, 0i16)?;
                self.write(TIMER, [0i16; 2])?;
                self.write(FRAMES, 0i16)?;
                self.write(SPEED, 7f32)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(189, 8)?;
                self.phase(1)?;
            }
            1 | 2 => {
                if phase == 1 {
                    if !self.has(FLAGS, ENDED)? {
                        return Ok(0);
                    }
                    self.play(190, 4)?;
                    self.phase(2)?;
                }
                self.em09_approach(actors, enemy, delay)?;
            }
            3 | 50 => {
                if phase == 3 {
                    let time = self.ram.read::<i16>(delay)?;
                    if resume == 0 && time % 32 == 0 {
                        return Ok(DRAIN);
                    }
                    if time > 0 {
                        return Ok(0);
                    }
                    self.play(192, 4)?;
                    self.phase(50)?;
                }
                if self.has(FLAGS, ENDED)? {
                    self.change(STATE, 0x4000100, 0)?;
                    self.change(FLAGS, 0x2020, 0)?;
                    self.change(COMBAT, 0x10040, 0)?;
                    actions::release(self.ram, self.actor, false)?;
                    self.finish(52)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }

    pub(in crate::actors::player) fn em09_captured(&mut self) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => self.restraint_start(false)?,
            1 if !self.struggle(self.scene.args[0])? => {}
            1 | 50 => {
                actions::release(self.ram, self.actor, false)?;
                self.shared(194, 8)?;
                self.phase(51)?;
            }
            51 if self.has(FLAGS, ENDED)? => {
                self.change(STATE, !0x4000000, 0)?;
                self.change(FLAGS, 0x2020, 0)?;
                self.change(COMBAT, 0x30040, 0)?;
                self.finish(59)?;
            }
            _ => {}
        }
        Ok(0)
    }

    pub(in crate::actors::player) fn em22_grab(&mut self, resume: u32) -> Result<u32> {
        let target = self.read::<u32>(PARTNER)?;
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.write(STATE, 0x4000000u32)?;
                self.change(COMBAT, 0, 0x30040)?;
                self.change(FLAGS, 0, 48)?;
                strikes::end(self.ram, self.actor)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(189, 8)?;
                stealth::link(self.ram, self.actor, target)?;
                let pos = self.read::<[f32; 4]>(POSITION)?;
                let yaw = self.read::<f32>(52)?;
                self.ram.write(target + POSITION, bytes_of(&pos))?;
                self.ram
                    .write(target + HEADING, bytes_of(&wrap(yaw + 0.)))?;
                self.ram.write(target + 1188, bytes_of(&wrap(yaw + PI)))?;
                self.phase(1)?;
            }
            1 | 2 => {
                if phase == 1 {
                    if resume == 0 {
                        match self.read::<i32>(FRAME)? {
                            13 => return self.call_out(SOUND, 0xd5a),
                            70 => return self.call_out(SOUND, 8),
                            _ => {}
                        }
                    }
                    if !self.has(FLAGS, ENDED)? {
                        return Ok(0);
                    }
                    if resume == 0 || self.scene.args[0] != 0x3ed {
                        return self.call_out(SOUND, 0x3ed);
                    }
                    self.play(190, 0)?;
                    self.phase(2)?;
                }
                if (phase == 1 || resume == 0) && self.read::<i32>(FRAME)? == 40 {
                    return self.call_out(SOUND, 0xd5a);
                }
                if self.ram.read::<u32>(target + ANIMATION)? != 193 {
                    self.play(191, 0)?;
                    stealth::unpair(self.ram, self.actor)?;
                    self.phase(3)?;
                }
            }
            3 | 100 => {
                if phase == 3 {
                    if resume == 0 && self.read::<i32>(FRAME)? == 68 {
                        return self.call_out(SOUND, 0xd5a);
                    }
                    if !self.has(FLAGS, ENDED)? {
                        return Ok(0);
                    }
                    self.phase(100)?;
                }
                self.change(COMBAT, 0x30040, 0)?;
                actions::release(self.ram, self.actor, false)?;
                self.finish(59)?;
            }
            _ => {}
        }
        Ok(0)
    }

    fn em22_launch(&mut self) -> Result<()> {
        self.write(CAMERA, 0i32)?;
        self.change(FLAGS, 0x2000100, 0)?;
        self.write(STATE, 0x1200u32)?;
        self.turn(-FRAC_PI_2)?;
        self.play(self.read(1812)?, 0)?;
        self.change(MOTION, 0, 1)?;
        self.write(888, 13.5f32)?;
        self.write(880, 1f32)?;
        self.write(884, 20f32)?;
        self.write(SPEED, 0.9f32)?;
        self.write(784, self.ram.read::<u32>(self.scene.args[2] + 4)?)?;
        self.write(924, -self.read::<f32>(HEADING)?)?;
        self.write(1796, 0i32)?;
        self.phase(54)
    }

    pub(in crate::actors::player) fn em22_held(&mut self, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if resume == 0
            && matches!(phase, 2 | 3)
            && grab::released(
                self.ram,
                op::GrabHolderReleased,
                self.actor,
                self.read(TARGET)?,
            )? != 0
        {
            self.shared(194, 0)?;
            self.phase(50)?;
            return Ok(0);
        }
        match phase {
            0 => self.restraint_start(true)?,
            1 | 2 | 50 => {
                if phase == 1 {
                    if !self.has(FLAGS, ENDED)? {
                        return Ok(0);
                    }
                    self.shared(193, 8)?;
                    self.phase(2)?;
                }
                if phase != 50 {
                    let time = self.read::<i16>(TICKS)?;
                    if resume == 0 && time % 32 == 0 {
                        return Ok(CUT);
                    }
                    if resume != SOUND && time % 60 == 0 {
                        return self.call_out(SOUND, 0x3eb);
                    }
                    if !self.struggle(self.actor + TICKS)? {
                        return Ok(0);
                    }
                    self.phase(50)?;
                }
                self.change(MOTION, 0, 1)?;
                actions::release(self.ram, self.actor, false)?;
                self.shared(194, 8)?;
                self.phase(51)?;
            }
            51 => {
                if resume == 0 && self.read::<i32>(FRAME)? == 65 {
                    return Ok(MATERIAL);
                }
                if self.has(FLAGS, ENDED)? {
                    self.phase(52)?;
                }
            }
            52 => {
                grab::release_pose(self.ram, self.actor)?;
                self.phase(53)?;
            }
            53 => {
                if resume == 0 {
                    return self.call_out(SOUND, 0x3ed);
                }
                self.em22_launch()?;
                return self.land_launch(false, 0);
            }
            54 => return self.land_launch(false, resume),
            _ => {}
        }
        Ok(0)
    }
}
