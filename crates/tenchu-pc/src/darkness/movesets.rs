#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod playstation;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod portable;
use super::models::{ANCHORS, PARENTS, SCALE, rest_rotation};
use crate::visuals::appearance::library::{Body, Library};
use glam::{EulerRot, Mat3, Mat4, Quat, Vec3};
use std::sync::Arc;
use tenchu_assets::{
    ReadAt, Result,
    darkness::motions::{self, Hero, Motion, Rig},
    disc::Disc,
    executable::{Character, MotionRegistration},
    motion::{Clip, Key},
    weapon::{Attack, Contact, Draw, Equipment, ImportedAttack, kind},
};
use tenchu_core::{game::moveset::Imported, ids::*};

pub struct Style {
    id: String,
    name: String,
    index: usize,
    clips: Vec<Clip>,
    character: Character,
    hits: Vec<(u16, motions::Hit)>,
}

const NAMES: [&str; 4] = ["Rikimaru", "Ayame", "Tesshu", "Tatsumaru"];
const WOH_IDS: [&str; 3] = ["woh:rikimaru", "woh:ayame", "woh:tesshu"];
const IDS: [&str; 4] = ["rfd:rikimaru", "rfd:ayame", "rfd:tesshu", "rfd:tatsumaru"];

pub fn for_body(id: &str) -> Option<&str> {
    if id.starts_with("pack:taizen/") {
        return id.strip_prefix("pack:");
    }
    if let Some(n) = id.strip_prefix("pack:kurenai/") {
        return match n.parse::<u16>().ok()? {
            0..=2 => Some("kurenai/0"),
            5..=9 => Some("kurenai/5"),
            _ => None,
        };
    }
    if id == "pack:rfd/bs01" {
        return Some(IDS[3]);
    }
    if let Some(offset) = id.strip_prefix("pack:woh/") {
        let name = super::catalog::ps2::name(usize::from_str_radix(offset, 16).ok()?)?;
        return NAMES[..WOH_IDS.len()]
            .iter()
            .position(|hero| name.split(" · ").next() == Some(hero))
            .map(|i| WOH_IDS[i]);
    }
    let body = id.strip_prefix("pack:rfd/")?;
    if let Some(i) = tenchu_assets::darkness::characters::fighter(body) {
        return Some(IDS[i]);
    }
    let id = body.split(':').next()?;
    let list = tenchu_assets::darkness::arena::FIGHTERS;
    let i = tenchu_assets::darkness::arena::moveset(id)?;
    (list[i].id != 23).then_some(list[i].name)
}

pub fn load(disc: &Disc<impl ReadAt>) -> Result<Vec<Style>> {
    let mut styles = motions::combat_styles(disc)?
        .iter()
        .map(|hero| convert(hero, super::Edition::of(disc)))
        .collect::<Result<Vec<_>>>()?;
    for (fighter, hero) in motions::arena_styles(disc)? {
        let key = tenchu_assets::darkness::arena::FIGHTERS
            .iter()
            .position(|f| f.id == fighter.id)
            .unwrap();
        match build(
            &hero,
            0x1800 + key as i16 * 0x20,
            fighter.name.into(),
            format!("{} · RFD", fighter.name),
        ) {
            Ok(style) => styles.push(style),
            Err(e) => eprintln!("Skipping {} style: {e}", fighter.name),
        }
    }
    Ok(styles)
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
        0x75 if index >= 2 => &[MOT_ATTACK_SLASH2],
        0x76 if index == 3 => &[MOT_ATTACK_SLASH3],
        0x77 if index == 3 => &[MOT_ATTACK_LUNGE],
        0x76 => &[MOT_ATTACK_SLASH2],
        0x78 => &[MOT_ATTACK_SLASH3],
        0x73 => &[MOT_ATTACK_LUNGE],
        0x8d => &[MOT_ATTACK_CROUCH],
        _ => &[],
    }
}

fn convert(hero: &Hero, edition: super::Edition) -> Result<Style> {
    let base = if edition == super::Edition::Xbox {
        0x1000
    } else {
        0x1400
    } + hero.index as i16 * 0x100;
    let (id, name) = identity(edition, hero.index);
    build(hero, base, id.into(), name)
}

pub(crate) fn identity(edition: super::Edition, index: usize) -> (&'static str, String) {
    let id = if edition == super::Edition::Xbox {
        IDS[index]
    } else {
        WOH_IDS[index]
    };
    (id, format!("{} · {}", NAMES[index], edition.name()))
}

// Native T2 clips start at 0x3000. The extra fighters only use a
// subset of S4 actions, so allocate 32 IDs per fighter below that limit.
fn clip_id(base: i16, action: u16) -> i16 {
    base + if base < 0x1800 {
        action as i16
    } else {
        match action {
            0x73..=0x78 => 16 + (action as i16 - 0x73),
            0x87 => 22,
            0x8d => 23,
            0xf0..=0xf2 => 24 + (action as i16 - 0xf0),
            _ => action as i16,
        }
    }
}

fn build(hero: &Hero, base: i16, id: String, name: String) -> Result<Style> {
    let mut character = Character {
        kind: base,
        weapon: [kind::NINJA, kind::KODATI, kind::FIST, kind::FIST][hero.index],
        turn: (hero.turn * 4096. / std::f32::consts::TAU).round() as i16,
        health: 100,
        width: 0,
        height: 0,
        model: format!("darkness/{}", NAMES[hero.index]),
        motions: Vec::new(),
    };
    let mut clips = Vec::new();
    let mut hits = Vec::new();
    for motion in &hero.motions {
        let mut clip = retarget(hero, motion)?;
        clip.id = clip_id(base, motion.action);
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
            .find(|clip| clip.id == clip_id(base, 0x74))
            .ok_or("Missing opening strike")?
            .clone();
        clip.id = clip_id(base, slot);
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
            .and_then(|m| m.hit)
            .ok_or("Missing opening hit")?;
        hit.combo = None;
        hits.push((slot, hit));
        clips.push(clip);
    }
    if hero.index == 2 {
        character.motions.push(MotionRegistration {
            action: MOT_ATTACK_LUNGE,
            clip: base + 0x74,
        });
    }
    Ok(Style {
        id,
        name,
        index: hero.index,
        clips,
        character,
        hits,
    })
}

fn retarget(hero: &Hero, motion: &Motion) -> Result<Clip> {
    let mut clip = Clip {
        id: 0,
        duration: 0,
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
        return Err("Invalid imported motion root".into());
    }
    let mut previous = [Vec3::ZERO; 15];
    // Both EM08 profiles move without alternating support feet.
    let moving = clip.forward_speed != 0 && hero.model != "em08";
    let count = if moving {
        stride_ticks(&hero.rig, motion, clip.forward_speed)?
    } else {
        motion.frames.len()
    };
    clip.duration = (count - 1) as i16;
    let mut feet = Vec::new();
    for time in 0..count {
        let worlds = if moving {
            let phase = time * motion.frames.len();
            let index = phase / count;
            let next = (index + 1) % motion.frames.len();
            let fraction = (phase % count) as f32 / count as f32;
            let sample = interpolate(&motion.frames[index], &motion.frames[next], fraction);
            let worlds = world_transforms(&hero.rig, &sample);
            feet.push(foot_positions(&worlds));
            worlds
        } else {
            // Preserve the held first sample on the authored melee event timeline.
            let index = if motion.hit.is_some() {
                time.saturating_sub(1)
            } else {
                time
            };
            world_transforms(&hero.rig, &motion.frames[index])
        };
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
    if moving {
        align_steps(&mut clip, &feet)?;
    }
    Ok(clip)
}

// Midpoints between the ankle and toe on the two S4 legs, in host units.
// At yaw zero both host engines move along -Z for positive forward speed.
fn foot_positions(worlds: &[Mat4; 31]) -> [f32; 2] {
    [24, 29].map(|i| (worlds[i].w_axis.z + worlds[i + 1].w_axis.z) * 0.5 * SCALE)
}

fn stride_ticks(rig: &Rig, motion: &Motion, speed: i16) -> Result<usize> {
    // The dash returns control at its authored end. Only retime looping walks.
    if motion.action == 6 {
        return Ok(motion.frames.len());
    }
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    for frame in &motion.frames {
        let [left, right] = foot_positions(&world_transforms(rig, frame));
        min = min.min(left - right);
        max = max.max(left - right);
    }
    // The two extremes of foot separation span one full stride.
    let ticks = ((max - min) / f32::from(speed).abs()).round() as usize;
    if !(2..=4096).contains(&ticks) {
        return Err("Invalid imported stride".into());
    }
    Ok(ticks)
}

fn interpolate(a: &motions::Frame, b: &motions::Frame, t: f32) -> motions::Frame {
    motions::Frame {
        rotations: std::array::from_fn(|i| {
            Quat::from_array(a.rotations[i])
                .normalize()
                .slerp(Quat::from_array(b.rotations[i]).normalize(), t)
                .to_array()
        }),
        translations: std::array::from_fn(|i| {
            Vec3::from(a.translations[i])
                .lerp(Vec3::from(b.translations[i]), t)
                .to_array()
        }),
    }
}

fn align_steps(clip: &mut Clip, feet: &[[f32; 2]]) -> Result<()> {
    // The supporting foot travels opposite to the actor. Accumulate its
    // displacement through the wrap, then remove the linear part already
    // supplied by the host velocity. A loop must introduce no root drift.
    let sign = f32::from(clip.forward_speed.signum());
    let mut travel = 0.;
    let mut offsets = Vec::new();
    for (i, &[left, right]) in feet.iter().enumerate() {
        offsets.push(travel);
        let next = feet[(i + 1) % feet.len()];
        travel += ((next[0] - left) * sign).max((next[1] - right) * sign) * sign;
    }
    let stride = travel / feet.len() as f32;
    for (i, offset) in offsets.iter_mut().enumerate() {
        *offset = i as f32 * stride - *offset;
    }
    let center = offsets.iter().sum::<f32>() / offsets.len() as f32;
    for (key, offset) in clip.root.iter_mut().zip(offsets) {
        let z = (offset - center).round() as i32;
        key.value[2] = i16::try_from(i32::from(key.value[2]).saturating_add(z))
            .map_err(|_| "imported stride exceeds the host animation range")?;
    }
    Ok(())
}

fn checked(values: [f32; 3]) -> Result<[i16; 3]> {
    if values
        .iter()
        .any(|v| !v.is_finite() || *v < i16::MIN as f32 || *v > i16::MAX as f32)
    {
        return Err("imported motion exceeds the host animation range".into());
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

pub(crate) use tenchu_rfd::retarget::world_transforms;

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
                            ["rikia", "ayamea", "tatua", "tatua"][style.index]
                        )
                })
            })
            .ok_or("Connect a T1 or T2 player library to prepare imported combat styles")?;
        let equipment = if style.index >= 2 {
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
                (_, 0x74) => Some(MOT_ATTACK_SLASH2),
                (3, 0x75) => Some(MOT_ATTACK_SLASH3),
                (0 | 1, 0x76) => Some(MOT_ATTACK_SLASH3),
                _ => None,
            };
            let next = next.filter(|&action| {
                style
                    .character
                    .motions
                    .iter()
                    .any(|motion| motion.action == action)
            });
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
                    clip: clip_id(style.character.kind, action),
                    power: hit.power,
                    start: hit.start,
                    end: hit.end,
                    combo: hit.combo.map_or(0, |[a, b]| (a + b) / 2),
                    steering: 0,
                    trail_start: if style.index >= 2 { 0 } else { hit.start },
                    trail_end: if style.index >= 2 { 0 } else { hit.end },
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
            id: style.id.clone(),
            name: style.name.clone(),
            resource: format!("darkness/movesets/{}", style.id),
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
    library
        .extra_movesets
        .retain(|b| !bodies.iter().any(|style| style.id == b.id));
    library.extra_movesets.extend(bodies);
    Ok(())
}

#[cfg(test)]
mod tests;
