//! The stage 5 wave shares one live count with the light tasks. Each
//! task releases its slot on defeat or shutdown, even during the delay.
use super::*;
use crate::{actors::actions::behavior, random::Random};

const CHARACTERS: [i32; 9] = [57, 57, 58, 57, 61, 57, 61, 58, 61];
const POINTS: [[f32; 4]; 6] = [
    [6120., -1195., -4500., 1.],
    [5300., -1197., -4400., 1.],
    [5230., -1198., -3740., 1.],
    [6020., -1197., -3780., 1.],
    [5700., -1196., -4600., 1.],
    [5600., -1198., -3670., 1.],
];

fn point(last: &mut i16, random: i32) -> usize {
    let candidate = (random & 5) as i16;
    if candidate == *last && candidate > 0 {
        return (candidate - 1) as usize;
    }
    *last = if candidate == *last { 5 } else { candidate };
    *last as usize
}

pub(super) fn light(ram: &mut Memory<'_>, [actor, elapsed, active, mode]: [u32; 4]) -> Result<u32> {
    if mode & 1 != 0 || defeated(ram, actor)? {
        ram.write(actor + 320, bytes_of(&[128.0f32; 3]))?;
        let left = ram.read::<i16>(active)?.wrapping_sub(1);
        ram.write(active, bytes_of(&left))?;
        return Ok(1);
    }
    let (delay, ramp) = if mode & 2 != 0 { (50, 33.) } else { (60, 40.) };
    let next = ram.read::<i16>(elapsed)?.wrapping_add(1);
    if next > delay {
        let mut scale = ram.read::<f32>(actor + 320)? + 128.0 / ramp;
        if scale > 128.0 {
            scale = 128.0;
        }
        ram.write(actor + 320, bytes_of(&[scale; 3]))?;
    }
    ram.write(elapsed, bytes_of(&next.min(delay)))?;
    Ok(0)
}

fn activate(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    set_action(ram, actor, 0)?;
    behavior(ram, actor, 0)?;
    flags(ram, actor + 1228, 0, 0x80008000)?;
    ram.write(actor + 1224, bytes_of(&8u16))
}

impl Event {
    pub(super) fn wave(
        &mut self,
        ram: &mut Memory<'_>,
        scene: Mission,
        rng: &mut Random,
    ) -> Result<Cue> {
        let wave = &mut self.status;
        match wave.phase {
            0 if ram.read::<u32>(scene.mission)? & 2 != 0 => {
                wave.second = 0;
                wave.flash = -1;
                for slot in [5, 6] {
                    let actor = ram.read(scene.actors + 4 * slot)?;
                    activate(ram, actor)?;
                    wave.second += 1;
                }
                wave.phase = 1;
                return Ok(Cue::WatchPair);
            }
            1 if scene.resume == 3 => {
                let count = ram.read::<i16>(scene.actors + 704)?;
                self.second = ram.read(scene.actors + 4 * (count as u32 - 1))?;
                wave.first = 2;
            }
            1 if wave.time >= 9 => wave.phase = 2,
            1 => {
                if wave.first == 0 && wave.second < 4 {
                    wave.first = 1;
                }
                match wave.first {
                    1 => {
                        let index = point(&mut wave.flash, rng.next());
                        let character = CHARACTERS
                            .get(wave.time as usize)
                            .ok_or("Invalid stage 5 wave index")?;
                        ram.write(scene.output, bytes_of(character))?;
                        ram.write(scene.output + 4, bytes_of(&POINTS[index]))?;
                        return Ok(Cue::SpawnWave);
                    }
                    2 if ram.read::<u32>(self.second + 796)? & 1 != 0 => wave.first = 3,
                    3 => {
                        activate(ram, self.second)?;
                        ram.write(self.second + 1232, bytes_of(&7u32))?;
                        ram.write(self.second + 320, &[0; 12])?;
                        wave.second = wave.second.wrapping_add(1);
                        wave.first = 0;
                        wave.time += 1;
                        return Ok(Cue::WatchSpawn);
                    }
                    _ => {}
                }
            }
            2 if wave.second == 0 => {
                scene.signal(ram, 1)?;
                flags(ram, scene.mission, 2, 0)?;
                wave.phase = 3;
                return Ok(Cue::Music);
            }
            _ => {}
        }
        Ok(Cue::None)
    }
}

#[cfg(test)]
mod tests {
    use super::point;

    #[test]
    fn repeated_spawn_does_not_remember_the_predecessor_except_on_wrap() {
        let mut last = -1;
        let points = [6, 4, 4, 0, 0, 5].map(|random| point(&mut last, random));
        assert_eq!(points, [4, 3, 3, 0, 5, 4]);
        assert_eq!(last, 5);
    }
}
