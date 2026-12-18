//! Barrier hits keep the original contact for the first animation but
//! replace the source with the victim for airborne movement.
use super::*;

const BARRIER_HIT: u32 = 50;
const VOICE: u32 = 27;
const CATEGORY: u32 = WORK + 20;

impl Player<'_, '_> {
    fn barrier_launch(&mut self) -> Result<()> {
        self.change(MOTION, 0, 1)?;
        self.begin_hit(true)?;
        self.write(STATE, 0x11200u32)?;
        self.write(SOURCE, self.actor)?;
        self.write(LAUNCH, [30u32, 31, 43, 44])?;
        self.write(KNOCKED_DOWN, 1u32)?;
        self.write(DROP_ACCELERATION, [1f32, 15., 6., 0.92])?;
        self.write(DRIFT, 0f32)?;
        self.write(LANDING_ACTION, self.scene.args[0])?;
        self.write(POST, self.scene.args[1])?;
        self.write(launch::LAUNCH_HEADING, self.read::<f32>(HEADING)?)?;
        self.write(LANDING_PHASE, 0i32)?;
        self.change(COMBAT, 0, 8)?;
        self.phase(3)
    }

    fn barrier_flags(&mut self) -> Result<()> {
        self.change(FLAGS, IN_EVENT, 0xa0)?;
        self.write(REACTION_DELAY, 0i16)
    }

    fn begin_barrier(&mut self, timed: bool) -> Result<u32> {
        let source = self.read(SOURCE)?;
        self.restore_heading()?;
        actions::behavior(self.ram, self.actor, 6)?;
        self.write(CAMERA, 0i32)?;
        if !timed {
            self.change(FLAGS, 0x1000, 0)?;
            strikes::end(self.ram, self.actor)?;
            if self.has(COMBAT, 0x8000)? && self.read::<u16>(MODEL + 216)? != 15 {
                strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
            }
            strikes::guard(self.ram, self.actor, false)?;
        }
        let (clip, voice, blend) = if self.has(STATE, 0x200)? {
            self.barrier_launch()?;
            (29, 10, 0)
        } else {
            self.begin_hit(false)?;
            self.write(STATE, 0x10000u32)?;
            self.phase(1)?;
            if timed {
                (162, 9, 3)
            } else {
                self.change(MOTION, 0, 1)?;
                (162, 10, 10)
            }
        };
        if timed {
            self.barrier_flags()?;
        }
        self.write(HEADING - 4, 0f32)?;
        self.write(84, self.read::<f32>(72)?)?;
        self.react_from(source, BARRIER_HIT, clip, voice, 0, blend)
    }

    fn repeat_barrier(&mut self) -> Result<u32> {
        if self.read::<f32>(MODEL + 84)? > self.read::<f32>(MODEL + 88)? * 0.8 {
            let source = self.read::<u32>(144)?;
            if source != 0
                && self.read::<i8>(138)? != 0
                && self.ram.read::<u32>(source + 148)? & 0x20 != 0
            {
                self.write(DELAY, 1i16)?;
            }
            if self.read::<i16>(CATEGORY)? == 10059 {
                self.write(DELAY, 1i16)?;
                self.write(CATEGORY, 0i16)?;
            }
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
            if self.read::<i16>(DELAY)? != 0 {
                actions::start(self.ram, self.actor)?;
                self.play(163, 0)?;
                return self.call_out(VOICE, 8);
            }
            self.change(FLAGS, 32, 0)?;
            self.change(MOTION, 1, 0)?;
            self.change(STATE, 0x10000, 0)?;
            actions::release(self.ram, self.actor, true)?;
            self.finish(17)?;
        }
        Ok(0)
    }

    pub(in crate::actors::player) fn hit_barrier(
        &mut self,
        timed: bool,
        resume: u32,
    ) -> Result<u32> {
        match (self.read::<i16>(PHASE)?, resume) {
            (_, BARRIER_HIT) => {
                if !timed {
                    self.barrier_flags()?;
                }
                self.channel(0, 3, 1)?;
                self.channel(1, 5, 1)?;
                if !timed {
                    self.write(DELAY, 0i16)?;
                }
            }
            (_, VOICE) => self.write(DELAY, 0i16)?,
            (0, _) => return self.begin_barrier(timed),
            (1, _) if self.has(FLAGS, ENDED)? => {
                if !timed {
                    actions::start(self.ram, self.actor)?;
                }
                self.play(163, 0)?;
                self.phase(2)?;
                if !timed {
                    return self.repeat_barrier();
                }
            }
            (2, _) if timed => {
                if self.ram.read::<i16>(self.read::<u32>(SOURCE)? + 196)? < 0 {
                    self.change(STATE, 0x1000, 0)?;
                    self.finish(17)?;
                }
            }
            (2, _) => return self.repeat_barrier(),
            (3, _) => return Ok(LAND),
            _ => {}
        }
        Ok(0)
    }
}
