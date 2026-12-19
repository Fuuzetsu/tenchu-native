//! EM09 registers one embedded sphere, sampling a different point
//! of the growing trail on successive ticks for a full second.
use super::*;
use crate::{actors::Actors, bodies::shot::spirit, pool::Pool, tasks::Tasks};

const BODY: u32 = 952;
const TRAIL: u32 = 1388;
const TIMER: u32 = WORK + 52;
use crate::effects::spirit as mist;
const REGISTER: u32 = 62;

impl Player<'_, '_> {
    fn em09_start(&mut self) -> Result<()> {
        self.start_strike()?;
        self.write(TIMER, [0i16; 2])?;
        self.write(FRAMES, 0i16)
    }

    fn cast_pose(&mut self, clip: u32, phase: i16) -> Result<()> {
        actions::release(self.ram, self.actor, false)?;
        strikes::anchors(self.ram, self.actor)?;
        self.play(clip, 8)?;
        self.phase(phase)
    }

    pub(super) fn em09_cast(
        &mut self,
        resume: u32,
        actors: &mut Actors,
        tasks: &mut Tasks,
        pool: &mut Pool,
    ) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if !(0..=3).contains(&phase) {
            return Ok(0);
        }
        if phase == 0 {
            self.em09_start()?;
            self.cast_pose(119, 1)?;
        }
        if phase <= 1 {
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            self.cast_pose(120, 2)?;
        }
        if phase <= 2 && self.read::<i32>(MODEL + 96)? > 10 {
            if resume == 0 {
                let id = spirit::cloud(
                    self.ram,
                    self.actor,
                    self.scene.args[0],
                    actors.serial(),
                    tasks,
                    pool,
                )?;
                return self.call_out(REGISTER, id);
            }
            self.phase(3)?;
        }
        if self.has(FLAGS, ENDED)? {
            self.clear_strike()?;
            actions::release(self.ram, self.actor, false)?;
            self.finish(50)?;
        }
        Ok(0)
    }

    pub(super) fn em09_trail(
        &mut self,
        resume: u32,
        actors: &mut Actors,
        tasks: &mut Tasks,
        pool: &mut Pool,
    ) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => {
                self.em09_start()?;
                let goal = spirit::trail(self.ram, self.actor, self.actor + BODY, actors.serial())?;
                self.write(WORK, goal)?;
                self.play(116, 8)?;
                self.phase(1)?;
                return Ok(0);
            }
            1 => {
                if !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
                let [update, draw, _] = self.scene.args;
                let trail = mist::trail(
                    self.ram,
                    tasks,
                    pool,
                    self.actor + MODEL,
                    self.read(WORK)?,
                    [update, draw],
                )?;
                self.write(TRAIL, trail)?;
                self.play(117, 8)?;
                self.phase(2)?;
                return Ok(bs10::REGISTER);
            }
            2 => self.phase(3)?,
            3 | 4 => {}
            _ => return Ok(0),
        }
        if phase <= 3 {
            if resume != bs10::EXPIRE {
                let trail = self.read::<u32>(TRAIL)?;
                let timer = self.read::<i16>(TIMER)?;
                if trail != 0 {
                    self.write(BODY + 32, mist::point(self.ram, trail, timer)?)?;
                }
                let timer = timer.wrapping_add(1);
                self.write(TIMER, timer)?;
                if timer < 60 {
                    return Ok(0);
                }
                if trail != 0 {
                    mist::retract(self.ram, trail)?;
                    self.write(TRAIL, 0u32)?;
                    return Ok(bs10::EXPIRE);
                }
            }
            self.play(118, 8)?;
            self.phase(4)?;
        }
        if self.has(FLAGS, ENDED)? {
            self.clear_strike()?;
            self.finish(52)?;
        }
        Ok(0)
    }
}
