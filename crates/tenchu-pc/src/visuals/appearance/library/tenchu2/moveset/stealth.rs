use super::*;
use tenchu_assets::audio::{
    bank::Bank,
    voice::{Dialect, VoiceSet},
};
use tenchu_core::game::moveset::stealth::{EU_CLIPS, HERO_CLIPS, Imported, JP_CLIPS};

pub(crate) fn load(
    disc: &Disc<impl ReadAt>,
    registry: &Registry,
) -> Result<BTreeMap<i16, Imported>> {
    let events = Registry::stealth_events_30hz(disc)?;
    let source = motions::collect(
        disc,
        (0..3)
            .flat_map(|hero| {
                (0..7)
                    .flat_map(move |style| [0x920 + style, 0xb10 + style])
                    .filter_map(move |action| registry.clip(hero, action))
            })
            .collect(),
    )?;
    let mut out = BTreeMap::new();
    for hero in 0..3 {
        let base = match registry.edition {
            Edition::Japan => JP_CLIPS,
            Edition::Europe => EU_CLIPS,
        } + hero * HERO_CLIPS;
        let mut clips = BTreeMap::new();
        let mut motions = Vec::new();
        for style in 0..7 {
            for (action, original) in [
                (MOT_ATTACK_IMPORTED_FRONT + style, 0x920 + style),
                (MOT_DEAD_IMPORTED_FRONT + style, 0xb10 + style),
            ] {
                let id = registry
                    .clip(hero, original)
                    .ok_or("Missing paired Tenchu 2 registration")?;
                if !(0..HERO_CLIPS).contains(&id) {
                    return Err("Paired Tenchu 2 clip exceeds import range".into());
                }
                let source = source.get(&id).ok_or("Missing paired Tenchu 2 motion")?;
                let mut clip = source.gaisen_pose();
                clip.id = base + id;
                clip.sweep = (-i32::from(source.blend))
                    .try_into()
                    .map_err(|_| "Paired Tenchu 2 blend out of range")?;
                clip.forward_speed = source.forward_speed;
                clip.side_speed = source.side_speed;
                motions.push(MotionRegistration {
                    action,
                    clip: clip.id,
                });
                clips.insert(clip.id, clip);
            }
        }
        let source = tenchu2::audio::sound_bank(disc, hero as usize, 0)?;
        let mut bank = Bank {
            volume: source.volume,
            pan: source.pan,
            programs: Vec::new(),
            samples: Vec::new(),
        };
        for program in 0..2 {
            bank.import_program(&source, program)?;
        }
        out.insert(
            hero,
            Imported {
                motions,
                clips: clips.into_values().collect(),
                events: std::array::from_fn(|style| {
                    events[hero as usize][[3, 4, 5, 6, 1, 2, 0][style]].clone()
                }),
                sound: Arc::new(VoiceSet {
                    bank: Arc::new(bank),
                    dialect: Dialect::Tenchu2,
                    weapon_cue_program: None,
                }),
            },
        );
    }
    Ok(out)
}
