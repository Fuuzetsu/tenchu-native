//! Inverse of the Xbox-to-PlayStation pose mapping in the parent module.
//! Keep the host's action clock, root path, weapon and combo branches.
use super::*;
use tenchu_core::game::moveset::Move;
use tenchu_rfd::{FightingStyle, PlayerMotion, campaign::Hero as Fighter};

pub(crate) fn compatible(library: &Library, body: &Body) -> bool {
    library
        .pick_move(body, MOT_ATTACK)
        .is_some_and(|m| attack(library, &m).is_some())
}

fn attack<'a>(library: &'a Library, m: &Move<'a>) -> Option<&'a Attack> {
    let hit = if let Some(style) = m.imported {
        &style.attacks.iter().find(|(a, _)| a.clip == m.clip.id)?.0
    } else {
        library.melee_clips.get(&m.clip.id)?
    };
    (hit.power > 0 && hit.start > 0 && hit.end >= hit.start).then_some(hit)
}

pub(crate) fn convert_style(
    library: &Library,
    body: &Body,
    heroes: &[Hero],
    basis: &[[i16; 4]; 33],
) -> Result<FightingStyle> {
    let fighter = match body.moveset_character().ok_or("No fighting style")?.weapon {
        kind::KODATI => Fighter::Ayame,
        kind::FIST => Fighter::Tesshu,
        _ => Fighter::Rikimaru,
    };
    let hero = heroes.get(fighter as usize).ok_or("Missing RFD hero")?;
    Ok(FightingStyle {
        hero: fighter,
        motions: convert_motions(library, body, hero, basis)?,
    })
}

pub(crate) fn convert_motions(
    library: &Library,
    body: &Body,
    hero: &Hero,
    basis: &[[i16; 4]; 33],
) -> Result<Vec<PlayerMotion>> {
    let mut motions = Vec::new();
    for dest in &hero.motions {
        let Some(source) = actions(hero.index, dest.action)
            .iter()
            .find_map(|&action| library.pick_move(body, action))
        else {
            continue;
        };
        let contact = if let Some(hit) = dest.hit {
            let Some(strike) = attack(library, &source) else {
                continue;
            };
            Some((hit, strike))
        } else {
            None
        };
        if source.clip.bones.len() < ANCHORS.len() {
            continue;
        }
        let mut rotations = Vec::with_capacity(dest.frames.len());
        for (tick, frame) in dest.frames.iter().enumerate() {
            let time = sample_time(
                tick,
                dest.frames.len() - 1,
                source.clip.duration,
                contact.map(|(h, a)| (h, [a.start, a.end])),
            );
            let mut pose = [Quat::IDENTITY; 15];
            for i in 0..15 {
                let [x, y, z] = tenchu_core::motion::sample(
                    &source.clip.bones[i],
                    time,
                    source.clip.duration,
                    basis,
                )?
                .map(|v| f32::from(v) * (std::f32::consts::TAU / 4096.));
                let local = Quat::from_euler(EulerRot::YXZ, y, x, z);
                pose[i] = PARENTS[i].map_or(local, |parent| pose[parent] * local);
            }
            rotations.push(local_rotations(&hero.rig, frame, pose));
        }
        motions.push(PlayerMotion {
            action: dest.action,
            power: contact.map(|(_, strike)| strike.power as u16),
            rotations,
        });
    }
    if !motions.iter().any(|m| m.action == 0x74) {
        return Err(format!("{} has no compatible opening attack.", body.name));
    }
    Ok(motions)
}

pub(super) fn sample_time(
    tick: usize,
    last: usize,
    duration: i16,
    contact: Option<(motions::Hit, [i16; 2])>,
) -> i16 {
    let segment = |a: usize, b: usize, lo: i16, hi: i16| {
        if b <= a {
            return hi;
        }
        let width = b - a;
        lo + (((tick - a) * usize::from((hi - lo) as u16) + width / 2) / width) as i16
    };
    if let Some((target, source)) = contact {
        let (start, end) = (target.start as usize, target.end as usize);
        let first = source[0].clamp(0, duration);
        let final_hit = source[1].clamp(first, duration);
        if tick < start {
            segment(0, start, 0, first)
        } else if tick <= end {
            segment(start, end, first, final_hit)
        } else {
            segment(end, last, final_hit, duration)
        }
    } else {
        segment(0, last, 0, duration)
    }
}

use tenchu_rfd::retarget::local_rotations;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires TENCHU_RFD_DISC; PS1 body rotations must survive the full retail S4 hierarchy"]
    fn borrowed_pose_does_not_keep_the_host_spine_or_clavicle_twist() -> Result<()> {
        let path = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let heroes = motions::load(&crate::source::open_disc(&path)?)?;
        let pose: [Quat; 15] = std::array::from_fn(|i| {
            Quat::from_euler(EulerRot::YXZ, i as f32 * 0.07, 0.2 - i as f32 * 0.03, -0.1)
        });
        for hero in heroes {
            for motion in &hero.motions {
                for index in [0, motion.frames.len() / 2, motion.frames.len() - 1] {
                    let frame = &motion.frames[index];
                    let converted = local_rotations(&hero.rig, frame, pose);
                    let mut sampled = motions::Frame {
                        rotations: converted.map(|q| {
                            let [x, y, z, w] = q.map(|v| f32::from(v) / 30000.);
                            [-x, y, -z, w]
                        }),
                        translations: frame.translations,
                    };
                    sampled.rotations[0] = frame.rotations[0];
                    let globals = world_transforms(&hero.rig, &sampled);
                    for (joint, owner) in [
                        (8, 1),
                        (9, 1),
                        (10, 1),
                        (11, 2),
                        (12, 1),
                        (16, 1),
                        (20, 0),
                        (21, 0),
                        (26, 0),
                        (25, 9),
                        (30, 12),
                    ] {
                        let skin =
                            globals[joint] * Mat4::from_cols_array(&hero.rig.inverse_bind[joint]);
                        let actual = Quat::from_mat4(&skin).normalize();
                        let expected = pose[owner] * Quat::from_mat3(&rest_rotation(owner));
                        assert!(
                            actual.angle_between(expected) < 0.0015,
                            "hero {} action {:x} frame {index} joint {joint}: extra host rotation {}",
                            hero.index,
                            motion.action,
                            actual.angle_between(expected)
                        );
                    }
                }
            }
        }
        Ok(())
    }
}
