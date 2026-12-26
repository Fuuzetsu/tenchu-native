use super::*;
use crate::{Game, Pad, campaign::Hero, extra::source, fixtures::EndMovies};
use tenchu_assets::{
    executable::Executable, game::GameAssets, script::Language, stage::MissionAssets,
};

fn region_position(
    terrain: &tenchu_assets::terrain::AreaMap,
    bounds: [[i16; 2]; 3],
) -> Result<[f32; 3]> {
    use tenchu_core::{
        math::Position,
        terrain::{Cursor, NONE, level},
    };
    let centre = |cell: i16| i32::from(cell) * 1000 + if cell < 0 { -500 } else { 500 };
    for x in bounds[0][0]..=bounds[0][1] {
        for z in bounds[2][0]..=bounds[2][1] {
            let p = Position::new(centre(x), i32::from(bounds[1][0]) * 1000 - 1000, centre(z));
            let floor = level(terrain, &mut Cursor::new(terrain), p, 0)?;
            if floor != NONE && (bounds[1][0]..=bounds[1][1]).contains(&((floor / 1000) as i16)) {
                return Ok([p.x, floor, p.z].map(|v| v as f32 / 10.));
            }
        }
    }
    // Some authored regions are crossed in the air. The isolated fixture
    // places the actor inside those volumes without inventing a floor.
    Ok(bounds.map(|[low, high]| ((i32::from(low) + i32::from(high)) / 2 * 100) as f32))
}

#[test]
#[ignore = "requires T1/RFD discs; native actor visibility, source opening cameras and handoff"]
fn native_gaisen_director_runs_all_hero_openings() -> Result<()> {
    let assets = GameAssets::open(disc("TENCHU_DISC")?)?;
    let exe = Executable::new(&assets.executable)?;
    let input = [Some(Pad::default()), None, None, None];
    for stage in 0..11 {
        let source_map = source::GaisenMap::load(&assets, stage)?;
        for hero in 0..2 {
            let source = tenchu_core::game::Game::new(
                MissionAssets::load_localized(&assets, stage, hero, 1, Language::English)?,
                &exe,
                hero,
                0x1234,
            )?;
            let mut reference = tenchu_core::game::Game::new(
                MissionAssets::load_localized(&assets, stage, hero, 1, Language::English)?,
                &exe,
                hero,
                0x1234,
            )?;
            for _ in 0..8000 {
                let presenting = reference.step_cinematic(0)?;
                if reference.tick > 1 && !presenting && !reference.cinematic.active {
                    break;
                }
            }
            assert!(!reference.cinematic.active);
            let expected = reference
                .player()
                .position
                .to_array()
                .map(|v| v as f32 / 10.);
            let mut map = floor();
            map.surfaces = source::gaisen_surfaces(&source_map.terrain, "")?;
            let mut game = Game::open(disc("TENCHU_RFD_DISC")?, None, Box::new(EndMovies))?;
            game.advance_to_title()?;
            game.start_extra_gaisen_mission(
                map,
                source,
                if hero == 0 {
                    Hero::Rikimaru
                } else {
                    Hero::Ayame
                },
                1,
            )?;
            let mut finished = false;
            for tick in 0..20_000 {
                game.tick(input).map_err(|e| {
                    format!(
                        "stage {stage}, hero {hero}, native tick {tick}: {e}; {:?}",
                        game.state()
                    )
                })?;
                let Some(director) = game.host.extra.as_ref().and_then(|a| a.gaisen.as_ref())
                else {
                    return Err(format!(
                        "stage {stage}, hero {hero}: director exited during opening; {:?}",
                        game.state()
                    ));
                };
                if director.presenting
                    && director.source.tick > 1
                    && director.source.tick.is_multiple_of(30)
                {
                    super::assert_scene_view(&game, director.source.camera.position.to_array());
                }
                if director.source.tick > 1
                    && !director.presenting
                    && !director.source.cinematic.active
                {
                    let player = game.state().players[0];
                    assert!(
                        player.maximum > 0. && player.health > 0.,
                        "stage {stage}, hero {hero}: {player:?}"
                    );
                    let ram = game.runtime.memory();
                    let actor = ram.read::<u32>(game.host.layout.players)?;
                    let anchor = ram.read::<[f32; 3]>(actor + 600)?;
                    assert!(director.bindings.iter().all(|b| b.observation.is_some()));
                    for axis in [0, 2] {
                        assert!(
                            (anchor[axis] - expected[axis]).abs() < 1.,
                            "stage {stage}, hero {hero}: native anchor {anchor:?}, authored {expected:?}"
                        );
                    }
                    // Native terrain may settle a spawn after the immediate
                    // placement scene. Check its actual support plane instead
                    // of equating a PS1 start height with the RFD body origin.
                    if (anchor[1] - expected[1]).abs() >= 1. {
                        let ground = game
                            .floor([expected[0], expected[1] - 100., expected[2]])?
                            .ok_or("Opening has no native support")?;
                        assert!(
                            (anchor[1] - ground[1]).abs() < 1.,
                            "stage {stage}, hero {hero}: anchor {anchor:?}, authored {expected:?}, support {ground:?}"
                        );
                    }
                    finished = true;
                    break;
                }
            }
            assert!(
                finished,
                "stage {stage}, hero {hero}: opening stalled; {:?}",
                game.state()
            );
            eprintln!(
                "native T1 stage {stage}, hero {hero}: opening handed off at {} ticks",
                game.state().mission_time
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires T1/RFD discs; paused scene clock and authored failure before cleanup"]
fn native_gaisen_director_preserves_pause_and_death_handoffs() -> Result<()> {
    use tenchu_core::game::events::Outcome;
    let assets = GameAssets::open(disc("TENCHU_DISC")?)?;
    let exe = Executable::new(&assets.executable)?;
    let input = [Some(Pad::default()), None, None, None];
    for stage in [0, 1, 10] {
        let source_map = source::GaisenMap::load(&assets, stage)?;
        let source = tenchu_core::game::Game::new(
            MissionAssets::load_localized(&assets, stage, 0, 1, Language::English)?,
            &exe,
            0,
            0x1234,
        )?;
        let mut map = floor();
        map.surfaces = source::gaisen_surfaces(&source_map.terrain, "")?;
        let mut game = Game::open(disc("TENCHU_RFD_DISC")?, None, Box::new(EndMovies))?;
        game.advance_to_title()?;
        game.start_extra_gaisen_mission(map, source, Hero::Rikimaru, 1)?;
        for _ in 0..20_000 {
            game.tick(input)?;
            if game.extra_gaisen_director().is_some_and(|d| d.tick > 20) {
                break;
            }
        }
        let frozen = game.extra_gaisen_director().unwrap().tick;
        game.tick([
            Some(Pad {
                buttons: Pad::START,
                ..Default::default()
            }),
            None,
            None,
            None,
        ])?;
        for _ in 0..30 {
            game.tick(input)?;
        }
        assert_eq!(game.extra_gaisen_director().unwrap().tick, frozen);
        game.tick([
            Some(Pad {
                buttons: Pad::A,
                ..Default::default()
            }),
            None,
            None,
            None,
        ])?;
        for _ in 0..20_000 {
            game.tick(input)?;
            if game
                .host
                .extra
                .as_ref()
                .and_then(|a| a.gaisen.as_ref())
                .is_some_and(|d| !d.presenting && !d.source.cinematic.active)
            {
                break;
            }
        }
        let mut ram = game.runtime.memory();
        let player = ram.read::<u32>(game.host.layout.players)?;
        ram.write(player + 72, &0f32.to_le_bytes())?;
        ram.write(player + 760, &1u16.to_le_bytes())?;
        let mut failed = false;
        let mut observed = 0;
        for _ in 0..20_000 {
            game.tick(input)?;
            assert!(!game.take_save_change());
            if let Some(director) = game.extra_gaisen_director() {
                observed += 1;
                failed |= director.events.outcome == Outcome::GameOver;
            } else {
                break;
            }
        }
        assert!(
            failed && observed >= 100,
            "stage {stage}: failure bypassed source wait ({observed} ticks); {:?}",
            game.state()
        );
        eprintln!(
            "native T1 stage {stage}: pause froze the source clock; defeat resolved after {observed} native ticks"
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires T1/RFD discs; isolated authored trigger/death routes, not ordinary play"]
fn native_gaisen_director_completes_authored_success_routes() -> Result<()> {
    use tenchu_core::game::events::Outcome;
    let assets = GameAssets::open(disc("TENCHU_DISC")?)?;
    let exe = Executable::new(&assets.executable)?;
    let input = [Some(Pad::default()), None, None, None];
    for stage in [1, 7, 0, 2, 3, 4, 5, 6, 8, 9, 10] {
        let source_map = source::GaisenMap::load(&assets, stage)?;
        for hero in [1, 0] {
            let source = tenchu_core::game::Game::new(
                MissionAssets::load_localized(&assets, stage, hero, 1, Language::English)?,
                &exe,
                hero,
                0x1234,
            )?;
            let mut map = floor();
            map.surfaces = source::gaisen_surfaces(&source_map.terrain, "")?;
            let mut game = Game::open(disc("TENCHU_RFD_DISC")?, None, Box::new(EndMovies))?;
            game.advance_to_title()?;
            game.start_extra_gaisen_mission(
                map,
                source,
                if hero == 0 {
                    Hero::Rikimaru
                } else {
                    Hero::Ayame
                },
                1,
            )?;
            let mut complete = false;
            let mut visited = std::collections::BTreeSet::new();
            let mut idle = 0;
            for tick in 0..80_000 {
                game.tick(input).map_err(|e| format!("stage {stage}, hero {hero}, native tick {tick}, scenes {visited:?}: {e}; {:?}", game.state()))?;
                assert!(!game.take_save_change());
                let Some(director) = game.host.extra.as_ref().and_then(|a| a.gaisen.as_ref())
                else {
                    break;
                };
                if director.source.events.outcome == Outcome::Complete {
                    complete = true;
                    continue;
                }
                assert_eq!(
                    director.source.events.outcome,
                    Outcome::Running,
                    "stage {stage}, hero {hero}, scenes {visited:?}"
                );
                if director.source.tick == 0
                    || director.presenting
                    || director.source.cinematic.active
                {
                    idle = 0;
                    if director.presenting {
                        visited.insert(director.source.cinematic.sequence);
                    }
                    continue;
                }
                idle += 1;
                let Some((event, target)) = director.source.events.active().next() else {
                    assert!(
                        idle < 600,
                        "stage {stage}, hero {hero}: no active event {:?}, scenes {visited:?}",
                        director.source.events
                    );
                    continue;
                };
                let event = &director.source.mission.scripts.events[event];
                assert!(
                    idle < 600,
                    "stage {stage}, hero {hero}: stalled event {event:?}, source health {}, observation {:?}, scenes {visited:?}",
                    director.source.roster.get(target).health,
                    director
                        .bindings
                        .iter()
                        .find(|b| b.source == target)
                        .and_then(|b| b.observation)
                        .map(|n| (n.position, n.health, n.maximum, n.busy, n.dead))
                );
                assert!(!matches!(event.id, 2 | 3), "unexpected failure route");
                let binding = director
                    .bindings
                    .iter()
                    .find(|b| b.source == target)
                    .expect("unbound authored event target");
                let mut ram = game.runtime.memory();
                let actor = ram.read::<u32>(
                    binding
                        .native
                        .map_or(game.host.layout.players, |i| 2_586_640 + i as u32 * 4),
                )?;
                if actor == 0 {
                    continue;
                }
                match event.mode {
                    0 | 8 => {}
                    1 => {
                        let position =
                            region_position(&director.source.mission.terrain, event.bounds)?;
                        crate::actors::position::place(&mut ram, actor, position)?;
                    }
                    3 => {
                        assert_eq!(event.value, 17);
                        assert!(!director.hidden(target), "boss was not activated");
                        ram.write(actor + 72, &0f32.to_le_bytes())?;
                    }
                    5 => {
                        assert!(!director.hidden(target), "boss was not activated");
                        let maximum = ram.read::<f32>(actor + 80)?;
                        let value = maximum * f32::from(event.value)
                            / f32::from(director.source.roster.get(target).max_health);
                        ram.write(actor + 72, &value.to_le_bytes())?;
                    }
                    mode => panic!("Unhandled authored event mode {mode}"),
                }
            }
            assert!(
                complete,
                "stage {stage}, hero {hero}: failed route {visited:?}; {:?}",
                game.state()
            );
            for _ in 0..1200 {
                if game.state().mode == 1 && game.state().title_phase == 1 {
                    break;
                }
                game.tick(input)?;
                assert!(!game.take_save_change());
            }
            assert_eq!((game.state().mode, game.state().title_phase), (1, 1));
            eprintln!(
                "native T1 stage {stage}, hero {hero}: complete authored route {visited:?}, native cleanup without save writes"
            );
        }
    }
    Ok(())
}
