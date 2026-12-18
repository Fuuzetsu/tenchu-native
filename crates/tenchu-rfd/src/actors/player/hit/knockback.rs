//! Heavy hits use a decaying horizontal speed. Rising hits evaluate
//! height from the delay counter, including a separate repeat-hit path.
use super::*;

const HEAVY: u32 = 33;
const RISING: u32 = 34;

#[repr(C)]
#[derive(Copy, Clone, Zeroable, Pod)]
struct Reactions {
    heavy: u32,
    rising: u32,
    land_heavy: u32,
    land_front: u32,
    land_rear: u32,
    land_repeat: u32,
    move_repeat: u32,
}

pub(super) fn vertical(
    ram: &mut Memory<'_>,
    a: u32,
    mut speed: f32,
    gravity: f32,
    pal: bool,
) -> Result<f32> {
    let dy = ram.read::<f32>(a + 636)? - speed;
    ram.write(a + 636, bytes_of(&dy))?;
    let limit = if pal { -35. } else { -45. };
    if speed < limit {
        speed = limit;
    }
    speed -= if pal { gravity * 6. / 5. } else { gravity };
    ram.write(a + DROP_SPEED, bytes_of(&speed))?;
    Ok(dy)
}

pub(super) fn motion(ram: &mut Memory<'_>, a: u32, op: u32, pal: bool) -> Result<()> {
    let [gravity, decay, speed, slide] = ram.read::<[f32; 4]>(a + DROP_ACCELERATION)?;
    let yaw = ram.read::<f32>(a + HEADING)?;
    let dy;
    if op == op::MoveHeavy {
        strikes::movement(ram, a, yaw, decay)?;
        ram.write(a + DECAY, bytes_of(&(decay * slide)))?;
        dy = vertical(ram, a, speed, gravity, pal)?;
    } else {
        let frame = ram.read::<i16>(a + DELAY)?;
        let mut time = f32::from(frame);
        if pal {
            time *= 1.2;
        }
        dy = 0. - (speed - gravity * time * time);
        ram.write(a + 636, bytes_of(&dy))?;
        ram.write(a + DELAY, bytes_of(&frame.wrapping_add(1)))?;
        strikes::movement(ram, a, yaw, decay)?;
    }
    if matches!(op, op::MoveHeavy | op::MoveFirst) && dy > 0. {
        flags(ram, a + FLAGS, IN_EVENT, DESCENDING)?;
    } else if op == op::MoveRepeat && dy >= 0. {
        flags(ram, a + FLAGS, 0, DESCENDING)?;
    }
    Ok(())
}

impl Player<'_, '_> {
    fn hit_animation(&mut self, kind: u32, clip: u32, voice: i32, blend: u32) -> Result<u32> {
        let joint = if self.read::<i16>(132)? == 3400 {
            10
        } else {
            1
        };
        self.react(kind, clip, voice, joint, blend)
    }

    fn launch_heavy(&mut self, source: u32, reactions: Reactions) -> Result<u32> {
        self.write(CAMERA, 0i32)?;
        begin(self.ram, self.actor, self.scene.idle, self.scene.enemies)?;
        flame(self.ram, self.actor, source)?;
        self.write(POSITION + 4, self.read::<f32>(STAGE + 4)?)?;
        let front = self.has(COMBAT, FRONT)?;
        let (clip, clips, drift, decay) = if front {
            (35, [36u32, 37, 41, 42], PI, -20f32)
        } else {
            (29, [30, 31, 43, 44], 0., 20.)
        };
        self.write(LAUNCH, clips)?;
        self.write(KNOCKED_DOWN, u32::from(!front))?;
        self.write(DRIFT, drift)?;
        self.write(DECAY, decay)?;
        self.write(LANDING_ACTION, reactions.land_heavy)?;
        self.write(LAUNCH_OFFSET, 0f32)?;
        self.write(DELAY, 0i16)?;
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        let air = self.has(STATE, 0x200)?;
        self.phase(if air { 2 } else { 1 })?;
        self.write(STATE, 0x2801200u32)?;
        let angle = self.impact_angle(source)?;
        let yaw = wrap(if front { angle } else { angle + PI });
        self.write(HEADING, yaw)?;
        self.write(DRIFT, wrap(yaw + drift))?;
        self.write(LANDING_PHASE, 0i32)?;
        self.write(SLIDE, 0.91f32)?;
        self.write(DROP_SPEED, 11f32)?;
        self.write(DROP_ACCELERATION, 0.6f32)?;
        self.hit_animation(HEAVY, if air { clips[0] } else { clip }, 11, 0)
    }

    fn launch_rising(&mut self, source: u32, reactions: Reactions) -> Result<u32> {
        self.write(STATE, 0x2801200u32)?;
        let count = self.read::<u32>(COUNT)?;
        let (clip, voice, blend) = if count == 0 {
            let [x, _, z] = self.read::<[f32; 3]>(STAGE)?;
            let [sx, _, sz] = self.ram.read::<[f32; 3]>(source + 32)?;
            let sum = self.ram.read::<f32>(source + 64)? + self.read::<f32>(64)?;
            let near = (sx - x) * (sx - x) + (sz - z) * (sz - z) - sum * sum < 16000.;
            self.write(POSITION + 4, self.read::<f32>(STAGE + 4)?)?;
            begin(self.ram, self.actor, self.scene.idle, self.scene.enemies)?;
            let front = self.has(COMBAT, FRONT)?;
            let speed = if near { -0.1f32 } else { 1. };
            self.write(DECAY, if front { speed } else { -speed })?;
            self.write(
                LANDING_ACTION,
                if front {
                    reactions.land_front
                } else {
                    reactions.land_rear
                },
            )?;
            self.write(KNOCKED_DOWN, u32::from(!front))?;
            self.write(DROP_SPEED, 7f32)?;
            let light = self.ram.read::<u32>(source + 148)? & 1 == 0;
            (
                if front { 187 } else { 188 },
                if light { 10 } else { 11 },
                5,
            )
        } else {
            self.change(FLAGS, DESCENDING, IN_EVENT)?;
            if self.has(FLAGS, ANCHORED)? {
                actions::release(self.ram, self.actor, true)?;
            }
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.write(DROP_SPEED, if count > 3 { 3.4 } else { 5. - count as f32 })?;
            self.write(LANDING_ACTION, reactions.land_repeat)?;
            self.write(REACTION_DELAY, 0i16)?;
            self.write(POST, reactions.move_repeat)?;
            self.write(
                DECAY,
                if self.has(COMBAT, FRONT)? {
                    -2.2f32
                } else {
                    2.2
                },
            )?;
            self.write(DELAY, 0i16)?;
            self.write(POSITION + 4, self.read::<f32>(POSITION + 4)? - 34.)?;
            (184, -1, 0)
        };
        self.write(DROP_ACCELERATION, 0.012f32)?;
        // The source assigns the radian heading to an integer before the turn.
        let angle = self.impact_angle(source)? as i32 as f32;
        self.write(
            HEADING,
            wrap(if self.has(COMBAT, FRONT)? {
                angle
            } else {
                angle + PI
            }),
        )?;
        self.change(FLAGS, 0, IN_EVENT)?;
        self.hit_animation(RISING, clip, voice, blend)
    }

    pub(in crate::actors::player) fn knockback(
        &mut self,
        service: u32,
        resume: u32,
    ) -> Result<u32> {
        let source = self.read::<u32>(SOURCE)?;
        match resume {
            HEAVY => return Ok(VIBRATE),
            RISING => {
                self.write(LANDING_PHASE, 0i32)?;
                self.write(REACTION_DELAY, 0i16)?;
                self.phase(1)?;
                recover(self.ram, self.actor, self.scene.enemies)?;
                flame(self.ram, self.actor, source)?;
                return Ok(VIBRATE);
            }
            VIBRATE => {
                delay(self.ram, self.actor, source)?;
                return Ok(0);
            }
            _ => {}
        }
        let reactions = self.ram.read::<Reactions>(self.scene.args[0])?;
        let heavy = if service == op::Knockback {
            let heavy = self.ram.read::<u32>(source + 148)? & 5 == 5;
            self.write(
                UPDATE,
                if heavy {
                    reactions.heavy
                } else {
                    reactions.rising
                },
            )?;
            heavy
        } else {
            service == op::HeavyHit
        };
        match (heavy, self.read::<i16>(PHASE)?) {
            (true, 0) => self.launch_heavy(source, reactions),
            (false, 0) => self.launch_rising(source, reactions),
            (true, 1) if self.has(FLAGS, ENDED)? => {
                self.play(self.read(LAUNCH)?, 3)?;
                self.phase(2)?;
                Ok(0)
            }
            (true, 2) | (false, 1) => Ok(LAND),
            _ => Ok(0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeated_hits_mark_the_apex_and_keep_the_event_active() -> Result<()> {
        let actor = 64;
        let mut ram = Memory(&mut [0; 2048]);
        ram.write(actor + DROP_ACCELERATION, bytes_of(&[0.25f32, 0., 1.]))?;
        for op in [op::MoveFirst, op::MoveRepeat] {
            ram.write(actor + DELAY, bytes_of(&2i16))?;
            ram.write(actor + FLAGS, bytes_of(&IN_EVENT))?;
            motion(&mut ram, actor, op, false)?;
            assert_eq!(ram.read::<f32>(actor + 636)?, 0.);
            let flags = ram.read::<u32>(actor + FLAGS)?;
            assert_eq!(flags & IN_EVENT, IN_EVENT);
            assert_eq!(flags & DESCENDING != 0, op == op::MoveRepeat);
        }
        Ok(())
    }
}
