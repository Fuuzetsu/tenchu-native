//! Civilian reactions. Voice selection advances the same random stream
//! as escape decisions, including the two cues possible on a watch tick.
use super::*;
use crate::enemy::{facing, focus};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_3};

const INHIBIT: u32 = 0x10000;
const BLOCKED: u32 = 1330;
const TARGET: u32 = 1268;
const DISTANCE: u32 = 1264;

struct Civilian {
    movement: Movement,
    stage: u32,
    alert: u16,
    combat: u32,
    distance: f32,
    sounds: [u32; 2],
    sight: bool,
}

impl Civilian {
    fn start(&mut self, ram: &mut Memory<'_>, actor: u32) -> Result<u32> {
        if self.combat & CHANGING != 0 {
            return Ok(0);
        }
        if self.combat & VISIBLE == 0 {
            self.alert = 2;
        } else if facing(ram, actor, FRAC_PI_2)? {
            target::turn_toward(ram, actor, self.movement.pal)?;
            self.alert = 8;
        }
        self.movement.phase = 0;
        self.movement.time = 0;
        Ok(ALERT_INPUT)
    }

    fn obstacle(&mut self, ram: &mut Memory<'_>, actor: u32, buttons: u32) -> Result<u32> {
        if ram.read::<u32>(actor + 796)? & 0x8000 == 0 {
            ram.write(actor + BLOCKED, bytes_of(&0i16))?;
        } else if !focus::glancing(ram, actor)? {
            let count = ram.read::<i16>(actor + BLOCKED)?;
            ram.write(actor + BLOCKED, bytes_of(&count.wrapping_add(1)))?;
            if count > 30 {
                ram.write(actor + BLOCKED, bytes_of(&0i16))?;
                let target = ram.read::<u32>(actor + TARGET)?;
                let delta = ram.read::<f32>(target + 36)? - ram.read::<f32>(actor + 36)?;
                if delta > -350. && ram.read::<u32>(target + 800)? & 0x200 == 0 {
                    return Ok(buttons | u32::from(Pad::A));
                }
                self.sight = true;
            }
        }
        Ok(buttons)
    }
}

impl<S: ReadAt> Host<S> {
    fn watch_civilian(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        c: &mut Civilian,
    ) -> Result<u32> {
        let mut buttons = 0;
        let m = &mut c.movement;
        let cooldowns = c.stage + 0x2b0;
        if m.phase == 0 {
            c.sounds[0] = self.voice(ram, [actor, 17, cooldowns, 0])?;
            m.time = self.rng.below(10) + 480;
            m.phase = 1;
        }
        if m.phase == 1 {
            if ram.read::<f32>(actor + 1260)? > c.distance + 200. {
                m.time = 0;
            }
            if c.distance < 800. {
                m.time = m.time.wrapping_sub(6)
            }
            if m.tick() < 0 && c.combat & CHANGING == 0 {
                c.sounds[1] = self.voice(ram, [actor, 0, cooldowns, 0])?;
                c.alert = 8;
                buttons = ALERT_INPUT;
                m.phase = 0;
            }
        }
        if ram.read::<u16>(c.stage + 0x29a)? == 8 {
            if c.combat & CHANGING == 0 {
                buttons = ALERT_INPUT;
                m.phase = 0;
                if c.combat & VISIBLE != 0 {
                    c.alert = 8;
                } else {
                    c.alert = 2;
                    m.time = 0;
                }
            }
        } else if c.combat & VISIBLE != 0 {
            target::turn_toward(ram, actor, m.pal)?;
        } else {
            c.alert = 0;
            m.phase = 0;
            buttons = 0;
        }
        Ok(buttons)
    }

    fn civilian_search(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        c: &mut Civilian,
    ) -> Result<u32> {
        if c.combat & INHIBIT != 0 {
            return Ok(0);
        }
        let m = &mut c.movement;
        match m.phase {
            0 => {
                m.time = self.rng.below(120) + 180;
                ram.write(actor + STEP, bytes_of(&0i32))?;
                m.phase = 1;
            }
            1 => {}
            2 => return Ok(0),
            _ => {
                m.phase = 1;
                return Ok(0);
            }
        }
        if ram.read::<u16>(c.stage + 0x29a)? != 8 && m.tick() <= 0 {
            if c.combat & CHANGING != 0 {
                return Ok(0);
            }
            c.alert = 0;
            m.phase = 0;
            flags(ram, actor + FLAGS, STARTED, 0)?;
            ram.write(actor + INDEX, bytes_of(&0u16))?;
            flags(ram, actor + COMBAT, 0x80000, 0)?;
            return Ok(ALERT_INPUT);
        }
        if c.combat & VISIBLE != 0 {
            c.alert = 8;
            m.phase = 0;
        }
        if ram.read::<u32>(actor + 796)? & 0x8000 != 0 {
            if self.patrol_jump(ram, actor)? {
                return Ok(Pad::A.into());
            }
            m.time = m.duration(self.rng.below(23) + 45);
            m.input = side(&mut self.rng);
            return Ok(0);
        }
        let step = ram.read::<i32>(actor + STEP)?;
        let next = if step <= 0 {
            m.input = match self.rng.below(5) {
                3 => Pad::RIGHT.into(),
                4 => Pad::LEFT.into(),
                _ => 0,
            };
            self.rng.below(90) + 60
        } else {
            step - 1
        };
        ram.write(actor + STEP, bytes_of(&next))?;
        Ok(m.input)
    }

    fn civilian_threat(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        c: &mut Civilian,
    ) -> Result<u32> {
        let m = &mut c.movement;
        if c.combat & INHIBIT == 0 {
            if m.phase == 0 {
                m.time = self.rng.below(5) + 10;
                m.phase = 1;
            }
            if m.phase == 1 && m.tick() <= 0 {
                if c.combat & VISIBLE == 0 {
                    c.alert = 2;
                    m.time = 0;
                    m.phase = 0;
                } else if focus::rank(
                    ram,
                    actor,
                    c.stage + 0x200,
                    self.tools.tweaks.independent_attacks,
                )? {
                    c.alert = 8;
                    c.sounds[0] = self.voice(ram, [actor, 1, c.stage + 0x2b0, 0])?;
                    m.phase = 0;
                }
            }
        }
        if c.combat & VISIBLE != 0 {
            target::turn_toward(ram, actor, m.pal)?;
        }
        Ok(0)
    }

    fn civilian_escape(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        c: &mut Civilian,
    ) -> Result<u32> {
        if c.combat & INHIBIT != 0 {
            return Ok(0);
        }
        let m = &mut c.movement;
        if c.combat & VISIBLE == 0 {
            m.phase = 0;
            c.alert = 2;
            m.time = 0;
            return Ok(0);
        }
        let other = ram.read::<u32>(actor + TARGET)?;
        match m.phase {
            0 | 1 => {
                if m.phase == 0 {
                    ram.write(actor + 1278, bytes_of(&0i16))?;
                    m.phase = 1;
                }
                if c.distance < 300. {
                    m.phase = 10;
                    return Ok(0);
                }
                let choice = self.rng.below(100);
                if choice > 80 {
                    m.time = self.rng.below(120) + 60;
                    m.phase = 20;
                } else if choice > 60 {
                    m.phase = 30;
                    m.time = self.rng.below(180) + 120;
                    m.input = Pad::DOWN.into();
                    target::turn_toward(ram, actor, m.pal)?;
                } else {
                    c.sounds[0] = self.voice(ram, [actor, 4, c.stage + 0x2b0, 0])?;
                    m.time = self.rng.below(180) + 900;
                    m.phase = 45;
                }
            }
            10 => {
                let choice = self.rng.below(100);
                if choice > 90 {
                    m.time = self.rng.below(120) + 60;
                    m.phase = 20;
                } else if choice > 80 {
                    m.time = self.rng.below(180) + 120;
                    m.input = Pad::DOWN.into();
                    m.phase = 30;
                } else if choice > 70 {
                    m.time = self.rng.below(180) + 180;
                    m.phase = 40;
                } else {
                    let hurt = ram.read::<f32>(actor + 80)? > ram.read::<f32>(actor + 72)?;
                    if hurt == (choice > 60) {
                        m.time = self.rng.below(180) + 600;
                        m.phase = 50;
                    } else {
                        let [x, z] = target::delta(ram, other + 32, actor + 32)?;
                        ram.write(actor + HEADING, bytes_of(&wrap(x.atan2(z))))?;
                        return Ok(0x2000000);
                    }
                }
            }
            20 | 30 => {
                if m.tick() <= 0 {
                    m.phase = 10;
                    return Ok(0);
                }
                let back = m.phase == 30;
                if !back && c.distance < 200. {
                    m.phase = 10;
                }
                target::approach(ram, actor, other, if back { PI } else { FRAC_PI_3 }, m.pal)?;
                if back {
                    return Ok(m.input);
                }
            }
            45 if c.distance < 300. => m.phase = 10,
            40 | 45 | 50 => {
                if m.tick() <= 0 {
                    m.phase = 0;
                    return Ok(0);
                }
                let walk = m.phase == 40;
                if walk || facing(ram, actor, 2.9670599)? {
                    target::turn_away(ram, actor, m.pal)?;
                }
                return c.obstacle(
                    ram,
                    actor,
                    if walk { UP | u32::from(Pad::BLACK) } else { UP },
                );
            }
            _ => ram.write(actor + 324, bytes_of(&0f32))?,
        }
        Ok(0)
    }

    pub(in crate::enemy) fn civilian(
        &mut self,
        ram: &mut Memory<'_>,
        service: u32,
        [actor, context, out, resume]: [u32; 4],
    ) -> Result<u32> {
        if resume != 0 {
            flags(
                ram,
                actor + COMBAT,
                VISIBLE,
                if resume == 2 { VISIBLE } else { 0 },
            )?;
            return Ok(0);
        }
        let [stage, pal] = ram.read::<[u32; 2]>(context)?;
        let mut c = Civilian {
            movement: Movement::read(ram, actor, pal != 0)?,
            stage,
            alert: ram.read(actor + ALERT)?,
            combat: ram.read(actor + COMBAT)?,
            distance: ram.read(actor + DISTANCE)?,
            sounds: [0xffff; 2],
            sight: false,
        };
        let buttons = match service {
            op::CivilianStart => c.start(ram, actor)?,
            op::CivilianWatch => self.watch_civilian(ram, actor, &mut c)?,
            op::CivilianSearch => self.civilian_search(ram, actor, &mut c)?,
            op::CivilianThreat => self.civilian_threat(ram, actor, &mut c)?,
            op::CivilianFlee => self.civilian_escape(ram, actor, &mut c)?,
            _ => unreachable!(),
        };
        c.movement.save(ram, actor)?;
        ram.write(actor + ALERT, bytes_of(&c.alert))?;
        ram.write(
            out,
            bytes_of(&[c.sounds[0], c.sounds[1], u32::from(c.sight)]),
        )?;
        Ok(buttons)
    }
}
