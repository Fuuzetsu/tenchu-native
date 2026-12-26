use super::*;
use crate::{Game, Pad, campaign, extra::mission::Outcome, fixtures};
use tenchu_assets::tenchu2::campaign::{Campaign, Kind, Objective, Region};

#[test]
#[ignore = "requires T2 disc; source objectives and native replacement identities"]
fn all_tenchu2_layouts_bind_their_authored_objectives() -> Result<()> {
    use tenchu_assets::tenchu2::{layout::Layout, registry::Registry};
    let disc = disc("TENCHU2_DISC")?;
    let campaign = Campaign::load(&disc)?;
    let registry = Registry::load(&disc)?;
    let mut total = 0;
    for layout in Layout::available(&disc)? {
        let population = crate::extra::source::tenchu2_population(&layout, &registry)?;
        let mut map = floor();
        map.actors = population.actors;
        let mission = crate::extra::mission::Mission::tenchu2(&campaign, layout.sequence, &map)?;
        assert_eq!(
            campaign.sequences[layout.sequence].kind,
            Kind::Gameplay(mission.objective)
        );
        if let Objective::Weaken { targets } | Objective::Defeat { targets } = mission.objective {
            for kind in targets.into_iter().filter(|&kind| kind != 0) {
                assert!(
                    map.actors.iter().any(|a| a.source_kind == kind),
                    "sequence {} has no native replacement for target {kind:#x}",
                    layout.sequence
                );
            }
        }
        total += 1;
    }
    assert_eq!(total, 56);
    Ok(())
}

#[test]
#[ignore = "requires RFD/T2 discs; isolated objective, pause and native cleanup fixture"]
fn extra_objective_uses_native_clock_and_success_cleanup() -> Result<()> {
    let mut source = Campaign::load(&disc("TENCHU2_DISC")?)?;
    let sequence = source.first_gameplay(0, 0).unwrap();
    source.sequences[sequence].kind = Kind::Gameplay(Objective::Reach {
        region: Region {
            center: [5, 0, 0],
            radius: 0,
        },
        unseen: false,
    });
    let mut game = Game::open(
        disc("TENCHU_RFD_DISC")?,
        None,
        Box::new(fixtures::EndMovies),
    )?;
    game.advance_to_title()?;
    game.start_extra_tenchu2_mission(floor(), &source, sequence, campaign::Hero::Rikimaru, 1)?;
    fixtures::wait_for_mission(
        &mut game,
        campaign::Mission {
            stage: 31,
            difficulty: 1,
            ..Default::default()
        },
    )?;
    let input = [Some(Pad::default()), None, None, None];
    for _ in 0..30 {
        game.tick(input)?;
    }
    assert_eq!(game.extra_mission_outcome(), None);
    let paused_time = game.state().mission_time;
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
    assert_eq!(game.state().mission_time, paused_time);
    // Isolated state fixture: put the player in the authored completion region.
    // This is not a synthetic-window ordinary-play route.
    let mut ram = game.runtime.memory();
    let actor = ram.read::<u32>(game.host.layout.players)?;
    crate::actors::position::place(&mut ram, actor, [500., 0., 0.])?;
    for _ in 0..30 {
        game.tick(input)?;
    }
    assert_eq!(game.state().mission_time, paused_time);
    assert_eq!(game.extra_mission_outcome(), None);
    game.tick([
        Some(Pad {
            buttons: Pad::A,
            ..Default::default()
        }),
        None,
        None,
        None,
    ])?;
    let mut completed = false;
    for _ in 0..1200 {
        game.tick(input)?;
        completed |= game.extra_mission_outcome() == Some(Outcome::Arrived);
        assert!(!game.take_save_change());
        if game.state().mode == 1 && game.state().title_phase == 1 {
            break;
        }
    }
    assert!(
        completed,
        "Objective never signalled native completion: {:?}",
        game.state()
    );
    assert!(game.host.extra.is_none());
    assert_eq!((game.state().mode, game.state().title_phase), (1, 1));
    Ok(())
}

#[test]
#[ignore = "requires RFD/T2 discs; native enemy death and detection objective fixtures"]
fn extra_objectives_observe_native_replacement_enemies() -> Result<()> {
    let mut source = Campaign::load(&disc("TENCHU2_DISC")?)?;
    let sequence = source.first_gameplay(0, 0).unwrap();
    for (objective, expected) in [
        (
            Objective::Defeat {
                targets: [0xe1, 0, 0],
            },
            Outcome::TargetsDefeated,
        ),
        (Objective::EliminateUnseen { count: 1 }, Outcome::Detected),
    ] {
        source.sequences[sequence].kind = Kind::Gameplay(objective);
        let mut map = floor();
        map.actors.push(crate::extra::Actor {
            source_slot: 3,
            source_kind: 0xe1,
            kind: 46,
            response: 23,
            start: [0., -1., 500., 0.],
            patrol: Vec::new(),
        });
        let mut game = Game::open(
            disc("TENCHU_RFD_DISC")?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        game.advance_to_title()?;
        game.start_extra_tenchu2_mission(map, &source, sequence, campaign::Hero::Rikimaru, 1)?;
        let input = [Some(Pad::default()), None, None, None];
        for _ in 0..2400 {
            game.tick(input)?;
            if game.state().playing() || game.extra_mission_outcome().is_some() {
                break;
            }
        }
        assert!(game.state().playing() || game.extra_mission_outcome().is_some());
        if expected == Outcome::TargetsDefeated {
            assert_eq!(game.extra_mission_outcome(), None);
            let mut ram = game.runtime.memory();
            let actor = ram.read::<u32>(game.host.layout.actors)?;
            assert!(ram.read::<f32>(actor + 80)? > 0.);
            ram.write(actor + 72, &0f32.to_le_bytes())?;
        }
        let mut observed = game.extra_mission_outcome();
        for _ in 0..1200 {
            game.tick(input)?;
            observed = observed.or(game.extra_mission_outcome());
            assert!(!game.take_save_change());
            if game.state().mode == 1 && game.state().title_phase == 1 {
                break;
            }
        }
        assert_eq!(observed, Some(expected), "{:?}", game.state());
        assert!(game.host.extra.is_none());
    }
    Ok(())
}
