use super::{Air, Parameters};
use crate::{
    host::{Memory, op},
    random::Random,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::Result;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Conditions {
    horizontal: f32,
    vertical: f32,
    period: i32,
    effects: u32,
    portal: [f32; 4],
    angle: f32,
}

impl Conditions {
    fn new(stage: u32, layout: u32) -> Self {
        let params = Parameters::stage(stage);
        let mut setup = Self {
            horizontal: params.horizontal,
            vertical: params.vertical,
            period: params.period.into(),
            effects: match stage {
                3 => 1,
                4 => 2,
                6 => 4,
                7 => 8,
                _ => 0,
            },
            portal: [0.; 4],
            angle: 0.,
        };
        if layout == 0 && matches!(stage, 4 | 17) {
            setup.effects |= 16;
            if stage == 4 {
                setup.portal = [11363.3, -4087.7, -6787.8, 1.];
            } else {
                setup.portal = [3750., -650., -8890., 1.];
                setup.angle = std::f32::consts::FRAC_PI_2;
            }
        }
        setup
    }
}

impl Air {
    pub(crate) fn request(
        &mut self,
        ram: &mut Memory<'_>,
        rng: &mut Random,
        op: u32,
        [a, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        match op {
            op::WindStage => ram.write(c, bytes_of(&Conditions::new(a, b)))?,
            op::WindStart => self.start(
                Parameters {
                    horizontal: f32::from_bits(a),
                    vertical: f32::from_bits(b),
                    period: c as i16,
                },
                rng,
            ),
            op::WindTick => {
                self.tick(rng);
                ram.write(a, bytes_of(&self.velocity.to_array()))?;
            }
            op::ClearGusts => self.clear(),
            op::DecayGusts => self.decay(),
            op::CreateGust => self.emit(
                Vec3::from(ram.read::<[f32; 3]>(a)?),
                f32::from_bits(b),
                f32::from_bits(c),
                f32::from_bits(d),
            ),
            op::WindCloth => {
                let p = Vec3::from(ram.read::<[f32; 3]>(a)?);
                ram.write(b, bytes_of(&self.cloth(p, c != 0, d != 0).to_array()))?;
            }
            _ => unreachable!(),
        }
        Ok(0)
    }
}
