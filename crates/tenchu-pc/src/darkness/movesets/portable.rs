//! Adapt the PS2 and PSP TgMD poses to the shared character wardrobe.
//! Local joint channels follow Kurenai's bones::unpack and PSP joint_stream.
use super::*;
use crate::startup::Destination;
use tenchu_assets::kurenai::{
    self,
    motion::{
        self,
        style::{Fighter, JOINTS, TO_S4, contact},
    },
    player::Hero as Actor,
};

pub(crate) struct Source {
    pub id: String,
    pub name: String,
    pub hero: Hero,
}

pub(crate) fn fighters(game: Destination) -> Result<Vec<Source>> {
    let Some(path) = game.connected()? else {
        return Ok(Vec::new());
    };
    let disc = crate::source::open_disc(&path)?;
    match game {
        Destination::Taizen => {
            let psp = tenchu_taizen::Game::new(
                tenchu_taizen::Assets::open(disc)?,
                tenchu_taizen::Language::Japanese,
            )?;
            crate::settings::taizen::NAMES
                .iter()
                .enumerate()
                .map(|(i, label)| {
                    let id = format!("taizen/{i}");
                    let hero = hero(&psp.fighter(i as u8)?, &id)?;
                    Ok(Source {
                        id,
                        name: format!("{label} · Taizen"),
                        hero,
                    })
                })
                .collect()
        }
        Destination::Kurenai => {
            let ps2 = kurenai::Assets::open(disc)?;
            [(Actor::Rin, "kurenai/0"), (Actor::Ayame, "kurenai/5")]
                .into_iter()
                .map(|(actor, id)| {
                    let hero = hero(&ps2.fighter(actor)?, id)?;
                    Ok(Source {
                        id: id.into(),
                        name: format!("{actor:?} · Kurenai"),
                        hero,
                    })
                })
                .collect()
        }
        _ => Err("Expected a TgMD disc".into()),
    }
}

pub(crate) fn include_styles(library: &mut Library, game: Destination) -> Result<()> {
    let base = if game == Destination::Taizen {
        0x2000
    } else {
        0x2500
    };
    let mut styles = Vec::new();
    for (i, source) in fighters(game)?.into_iter().enumerate() {
        let id = source.id;
        match build(
            &source.hero,
            base + i as i16 * 0x20,
            id.clone(),
            source.name,
        ) {
            Ok(s) => styles.push(s),
            Err(e) => eprintln!("Skipping {id} combat style: {e}"),
        }
    }
    include(library, &styles)
}

fn frame(rig: &Rig, key: &motion::Frame) -> motions::Frame {
    let mut sample = motions::Frame {
        rotations: [Quat::IDENTITY.to_array(); 31],
        translations: rig.translations,
    };
    for (i, &j) in TO_S4[..motion::BONES].iter().enumerate() {
        let j = usize::from(j);
        let track = match i {
            0 | 1 => i * 2,
            _ => i,
        };
        if matches!(i, 0 | 1 | 4 | 6) {
            sample.translations[j] = std::array::from_fn(|a| f32::from(key[track][a]) / 32.);
        }
        if !matches!(i, 2 | 3 | 4 | 6) {
            let q = Quat::from_array(key[track + usize::from(i < 2)].map(f32::from));
            if q.length_squared() > 0. {
                sample.rotations[j] = q.conjugate().normalize().to_array();
            }
        }
    }
    sample
}

fn rig(source: &motion::Rig) -> Result<Rig> {
    // Check the parent graph before passing it to the recursive pose walker.
    for &link in &source.parents {
        let mut next = link;
        for _ in 0..motion::BONES {
            let Some(i) = next else { break };
            next = *source.parents.get(i).ok_or("Invalid fighter joint")?;
        }
        if next.is_some() {
            return Err("Invalid fighter skeleton".into());
        }
    }
    let mut rig = Rig {
        inverse_bind: JOINTS.map(|i| source.bind[i]),
        translations: [[0.; 3]; 31],
        parents: [None; 31],
    };
    for (j, &i) in JOINTS.iter().enumerate() {
        let mapped = usize::from(TO_S4[i]);
        if mapped == j {
            rig.translations[j] = source.translations[i];
            rig.parents[j] = source.parents[i].map(|p| usize::from(TO_S4[p]));
        } else {
            rig.parents[j] = Some(mapped)
        }
    }
    Ok(rig)
}

pub(crate) fn mapping(profile: &Fighter, index: usize) -> Result<Vec<(u16, u16)>> {
    let first = profile
        .strike()
        .ok_or("No melee contact in source moveset")?;
    let mut table = vec![
        (0, 0),
        (1, 2),
        (3, 6),
        (4, 8),
        (14, 0x0e),
        (106, 0x87),
        (first, 0x74),
    ];
    if first == 84 {
        table.extend(if index == 3 {
            [(85, 0x75), (86, 0x76)]
        } else {
            [(85, 0x76), (86, 0x78)]
        });
    }
    if first != 92 {
        table.push((92, 0x73));
    }
    Ok(table)
}

pub(crate) fn hero(profile: &Fighter, model: &str) -> Result<Hero> {
    let rig = rig(&profile.rig)?;
    let index = match model {
        "kurenai/5" | "taizen/1" => 1,
        "taizen/3" => 3,
        _ if profile.weapon == 0 => 3,
        _ => 0,
    };
    let mut motions = Vec::new();
    for (action, slot) in mapping(profile, index)? {
        let Some(clip) = profile.clips.get(&action) else {
            continue;
        };
        let hit = contact(clip).map(|(start, end, power, parts)| motions::Hit {
            start,
            end,
            power,
            parts,
            combo: profile.combo.get(&action).copied(),
        });
        if matches!(action, 84..=86 | 92) && hit.is_none() {
            continue;
        }
        let mut frames = Vec::with_capacity(usize::from(clip.end) + 1);
        for key in &clip.frames {
            let next = frame(&rig, key);
            if let Some(last) = frames.last() {
                frames.push(interpolate(last, &next, 0.5));
            }
            frames.push(next);
        }
        frames.truncate(usize::from(clip.end) + 1);
        if frames.is_empty() {
            return Err("Empty character motion".into());
        }
        motions.push(Motion {
            action: slot,
            hit,
            frames,
        });
    }
    Ok(Hero {
        index,
        model: model.into(),
        rig,
        motions,
        walk: profile.walk,
        run: profile.run,
        turn: profile.turn,
    })
}

use std::collections::BTreeMap;
use tenchu_rfd::PlayerMotion;

/// Convert rotations via the two bind poses. The host owns root motion,
/// collision, event masks, transitions and the length of each action.
pub(crate) fn exchange(source: &Hero, target: &Hero) -> Result<Vec<PlayerMotion>> {
    let bind: [Quat; 31] = std::array::from_fn(|j| {
        let inverse = |hero: &Hero| {
            Quat::from_mat4(&Mat4::from_cols_array(&hero.rig.inverse_bind[j])).normalize()
        };
        inverse(source) * inverse(target).conjugate()
    });
    let mut out = Vec::new();
    for dest in &target.motions {
        let keys = actions(target.index, dest.action);
        let Some(clip) = source.motions.iter().find(|m| {
            if keys.is_empty() {
                return m.action == dest.action;
            }
            actions(source.index, m.action)
                .iter()
                .any(|a| keys.contains(a))
                && m.hit.is_some() == dest.hit.is_some()
        }) else {
            continue;
        };
        let contact = dest.hit.zip(clip.hit).map(|(t, s)| (t, [s.start, s.end]));
        let count = dest.frames.len();
        let rotations = (0..count)
            .map(|tick| {
                let time = playstation::sample_time(
                    tick,
                    count - 1,
                    (clip.frames.len() - 1) as i16,
                    contact,
                );
                let pose = world_transforms(&source.rig, &clip.frames[time as usize]);
                let globals: [Quat; 31] =
                    std::array::from_fn(|i| Quat::from_mat4(&pose[i]).normalize() * bind[i]);
                std::array::from_fn(|j| {
                    let parent = target.rig.parents[j].map_or(Quat::IDENTITY, |p| globals[p]);
                    let [x, y, z, w] = (parent.conjugate() * globals[j]).normalize().to_array();
                    [-x, y, -z, w].map(|v| (v * 30000.).round() as i16)
                })
            })
            .collect();
        out.push(PlayerMotion {
            action: dest.action,
            power: clip.hit.map(|h| h.power as u16),
            rotations,
        });
    }
    if !out.iter().any(|m| m.action == 0x74 && m.power.is_some()) {
        return Err("No compatible opening strike".into());
    }
    Ok(out)
}

pub(crate) fn install(
    mut profile: Fighter,
    index: usize,
    styles: Vec<PlayerMotion>,
) -> Result<BTreeMap<u16, motion::Clip>> {
    use kurenai::sequence::Event;
    let mut replaced = BTreeMap::new();
    for (id, slot) in mapping(&profile, index)? {
        let Some(style) = styles.iter().find(|m| m.action == slot) else {
            continue;
        };
        let Some(mut clip) = profile.clips.remove(&id) else {
            continue;
        };
        for (i, frame) in clip.frames.iter_mut().enumerate() {
            let pose = style
                .rotations
                .get(i * 2)
                .or_else(|| style.rotations.last())
                .ok_or("Empty source pose")?;
            for (j, &joint) in TO_S4[..motion::BONES].iter().enumerate() {
                let track = match j {
                    0 => 1,
                    1 => 3,
                    2 | 3 | 4 | 6 => continue,
                    _ => j,
                };
                let [x, y, z, w] = pose[usize::from(joint)].map(f32::from);
                frame[track] = [x, -y, z, w].map(|v| (v * (4096. / 30000.)).round() as i16);
            }
        }
        if let Some(power) = style.power
            && let Some(sequence) = &mut clip.sequence
        {
            for command in &mut sequence.commands {
                if let Event::AttackOn(hit) = &mut command.event
                    && hit.damage > 0
                {
                    hit.damage = power.min(i16::MAX as u16) as i16;
                }
            }
        }
        replaced.insert(id, clip);
    }
    Ok(replaced)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires connected Taizen and Kurenai discs"]
    fn portable_disc_combat_profiles() -> Result<()> {
        for game in [Destination::Kurenai, Destination::Taizen] {
            let sources = fighters(game)?;
            assert_eq!(
                sources.len(),
                if game == Destination::Taizen { 33 } else { 2 }
            );
            for source in sources {
                let hero = &source.hero;
                let style = build(hero, 0x2000, source.id.clone(), source.name)
                    .map_err(|e| format!("{}: {e}", source.id))?;
                assert!(
                    style
                        .hits
                        .iter()
                        .any(|(slot, h)| *slot == 0x74 && h.power > 0)
                );
                assert!(
                    style
                        .character
                        .motions
                        .iter()
                        .any(|m| m.action == MOT_NORMAL)
                );
                assert!(style.character.motions.iter().any(|m| m.action == MOT_MOVE));
            }
        }
        Ok(())
    }
}
