use super::{Hero, assets};
use tenchu_kurenai::{items::Rack, mission::Mission, particles::render, world::World};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stage_particles() {
    let data = assets();
    // Each tuple counts the SSP draws and the second light callback batch
    // separately. Even the later invisible particles consume setup RNG.
    for (ep, ssp, lights, other, slots) in [
        (0, 8528, 3120, 8, 163),
        (3, 722, 1696, 4, 61),
        (5, 11067, 2392, 4, 86),
        (7, 816, 3936, 18, 88),
        (9, 2376, 1216, 30, 110),
        (12, 2479, 2176, 4, 55),
        (13, 2666, 2176, 4, 124),
        (15, 152, 3632, 4, 96),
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
            assert_eq!(geometry(), 14);
            assert_eq!(geometry(), 14);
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
    }
}
