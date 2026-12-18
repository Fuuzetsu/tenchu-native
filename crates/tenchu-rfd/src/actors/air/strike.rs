//! Air attacks have a short-jump fallback strike on impact, before the
//! landing animation starts its blend. The event list can still be active.
use super::*;

fn appearance(ram: &Memory<'_>, actor: u32) -> Result<u8> {
    let kind = ram.read::<u32>(actor + 816)?;
    ram.read(kind + 1)
}

fn impact(appearance: u8, heavy: bool) -> Option<(u32, i16)> {
    match appearance {
        0..=2 if heavy => Some((73, 30)),
        0..=2 => Some((0, 10)),
        3 | 5..=7 | 15 | 20 | 23 | 25 | 30 | 31 | 36..=39 => Some((9, 10)),
        _ => None,
    }
}

impl Air<'_, '_> {
    fn start_strike(&mut self, scene: &Scene, a: u32) -> Result<()> {
        let ram = &mut *self.ram;
        if ram.read::<u32>(a + FLAGS)? & 0x400000 != 0 {
            let yaw = math::wrap(ram.read::<f32>(a + HEADING)? + std::f32::consts::PI);
            ram.write(a + HEADING, bytes_of(&yaw))?;
        }
        ram.write(a + PITCH, &[0; 4])?;
        flags(ram, a + STATE, 0, 0x100)?;
        flags(ram, a + FLAGS, 0x60100, 0x100080)?;
        flags(ram, a + MOTION, 0, 1)?;
        let mut clip = 105;
        let events = match appearance(ram, a)? {
            0..=2 if equipment(ram, a)? == 5 => {
                clip = 127;
                scene.scripts[4]
            }
            8..=11 => scene.scripts[6],
            16 | 17 => scene.scripts[5],
            id @ (59 | 60 | 36 | 38 | 39 | 102) => {
                let script = match id {
                    59 | 60 => {
                        flags(ram, a + MOTION, 1, 0)?;
                        13
                    }
                    102 => 12,
                    _ => 16,
                };
                actions::handler(ram, a, 32, script)?
            }
            _ => scene.scripts[3],
        };
        ram.write(a + EVENTS, bytes_of(&events))?;
        self.play(scene, a, clip, 0)?;
        let ram = &mut *self.ram;
        if ram.read::<u16>(a + MODEL + 216)? == 15 {
            strikes::visibility(ram, a + MODEL, true, false)?;
        }
        let mut position = ram.read::<[f32; 4]>(a + POSITION)?;
        position[..3].copy_from_slice(&ram.read::<[f32; 3]>(a + 600)?);
        let ceiling = ram.read::<u32>(a + 812)? != 22;
        if ceiling {
            let joint = model::joint(ram, a + MODEL, 1)?;
            let body = model::joint(ram, a + MODEL, 0)?;
            position[1] -= body.y - joint.y;
        }
        ram.write(a + POSITION, bytes_of(&position))?;
        if ceiling {
            self.stage
                .correct_ceiling(ram, a, position, true, scene.bounds)?;
        }
        ram.write(a + PHASE, bytes_of(&1i16))
    }

    fn impact(&mut self, scene: &Scene, a: u32) -> Result<()> {
        let ram = &mut *self.ram;
        strikes::visibility(ram, a + MODEL, true, false)?;
        flags(ram, a + STATE, 0x200, 0)?;
        flags(ram, a + FLAGS, 0x60100, 0)?;
        let id = appearance(ram, a)?;
        let heavy = id <= 2 && equipment(ram, a)? == 5;
        if ram.read::<u32>(a + FLAGS)? & ACTIVE == 0
            && let Some((bits, impact)) = impact(id, heavy)
        {
            self.actors
                .begin(ram, a, scene.hit(0x10000, bits, impact))?;
        }
        let y = ram.read::<f32>(a + 684)?;
        ram.write(a + POSITION + 4, bytes_of(&y))?;
        self.play(scene, a, if heavy { 128 } else { 106 }, 5)?;
        self.ram.write(a + PHASE, bytes_of(&3i16))?;
        flags(self.ram, a + MOTION, 1, 0)?;
        target::idle(self.ram, a, scene.idle)?;
        self.landing_events(scene, a, self.ram.read(a + 668)?)
    }

    pub(super) fn strike(&mut self, scene: &Scene, a: u32, resume: u32) -> Result<u32> {
        let phase = self.ram.read::<i16>(a + PHASE)?;
        let state = self.ram.read::<u32>(a + FLAGS)?;
        match phase {
            0 => self.start_strike(scene, a)?,
            1 | 2 => match resume {
                0 => {
                    if phase == 1 && self.ram.read::<f32>(a + MODEL + 84)? >= 5. {
                        strikes::visibility(self.ram, a + MODEL, true, true)?;
                        self.ram.write(a + PHASE, bytes_of(&2i16))?;
                    }
                    if state & ENDED == 0 {
                        let at = self.ram.read(a + 600)?;
                        self.stage
                            .correct_ceiling(self.ram, a, at, false, scene.bounds)?;
                    }
                    return Ok(PLAY_EVENTS);
                }
                PLAY_EVENTS if state & LANDED != 0 => return Ok(SHAKE),
                SHAKE => self.impact(scene, a)?,
                _ => {}
            },
            3 | 4 => {
                if resume == 0 {
                    if phase == 3 && state & 4 == 0 {
                        strikes::end(self.ram, a)?;
                        self.ram.write(a + PHASE, bytes_of(&4i16))?;
                    }
                    match self.ram.read::<u16>(a + MODEL + 216)? {
                        15 if self.ram.read::<f32>(a + MODEL + 84)? >= 51. => {
                            strikes::visibility(self.ram, a + MODEL, false, false)?
                        }
                        17 => return Ok(AURA),
                        _ => {}
                    }
                    return Ok(PLAY_EVENTS);
                }
                if resume == AURA {
                    return Ok(PLAY_EVENTS);
                }
                if state & ENDED != 0 {
                    flags(self.ram, a + FLAGS, 0x80, 0)?;
                    self.finish(scene, a, 8)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_early_landing_can_start_a_hit_only_for_specific_appearances() {
        assert_eq!(impact(1, true), Some((73, 30)));
        assert_eq!(impact(1, false), Some((0, 10)));
        assert_eq!(impact(3, true), Some((9, 10)));
        assert_eq!(impact(9, false), None);
        assert_eq!(impact(17, false), None);
    }
}
