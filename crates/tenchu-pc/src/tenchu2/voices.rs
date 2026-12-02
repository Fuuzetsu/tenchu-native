use tenchu_assets::{Result, executable::Executable, stage::imports::Voice};

#[cfg(not(target_arch = "wasm32"))]
use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use tenchu_assets::{
    audio::stream::Clip,
    tenchu2::{Edition, characters, registry::Registry},
};

#[cfg(not(target_arch = "wasm32"))]
pub fn selected_hero(id: &str) -> Option<(Edition, u8)> {
    [Edition::Japan, Edition::Europe]
        .into_iter()
        .find_map(|edition| {
            characters::hero(id.strip_prefix(edition.model_prefix())?)
                .map(|hero| (edition, hero as u8))
        })
}

#[cfg(not(target_arch = "wasm32"))]
pub fn death_clip(edition: Edition, hero: u8, falling: bool) -> Option<Arc<Clip>> {
    load_death_clip(&super::discs::open(edition)?, hero, falling)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn imported_death_clip(kind: i16, falling: bool) -> Option<Arc<Clip>> {
    let (edition, kind) = imported_source(kind)?;
    let disc = super::discs::open(edition)?;
    let hero = if kind < 3 {
        kind as u8
    } else {
        let registry = Registry::load(&disc).ok()?;
        characters::hero(
            &registry
                .actors
                .iter()
                .find(|actor| actor.kind == kind)?
                .model,
        )? as u8
    };
    load_death_clip(&disc, hero, falling)
}

// These are the existing saved kinds assigned by appearance/library/tenchu2/moveset.
#[cfg(not(target_arch = "wasm32"))]
pub fn imported_source(kind: i16) -> Option<(Edition, i16)> {
    for (edition, base) in [(Edition::Japan, 0x3000), (Edition::Europe, 0x4800)] {
        for hero in 0..3 {
            if kind == base + hero * 0x801 {
                return Some((edition, hero));
            }
        }
    }
    match kind {
        0x6800..0x7400 => Some((Edition::Japan, kind - 0x6800)),
        0x7400..=i16::MAX => Some((Edition::Europe, kind - 0x7400)),
        _ => None,
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn load_death_clip(
    disc: &tenchu_assets::disc::Disc<impl tenchu_assets::ReadAt>,
    hero: u8,
    falling: bool,
) -> Option<Arc<Clip>> {
    if hero >= 3 {
        return None;
    }
    let tracks = tenchu_assets::tenchu2::music::cues(disc).ok()?;
    let track = tracks.get(&(14 + u16::from(hero) * 2 + u16::from(falling)))?;
    Some(Arc::new(Clip::load(disc, track).ok()?))
}

// Sandbox combat still uses Gaisen's sound events. Match the body rather than
// the selected sword/spear/archer AI, which otherwise gives every actor a man's voice.
pub fn donor_kind(model: &str) -> Option<i16> {
    match model {
        "rikimaru" | "rikia" => Some(0),
        "ayame" | "ayamea" => Some(1),
        "yasha" | "karakuno" | "mizukuno" | "roukuno" | "kagami" | "kagami2" | "kagami3"
        | "byakko" | "yuki" | "kei" | "kiku" | "jochu" | "muraa" | "ol" | "kizoku" | "rouba" => {
            Some(0x22)
        }
        _ => None,
    }
}

pub fn donor(executable: &Executable<'_>, model: &str) -> Result<Option<Voice>> {
    let Some(kind) = donor_kind(model) else {
        return Ok(None);
    };
    if kind < 2 {
        return Ok(Some(Voice {
            stage: 0,
            character: kind,
            program: 5,
        }));
    }
    for stage in 0..11 {
        if let Some(program) = executable
            .appearance(stage)?
            .iter()
            .position(|&k| k == kind)
        {
            return Ok(Some(Voice {
                stage,
                character: 0,
                program: program + 6,
            }));
        }
    }
    Err(format!("Missing Gaisen voice donor {kind:#x}"))
}
