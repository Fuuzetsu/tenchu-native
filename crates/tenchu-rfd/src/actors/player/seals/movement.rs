//! While hidden, lock-on uses a projected body position. Wall clipping
//! operates on the stage destination, accumulating only the accepted step.
use super::*;

const SPEED: u32 = WORK;
const DIRECTION: u32 = WORK + 8;
const OFFSET: u32 = WORK + 12;
const DESTINATION: u32 = WORK + 16;
const DISPLACEMENT: u32 = WORK + 32;
const FACING: u32 = WORK + 48;
const TRIGGER: u32 = WORK + 52;
const CLIP: u32 = 98;

impl Player<'_, '_> {
    fn project_warp(&mut self) -> Result<u32> {
        let point = self.world + std::mem::offset_of!(Scene, point) as u32;
        let body = self.read::<Point>(32)?;
        let delta = self.read::<Point>(DISPLACEMENT)?;
        let origin: Point = std::array::from_fn(|i| body[i] + delta[i]);
        self.ram.write(point, bytes_of(&origin))?;
        target::request(
            self.ram,
            self.bodies,
            op::WarpAim,
            [
                self.actor,
                0.10471976f32.to_bits(),
                self.actor + FACING,
                point,
            ],
        )?;
        let angle = wrap(self.read::<f32>(OFFSET)? + self.read::<f32>(FACING)?);
        let speed = self.read::<f32>(SPEED)?;
        let step = [-angle.sin() * speed, 0., -angle.cos() * speed, 0.];
        self.write(SPEED, speed * 0.96)?;
        self.ram.write(point, bytes_of(&step))?;
        Ok(CLIP)
    }

    fn move_hidden(&mut self, resume: u32) -> Result<u32> {
        match resume {
            SOUND => {
                self.change(FLAGS, 0x2000, 0)?;
                self.phase(2)?;
                actions::start(self.ram, self.actor)?;
            }
            CLIP => {
                for base in [DESTINATION, DISPLACEMENT] {
                    let mut p = self.read::<[f32; 3]>(base)?;
                    for (v, d) in p.iter_mut().zip(self.scene.point) {
                        *v += d;
                    }
                    self.write(base, p)?;
                }
                if self.has(FLAGS, ENDED)? {
                    let p = self.read::<Point>(DESTINATION)?;
                    self.write(STAGE_POSITION, [p; 2])?;
                    self.write(POSITION, p)?;
                    self.write(HEADING, self.read::<f32>(FACING)?)?;
                    self.play(120, 8)?;
                    return self.call_out(SOUND, 0xd5d);
                }
            }
            _ => return self.project_warp(),
        }
        Ok(0)
    }

    fn after_warp(&mut self) -> Result<u32> {
        if self.read::<i32>(FRAME)? >= 32 && !self.has(STATE, 0x200)? {
            self.change(FLAGS, 0x20, 0)?;
            let held = self.read::<u32>(HELD)?;
            let next = if self.read::<u32>(RECENT)? & (A | B) == A | B {
                Some(57)
            } else if held & RIGHT != 0 && self.read::<i16>(STICK_SPEED)? > 0 && held & A != 0 {
                Some(19)
            } else if self.has(PRESSED, X)? {
                Some(60)
            } else {
                None
            };
            if let Some(next) = next {
                self.action(next)?;
                return Ok(0);
            }
        }
        if actions::step(
            self.ram,
            self.actor,
            op::ActorDrop,
            0.,
            0.2,
            self.scene.pal != 0,
        )? != 0
        {
            actions::finish(self.ram, self.actor)?;
            self.change(FLAGS, 0x2820, 0)?;
            self.change(COMBAT, 0x10040, 0)?;
            self.finish(70)?;
        }
        Ok(0)
    }

    pub(in crate::actors::player) fn seal_move(&mut self, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                if resume != DEPART {
                    actions::behavior(self.ram, self.actor, 0)?;
                    self.write(STATE, 0u32)?;
                    self.write(CAMERA, 0i32)?;
                    self.change(FLAGS, 0, 0x2020)?;
                    self.change(COMBAT, 0, 0x10040)?;
                    self.unanchor()?;
                    self.play(123, 8)?;
                    return Ok(DEPART);
                }
                self.phase(1)?;
                let heading = self.read::<f32>(STICK)?;
                let facing = self.read::<f32>(HEADING)?;
                self.write(DIRECTION, [heading, wrap(heading - facing)])?;
                self.write(TRIGGER, (self.read::<u32>(HELD)? & RIGHT) as u16)?;
                self.write(DESTINATION, self.read::<Point>(STAGE_POSITION)?)?;
                self.write(DISPLACEMENT, [0f32; 4])?;
                self.write(FACING, facing)?;
                self.write(SPEED, 12f32)?;
            }
            1 => return self.move_hidden(resume),
            2 | 3 => {
                if self.read::<i16>(PHASE)? == 2
                    && self.read::<f32>(MOTION_FRAME)? > self.read::<f32>(MODEL + 88)? * 0.5
                {
                    self.change(FLAGS, 0x2000, 0)?;
                    self.phase(3)?;
                }
                return self.after_warp();
            }
            _ => {}
        }
        Ok(0)
    }
}
