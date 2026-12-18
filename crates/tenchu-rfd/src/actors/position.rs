//! Stage movement translates the entire body and both animation anchors.
//! A zero turn still reconciles the stage and animation positions.
use crate::{host::Memory, math};
use bytemuck::bytes_of;
use tenchu_assets::Result;

const MODEL: u32 = 272;
const YAW: u32 = 292;
const STAGE: u32 = 600;
const PREVIOUS: u32 = 616;

pub(crate) fn place(ram: &mut Memory<'_>, actor: u32, to: [f32; 3]) -> Result<()> {
    let from = ram.read::<[f32; 3]>(actor + STAGE)?;
    let delta = [to[0] - from[0], to[1] - from[1], to[2] - from[2], 0.];
    for base in [STAGE, PREVIOUS, MODEL, 32, 664, 648] {
        let mut p: [f32; 4] = ram.read(actor + base)?;
        for (value, shift) in p.iter_mut().zip(delta) {
            *value += shift;
        }
        ram.write(actor + base, bytes_of(&p))?;
    }
    Ok(())
}

pub(crate) fn rotate(
    ram: &mut Memory<'_>,
    actor: u32,
    projection: u32,
    pivot: [f32; 4],
    angle: f32,
) -> Result<()> {
    let local: [f32; 4] = ram.read(actor + MODEL)?;
    let matrix = math::multiply(math::rotation_y(angle), math::IDENTITY);
    ram.write(projection, bytes_of(&matrix))?;
    let point = math::transform(&matrix, std::array::from_fn(|i| local[i] - pivot[i]));
    let y = ram.read(actor + STAGE + 4)?;
    place(ram, actor, [point[0] + pivot[0], y, point[2] + pivot[2]])?;
    let yaw = math::wrap(ram.read::<f32>(actor + YAW)? + angle);
    ram.write(actor + YAW, bytes_of(&yaw))
}

pub(crate) fn pair(ram: &mut Memory<'_>, actor: u32, [x, y, z, heading]: [f32; 4]) -> Result<()> {
    ram.write(actor + 768, bytes_of(&48u32))?;
    ram.write(actor + YAW, bytes_of(&heading))?;
    for base in [STAGE, PREVIOUS, MODEL, 32] {
        ram.write(actor + base, bytes_of(&[x, y, z, 1.]))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stationary_pivot_uses_the_model_offset_but_keeps_the_stage_height() -> Result<()> {
        let mut ram = Memory(&mut [0; 1536]);
        let a = 64;
        ram.write(a + STAGE, bytes_of(&[10f32, 20., 30., 1.]))?;
        ram.write(a + MODEL, bytes_of(&[14f32, 24., 36., 1.]))?;
        ram.write(a + 648, bytes_of(&[12f32, 21., 34., 2.]))?;
        ram.write(a + 664, bytes_of(&[13f32, 20., 35., 3.]))?;
        rotate(&mut ram, a, 1024, [60., -100., 0., 1.], 0.)?;
        assert_eq!(ram.read::<[f32; 4]>(a + STAGE)?, [14., 20., 36., 1.]);
        assert_eq!(ram.read::<[f32; 4]>(a + MODEL)?, [18., 24., 42., 1.]);
        assert_eq!(ram.read::<[f32; 4]>(a + 648)?, [16., 21., 40., 2.]);
        assert_eq!(ram.read::<[f32; 4]>(a + 664)?, [17., 20., 41., 3.]);
        Ok(())
    }
}
