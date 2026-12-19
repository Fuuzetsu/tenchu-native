//! Wrath of Heaven. Both prayers spend all but one health point.
//! Rikimaru binds a single victim. Ayame can continue into another dash.
mod victim;
use super::*;
use crate::{
    actors::{actor_damage_category, health, stealth},
    effects::wrath::Wrath,
    pool::Pool,
    tasks::Tasks,
};
use std::f32::consts::PI;
pub(super) use victim::{CUT, DAMAGE, damage, land};

const SHOT: u32 = 772;
const RELEASE: u32 = 766;
const TIMER: u32 = 1212;
const ACTION: u32 = 808;
const SUBJECT: u32 = 1160;
const TARGET: u32 = 1164;
const COMBAT: u32 = 1228;
const ENEMY: u32 = 1268;
const DECAY: u32 = 884;
const SLIDE: u32 = 892;
const CHARGE: u32 = 924;
const FRAME: u32 = MODEL + 96;
const POSITION: u32 = MODEL + 112;
const DETAIL: u32 = MODEL + 380;
const REFRESH: u32 = 17;
const CHIME: u32 = 75;

pub(super) struct Effects<'a> {
    pub wrath: &'a mut Wrath,
    pub pool: &'a mut Pool,
    pub tasks: &'a mut Tasks,
}

fn first_target(ram: &Memory<'_>, actor: u32, bodies: &[u32]) -> Result<u32> {
    let radius = ram.read::<f32>(actor + 64)? + 500.;
    let [x, y, z] = ram.read::<[f32; 3]>(actor + 32)?;
    for &body in bodies {
        if body == 0
            || !matches!(ram.read::<i16>(body+132)?,1..=4|1000..=9999)
            || ram.read::<u32>(body + STATE)? & 0x889480 != 0
            || ram.read::<u32>(body + FLAGS)? & 0x2000 != 0
        {
            continue;
        }
        let [tx, ty, tz] = ram.read::<[f32; 3]>(body + 32)?;
        if (ty - y).abs() > 200. {
            continue;
        }
        let dx = tx - x;
        let dz = tz - z;
        let r = radius + ram.read::<f32>(body + 64)?;
        if dx * dx + dz * dz > r * r {
            continue;
        }
        return Ok(body);
    }
    Ok(0)
}

impl Player<'_, '_> {
    fn cast_wrath(&mut self, fx: &mut Effects<'_>, code: u32) -> Result<()> {
        let [callbacks, split, _] = self.ram.read::<[u32; 3]>(self.scene.args[0])?;
        let data = if code == 40 {
            split
        } else {
            self.actor + ACTION
        };
        fx.wrath.start(
            self.ram,
            fx.pool,
            fx.tasks,
            [code, self.actor + MODEL, data, callbacks],
        )?;
        Ok(())
    }

    fn wrath_second(&self) -> i16 {
        if self.scene.pal != 0 { 50 } else { 60 }
    }

    fn wrath_timer_expired(&mut self) -> Result<bool> {
        let timer = self.read::<i16>(TIMER)?.wrapping_sub(1);
        self.write(TIMER, timer)?;
        Ok(timer < 0)
    }

    fn wrath_move(&mut self) -> Result<()> {
        if (10..=20).contains(&self.read::<i32>(FRAME)?) {
            let limit = if self.scene.pal != 0 { 35. } else { 45. };
            let speed = self.read::<f32>(DECAY)?;
            let step = if speed > limit { limit } else { speed };
            strikes::movement(self.ram, self.actor, self.read(HEADING)?, step)?;
            self.write(DECAY, speed * self.read::<f32>(SLIDE)?)?;
        }
        Ok(())
    }

    fn wrath_prayer(&mut self, ayame: bool, resume: u32, fx: &mut Effects<'_>) -> Result<u32> {
        if self.read::<i16>(PHASE)? == 0 {
            actions::behavior(self.ram, self.actor, 6)?;
            self.write(STATE, 0x100u32)?;
            self.write(CAMERA, 0u32)?;
            if self.has(FLAGS, 16)? {
                actions::release(self.ram, self.actor, false)?;
            }
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(130, 2)?;
            self.cast_wrath(fx, if ayame { 44 } else { 43 })?;
            if ayame {
                self.write(SUBJECT, 0u32)?;
                self.write(TIMER, 0i16)?;
            }
            self.phase(1)?;
            return Ok(0);
        }
        if self.read::<i16>(PHASE)? == 1 {
            if resume == 0 {
                return self.events(self.scene.scripts[if ayame { 45 } else { 65 }]);
            }
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            if !ayame {
                actions::release(self.ram, self.actor, false)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(131, 0)?;
            }
            self.write(84, self.read::<f32>(72)?)?;
            self.write(72, 1f32)?;
            self.wrath_health(ayame)?;
            if ayame {
                self.cast_wrath(fx, 41)?;
                self.play(131, 0)?;
                self.change(COMBAT, 0, 64)?;
                self.start_ayame_dash()?;
            } else {
                self.write(DECAY, 33f32)?;
                self.write(SLIDE, 0.98f32)?;
                self.phase(2)?;
            }
            return Ok(0);
        }
        if ayame {
            return self.ayame_dash(resume, fx);
        }
        if resume == 0 {
            let phase = self.read::<i16>(PHASE)?;
            if !matches!(phase, 2 | 3) {
                return Ok(0);
            }
            if phase == 2 && self.read::<i32>(FRAME)? >= 10 {
                self.cast_wrath(fx, 41)?;
                self.phase(3)?;
            }
            self.wrath_move()?;
            return self.events(self.scene.scripts[66]);
        }
        if self.has(FLAGS, ENDED)? {
            actions::release(self.ram, self.actor, false)?;
            self.rest(0)?;
        }
        Ok(0)
    }

    fn start_ayame_dash(&mut self) -> Result<()> {
        self.write(DECAY, 80f32)?;
        self.write(SLIDE, 0.82f32)?;
        self.write(FRAMES, 0i16)?;
        self.phase(3)
    }

    fn next_ayame_dash(&mut self) -> Result<()> {
        self.play(171, 0)?;
        self.write(ENEMY, 0u32)?;
        let count = self.read::<i16>(TIMER)?.wrapping_add(1);
        self.write(TIMER, count)?;
        if count < 5 && self.read::<i16>(FRAMES)? != 0 {
            let target = first_target(self.ram, self.actor, self.bodies.roster().1)?;
            if target != 0 {
                self.write(ENEMY, target)?;
                let [x, _, z] = self.read::<[f32; 3]>(600)?;
                let [tx, _, tz] = self.ram.read::<[f32; 3]>(target + 32)?;
                self.write(HEADING, wrap((x - tx).atan2(z - tz)))?;
            }
        }
        if self.read::<u32>(ENEMY)? != 0 {
            self.phase(2)?;
            self.write(FRAMES, 0i16)?;
        } else {
            self.phase(if self.read::<u32>(SUBJECT)? != 0 {
                5
            } else {
                4
            })?;
        }
        strikes::end(self.ram, self.actor)?;
        strikes::visibility(self.ram, self.actor + MODEL, true, false)
    }

    fn ayame_dash(&mut self, resume: u32, fx: &mut Effects<'_>) -> Result<u32> {
        let ended = self.has(FLAGS, ENDED)?;
        match self.read::<i16>(PHASE)? {
            2 if ended => {
                self.play(131, 0)?;
                self.change(COMBAT, 0, 64)?;
                self.cast_wrath(fx, 41)?;
                self.start_ayame_dash()?;
            }
            3 if resume == 0 => {
                self.wrath_move()?;
                let contact = self.read::<u32>(140)?;
                if contact != 0
                    && actor_damage_category(self.ram.read(contact + 132)?)
                    && self.ram.read::<u32>(contact + STATE)? & 0x80000 == 0
                {
                    self.write(FRAMES, 1i16)?;
                }
                return self.events(self.scene.scripts[69]);
            }
            3 if ended => self.next_ayame_dash()?,
            4 if ended => {
                self.play(172, 0)?;
                self.phase(7)?;
            }
            5 if ended => {
                self.write(CAMERA, 49u32)?;
                self.write(SHOT, 12u32)?;
                self.play(98, 0)?;
                self.change(MOTION, 0, 1)?;
                self.write(CHARGE, 60f32)?;
                self.phase(6)?;
            }
            6 => {
                let time = self.read::<f32>(CHARGE)? - 1.;
                self.write(CHARGE, time)?;
                if time < 0. {
                    self.play(172, 0)?;
                    self.change(COMBAT, 64, 0)?;
                    self.change(MOTION, 1, 0)?;
                    self.phase(7)?;
                }
            }
            7 if ended => {
                actions::release(self.ram, self.actor, false)?;
                self.rest(0)?;
            }
            _ => {}
        }
        Ok(0)
    }

    fn wrath_charge(&mut self, resume: u32, fx: &mut Effects<'_>) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                self.write(CAMERA, 49u32)?;
                self.write(SHOT, 11u32)?;
                self.write(STATE, 64u32)?;
                actions::behavior(self.ram, self.actor, 6)?;
                self.write(DETAIL, [0u8; 2])?;
                let subject = self.read::<u32>(SUBJECT)?;
                let [x, _, z] = self.ram.read::<[f32; 3]>(subject + 32)?;
                self.write(POSITION, x)?;
                self.write(POSITION + 8, z)?;
                target::rotate(self.ram, self.actor, PI)?;
                self.change(FLAGS, 0, 0x400020)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(171, 0)?;
                strikes::end(self.ram, self.actor)?;
                strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
                self.change(COMBAT, 0, 64)?;
                self.change(MOTION, 1, 0)?;
                self.write(906, 0i16)?;
                stealth::link(self.ram, self.actor, subject)?;
                self.phase(1)?;
            }
            1 if resume == CHIME => self.phase(2)?,
            1 if self.has(FLAGS, ENDED)? => {
                self.cast_wrath(fx, 42)?;
                self.play(172, 0)?;
                self.write(TIMER, self.wrath_second() * 2)?;
                return Ok(CHIME);
            }
            2 if resume == REFRESH => {
                self.write(SHOT, 12u32)?;
                self.change(FLAGS, 0x400000, 0)?;
                self.phase(3)?;
            }
            2 => {
                if resume == 0 && self.read::<i16>(TIMER)? == self.wrath_second() {
                    return Ok(CHIME);
                }
                if self.wrath_timer_expired()? {
                    self.change(MOTION, 0, 1)?;
                    self.play(98, 0)?;
                    stealth::unpair(self.ram, self.actor)?;
                    return Ok(REFRESH);
                }
            }
            3 if self.has(FLAGS, ENDED)? => {
                self.write(TIMER, self.wrath_second())?;
                self.phase(4)?;
            }
            4 if self.wrath_timer_expired()? => {
                self.change(COMBAT, 64, 0)?;
                actions::release(self.ram, self.actor, false)?;
                self.rest(16)?;
            }
            _ => {}
        }
        Ok(0)
    }

    pub(super) fn wrath(&mut self, service: u32, resume: u32, mut fx: Effects<'_>) -> Result<u32> {
        match service {
            op::WrathPrayer | op::AyameWrath => {
                self.wrath_prayer(service == op::AyameWrath, resume, &mut fx)
            }
            op::WrathCharge => self.wrath_charge(resume, &mut fx),
            op::WrathVictim | op::AyameWrathVictim => {
                self.wrath_victim(service == op::AyameWrathVictim, resume, &mut fx)
            }
            _ => unreachable!(),
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn dash_target_uses_body_order_and_inclusive_contact_limits() -> Result<()> {
    let mut bytes = vec![0; 8192];
    let mut ram = Memory(&mut bytes);
    let [actor, a, b, c] = [0, 2048, 4096, 6144];
    for id in [actor, a, b, c] {
        ram.write(id + 64, bytes_of(&25f32))?;
        ram.write(id + 132, bytes_of(&1000i16))?;
    }
    ram.write(a + STATE, bytes_of(&0x80000u32))?;
    ram.write(b + 32, bytes_of(&[550f32, 200., 0.]))?;
    assert_eq!(first_target(&ram, actor, &[a, b, c])?, b);
    ram.write(b + FLAGS, bytes_of(&0x2000u32))?;
    assert_eq!(first_target(&ram, actor, &[a, b, c])?, c);
    ram.write(c + 132, bytes_of(&999i16))?;
    assert_eq!(first_target(&ram, actor, &[a, b, c])?, 0);
    Ok(())
}
