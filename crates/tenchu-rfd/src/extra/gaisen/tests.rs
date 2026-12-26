use super::*;

#[test]
fn native_health_preserves_positive_source_thresholds() -> Result<()> {
    assert_eq!(source_health(50., 100., 200)?, 100);
    assert_eq!(source_health(50.01, 100., 200)?, 101);
    assert_eq!(source_health(0.01, 100., 200)?, 1);
    assert_eq!(source_health(0., 100., 200)?, 0);
    assert!(source_health(1., 0., 200).is_err());
    Ok(())
}

#[test]
#[ignore = "requires T1 disc; complete source rosters, bindings and 66 opening timelines"]
fn gaisen_director_binds_all_layouts_and_preserves_opening_handoffs() -> Result<()> {
    use tenchu_assets::{
        executable::Executable, game::GameAssets, script::Language, stage::MissionAssets,
    };
    let assets = GameAssets::open(crate::extra::tests::disc("TENCHU_DISC")?)?;
    let exe = Executable::new(&assets.executable)?;
    let mut count = 0;
    let mut event_modes = std::collections::BTreeSet::new();
    for hero in 0..2 {
        for stage in 0..11 {
            for layout in 1..=3 {
                let source = Game::new(
                    MissionAssets::load_localized(&assets, stage, hero, layout, Language::English)?,
                    &exe,
                    hero,
                    0x1234,
                )?;
                event_modes.extend(
                    source
                        .mission
                        .scripts
                        .events
                        .iter()
                        .map(|e| (e.mode, e.value)),
                );
                let mut map = crate::extra::tests::floor();
                let mut director = Director::new(source, &mut map)?;
                map.validate()?;
                for binding in &director.bindings {
                    if let Some(index) = binding.native {
                        assert_eq!(map.actors[index].source_slot, binding.source);
                        assert_eq!(
                            map.actors[index].source_kind,
                            director.source.roster.get(binding.source).kind
                        );
                    }
                }
                for frame in 0..16_000 {
                    let actors: Vec<_> = director
                        .bindings
                        .iter()
                        .map(|binding| {
                            let actor = director.source.roster.get(binding.source);
                            NativeActor {
                                position: actor.position.to_array().map(|v| v as f32 / 10.),
                                yaw: radians(actor.rotation[1]),
                                health: if actor.health > 0 {
                                    f32::from(actor.health)
                                } else {
                                    0.
                                },
                                maximum: f32::from(actor.max_health.max(1)),
                                busy: false,
                                dead: actor.health == 0,
                                death_frame: actor.motion.count,
                                death_finished: actor.motion.loops < 0,
                            }
                        })
                        .collect();
                    director.update(frame, &actors, 0)?;
                    let tick = director.source.tick;
                    director.update(frame, &actors, 0)?;
                    assert_eq!(
                        director.source.tick, tick,
                        "duplicate native frame advanced a scene"
                    );
                    if tick > 1 && !director.presenting && !director.source.cinematic.active {
                        break;
                    }
                }
                assert!(
                    !director.source.cinematic.active,
                    "hero {hero}, stage {stage}, layout {layout}"
                );
                assert!(!director.presenting);
                count += 1;
            }
        }
    }
    eprintln!("T1 event modes/values: {event_modes:?}");
    assert_eq!(count, 66);
    Ok(())
}
