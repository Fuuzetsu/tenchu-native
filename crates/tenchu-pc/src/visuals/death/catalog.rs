use super::*;
use std::collections::BTreeSet;

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
)]
pub enum Source {
    #[default]
    Tenchu1,
    Tenchu2,
    Both,
}

pub type Exclusions = BTreeSet<(Source, i16)>;

impl Source {
    pub fn includes(self, t1: bool, id: i16, excluded: &Exclusions) -> bool {
        self.accepts(t1)
            && !excluded.contains(&(if t1 { Self::Tenchu1 } else { Self::Tenchu2 }, id))
    }

    pub const ALL: [Self; 3] = [Self::Tenchu1, Self::Tenchu2, Self::Both];
    pub fn name(self) -> &'static str {
        match self {
            Self::Tenchu1 => "Tenchu 1",
            Self::Tenchu2 => "Tenchu 2",
            Self::Both => "Both",
        }
    }
    pub fn accepts(self, t1: bool) -> bool {
        self == Self::Both || t1 == (self == Self::Tenchu1)
    }
}

pub fn tenchu1(assets: &GameAssets<impl ReadAt>) -> Result<Vec<Clip>> {
    let executable = Executable::new(&assets.executable)?;
    let reference = tenchu_assets::model::archive(&assets.asset("HUMAN/RIKIMARU.MAD")?)?;
    let parents = super::super::appearance::parents(&reference);
    let mut wanted = BTreeSet::new();
    let mut compatible = BTreeMap::new();
    for character in executable.characters()? {
        // game_types.h character pages: ordinary people, guards and ninja.
        // Bosses, undead and beasts can share the human hierarchy.
        if !matches!(character.kind, 0x00..=0x63 | 0x90..=0x96) {
            continue;
        }
        let human = if let Some(human) = compatible.get(&character.model) {
            *human
        } else {
            let parts = tenchu_assets::model::archive(
                &assets.asset(&format!("HUMAN/{}.MAD", character.model))?,
            )?;
            let human = super::super::appearance::parents(&parts) == parents;
            compatible.insert(character.model.clone(), human);
            human
        };
        if human {
            wanted.extend(
                character
                    .motions
                    .iter()
                    .filter(|r| matches!(r.action, MOT_DEAD | MOT_DEAD_ALT) && r.clip >= 0)
                    .map(|r| r.clip),
            );
        }
    }
    wanted.extend(
        executable
            .common_motions()?
            .iter()
            .filter(|r| matches!(r.action, MOT_DEAD | MOT_DEAD_ALT) && r.clip >= 0)
            .map(|r| r.clip),
    );
    // Hikone survives this knockdown. Bizenya also registers it as MOT_DEAD.
    wanted.remove(&422);
    let mut found = BTreeMap::new();
    for path in assets
        .archive
        .files
        .keys()
        .filter(|p| p.starts_with("K:/WORK/CDIMAGE/HUMAN/MOTION/") && p.ends_with(".AMD"))
    {
        for clip in tenchu_assets::motion::parse(&assets.asset(path)?)? {
            if wanted.contains(&clip.id) {
                found.entry(clip.id).or_insert(clip);
            }
        }
    }
    if let Some(id) = wanted.iter().find(|id| !found.contains_key(id)) {
        return Err(format!("Missing humanoid death motion {id}"));
    }
    Ok(found
        .into_values()
        .filter(|clip| clip.duration > 0)
        .collect())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn tenchu2(disc: &tenchu_assets::disc::Disc<impl ReadAt>) -> Result<Vec<Clip>> {
    use tenchu_assets::tenchu2::{motions, registry::Registry};
    let registry = Registry::load(disc)?;
    let rig = |name: &str| tenchu_assets::tenchu2::characters::rig(disc, name).map(|rig| rig.parts);
    let parents = super::super::appearance::parents(&rig("rikimaru")?);
    let mut compatible = BTreeMap::new();
    let mut wanted = BTreeSet::new();
    for actor in &registry.actors {
        // actor.h: heroes, palace civilians, guards/ninja and town civilians.
        // The ninja dog (0x1a), animal page and named bosses are separate.
        if !matches!(actor.kind, 0x00..=0x02 | 0x10..=0x13 | 0x20..=0x6f) {
            continue;
        }
        let human = if let Some(human) = compatible.get(&actor.model) {
            *human
        } else {
            let human = super::super::appearance::parents(&rig(&actor.model)?) == parents;
            compatible.insert(actor.model.clone(), human);
            human
        };
        if human {
            wanted.extend(
                (0xb00..=0xb05)
                    .filter_map(|action| registry.clip(actor.kind, action))
                    .filter(|&id| id >= 0),
            );
        }
    }
    // The civilian collapse ends seated on the player rig.
    wanted.remove(&725);
    let found = motions::collect(disc, wanted.clone())?;
    if let Some(id) = wanted.iter().find(|id| !found.contains_key(id)) {
        return Err(format!("Missing T2 humanoid death motion {id}"));
    }
    Ok(found
        .into_values()
        .filter(|clip| clip.duration > 0)
        .map(|clip| {
            let mut converted = clip.gaisen_pose();
            converted.forward_speed = clip.forward_speed;
            converted.side_speed = clip.side_speed;
            converted
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires both discs; parse and animate every imported humanoid death on both T1 heroes"]
    fn death_catalogues_animate_every_source_clip() {
        let assets =
            crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
        let disc =
            crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
        let t1 = tenchu1(&assets).unwrap();
        let t2 = tenchu2(&disc).unwrap();
        println!("Humanoid death catalogue: T1={} T2={}", t1.len(), t2.len());
        assert!(t1.len() > 4 && t2.len() > 5);
        assert!(!t1.iter().any(|c| c.id == 422));
        assert!(!t2.iter().any(|c| c.id == 725));
        assert!(t1.iter().chain(&t2).all(|clip| clip.duration > 0));
        for hero in 0..2 {
            let game = crate::session::Options {
                character: hero,
                ..Default::default()
            }
            .load(&assets)
            .unwrap();
            let mut motion = game.player().motion.clone();
            for (source, clips) in [("T1", &t1), ("T2", &t2)] {
                for (index, clip) in clips.iter().enumerate() {
                    motion.clip = Some(index);
                    motion.mask = u32::MAX;
                    motion.loops = 0;
                    for frame in 0..=clip.duration {
                        motion.count = frame;
                        motion
                            .step(clips, &game.math.tables.hermite)
                            .unwrap_or_else(|e| {
                                panic!("{source} clip {} frame {frame}: {e}", clip.id)
                            });
                        let matrices = motion
                            .pose
                            .matrices(&game.math, game.player().root(&game.math));
                        assert_eq!(matrices.len(), game.player().parts.len());
                    }
                }
            }
        }
    }
}
