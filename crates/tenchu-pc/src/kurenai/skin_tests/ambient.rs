use super::{Hero, assets};
use tenchu_kurenai::{items::Rack, mission::Mission, particles::render, world::World};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_skin_requests() {
    use tenchu_kurenai::world::{ActorEdit, SkinActor};
    let data = assets();
    for split in [false, true] {
        let mut w = World::load(
            &data,
            Hero::for_episode(0).unwrap(),
            0,
            Mission::new(0, 1),
            0,
            &Rack::from_save([-1; 100]),
        )
        .unwrap();
        w.story = None;
        w.mission.game.cutscene_status = 0;
        w.mission.game.cutscene_mode = 0;
        w.mission.game.hidden = false;
        if split {
            w.enable_coop(&data, 0).unwrap();
        }
        for _ in 0..12 {
            w.tick(&Default::default(), Default::default(), &mut || 7)
                .unwrap();
        }
        let point = w.roster.get(3).unwrap().unit.actor.position;
        let primary = w.projection();
        assert!(primary.project(point).unwrap().x < 1792.);
        if split {
            w.edit_actor(1, ActorEdit::Move(point)).unwrap();
        }
        w.tick(&Default::default(), Default::default(), &mut || 7)
            .unwrap();

        let model = &w.roster.get(3).unwrap().unit.model;
        assert!(!model.skipped_request);
        assert_eq!(model.render_flags & 0x100 != 0, split);
        assert_eq!(model.camera_distance_squared < 300_000., split);
        let order: Vec<_> = w.skin_order().collect();
        // Among the four active guards, resource 26 sorts before 27,
        // and equal keys preserve priority 9100's reverse task order.
        assert_eq!(&order[..4], &[4, 2, 3, 1].map(SkinActor::Enemy));
        assert!(!order.contains(&SkinActor::Enemy(10)));
        // Camouflage moves a request to group 7.
        assert_eq!(order.last(), Some(&SkinActor::Player));
        w.roster.get_mut(2).unwrap().unit.model.render_flags |= 0x20000;
        assert_eq!(w.skin_order().last(), Some(SkinActor::Enemy(2)));
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stage_moons() -> tenchu_assets::Result<()> {
    use glam::Vec3;
    use tenchu_kurenai::{mission::GameMode, player::View, save::Save, world::Playhouse};

    let data = assets();
    let sprites = |w: &World, eye: Vec3, dir: Vec3| {
        let mut out = Vec::new();
        let camera = View {
            eye,
            target: eye + dir,
            ..Default::default()
        };
        w.moons(0, Some(camera), |page, quad| {
            let render::Primitive::Quad(corners) = quad else {
                unreachable!()
            };
            out.push((page, corners));
        });
        out
    };
    let mut m = Mission::new(3, 1);
    m.mode = GameMode::Direct;
    let mut w = World::load(&data, Hero::Ayame, 0, m, 0, &Rack::from_save([-1; 100]))?;
    let dir = Vec3::new(-8400., -4100., 3200.);
    for _ in 0..3 {
        w.tick(&Default::default(), Default::default(), &mut || 7)?;
    }
    // The map manager's first visibility update reaches priority 49 a field later.
    assert!(sprites(&w, Vec3::ZERO, dir).is_empty());
    w.tick(&Default::default(), Default::default(), &mut || 7)?;
    let first = sprites(&w, Vec3::ZERO, dir);
    assert_eq!(first.len(), 1);
    let (page, quad) = first[0];
    assert_eq!(page, 32);
    assert_eq!(quad[0].uv, [0.; 2]);
    assert_eq!(quad[3].uv, [255.; 2]);
    let size = quad[3].position - quad[0].position;
    assert_eq!([size.x, size.y], [91., 45.5]);
    assert!(sprites(&w, Vec3::ZERO, -dir).is_empty());
    let moved = sprites(&w, Vec3::new(1024., 0., 0.), dir);
    for (a, b) in quad.iter().zip(moved[0].1) {
        assert!((a.position - b.position).abs().max_element() <= 1. / 16.);
    }

    for (unlock, page, direction) in [
        (8, 31, Vec3::new(13140., -17067., 8888.)),
        (9, 32, Vec3::new(20417., -15832., 6636.)),
    ] {
        let w = Playhouse::load(&data, &Save::default(), unlock, 0, Default::default())?.world;
        assert_eq!(w.display.environment.moons.len(), 2);
        let a = sprites(&w, Vec3::ZERO, direction);
        let b = sprites(&w, Vec3::Y * 500., direction);
        assert_eq!(a.len(), 1);
        assert_eq!(a[0].0, page);
        assert_ne!(a[0].1[0].position.y, b[0].1[0].position.y);
    }
    for (unlock, enabled) in [(30, false), (31, false), (39, true), (40, true)] {
        let w = Playhouse::load(&data, &Save::default(), unlock, 0, Default::default())?.world;
        let env = &w.display.environment;
        assert_eq!(env.sky.is_some(), enabled);
        assert_eq!(env.landscape.is_some(), enabled);
        assert_eq!(env.moons[0].uv_end, 127.);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stage_particles() {
    let data = assets();
    // Each tuple counts the SSP draws and the second light callback batch
    // separately. Even the later invisible particles consume setup RNG.
    // player_init selects a pose. The first player_main initializes its
    // hair chain, so the second field still has no attachment wind sample.
    for (ep, ssp, lights, other, slots, second, weather) in [
        (0, 8528, 3120, 8, 163, 22, 884),
        (3, 722, 1696, 4, 61, 26, 272),
        (5, 11067, 2392, 4, 86, 24, 650),
        (7, 816, 3936, 18, 88, 32, 136),
        (9, 2376, 1216, 30, 110, 23, 136),
        (12, 2479, 2176, 4, 55, 21, 238),
        (13, 2666, 2176, 4, 124, 26, 1620),
        (15, 152, 3632, 4, 96, 26, 0),
    ] {
        let mut w = World::load(
            &data,
            Hero::for_episode(ep).unwrap(),
            0,
            Mission::new(ep.into(), 1),
            0,
            &Rack::from_save([-1; 100]),
        )
        .unwrap();
        w.story = None;
        w.mission.game.cutscene_status = 0;
        w.mission.game.cutscene_mode = 0;
        w.mission.game.hidden = false;
        for frame in 0..3 {
            let mut draws = 0;
            w.tick(&Default::default(), Default::default(), &mut || {
                draws += 1;
                4
            })
            .unwrap();
            if frame == 0 {
                assert_eq!(draws, ssp + lights + other, "episode {ep}");
            }
            if frame == 1 {
                assert_eq!(draws, second + weather, "episode {ep}");
            }
            if frame < 2 {
                assert_eq!(
                    w.mission
                        .particles
                        .stage
                        .frames(&w.display.environment, false)
                        .count(),
                    0
                );
            }
        }
        let stage = &w.mission.particles.stage;
        assert_eq!(
            stage
                .frames(&w.display.environment, false)
                .map(|(_, _, p)| p.len())
                .sum::<usize>(),
            slots,
            "episode {ep}"
        );
        if ep == 0 {
            let (_, _, ripples) = stage
                .frames(&w.display.environment, false)
                .find(|(kind, ..)| *kind == 27)
                .unwrap();
            assert_eq!(ripples.len(), 4);
            assert!(ripples.iter().all(|p| p.position == ripples[0].position));
            let geometry = || {
                let mut count = 0;
                render::draw(&w, w.projection(), w.player.actor.position, |_, _, _| {
                    count += 1
                });
                count
            };
            assert_eq!(
                stage
                    .weather_frames(false)
                    .map(|(k, ..)| k)
                    .collect::<Vec<_>>(),
                [43]
            );
            assert_eq!(geometry(), 18);
            assert_eq!(geometry(), 18);
        }
        if ep == 3 {
            // The stage 01 Andon bank passes a capacity of 64.
            let mut lamps: Vec<_> = stage
                .frames(&w.display.environment, false)
                .filter(|(kind, ..)| *kind == 214)
                .map(|(_, pos, _)| pos)
                .collect();
            lamps.reverse();
            assert_eq!(lamps.len(), 61);
            // Slots 43..=47 in the original packed bank alias the light IDs.
            let ids: Vec<_> = w
                .display
                .lights
                .iter()
                .enumerate()
                .filter_map(|(i, l)| (l.flags & 0xe600 == 0x200).then_some(8 + i as u32))
                .collect();
            assert_eq!(lamps[43].to_array().map(f32::to_bits), ids[44..47]);
            assert_eq!(lamps[47].x.to_bits(), ids[60]);
        }
        if ep == 12 {
            assert_eq!(
                stage
                    .frames(&w.display.environment, false)
                    .filter(|(kind, ..)| *kind == 53)
                    .count(),
                15
            );
            let frame = |w: &World, paused| {
                let (_, _, p) = w
                    .mission
                    .particles
                    .stage
                    .frames(&w.display.environment, paused)
                    .find(|(k, ..)| *k == 53)
                    .unwrap();
                (p[0].life, p[0].position)
            };
            let display = frame(&w, false);
            let paused = frame(&w, true);
            assert_eq!(paused.0, display.0 - 1);
            w.mission.game.paused = true;
            w.tick(&Default::default(), Default::default(), &mut || 4)
                .unwrap();
            assert_eq!(frame(&w, true), paused);
        }
        if ep == 13 {
            use tenchu_kurenai::{
                ground::Ground,
                particles::render::{Primitive, Texture},
            };
            let banks = w
                .mission
                .particles
                .stage
                .weather_frames(false)
                .collect::<Vec<_>>();
            assert_eq!(banks.len(), 15);
            for (bank, bone) in banks.iter().zip([24, 21, 18, 17, 14, 13, 10]) {
                assert_eq!(
                    (bank.0, bank.1, bank.2.len()),
                    (268, w.player.model.bone_position(bone), 2)
                );
            }
            let ground = Ground::new(&w.stage);
            let drops: Vec<_> = banks
                .iter()
                .filter(|b| b.0 == 145)
                .flat_map(|b| b.2)
                .collect();
            assert_eq!(drops.len(), 32);
            assert!(
                drops
                    .iter()
                    .all(|p| p.position.y == ground.rain_height(p.position).y - 1.5)
            );
            let mut bolts = 0;
            let mut flashes = 0;
            // The lightning flash only reaches from the top to the horizon.
            let eye = w.projection().eye;
            let view = tenchu_kurenai::projection::Projection::player(
                tenchu_kurenai::player::View {
                    eye,
                    target: w.projection().target.with_y(eye.y),
                    ..Default::default()
                },
                450.,
            );
            render::draw(&w, view, w.player.actor.position, |texture, _, shape| {
                if let (Texture::Page(5), Primitive::Quad(q)) = (texture, shape) {
                    if q[0].uv == [32., 130.] {
                        bolts += 1;
                        assert_eq!(q[0].color[3] - q[2].color[3], 8);
                    }
                    if q[0].position.z == 32. {
                        flashes += 1;
                        assert_eq!((q[0].color[3], q[2].color[3]), (64, 0));
                    }
                }
            });
            assert_eq!((bolts, flashes), (120, 8));
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stage05_l2_groups() -> tenchu_assets::Result<()> {
    use crate::rewind::Recorder;
    use tenchu_kurenai::{
        input::{L2, Pad, Port},
        save::Save,
        world::Playhouse,
    };

    let data = assets();
    let neutral = Port::default();
    let mut held = Port::default();
    held.update(Pad {
        buttons: L2,
        ..Pad::default()
    });
    let mut analog = neutral.clone();
    analog.analog.held = L2;
    let step = |w: &mut World, one: &Port, two: &Port| -> tenchu_assets::Result<usize> {
        let mut count = 0;
        let mut timer = || {
            count += 1;
            7
        };
        if w.partner.is_some() {
            w.tick_coop([one, two], Default::default(), &mut timer)?;
        } else {
            w.tick(one, Default::default(), &mut timer)?;
        }
        Ok(count)
    };
    let fireflies = |w: &World| {
        w.mission
            .particles
            .stage
            .frames(&w.display.environment, w.mission.game.paused)
            .filter(|(kind, ..)| *kind == 53)
            .map(|(_, _, p)| (p[0].position, p[0].life))
            .collect::<Vec<_>>()
    };

    for (episode, count, lights, torches) in [(11, 45, 17, 6), (12, 15, 13, 5)] {
        for split in [false, true] {
            let mut w = World::load(
                &data,
                Hero::for_episode(episode).unwrap(),
                0,
                Mission::new(episode.into(), 1),
                0,
                &Rack::from_save([-1; 100]),
            )?;
            w.story = None;
            w.mission.game.cutscene_status = 0;
            w.mission.game.cutscene_mode = 0;
            w.mission.game.hidden = false;
            w.mission.in_cutscene = false;
            if split {
                w.enable_coop(&data, 0)?;
            }
            for _ in 0..7 {
                step(&mut w, &neutral, &neutral)?;
            }
            step(&mut w, &neutral, &held)?;
            assert_eq!(fireflies(&w).len(), count);
            let lit = |w: &World| {
                assert_eq!(w.display.lights.len(), lights);
                let groups = w
                    .mission
                    .particles
                    .stage
                    .frames(&w.display.environment, w.mission.game.paused);
                assert!(
                    groups
                        .map(|(kind, ..)| kind)
                        .eq(std::iter::repeat_n(198, torches))
                );
            };
            let random = w.mission.random;
            w.mission.game.paused = true;
            assert_eq!(step(&mut w, &held, &neutral)?, 0);
            lit(&w);
            assert_eq!(step(&mut w, &analog, &held)?, 0);
            let frozen = fireflies(&w);
            assert_eq!(frozen.len(), count);
            assert_eq!(w.mission.random, random);

            // The same two live fields with and without L2. Each expiring
            // layer 212 sample takes 19 draws if its group is active.
            w.mission.game.paused = false;
            let mut raw = Recorder::default();
            w.capture(&mut raw)?;
            let mut active = 0;
            let mut resets = 0;
            for _ in 0..2 {
                active += step(&mut w, &neutral, &neutral)?;
                resets += w
                    .mission
                    .particles
                    .stage
                    .frames(&w.display.environment, false)
                    .filter(|(kind, ..)| *kind == 212)
                    .flat_map(|(_, _, p)| p)
                    .filter(|p| p.life == 1)
                    .count();
            }
            assert_eq!(resets > 0, episode == 11);
            w.restore(raw.finish()?.decode()?)?;
            let mut hidden = 0;
            for _ in 0..2 {
                hidden += step(&mut w, &held, &neutral)?;
                lit(&w);
            }
            assert_eq!(hidden + 19 * resets, active);
            step(&mut w, &neutral, &neutral)?;
            assert_eq!(fireflies(&w), frozen);
        }
    }

    // The museum draws the same EP11 SSP through its own callback.
    let mut gallery = Playhouse::load(&data, &Save::default(), 21, 0, Default::default())?;
    for _ in 0..15 {
        gallery.tick(&data, &held, &mut || 7)?;
    }
    assert_eq!(fireflies(&gallery.world).len(), 15);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_game_over_particles() {
    use tenchu_assets::kurenai::ui::Blend;
    use tenchu_kurenai::{
        game::{Exit, Screen},
        input::{Port, START},
        messages,
    };
    let disc = assets();
    let data = disc.messages(0).unwrap();
    let mut w = World::load(
        &disc,
        Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    w.mission = Mission::new(0, 1);
    w.player.actor.action_flags |= 0x20;
    w.player.actor.life = 0.;
    let m = &mut w.mission;
    m.tick_story_control(&w.stage, &w.data, &mut w.player, &Port::default())
        .unwrap();
    assert_eq!(m.game.step, 100);
    m.game.step = 102;
    m.game.fade.remaining = -1;
    let mut port = Port::default();
    for tick in 0..=621 {
        if tick == 500 {
            port.digital.pressed = START;
        }
        let m = &mut w.mission;
        m.game.requests.clear();
        m.tick_story_control(&w.stage, &w.data, &mut w.player, &port)
            .unwrap();
        let mut calls = 0;
        m.tick_particles(&w.stage, &w.data, Default::default(), &mut || {
            calls += 1;
            7
        });
        m.game.fade.tick(false);
        let quads = m.particles.stage.game_over();
        match tick {
            0 => assert_eq!((calls, quads.len()), (0, 0)),
            1 => assert_eq!((calls, quads.len()), (1440, 0)),
            2 => assert_eq!((calls, quads.len()), (8, 4)),
            26 => assert_eq!(quads.len(), 4),
            27 => assert_eq!(quads.len(), 8),
            495 => {
                assert_eq!(quads.len(), 80);
                assert!(quads.iter().all(|q| q.page == 4
                    && q.blend == Blend::Add
                    && q.xy.iter().flatten().copied().all(f32::is_finite)));
                let all = messages::prompts(&w, &data);
                assert_eq!(all.len(), 83);
                assert!(all[80..].iter().all(|q| q.page == 100));
            }
            621 => {
                assert_eq!(m.game.screen, Screen::Leaving(Exit::ItemSelect));
                assert!(quads.is_empty());
            }
            _ => (),
        }
    }
}
