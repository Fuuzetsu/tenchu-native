use super::Assets;
use glam::Vec3;
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{
        animal::{Command, Kind},
        player::Hero,
    },
};
use tenchu_kurenai::{
    game::{Exit, Screen},
    input::Port,
    items::Rack,
    mission::{GameMode, HitEvent, Mission},
    skin,
    world::World,
};

fn load(assets: &Assets<impl ReadAt>, episode: u8) -> Result<World> {
    let mut mission = Mission::new(i16::from(episode), 1);
    mission.mode = GameMode::Direct;
    World::load(
        assets,
        Hero::for_episode(episode).unwrap(),
        0,
        mission,
        0,
        &Rack::from_save([-1; 100]),
    )
}

fn tick(world: &mut World) -> Result<()> {
    world.tick(&Port::default(), Default::default(), &mut || 7)
}

fn draw(world: &World) -> usize {
    let mut triangles = 0;
    for (slot, model) in world.animals.models() {
        let skin = &world.display.skins[&slot];
        let eye = model.position + Vec3::new(0., -120., 220.);
        skin::draw(skin, model, eye, 420., |material, triangle| {
            assert!(material.texture.is_some_and(|i| i < skin.textures.len()));
            for vertex in triangle {
                assert!(vertex.position.is_finite() && vertex.normal.is_finite());
            }
            triangles += 1;
        });
    }
    triangles
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_animal_placements_and_requests() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut totals = [0; 3];
    for episode in 0..=36 {
        for pattern in 0..3 {
            let placements = assets.animals(episode, pattern)?;
            for p in &placements {
                match p.kind {
                    Kind::Chicken => {
                        assert!(p.sequence.is_empty());
                        assert_ne!(p.escape[0], p.escape[1]);
                        totals[0] += 1;
                    }
                    Kind::Mouse | Kind::Cat => {
                        assert!(matches!(p.sequence.first(), Some(Command::Position(_))));
                        assert!(matches!(p.sequence.last(), Some(Command::Loop(_))));
                        totals[if p.kind == Kind::Mouse { 1 } else { 2 }] += 1;
                    }
                    Kind::Reset => panic!("unexpected cleanup-only placement"),
                }
            }
            if pattern != 0 || placements.is_empty() {
                continue;
            }
            let mut world = load(&assets, episode)?;
            world.stage.object_visibility.fill(u32::MAX);
            for _ in 0..4 {
                tick(&mut world)?;
                assert_eq!(world.animals.models().count(), 0);
            }
            tick(&mut world)?;
            let visible: Vec<_> = world
                .animals
                .models()
                .map(|(slot, m)| (slot, m.position.x, m.position.z))
                .collect();
            assert_eq!(
                visible,
                placements
                    .iter()
                    .rev()
                    .map(|p| (p.model, p.position[0], p.position[2]))
                    .collect::<Vec<_>>()
            );
            let random = world.mission.random;
            let count = draw(&world);
            assert!(count > 0);
            assert_eq!(draw(&world), count);
            assert_eq!(world.mission.random, random);
            if episode == 5 {
                let start = Vec3::from(placements[0].position);
                assert!(
                    placements
                        .iter()
                        .all(|p| p.position == placements[0].position)
                );
                tick(&mut world)?;
                let positions: Vec<_> = world.animals.models().map(|(_, m)| m.position).collect();
                assert_eq!(positions.len(), 3);
                assert!(
                    positions
                        .iter()
                        .all(|p| (p.distance(start) - 3.).abs() < 0.001)
                );
                assert_ne!(positions[0], positions[1]);
            }
        }
    }
    assert_eq!(totals, [9, 18, 6]);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_animal_reactions_and_pause() -> Result<()> {
    reactions(false)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_animal_reactions_and_pause() -> Result<()> {
    reactions(true)
}

fn reactions(coop: bool) -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    for (episode, expected) in [
        (
            1,
            vec![
                (10, 0xd72),
                (34, 0xd72),
                (58, 0xd72),
                (82, 0xd72),
                (82, 0xd71),
            ],
        ),
        (10, vec![(4, 0xc03), (66, 0xc04)]),
    ] {
        let start = Vec3::from(assets.animals(episode, 0)?[0].position);
        let mut world = load(&assets, episode)?;
        if coop {
            world.enable_coop(&assets, 0)?;
            // The chicken is in P1's block, the cat is outside P1's mask.
            assert_eq!(
                world
                    .stage
                    .object_visible(world.player.actor.position.into(), start.into()),
                episode == 1
            );
        }
        let mut sounds = Vec::new();
        for frame in 0..85 {
            let player = world
                .partner
                .as_deref_mut()
                .map_or(&mut world.player, |p| &mut p.player);
            player.actor.position = start;
            player.model.set_position(start);
            if frame == 4 {
                // Force idle motion 3 before the flee transition. Motion 0
                // can already be at frame 1 on the first fleeing tick.
                world.mission.random = Default::default();
            }
            let mut timer = || if frame == 4 { 0 } else { 7 };
            if coop {
                world.tick_coop([&Port::default(); 2], [Default::default(); 2], &mut timer)?;
            } else {
                world.tick(&Port::default(), Default::default(), &mut timer)?;
            }
            for event in &world.mission.hit_events {
                if let HitEvent::Sound(_, id @ (0xd71 | 0xd72 | 0xc03 | 0xc04), _) = *event {
                    sounds.push((frame, id));
                }
            }
            if episode == 10 && frame == 4 {
                assert!(world.mission.hit_events.iter().any(|event| {
                    matches!(
                        event,
                        HitEvent::Noise {
                            position,
                            range_squared: 1_000_000.,
                            kind: 1,
                            difficulty: 7,
                        } if *position == start
                    )
                }));
            }
        }
        assert_eq!(sounds, expected);
        let pose = |w: &World| {
            w.animals
                .models()
                .next()
                .map(|(_, m)| (m.position, m.frame, m.angles))
        };
        let moving = pose(&world).unwrap();
        assert!(moving.0.distance(start) > 30.);
        world.mission.game.player_pauses = 1;
        tick(&mut world)?;
        assert_eq!(pose(&world), Some(moving));
        world.mission.game.player_pauses = 0;
        world.mission.game.paused = true;
        tick(&mut world)?;
        assert_eq!(pose(&world), Some(moving));
        world.stage.object_visibility.fill(0);
        tick(&mut world)?;
        assert_eq!(pose(&world), None);
        world.stage.object_visibility.fill(u32::MAX);
        world.mission.game.cutscene_status = 1;
        tick(&mut world)?;
        assert_eq!(pose(&world), None);
        world.mission.game.cutscene_status = 0;
        tick(&mut world)?;
        assert_eq!(pose(&world), Some(moving));
        world.mission.game.screen = Screen::Leaving(Exit::Results);
        tick(&mut world)?;
        tick(&mut world)?;
        assert_eq!(pose(&world), None);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_animal_one_alarm_for_two_heroes() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let start = Vec3::from(assets.animals(10, 0)?[0].position);
    let mut w = load(&assets, 10)?;
    w.enable_coop(&assets, 0)?;
    for _ in 0..5 {
        for (player, dx) in [
            (&mut w.player, -110.),
            (&mut w.partner.as_deref_mut().unwrap().player, 140.),
        ] {
            player.actor.position = start + Vec3::X * dx;
            player.model.set_position(player.actor.position);
        }
        w.tick_coop([&Port::default(); 2], [Default::default(); 2], &mut || 7)?;
    }
    for player in [&w.player, &w.partner.as_deref().unwrap().player] {
        assert!(player.actor.position.distance(start) < 200.);
        assert!(
            w.stage
                .object_visible(player.actor.position.into(), start.into())
        );
    }
    let alarms = w.mission.hit_events.iter().filter(|event| matches!(event, HitEvent::Noise { position, kind: 1, difficulty: 7, .. } if *position == start));
    assert_eq!(alarms.count(), 1);
    Ok(())
}
