use std::sync::Arc;
use tenchu_assets::audio::{
    stream::Clip,
    voice::{Dialect, Sourced},
};
use tenchu_core::{
    audio::Sound,
    game::{Game, moveset::SELECTED_VOICE},
};

pub fn selected_death(game: &Game, event: &mut Sourced<Sound>) -> Option<Arc<Clip>> {
    let original = event.player_death?;
    let voice = game
        .mission
        .moveset_voices
        .get(&SELECTED_VOICE)
        .or_else(|| {
            game.moveset
                .kind
                .and_then(|kind| game.mission.moveset_voices.get(&kind))
        })?;
    let falling = original == 0x49;
    #[cfg(not(target_arch = "wasm32"))]
    if voice.dialect == Dialect::Tenchu2 {
        use crate::tenchu2::voices;
        let clip = if game.moveset.voice_model.is_empty() {
            game.moveset
                .kind
                .and_then(|kind| voices::imported_death_clip(kind, falling))
        } else {
            voices::selected_hero(&game.moveset.voice_model)
                .and_then(|(edition, hero)| voices::death_clip(edition, hero, falling))
        };
        if clip.is_some() {
            return clip;
        }
    }
    let cue = if falling && voice.gaisen_player_cue(0x49) {
        0x49
    } else {
        voice.cue(Dialect::Gaisen, 8, true)
    };
    // Keep authored VAB pitch/envelope/loop behavior for NPCs and T1 heroes.
    // Empty T2 hero death tones need the original campaign voice if XA is unavailable.
    if tenchu_audio::voice_clip(&voice.bank, cue, 44100 * 3).is_some() {
        event.sound.id = cue;
        event.bank = Some(voice.bank.clone());
    } else {
        event.sound.id = original;
        event.bank = None;
    }
    None
}
