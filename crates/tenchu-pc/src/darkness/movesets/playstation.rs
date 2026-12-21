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
            let time = sample_time(tick, dest.frames.len() - 1, source.clip.duration, contact);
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
    Ok(FightingStyle {
        hero: fighter,
        motions,
    })
}

fn sample_time(
    tick: usize,
    last: usize,
    duration: i16,
    contact: Option<(motions::Hit, &Attack)>,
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
        let first = source.start.min(duration);
        let final_hit = source.end.min(duration);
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

fn local_rotations(rig: &Rig, frame: &motions::Frame, pose: [Quat; 15]) -> [[i16; 4]; 15] {
    let native = world_transforms(rig, frame).map(|world| Quat::from_mat4(&world).normalize());
    let globals: [Quat; 15] = std::array::from_fn(|i| {
        let bind = Mat4::from_cols_array(&rig.inverse_bind[ANCHORS[i]]);
        pose[i]
            * Quat::from_mat3(&rest_rotation(i))
            * Quat::from_mat4(&bind).normalize().conjugate()
    });
    std::array::from_fn(|i| {
        // Keep the native spine, clavicles and other intermediate joints.
        // Express the new world orientation relative to their animated pose.
        let joint = ANCHORS[i];
        let mut parent = rig.parents[joint].map_or(Quat::IDENTITY, |j| native[j]);
        let mut link = rig.parents[joint];
        while let Some(j) = link {
            if let Some(index) = ANCHORS.iter().position(|&k| k == j) {
                parent = globals[index] * native[j].conjugate() * parent;
                break;
            }
            link = rig.parents[j];
        }
        let [x, y, z, w] = (parent.conjugate() * globals[i]).normalize().to_array();
        [-x, y, -z, w].map(|v| (v * 30000.).round() as i16)
    })
}
