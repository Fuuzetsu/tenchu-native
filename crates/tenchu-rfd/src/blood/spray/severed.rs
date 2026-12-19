//! Optional follow-up sprays. The two joints have independent transforms
//! once the game releases joint 11. Leave the 23-piece breakup alone.
use super::*;
use crate::host::Memory;

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Separation {
    pub actor: usize,
    ends: [(Vec3, Matrix); 2],
}

impl Separation {
    pub(crate) fn collect(
        out: &mut Vec<Self>,
        ram: &Memory<'_>,
        actor: u32,
        basis: Matrix,
    ) -> tenchu_assets::Result<()> {
        let model = actor + 160;
        if actor == 0
            || ram.read::<u32>(model + 212)? & 0x800 == 0
            || ram.read::<u16>(model + 216)? == 54
            || ram.read::<u32>(model + 40)? == 0
            || ram.read::<u16>(model + 362)? < 11
        {
            return Ok(());
        }
        let end = |joint| -> tenchu_assets::Result<_> {
            Ok((
                crate::model::joint(ram, model, joint)?,
                crate::model::attachment(ram, model, joint, 0, basis)?,
            ))
        };
        let (a, b) = crate::model::detached::Cut::read(ram, model)?.stump();
        let mut wound = end(a)?;
        if b != 11 {
            wound.0 = crate::model::detached::elbow(ram, model, b)?;
        }
        out.push(Self {
            actor: actor as usize,
            ends: [wound, end(b)?],
        });
        Ok(())
    }

    pub fn positions(&self) -> [Vec3; 2] {
        self.ends.map(|(p, _)| p)
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct SeveredSpray {
    sprays: [Spray; 2],
    rng: Random,
}

pub struct CutDroplet {
    pub position: Vec3,
    pub radius: f32,
    pub movement: Vec3,
    pub alpha: f32,
    pub uv: [[f32; 2]; 4],
}

impl SeveredSpray {
    pub fn new(seed: u32) -> Self {
        Self {
            sprays: [
                Spray::new(0, 10, 1, Vec3::Z, false),
                Spray::new(0, 11, 1, -Vec3::Z, false),
            ],
            rng: Random(seed),
        }
    }

    /// Use the same launch, damping, acceleration and atlas as ordinary
    /// sprays, with a private RNG and no collision or task-list writes.
    pub fn tick(
        &mut self,
        cut: &Separation,
        strength: u16,
        mut contact: impl FnMut(Vec3, Vec3) -> bool,
    ) {
        let count = (40 * usize::from(strength.min(200))).div_ceil(100);
        for (spray, (origin, attachment)) in self.sprays.iter_mut().zip(cut.ends) {
            spray.drops.resize(count, Drop::default());
            let leading = spray
                .drops
                .first()
                .filter(|p| p.launched && p.timer != 0 && !spray.landed)
                .map(|p| p.position);
            spray.advance(&mut self.rng, origin, attachment, true);
            if let Some(previous) = leading {
                spray.landed = contact(previous, spray.drops[0].position);
            }
        }
    }

    pub fn droplets(&self) -> impl Iterator<Item = CutDroplet> + '_ {
        self.sprays.iter().flat_map(|s| {
            s.drops
                .iter()
                .enumerate()
                .filter(|(_, p)| p.launched && p.timer != 0)
                .map(|(i, p)| CutDroplet {
                    position: p.position,
                    radius: p.size,
                    movement: p.velocity * 3.,
                    alpha: f32::from(p.alpha) * if i < s.drops.len() / 2 { 2. } else { 1. } / 255.,
                    uv: uv(p.tile, i < s.drops.len() / 4),
                })
        })
    }
}
