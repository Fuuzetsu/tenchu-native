use super::*;
use crate::{
    Game, Pad,
    campaign::Hero,
    extra::{catalog, source, tenchu2},
    fixtures::EndMovies,
};
use tenchu_assets::tenchu2::{campaign::Kind, registry::Registry, story::Resources};

#[test]
#[ignore = "requires T2 disc; every selected layout, success/failure branch and ending"]
fn tenchu2_extra_routes_stop_at_the_selected_mission_boundary() -> Result<()> {
    use tenchu2::{Destination, Route};
    let catalog = catalog::Tenchu2::load(&disc("TENCHU2_DISC")?)?;
    let mut selections = 0;
    for mission in &catalog.missions {
        let layouts = std::iter::once(None).chain(
            mission
                .sequences
                .iter()
                .copied()
                .filter(|&id| matches!(catalog.campaign.sequences[id].kind, Kind::Gameplay(_)))
                .map(Some),
        );
        for layout in layouts {
            selections += 1;
            for success in [true, false] {
                let mut route = Route::new(&catalog, mission.hero, mission.slot, layout)?;
                let mut visited = std::collections::BTreeSet::new();
                while let Destination::Sequence(id, row) = route.destination() {
                    assert!(visited.insert(id), "cycle at {id}");
                    assert!(mission.sequences.contains(&id));
                    match row.kind {
                        Kind::Gameplay(_) => {
                            route.finish_area(if success {
                                crate::extra::mission::Outcome::Arrived
                            } else {
                                crate::extra::mission::Outcome::Dead
                            })?;
                        }
                        _ => {
                            route.advance(false)?;
                        }
                    }
                }
                if success {
                    assert_eq!(route.destination(), Destination::Complete);
                } else {
                    assert_eq!(route.destination(), Destination::Failed);
                }
                route.retry();
                assert!(matches!(route.request(), Some(Destination::Sequence(id, _))
                    if id == layout.unwrap_or(mission.start)));
            }
        }
    }
    assert_eq!(selections, 85);
    Ok(())
}

#[test]
#[ignore = "requires T2 disc; scene identity mapping including explicit unconverted props"]
fn tenchu2_scene_cast_inventory_covers_every_reachable_event() -> Result<()> {
    let disc = disc("TENCHU2_DISC")?;
    let catalog = catalog::Tenchu2::load(&disc)?;
    let registry = Registry::load(&disc)?;
    let ids: std::collections::BTreeSet<_> = catalog
        .missions
        .iter()
        .flat_map(|m| m.sequences.iter().copied())
        .collect();
    let mut scenes = 0;
    let mut humanoids = 0;
    let mut pending = std::collections::BTreeMap::<String, usize>::new();
    for id in ids {
        let row = catalog.campaign.sequences[id];
        if row.kind != Kind::Event {
            continue;
        }
        let resources = Resources::load(&disc, row.resource)?;
        let cast = source::tenchu2_scene_population(&resources, &registry)?;
        assert_eq!(
            cast.actors.len() + cast.animals.len() + cast.special.len(),
            resources.script.actors.len()
        );
        for actor in &cast.actors {
            actor.validate()?;
            let model = &resources.models[&actor.source_kind];
            assert_ne!(
                tenchu_core::motion::Pose::new(&model.parts)?.root_height(),
                0,
                "{}",
                model.name
            );
        }
        humanoids += cast.actors.len();
        for (_, _, name) in cast.special {
            *pending.entry(name).or_default() += 1;
        }
        scenes += 1;
    }
    assert_eq!(scenes, 146);
    eprintln!("{scenes} T2 scenes, {humanoids} RFD humanoid replacements; pending {pending:?}");
    Ok(())
}

#[test]
#[ignore = "requires T2/RFD discs; native scene skeletons, paused clocks and cleanup"]
fn native_tenchu2_scenes_animate_and_finish() -> Result<()> {
    let disc2 = disc("TENCHU2_DISC")?;
    let catalog = catalog::Tenchu2::load(&disc2)?;
    let ids: std::collections::BTreeSet<_> = catalog
        .missions
        .iter()
        .flat_map(|m| m.sequences.iter().copied())
        .filter(|&id| catalog.campaign.sequences[id].kind == Kind::Event)
        .collect();
    let limit = std::env::var("TENCHU_RFD_SCENE_LIMIT")
        .ok()
        .map(|v| v.parse::<usize>().unwrap())
        .unwrap_or(ids.len());
    let offset = std::env::var("TENCHU_RFD_SCENE_OFFSET")
        .ok()
        .map(|v| v.parse::<usize>().unwrap())
        .unwrap_or(0);
    for id in ids.into_iter().skip(offset).take(limit) {
        let event = catalog.campaign.sequences[id].resource;
        let scene = tenchu2::Scene::load(&disc2, id, event)?;
        let duration = scene.resources.script.duration;
        let actors = scene.cast.actors.len();
        let pending = scene.cast.special.len();
        let map = if std::env::var_os("TENCHU_RFD_FRAMES").is_some() {
            scene.prepare_map()?
        } else {
            let mut map = floor();
            map.surfaces = source::tenchu2_surfaces(&scene.level.collision, "");
            map
        };
        let mut game = Game::open(disc("TENCHU_RFD_DISC")?, None, Box::new(EndMovies))?;
        game.advance_to_title()?;
        game.start_extra_tenchu2_scene(map, scene, Hero::Rikimaru, 1)?;
        let input = [Some(Pad::default()), None, None, None];
        let mut complete = false;
        let mut paused = false;
        #[cfg(feature = "gpu")]
        let mut captured = std::collections::BTreeSet::new();
        for tick in 0..duration * 2 + 4000 {
            game.tick(input)
                .map_err(|e| format!("T2 sequence {id}, event {event}, native tick {tick}: {e}"))?;
            assert!(!game.take_save_change());
            let Some((_, state)) = game.extra_tenchu2_scene() else {
                break;
            };
            complete |= state.ending.is_some_and(|ending| ending.complete);
            if matches!(state.frame, 60 | 120) {
                super::assert_scene_view(&game, state.camera.position.to_array());
            }
            if !paused && state.frame >= 20 {
                let frame = state.frame;
                game.tick([
                    Some(Pad {
                        buttons: Pad::START,
                        ..Default::default()
                    }),
                    None,
                    None,
                    None,
                ])?;
                for _ in 0..20 {
                    game.tick(input)?;
                }
                assert_eq!(game.extra_tenchu2_scene().unwrap().1.frame, frame);
                game.tick([
                    Some(Pad {
                        buttons: Pad::A,
                        ..Default::default()
                    }),
                    None,
                    None,
                    None,
                ])?;
                paused = true;
            }
            #[cfg(feature = "gpu")]
            if let Some((_, state)) = game.extra_tenchu2_scene()
                && matches!(state.frame, 60 | 120)
                && captured.insert(state.frame)
                && let Some(path) = std::env::var_os("TENCHU_RFD_FRAMES")
            {
                let (_, state) = game.extra_tenchu2_scene().unwrap();
                let source_frame = state.frame;
                let mut capture = crate::tests::Capture::new(path.into(), false);
                capture.options(crate::gpu::Options {
                    shading: false,
                    fog: false,
                    hide_hud: true,
                    ..Default::default()
                });
                capture.render(&game)?;
                let pixels = capture.capture(&format!("t2-scene-{id}-{source_frame}"));
                if id == 3 {
                    assert!(
                        pixels
                            .chunks_exact(4)
                            .filter(|p| p[..3].iter().any(|&v| v > 16))
                            .count()
                            > 10_000,
                        "Training exit lost its native cast/scenery"
                    );
                }
            }
        }
        assert!(complete && paused, "sequence {id} did not finish");
        for _ in 0..1200 {
            if game.state().mode == 1 && game.state().title_phase == 1 {
                break;
            }
            game.tick(input)?;
        }
        assert_eq!((game.state().mode, game.state().title_phase), (1, 1));
        eprintln!(
            "T2 sequence {id} E{event}: {duration} scene ticks, {actors} native humanoids, {pending} pending props/effects; cleanup passed"
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires T2/RFD discs; isolated objective-to-scene-to-area mission transitions"]
fn native_tenchu2_routes_keep_all_intermediate_areas_and_scenes() -> Result<()> {
    use tenchu_assets::tenchu2::{campaign::Objective, layout::Layout};
    use tenchu2::{Destination, Route};
    let disc2 = disc("TENCHU2_DISC")?;
    let catalog = catalog::Tenchu2::load(&disc2)?;
    let registry = Registry::load(&disc2)?;
    let limit = std::env::var("TENCHU_RFD_ROUTE_LIMIT")
        .ok()
        .map(|v| v.parse::<usize>().unwrap())
        .unwrap_or(catalog.missions.len());
    for mission in catalog.missions.iter().take(limit) {
        let mut game = Game::open(disc("TENCHU_RFD_DISC")?, None, Box::new(EndMovies))?;
        game.advance_to_title()?;
        game.start_extra_tenchu2_route(Route::new(&catalog, mission.hero, mission.slot, None)?)?;
        let hero = if mission.hero == 1 {
            Hero::Ayame
        } else {
            Hero::Rikimaru
        };
        let input = [Some(Pad::default()), None, None, None];
        let mut visited = std::collections::BTreeSet::new();
        let mut completed = false;
        for _ in 0..100_000 {
            match game.extra_tenchu2_request() {
                Some(Destination::Sequence(id, row)) => {
                    assert!(visited.insert(id), "repeated native sequence {id}");
                    match row.kind {
                        Kind::Gameplay(_) => {
                            let layout = Layout::load(&disc2, id)?;
                            let structure = source::tenchu2_gameplay(&disc2, &layout)?;
                            let cast = source::tenchu2_population(&layout, &registry)?;
                            let [x, y, z] = layout.start.map(|v| v as f32 / 10.);
                            let mut map = floor();
                            map.start = [
                                x,
                                y,
                                z,
                                f32::from(layout.facing) * std::f32::consts::TAU / 4096.,
                            ];
                            map.surfaces = source::tenchu2_surfaces(&structure.collision, "");
                            map.actors = cast.actors;
                            map.animals = cast.animals;
                            game.start_extra_tenchu2_mission(map, &catalog.campaign, id, hero, 1)?;
                        }
                        Kind::Event => {
                            let scene = tenchu2::Scene::load(&disc2, id, row.resource)?;
                            let mut map = floor();
                            map.surfaces = source::tenchu2_surfaces(&scene.level.collision, "");
                            game.start_extra_tenchu2_scene(map, scene, hero, 1)?;
                        }
                        _ => game.advance_extra_tenchu2_presentation()?,
                    }
                }
                Some(Destination::Complete) => {
                    completed = true;
                    break;
                }
                Some(Destination::Failed) => panic!(
                    "unexpected failure: {} / {}, {visited:?}",
                    mission.hero, mission.slot
                ),
                None => {}
            }
            if game.state().mode == 3
                && game.state().phase == 5
                && let Some(active) = &game.host.extra
                && let Some(progress) = active.mission.as_ref().filter(|p| p.outcome.is_none())
            {
                let mut ram = game.runtime.memory();
                let player = ram.read::<u32>(game.host.layout.players)?;
                if player != 0 {
                    let maximum: f32 = ram.read(player + 80)?;
                    ram.write(player + 72, &maximum.to_le_bytes())?;
                }
                // This fixture selects the success edge directly; it does not
                // stand in for ordinary input, stealth or combat validation.
                ram.write(21_241_856 + 6720 + 14, &0u16.to_le_bytes())?;
                match progress.mission.objective {
                    Objective::Reach { region, .. } if player != 0 => {
                        crate::actors::position::place(
                            &mut ram,
                            player,
                            region.center.map(|v| f32::from(v) * 100.),
                        )?;
                    }
                    objective => {
                        for (index, source) in active.map.actors.iter().enumerate() {
                            let selected = match objective {
                                Objective::Weaken { targets } | Objective::Defeat { targets } => {
                                    targets.contains(&source.source_kind)
                                }
                                Objective::EliminateAll | Objective::EliminateUnseen { .. } => true,
                                _ => false,
                            };
                            if !selected {
                                continue;
                            }
                            let actor = ram.read::<u32>(2_586_640 + index as u32 * 4)?;
                            if actor == 0 {
                                continue;
                            }
                            let health = if matches!(objective, Objective::Weaken { .. }) {
                                ram.read::<f32>(actor + 80)? * 0.49
                            } else {
                                0.
                            };
                            ram.write(actor + 72, &health.to_le_bytes())?;
                        }
                    }
                }
            }
            game.tick(input).map_err(|e| {
                format!(
                    "T2 native route {} / {}, {visited:?}: {e}",
                    mission.hero, mission.slot
                )
            })?;
            assert!(!game.take_save_change());
        }
        assert!(
            completed,
            "T2 native route {} / {} stalled: {visited:?}; {:?}",
            mission.hero,
            mission.slot,
            game.state()
        );
        eprintln!(
            "T2 native route {} / {} completed {visited:?}",
            mission.hero, mission.slot
        );
    }
    Ok(())
}
