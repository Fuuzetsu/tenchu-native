use super::models::{ANCHORS, PARENTS, SCALE, rest_rotation};
use crate::visuals::appearance::library::{Body, Library};
use glam::{EulerRot, Mat3, Mat4, Quat, Vec3};
use std::sync::Arc;
use tenchu_assets::{
    ReadAt, Result,
    disc::Disc,
    executable::{Character, MotionRegistration},
    motion::{Clip, Key},
    weapon::{Attack, Contact, Draw, Equipment, ImportedAttack, kind},
    wrath::motions::{self, Hero, Motion, Rig},
};
use tenchu_core::{game::moveset::Imported, ids::*};

pub struct Style {
    index: usize,
    clips: Vec<Clip>,
    character: Character,
    hits: Vec<(u16, motions::Hit)>,
}

const NAMES: [&str; 3] = ["Rikimaru", "Ayame", "Tesshu"];
const IDS: [&str; 3] = ["woh:rikimaru", "woh:ayame", "woh:tesshu"];

pub fn for_body(id: &str) -> Option<&'static str> {
    let offset = usize::from_str_radix(id.strip_prefix("pack:woh/")?, 16).ok()?;
    let name = super::catalog::name(offset)?;
    NAMES
        .iter()
        .position(|hero| name.split(" · ").next() == Some(hero))
        .map(|i| IDS[i])
}

pub fn load(disc: &Disc<impl ReadAt>) -> Result<Vec<Style>> {
    motions::load(disc)?.iter().map(convert).collect()
}

fn actions(index: usize, action: u16) -> &'static [i16] {
    match action {
        0 => &[MOT_NORMAL, MOT_ENGAGE_STANCE],
        2 => &[MOT_MOVE, MOT_CHASE],
        3 => &[MOT_NORMAL_TURN_L, MOT_ENGAGE_TURN_L],
        4 => &[MOT_NORMAL_TURN_R, MOT_ENGAGE_TURN_R],
        6 => &[MOT_MOVE_DASH_FWD, MOT_CHASE_DASH_FWD],
        8 => &[MOT_MOVE_BACK, MOT_CHASE_BACK],
        0x87 => &[MOT_SQUAT],
        0x74 => &[MOT_ATTACK],
        0x75 if index == 2 => &[MOT_ATTACK_SLASH2],
        0x76 => &[MOT_ATTACK_SLASH2],
        0x78 => &[MOT_ATTACK_SLASH3],
        0x73 => &[MOT_ATTACK_LUNGE],
        0x8d => &[MOT_ATTACK_CROUCH],
        _ => &[],
    }
}

fn convert(hero: &Hero) -> Result<Style> {
    let base = 0x1000 + hero.index as i16 * 0x100;
    let mut character = Character {
        kind: base,
        weapon: [kind::NINJA, kind::KODATI, kind::FIST][hero.index],
        turn: (hero.turn * 4096. / std::f32::consts::TAU).round() as i16,
        health: 100,
        width: 0,
        height: 0,
        model: format!("wrath/{}", NAMES[hero.index]),
        motions: Vec::new(),
    };
    let mut clips = Vec::new();
    let mut hits = Vec::new();
    for motion in &hero.motions {
        let mut clip = retarget(hero, motion)?;
        clip.id = base + motion.action as i16;
        for &action in actions(hero.index, motion.action) {
            character.motions.push(MotionRegistration {
                action,
                clip: clip.id,
            });
        }
        if let Some(hit) = motion.hit {
            hits.push((motion.action, hit));
        }
        clips.push(clip);
    }
    // Reorient a complete source strike for the host's directional slots.
    for (slot, action, yaw) in [
        (0xf0, MOT_ATTACK_RIGHT1, -1024i16),
        (0xf1, MOT_ATTACK_LEFT1, 1024),
        (0xf2, MOT_ATTACK_BACK, 2048),
    ] {
        let mut clip = clips
            .iter()
            .find(|clip| clip.id == base + 0x74)
            .unwrap()
            .clone();
        clip.id = base + slot;
        for key in &mut clip.bones[0] {
            key.value[1] = key.value[1].wrapping_add(yaw);
        }
        for key in &mut clip.root {
            let [x, y, z] = key.value;
            key.value = match yaw {
                -1024 => [-z, y, x],
                1024 => [z, y, -x],
                _ => [-x, y, -z],
            };
        }
        character.motions.push(MotionRegistration {
            action,
            clip: clip.id,
        });
        let mut hit = hero
            .motions
            .iter()
            .find(|motion| motion.action == 0x74)
            .unwrap()
            .hit
            .unwrap();
        hit.combo = None;
        hits.push((slot as u16, hit));
        clips.push(clip);
    }
    if hero.index == 2 {
        character.motions.push(MotionRegistration {
            action: MOT_ATTACK_LUNGE,
            clip: base + 0x74,
        });
    }
    Ok(Style {
        index: hero.index,
        clips,
        character,
        hits,
    })
}

fn retarget(hero: &Hero, motion: &Motion) -> Result<Clip> {
    let mut clip = Clip {
        id: 0,
        duration: (motion.frames.len() - 1) as i16,
        sweep: -3,
        forward_speed: match motion.action {
            2 => (hero.walk * SCALE * 2.).round() as i16,
            6 => (hero.run * SCALE * 2.).round() as i16,
            8 => -(hero.walk * SCALE * 2.).round() as i16,
            _ => 0,
        },
        side_speed: 0,
        root: Vec::new(),
        bones: vec![Vec::new(); 15],
    };
    let bind = Mat4::from_cols_array(&hero.rig.inverse_bind[ANCHORS[0]])
        .inverse()
        .w_axis
        .truncate();
    if !bind.is_finite() || bind.y.abs() < 1. {
        return Err("Invalid WoH motion root".into());
    }
    let mut previous = [Vec3::ZERO; 15];
    for time in 0..motion.frames.len() {
        // The source loads the next quaternion on even 60 Hz frames and draws
        // the previous sample first (267e80/268f20). Host ticks are 30 Hz.
        let frame = &motion.frames[time.saturating_sub(1)];
        let worlds = world_transforms(&hero.rig, frame);
        let global: [Mat3; 15] = std::array::from_fn(|i| {
            Mat3::from_mat4(worlds[ANCHORS[i]])
                * Mat3::from_mat4(Mat4::from_cols_array(&hero.rig.inverse_bind[ANCHORS[i]]))
                * rest_rotation(i).transpose()
        });
        let position = worlds[ANCHORS[0]].w_axis.truncate();
        clip.root.push(Key {
            time: time as i16,
            value: checked([
                (position.x - bind.x) * SCALE,
                position.y / bind.y * 4096.,
                (position.z - bind.z) * SCALE,
            ])?,
        });
        for i in 0..15 {
            let local =
                PARENTS[i].map_or(global[i], |parent| global[parent].transpose() * global[i]);
            let (y, x, z) = Quat::from_mat3(&local).normalize().to_euler(EulerRot::YXZ);
            let rotation = continuous(Vec3::new(x, y, z), previous[i]);
            previous[i] = rotation;
            clip.bones[i].push(Key {
                time: time as i16,
                value: checked((rotation * (4096. / std::f32::consts::TAU)).to_array())?,
            });
        }
    }
    Ok(clip)
}

fn checked(values: [f32; 3]) -> Result<[i16; 3]> {
    if values
        .iter()
        .any(|v| !v.is_finite() || *v < i16::MIN as f32 || *v > i16::MAX as f32)
    {
        return Err("WoH motion exceeds the host animation range".into());
    }
    Ok(values.map(|v| v.round() as i16))
}

fn continuous(value: Vec3, previous: Vec3) -> Vec3 {
    use std::f32::consts::{PI, TAU};
    let nearest = |v: Vec3| {
        previous + (v - previous + Vec3::splat(PI)).rem_euclid(Vec3::splat(TAU)) - Vec3::splat(PI)
    };
    let a = nearest(value);
    let b = nearest(Vec3::new(PI - value.x, value.y + PI, value.z + PI));
    if a.distance_squared(previous) <= b.distance_squared(previous) {
        a
    } else {
        b
    }
}

fn world_transforms(rig: &Rig, frame: &motions::Frame) -> [Mat4; 31] {
    fn visit(i: usize, rig: &Rig, frame: &motions::Frame, out: &mut [Option<Mat4>; 31]) -> Mat4 {
        if let Some(matrix) = out[i] {
            return matrix;
        }
        let parent = rig.parents[i].map_or(Mat4::IDENTITY, |p| visit(p, rig, frame, out));
        let matrix = parent
            * Mat4::from_rotation_translation(
                Quat::from_array(frame.rotations[i]).normalize().conjugate(),
                Vec3::from(frame.translations[i]),
            );
        out[i] = Some(matrix);
        matrix
    }
    let mut out = [None; 31];
    std::array::from_fn(|i| visit(i, rig, frame, &mut out))
}

pub fn include(library: &mut Library, styles: &[Style]) -> Result<()> {
    let mut bodies = Vec::new();
    for style in styles {
        let source = library
            .get(if style.index == 1 { "disc:1" } else { "disc:0" })
            .or_else(|| {
                library.bodies.iter().find(|body| {
                    body.resource
                        == format!(
                            "tenchu2/actors/{}",
                            ["rikia", "ayamea", "tatua"][style.index]
                        )
                })
            })
            .ok_or("Connect a T1 or T2 player library to prepare Wrath of Heaven combat styles")?;
        let equipment = if style.index == 2 {
            Equipment {
                draw: Draw::Fixed,
                attachments: Vec::new(),
            }
        } else {
            source
                .equipment
                .as_deref()
                .ok_or("Missing host weapon equipment")?
                .clone()
        };
        let hitbox = library
            .moveset_contacts
            .iter()
            .find(|h| h.kind == style.character.weapon)
            .or_else(|| {
                library
                    .bodies
                    .iter()
                    .filter_map(|body| body.imported_moveset.as_ref())
                    .filter(|moves| moves.character.weapon == style.character.weapon)
                    .flat_map(|moves| &moves.attacks)
                    .flat_map(|(_, attack)| attack.contacts.iter().flatten())
                    .map(|contact| &contact.hitbox)
                    .next()
            })
            .ok_or("Missing host weapon contact")?;
        let mut attacks = Vec::new();
        for &(action, hit) in &style.hits {
            let next = match (style.index, action) {
                (2, 0x74) | (0 | 1, 0x74) => Some(MOT_ATTACK_SLASH2),
                (0 | 1, 0x76) => Some(MOT_ATTACK_SLASH3),
                _ => None,
            };
            let contact = |part| {
                Some(Contact {
                    part,
                    hitbox: hitbox.clone(),
                })
            };
            let contacts = [
                contact(13),
                (hit.parts & 0x80000 != 0).then(|| Contact {
                    part: 14,
                    hitbox: hitbox.clone(),
                }),
            ];
            attacks.push((
                Attack {
                    clip: style.character.kind + action as i16,
                    power: hit.power,
                    start: hit.start,
                    end: hit.end,
                    combo: hit.combo.map_or(0, |[a, b]| (a + b) / 2),
                    steering: 0,
                    trail_start: if style.index == 2 { 0 } else { hit.start },
                    trail_end: if style.index == 2 { 0 } else { hit.end },
                },
                ImportedAttack {
                    contacts,
                    combo: [next; 3],
                    combo_window: hit.combo,
                    defer_contact_end: true,
                    turn_on_exit: action >= 0xf0,
                    holster: None,
                },
            ));
        }
        let imported = Arc::new(Imported {
            voice: None,
            character: style.character.clone(),
            clips: style.clips.clone(),
            weapon_frames: Vec::new(),
            attacks,
            equipment: equipment.clone(),
            stealth: None,
        });
        bodies.push(Body {
            id: IDS[style.index].into(),
            name: format!("{} · Wrath of Heaven", NAMES[style.index]),
            resource: format!("wrath/movesets/{}", NAMES[style.index]),
            parts: source.parts.clone(),
            vram: source.vram.clone(),
            character: None,
            imported_moveset: Some(imported),
            clips: Arc::new(style.clips.clone()),
            idle: Some(0),
            think: 0,
            voice: None,
            voice_set: None,
            equipment: Some(Arc::new(equipment)),
            #[cfg(not(target_arch = "wasm32"))]
            native: None,
        });
    }
    library.extra_movesets = bodies;
    Ok(())
}

#[cfg(test)]
mod tests;
