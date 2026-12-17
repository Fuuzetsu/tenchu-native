use super::*;
use tenchu_assets::tenchu1::{Edition, Resources};

#[test]
#[ignore = "requires owned TENCHU_DEMO_DISC, TENCHU_RNK_DISC, TENCHU_SA_DISC, TENCHU_SA_EU_DISC and isolated resource configs"]
fn resource_discs_and_demo_imports() {
    for (key, edition, count) in [
        ("TENCHU_DEMO_DISC", Edition::Demo, 52),
        ("TENCHU_RNK_DISC", Edition::Rittai, 52),
        ("TENCHU_SA_DISC", Edition::StealthAssassinsUs, 62),
        ("TENCHU_SA_EU_DISC", Edition::StealthAssassinsEurope, 62),
    ] {
        let path = std::path::PathBuf::from(std::env::var_os(key).expect(key));
        let disc = crate::source::open_disc(&path).unwrap();
        let resources = Resources::open(&disc).unwrap();
        assert_eq!(resources.edition, edition);
        assert_eq!(resources.hud().unwrap().images.len(), count);
        assert_eq!(discs::connect(&path).unwrap(), edition);
        assert_eq!(discs::path(edition).unwrap(), path.canonicalize().unwrap());
        assert!(
            crate::disc_storage::list()
                .unwrap()
                .iter()
                .any(|entry| entry.path.as_ref() == discs::path(edition).as_ref())
        );
    }
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let library = crate::visuals::appearance::library::Library::load(&assets).unwrap();
    for id in ["demo:130", "demo:96", "demo:97", "demo:98"] {
        let body = library.get(id).unwrap();
        assert_eq!(body.parts.len(), 15);
        assert!(
            body.sources()
                .iter()
                .all(|source| source.id.starts_with("demo/"))
        );
        for hero in 0..2 {
            let mut game = crate::session::Options {
                character: hero,
                ..Default::default()
            }
            .load(&assets)
            .unwrap();
            body.apply_moveset(&mut game, Default::default()).unwrap();
            for tick in 0..180 {
                game.step(if tick % 45 == 0 {
                    tenchu_core::input::SQUARE
                } else {
                    0
                })
                .unwrap_or_else(|e| panic!("{id}, hero {hero}, tick {tick}: {e}"));
            }
            let mut game = crate::session::Options {
                character: hero,
                ..Default::default()
            }
            .load(&assets)
            .unwrap();
            let actor = *game
                .roster
                .order
                .iter()
                .find(|&&actor| {
                    actor != game.player_id
                        && (0x10..0x80).contains(&game.roster.get(actor).kind)
                        && game.editable_actor(actor).is_ok()
                })
                .unwrap();
            let original = game.roster.get(actor).kind;
            crate::enemy_replacements::apply(
                &mut game,
                &std::collections::BTreeMap::from([(
                    actor,
                    crate::enemy_replacements::Replacement {
                        original,
                        model: id.into(),
                    },
                )]),
                &library,
            )
            .unwrap();
            let position = game.roster.get(actor).position;
            game.teleport_player(position.wrapping_add([0, 0, 1500].into()), true)
                .unwrap();
            game.roster.keep_all_active = true;
            for tick in 0..240 {
                game.step(0)
                    .unwrap_or_else(|e| panic!("enemy {id}, hero {hero}, tick {tick}: {e}"));
            }
        }
    }
}

#[test]
#[ignore = "requires connected regional resource configs, TENCHU_DISC, TENCHU_HUD_REVIEW and GPU"]
fn regional_hud_review() {
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let output = std::path::PathBuf::from(std::env::var_os("TENCHU_HUD_REVIEW").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    let mut game = crate::session::Options::default().load(&assets).unwrap();
    for _ in 0..30 {
        game.step(0).unwrap();
    }
    for (health, alert) in [(100, 46), (35, 47), (7, 48), (1, 49)] {
        game.roster.get_mut(game.player_id).health = health;
        for i in 0..5 {
            game.hud.request_life(i, (i as i16 + 1) * 17, 100);
        }
        game.step(0).unwrap();
        game.hud
            .sprites
            .retain(|sprite| !game.mission.images[46..50].contains(&sprite.image));
        let mut ki = tenchu_core::hud::Sprite::new(game.mission.images[alert], [-134, 92]);
        ki.blend = 2;
        game.hud.sprites.push(ki);
        let before = postcard::to_allocvec(&game).unwrap();
        for style in HudArt::ALL {
            for sharp in [false, true] {
                let mut settings = crate::settings::Settings {
                    sharp_text: sharp,
                    ..Default::default()
                };
                settings.graphics.hud_art = style;
                if style != HudArt::Gaisen {
                    assert!(hud::Hud::configured(style).is_some());
                }
                crate::capture::frame_with_settings(
                    &game,
                    &output.join(format!("{style:?}-hp{health}-ki{alert}-sharp{sharp}.png")),
                    &assets,
                    &settings,
                )
                .unwrap();
            }
        }
        assert_eq!(postcard::to_allocvec(&game).unwrap(), before);
    }
}

#[test]
#[ignore = "requires missing TENCHU_RNK_CONFIG, TENCHU_SA_US_CONFIG and TENCHU_SA_EU_CONFIG paths"]
fn disconnected_regional_hud_uses_original_artwork() {
    for edition in [
        Edition::Rittai,
        Edition::StealthAssassinsUs,
        Edition::StealthAssassinsEurope,
    ] {
        assert!(discs::path(edition).is_none());
    }
    for style in HudArt::ALL {
        assert!(hud::Hud::configured(style).is_none());
    }
    let settings: crate::settings::Settings = serde_json::from_str("{}").unwrap();
    assert_eq!(settings.graphics.hud_art, HudArt::Gaisen);
}
