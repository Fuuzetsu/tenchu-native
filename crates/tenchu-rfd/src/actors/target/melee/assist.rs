//! Optional wind-up steering for forward player combos. Reconsider the
//! roster only at a new swing. A lost target cannot pull the attack back.
use super::*;
use crate::{
    collision::{Stage, path::Query},
    terrain::Terrain,
};
use glam::Vec3;

#[derive(Copy, Clone)]
pub(in crate::actors) struct Assist<'a> {
    pub collision: &'a Stage,
    pub terrain: &'a Terrain,
    pub versus: bool,
    pub pal: bool,
}

#[derive(Clone, Copy)]
struct Candidate {
    id: u32,
    yaw: f32,
    score: f32,
}

fn center(ram: &Memory<'_>, id: u32) -> Result<Vec3> {
    let mut position = Vec3::from_array(ram.read(id + 32)?);
    position.y += ram.read::<f32>(id + 68)? * 0.5;
    Ok(position)
}

impl Assist<'_> {
    fn candidate(&self, ram: &Memory<'_>, actor: u32, id: u32) -> Result<Option<Candidate>> {
        if id == 0
            || id == actor
            || !valid_category(ram, id, true)?
            || character(ram, id)? == 10
            || ram.read::<f32>(id + 72)? < 1.0
            || ram.read::<u32>(id + 796)? & 0x80006000 != 0
            || ram.read::<u32>(id + 800)? & 0x8480 != 0
            || (ram.read::<f32>(id + 36)? - ram.read::<f32>(actor + 36)?).abs() >= 200.
        {
            return Ok(None);
        }
        let [x, z] = delta(ram, actor + 32, id + 32)?;
        let range = ram.read::<f32>(actor + 64)? + 240. + ram.read::<f32>(id + 64)?;
        let distance2 = x * x + z * z;
        if distance2 == 0. || distance2 > range * range {
            return Ok(None);
        }
        let yaw = hit_angle(ram, actor, x, z)?;
        if !(-FRAC_PI_3..=FRAC_PI_3).contains(&yaw)
            || !self.collision.clear_path(
                self.terrain,
                center(ram, actor)?,
                center(ram, id)?,
                Query::Actor,
            )
        {
            return Ok(None);
        }
        // Scale the Gaisen angular penalty (three units per 1/4096
        // turn) from its 3000-unit reach to a nominal 300 here.
        let score = distance2.sqrt() + yaw.abs() * (3. * 4096. / (10. * std::f32::consts::TAU));
        Ok(Some(Candidate { id, yaw, score }))
    }

    fn select(
        &self,
        ram: &Memory<'_>,
        actor: u32,
        roster: &[u32],
        retained: u32,
        opening: bool,
    ) -> Result<Option<Candidate>> {
        let mut best: Option<Candidate> = None;
        for &id in roster {
            if !opening && retained != id {
                continue;
            }
            if let Some(candidate) = self.candidate(ram, actor, id)? {
                if retained == id {
                    return Ok(Some(candidate));
                }
                if best.is_none_or(|prev| candidate.score < prev.score) {
                    best = Some(candidate);
                }
            }
        }
        Ok(best)
    }

    pub(in crate::actors) fn steer(
        &self,
        ram: &mut Memory<'_>,
        bodies: &Contacts,
        actor: u32,
        opening: bool,
    ) -> Result<()> {
        let (players, roster) = bodies.roster();
        let retained = ram.read::<u32>(actor + TARGET)?;
        let mut next = self.select(ram, actor, roster, retained, opening)?;
        if next.is_none() && self.versus {
            if players[3..].iter().any(|&p| p != 0) {
                next = self.select(
                    ram,
                    actor,
                    &players.map(|p| if p == actor { 0 } else { p }),
                    retained,
                    opening,
                )?;
            } else {
                let other = players[usize::from(ram.read::<u8>(actor + 915)? == 0)];
                next = self.select(ram, actor, &[other], retained, opening)?;
            }
        }
        let Some(target) = next else {
            return ram.write(actor + TARGET, &[0; 8]);
        };
        let limit = turn_rate(self.pal);
        let step = target.yaw.clamp(-limit, limit);
        ram.write(
            actor + TARGET,
            bytes_of(&[target.id, (target.yaw - step).to_bits()]),
        )?;
        if step != 0. {
            rotate(ram, actor, step)?;
        }
        Ok(())
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn center_bias_and_retention_end_at_the_reach_boundary() -> Result<()> {
    let mut ram = Memory(&mut [0; 8192]);
    let actor = 64;
    let side = 2400;
    let front = 4600;
    for (id, x, z) in [(actor, 50., -50.), (side, 150., -150.), (front, 50., -270.)] {
        ram.write(id + 32, bytes_of(&[x, 0f32, z]))?;
        ram.write(id + 64, bytes_of(&[30f32, -160., 20.]))?;
        ram.write(id + 132, bytes_of(&1000i16))?;
        ram.write(id + 816, bytes_of(&7600u32))?;
    }
    let assist = Assist {
        terrain: &Terrain::test_cell([0.; 4], 500.),
        collision: &Stage::default(),
        versus: false,
        pal: false,
    };
    let pick = |ram: &Memory<'_>, current, opening| -> Result<_> {
        Ok(assist
            .select(ram, actor, &[side, front], current, opening)?
            .map(|v| v.id))
    };
    assert_eq!(pick(&ram, 0, true)?, Some(front));
    assert_eq!(pick(&ram, side, true)?, Some(side));
    ram.write(side + 32, bytes_of(&[50f32, 0., -350.]))?;
    assert_eq!(pick(&ram, side, false)?, Some(side));
    ram.write(side + 32, bytes_of(&[50f32, 0., -351.]))?;
    assert_eq!(pick(&ram, side, false)?, None);
    assert_eq!(pick(&ram, side, true)?, Some(front));
    ram.write(front + 72, bytes_of(&0f32))?;
    assert_eq!(pick(&ram, front, true)?, None);
    Ok(())
}
