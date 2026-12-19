//! BS03 strikes and BS04 chain, charge, volley and two-pass whirl.
use super::*;
use crate::{actors::Actors, model, wind::Air};

const TIMER: u32 = COUNTERS + 4;
const STEP: u32 = TIMER + 2;
const PASS: u32 = CLIP;
const DAMAGE: u32 = 76;
const IMPACT: u32 = 90;
const EFFECT: u32 = 1388;
const SOUND: u32 = 28;
const SPARK: u32 = 120;
const SHOTS: u32 = 121;
const START_RING: u32 = 122;
const STOP_RING: u32 = 123;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Heavy {
    turns: [u32; 2],
    volley: u32,
    strike: u32,
    attack58: u32,
    window: u32,
    final_phase: i32,
    codes: u32,
    gauge: [u16; 2],
    wind: u32,
}

impl Player<'_, '_> {
    fn four_events(&mut self) -> Result<u32> {
        match self.read::<u32>(ANIMATION)? {
            clip @ 116..=119 => self.motion_events(clip - 108),
            _ => Ok(0),
        }
    }

    fn bs03_strike(&mut self, service: u32, h: &Heavy, resume: u32) -> Result<u32> {
        let (clip, blend, recovery, anchor) = match service {
            op::Bs03Special => (116, 8, 69, false),
            op::Bs03Attack57 => (119, 8, 70, false),
            op::Bs03Attack58 => (85, 6, 52, true),
            op::Bs03Attack59 => (118, 8, 70, true),
            _ => (117, 10, 69, true),
        };
        let mut phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            self.start_boss_attack()?;
            if service == op::Bs03Attack58 {
                self.write(TIMER, 0u32)?;
                self.write(FRAMES, 0i16)?;
            }
            if anchor {
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
            }
            self.play(clip, blend)?;
            if service == op::Bs03Strike {
                self.write(HOLD, 0i16)?;
            }
            self.phase(1)?;
            if service == op::Bs03Strike {
                return Ok(0);
            }
            phase = 1;
        }
        let delayed = matches!(service, op::Bs03Strike | op::Bs03Attack58);
        if delayed && phase == 1 {
            if service == op::Bs03Strike {
                strikes::end(self.ram, self.actor)?;
            }
            self.phase(2)?;
        } else if phase != if delayed { 2 } else { 1 } {
            return Ok(0);
        }
        if resume == 0 {
            if service == op::Bs03Attack58 {
                return self.events(h.attack58);
            }
            let event = self.four_events()?;
            if event != 0 {
                return Ok(event);
            }
        }
        if self.has(FLAGS, ENDED)? {
            if service != op::Bs03Strike {
                self.end_boss_attack()?;
            }
            if anchor {
                actions::release(self.ram, self.actor, false)?;
            }
            self.finish(recovery)?;
            if service == op::Bs03Strike {
                self.end_boss_attack()?;
            }
        }
        Ok(0)
    }

    fn heavy_strike(&mut self, h: &Heavy, resume: u32) -> Result<u32> {
        if resume != 0 {
            return self.attack_chain(op::AttackChain, resume, h.turns);
        }
        if self.read::<i16>(PHASE)? == 0 {
            self.write(CLIP, 116i32)?;
            self.write(READER, self.scene.idle)?;
            self.write(COUNTERS, [0u32; 4])?;
            self.write(DELAY, 0u16)?;
            self.write(AIM, 1u16)?;
            self.write(HOLD, 0i16)?;
            self.write(BLEND, 10i32)?;
            self.write(NEXT_WINDOW, [h.window; 2])?;
            self.write(EVENTS, actions::handler(self.ram, self.actor, 32, 8)?)?;
            if !target::player(self.ram, self.actor)? {
                let other = self.read::<u32>(1268)?;
                let [x, z] = target::delta(self.ram, other + 32, self.actor + 32)?;
                self.write(HEADING, wrap(x.atan2(z)))?;
            }
        }
        self.events(self.read(EVENTS)?)
    }

    fn heavy_contact(&mut self, h: &Heavy, actors: &mut Actors, flags: u32) -> Result<()> {
        let strike = strikes::Strike {
            hit: strikes::Damage {
                mask: 0x70000,
                power: self.read(DAMAGE)?,
                flags,
            },
            impact: self.read(IMPACT)?,
            final_phase: h.final_phase as i16,
            codes: h.codes,
            gauge: h.gauge,
        };
        actors.begin(self.ram, self.actor, strike)
    }

    fn heavy_finish(&mut self, animation: u8) -> Result<u32> {
        if self.has(FLAGS, ENDED)? {
            self.end_boss_attack()?;
            self.finish(animation)?;
        }
        Ok(0)
    }

    fn heavy_turn(&mut self, speed: f32) -> Result<()> {
        let rate = if self.scene.pal != 0 {
            speed * 6. / 5.
        } else {
            speed
        };
        target::turn_at_rate(self.ram, self.actor, rate)
    }

    fn heavy_spark(&mut self, point: [f32; 4], index: u32) -> Result<u32> {
        self.ram.write(
            self.world + std::mem::offset_of!(Scene, point) as u32,
            bytes_of(&point),
        )?;
        self.call_out(SPARK, index)
    }

    fn charge(&mut self, h: &Heavy, actors: &mut Actors, resume: u32) -> Result<u32> {
        let pal = self.scene.pal != 0;
        match self.read::<i16>(PHASE)? {
            0 => {
                self.start_boss_attack()?;
                strikes::guard(self.ram, self.actor, true)?;
                self.play(120, 8)?;
                self.write(SLIDE, 30f32)?;
                self.write(TIMER, 0u32)?;
                self.phase(1)?;
                return Ok(0);
            }
            1 => {
                if !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
                self.play(121, 8)?;
                self.write(DAMAGE, 20f32)?;
                self.write(IMPACT, 20i16)?;
                self.phase(2)?;
                return self.call_out(SOUND, 26);
            }
            2 => {
                if resume == SOUND {
                    return Ok(0);
                }
                target::turn_toward(self.ram, self.actor, pal)?;
                let step = self.read::<i16>(STEP)?.wrapping_add(1);
                if step < if pal { 75 } else { 90 } {
                    self.write(STEP, step)?;
                    return Ok(0);
                }
                self.write(STEP, 0i16)?;
                self.phase(3)?;
                return self.call_out(SOUND, 0xc74);
            }
            3 => {}
            4 => return self.heavy_finish(50),
            _ => return Ok(0),
        }
        let timer = self.read::<i16>(TIMER)?;
        if timer % if pal { 4 } else { 5 } == 0 {
            let joint = if resume == SPARK {
                self.scene.args[0] + 1
            } else {
                2
            };
            if joint <= 3 {
                let point = model::joint_point(self.ram, self.actor + MODEL, joint)?;
                return self.heavy_spark(point, joint);
            }
        }
        self.heavy_turn(0.03)?;
        self.heavy_contact(h, actors, 0x21080)?;
        self.slide_forward(self.read(SLIDE)?)?;
        let blocked = if self.has(FLAGS, 0x8000)? {
            self.read::<i16>(STEP)?.wrapping_add(1)
        } else {
            0
        };
        self.write(STEP, blocked)?;
        if blocked > 10 {
            // Hitting a wall skips the timer increment and guard release.
            self.play(122, 0)?;
            strikes::end(self.ram, self.actor)?;
            self.phase(4)?;
            return Ok(0);
        }
        self.write(TIMER, timer.wrapping_add(1))?;
        if timer < if pal { 25 } else { 30 } {
            return Ok(0);
        }
        strikes::end(self.ram, self.actor)?;
        self.play(122, 0)?;
        strikes::guard(self.ram, self.actor, false)?;
        self.phase(4)?;
        self.heavy_finish(50)
    }

    fn volley(&mut self, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                if resume == 0 {
                    self.start_boss_attack()?;
                    self.write(TIMER, 0u32)?;
                    self.write(FRAMES, 0i16)?;
                    return self.call_out(SOUND, 0xcac);
                }
                self.play(123, 8)?;
                self.phase(1)?;
                return self.motion_events(11);
            }
            1 => {
                if resume == 0 {
                    return self.motion_events(11);
                }
                if resume == PLAY {
                    if !self.has(FLAGS, ENDED)? {
                        return Ok(0);
                    }
                    return self.call_out(SOUND, 0xcad);
                }
                self.play(124, 0)?;
                self.phase(2)?;
            }
            2 => {}
            3 | 4 => return self.volley_exit(),
            _ => return Ok(0),
        }
        let timer = self.read::<i16>(TIMER)?;
        if resume != SHOTS {
            self.heavy_turn(0.1)?;
            if timer % 10 == 0 {
                return Ok(SHOTS);
            }
        }
        self.write(TIMER, timer.wrapping_add(1))?;
        if timer < if self.scene.pal != 0 { 50 } else { 60 } {
            return Ok(0);
        }
        self.phase(3)?;
        self.volley_exit()
    }

    fn volley_exit(&mut self) -> Result<u32> {
        if self.read::<i16>(PHASE)? == 3 {
            self.play(125, 0)?;
            self.phase(4)?;
        }
        self.heavy_finish(52)
    }

    fn whirl_spark(&mut self) -> Result<u32> {
        let mut point = self.read::<[f32; 4]>(MODEL + 144)?;
        point[1] = self.read(36)?;
        self.heavy_spark(point, 0)
    }

    fn whirl_end(&mut self, resume: u32, interval: i32) -> Result<u32> {
        if resume == 0 {
            return self.motion_events(10);
        }
        let frame = self.read::<i32>(FRAME)?;
        if frame < 90 && frame % interval == 0 && resume == PLAY {
            return self.whirl_spark();
        }
        if frame >= 90 && self.read::<u32>(EFFECT)? != 0 {
            return Ok(STOP_RING);
        }
        self.heavy_finish(50)
    }

    fn whirl(
        &mut self,
        h: &Heavy,
        actors: &mut Actors,
        air: &mut Air,
        mut resume: u32,
    ) -> Result<u32> {
        let pal = self.scene.pal != 0;
        let interval = if pal { 6 } else { 8 };
        let frame = self.read::<i32>(FRAME)?;
        match self.read::<i16>(PHASE)? {
            0 => {
                self.start_boss_attack()?;
                self.write(TIMER, 0u32)?;
                self.write(PASS, 0u32)?;
                self.play(117, 8)?;
                strikes::guard(self.ram, self.actor, true)?;
                self.phase(1)?;
                return Ok(0);
            }
            1 => {
                if resume == 0 {
                    match frame {
                        45 | 60 => return self.call_out(SOUND, 62),
                        58 => return Ok(START_RING),
                        _ => {}
                    }
                }
                if !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
                self.play(118, 0)?;
                self.write(DAMAGE, 5f32)?;
                self.write(IMPACT, 5i16)?;
                self.phase(2)?;
                return self.call_out(SOUND, 0xcae);
            }
            2 => {
                if resume == SOUND && self.scene.args[0] == 0xcae {
                    resume = 0;
                }
                if frame % interval == 0 {
                    if resume == 0 {
                        return self.whirl_spark();
                    }
                    if resume == SPARK && frame % (interval * 2) == 0 {
                        let mut point = glam::Vec3::from_slice(&self.scene.point);
                        point.y -= self.rng.unit() * 90. + 80.;
                        let strength = self.rng.unit() * 3. + 6.;
                        if h.wind != 0 {
                            air.emit(point, strength, 200., 12.);
                        }
                    }
                }
                if frame % 10 == 0 && resume != SOUND {
                    return self.call_out(SOUND, 62);
                }
                target::turn_toward(self.ram, self.actor, pal)?;
                let step = self.read::<i16>(STEP)?;
                if step % 8 == 0 {
                    self.heavy_contact(h, actors, 1)?;
                }
                let step = step.wrapping_add(1);
                if step < if pal { 50 } else { 60 } {
                    self.write(STEP, step)?;
                    return Ok(0);
                }
                self.write(STEP, 0i16)?;
                self.write(SLIDE, if pal { 24f32 } else { 20f32 })?;
                self.phase(3)?;
                resume = 0;
            }
            3 => {}
            4 => return self.whirl_end(resume, interval),
            _ => return Ok(0),
        }
        let timer = self.read::<i16>(TIMER)?;
        if resume != SPARK {
            if frame % 10 == 0 && resume == 0 {
                return self.call_out(SOUND, 62);
            }
            if timer % 8 == 0 {
                self.heavy_contact(h, actors, 1)?;
            }
            self.slide_forward(self.read(SLIDE)?)?;
            if frame % interval == 0 {
                return self.whirl_spark();
            }
        }
        if timer < if pal { 25 } else { 30 } {
            self.write(TIMER, timer.wrapping_add(1))?;
            return Ok(0);
        }
        self.write(TIMER, 0i16)?;
        let pass = self.read::<u32>(PASS)?.wrapping_add(1);
        self.write(PASS, pass)?;
        if pass < 2 {
            self.phase(2)?;
            return Ok(0);
        }
        strikes::end(self.ram, self.actor)?;
        self.play(119, 0)?;
        strikes::guard(self.ram, self.actor, false)?;
        self.phase(4)?;
        self.whirl_end(0, interval)
    }

    pub(in crate::actors::player) fn heavy_attack(
        &mut self,
        service: u32,
        resume: u32,
        actors: &mut Actors,
        air: &mut Air,
    ) -> Result<u32> {
        let h: Heavy = self.ram.read(self.scene.args[1])?;
        match service {
            op::ReadBs03Guard => {
                let guard = self.scene.enemies == 0 && self.rng.below(100) < 75;
                self.write(HELD, if guard { B } else { 0 })?;
                Ok(0)
            }
            op::PlayFourAttackEvents => {
                if resume == 0 {
                    self.four_events()
                } else {
                    Ok(0)
                }
            }
            op::Bs03Special..=op::Bs03Attack59 => self.bs03_strike(service, &h, resume),
            op::Bs04Strike => self.heavy_strike(&h, resume),
            op::SelectBs04Attack => {
                if resume == 0 {
                    let volley = self.has(HELD, RIGHT)?
                        && chain::directional(self.ram, self.actor, self.scene.args[2] != 0)?;
                    self.write(UPDATE, if volley { h.volley } else { h.strike })?;
                }
                if self.read::<u32>(UPDATE)? == h.volley {
                    self.volley(resume)
                } else {
                    self.heavy_strike(&h, resume)
                }
            }
            op::Bs04Volley => self.volley(resume),
            op::Bs04Charge => self.charge(&h, actors, resume),
            op::Bs04Whirl => self.whirl(&h, actors, air, resume),
            _ => unreachable!(),
        }
    }
}
