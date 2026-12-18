use super::{Memory, Pose, Result, pose};
use crate::random::Random;
use bytemuck::bytes_of;

const BOUNCED: u16 = 2;

impl Pose {
    fn release(&mut self, yaw: f32, scatter: bool, rng: &mut Random) {
        let (turn, speed, fall) = if scatter {
            let turn = (3. - rng.unit() * 1.5) * 0.017453292 + yaw;
            (turn, rng.unit() * 2. + 1., rng.unit() * -8. - 2.)
        } else {
            (yaw, 2., -8.)
        };
        self.position = self.world[3];
        self.current = self.world;
        self.velocity = [-turn.sin() * speed, fall, -turn.cos() * speed, 0.];
        self.flags &= !BOUNCED;
    }
}

/// The single joint can trigger another cut. The scattered parts never do.
pub(crate) fn start(
    ram: &mut Memory<'_>,
    model: u32,
    setting: u32,
    rng: &mut Random,
) -> Result<bool> {
    let id = ram.read::<u16>(model + 216)?;
    let scatter = id == 54;
    if id == 35 || !scatter && (setting > 1 || setting == 1 && rng.below(100) < 40) {
        return Ok(false);
    }
    let render = ram.read::<u32>(model + 212)? | 0x800;
    ram.write(model + 212, bytes_of(&render))?;
    let joints = if scatter {
        ram.write(model + 380, &[0x83; 2])?;
        8..=30
    } else {
        11..=11
    };
    let yaw = ram.read(model + 132)?;
    for index in joints {
        let address = pose(ram, model, index)?;
        let mut part: Pose = ram.read(address)?;
        part.release(yaw, scatter, rng);
        ram.write(address, bytes_of(&part))?;
    }
    let flags = ram.read::<u32>(model + 76)? | 0x80;
    ram.write(model + 76, bytes_of(&flags))?;
    Ok(!scatter)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::IDENTITY;
    use bytemuck::Zeroable;

    #[test]
    fn release_keeps_the_stop_bit_and_world_position() {
        let mut part = Pose::zeroed();
        part.world = IDENTITY;
        part.world[3] = [15., -40., 22., 1.];
        part.flags = 7;
        let mut rng = Random(15);
        part.release(0., false, &mut rng);
        assert_eq!(part.flags, 5);
        assert_eq!(part.position, part.world[3]);
        assert_eq!(part.velocity, [0., -8., -2., 0.]);
        assert_eq!(rng.0, 15);
        part.release(0., true, &mut rng);
        let mut expected = Random(15);
        for _ in 0..3 {
            expected.next();
        }
        assert_eq!(rng.0, expected.0);
    }
}
