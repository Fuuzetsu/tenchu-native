use super::{Hero, assets};
use tenchu_kurenai::{items::Rack, mission::Mission, particles::render, world::World};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stage_particles() {
    let data = assets();
    // Each tuple counts the SSP draws and the second light callback batch
    // separately. Even the later invisible particles consume setup RNG.
    // Second-field totals include skins admitted by the previous fade.
    for (ep, ssp, lights, other, slots, second, weather) in [
        (0, 8528, 3120, 8, 163, 23, 884),
        (3, 722, 1696, 4, 61, 27, 272),
        (5, 11067, 2392, 4, 86, 25, 650),
        (7, 816, 3936, 18, 88, 33, 136),
        (9, 2376, 1216, 30, 110, 24, 136),
        (12, 2479, 2176, 4, 55, 22, 238),
        (13, 2666, 2176, 4, 124, 27, 1620),
        (15, 152, 3632, 4, 96, 27, 0),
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
