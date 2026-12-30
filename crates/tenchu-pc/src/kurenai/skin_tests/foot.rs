use super::{Hero, Vec3, assets};
use tenchu_assets::kurenai::sequence::Event;
use tenchu_kurenai::{
    input::{Pad, Port},
    items::Rack,
    mission::Mission,
    particles::{
        Task,
        render::{self, Primitive, Texture},
    },
    player::{Control, Player, View},
    projection::Projection,
    world::World,
};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_foot_particles() {
    let mut w = World::load(
        &assets(),
        Hero::Ayame,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    let mut port = Port::default();
    // Replay the same clip command over each relevant surface envelope.
    for (attribute, distance, layers, samples) in [
        (2, 1299., &[224, 275][..], 95),
        (13, 1299., &[38, 41], 148),
        (12, 1299., &[], 0),
        (13, 1300., &[], 0),
    ] {
        w.mission = Mission::new(0, 1);
        w.player = Player::new(&w.data, w.stage.start).unwrap();
        w.stage.attributes.fill(attribute);
        let mut foot = Vec3::ZERO;
        for frame in 0..9 {
            port.update(Pad {
                left: [127, 254],
                ..Default::default()
            });
            w.player.model.camera_distance_squared = distance * distance;
            w.mission.particles.tasks.clear();
            w.player
                .tick(
                    &w.data,
                    &w.stage,
                    &port,
                    Control {
                        view: View {
                            yaw: w.stage.start.yaw,
                            ..Default::default()
                        },
                        ..Default::default()
                    },
                    &mut w.mission,
                    &mut || 0,
                )
                .unwrap();
            if frame == 8 {
                assert!(w.player.events.contains(&Event::Foot { kind: 1, bone: 3 }));
                foot = w.player.model.bone_position(3);
            }
        }
        let mut ids = vec![];
        for task in &w.mission.particles.tasks {
            let Task::Animation(a) = task else { panic!() };
            ids.push(a.kind);
            if attribute == 13 {
                assert_eq!(a.position.y, -1480.);
            }
        }
        assert_eq!(ids, layers);
        let view = Projection::player(
            View {
                eye: foot + Vec3::new(0., -100., 350.),
                target: foot,
                ..Default::default()
            },
            450.,
        );
        let mut draws = 0;
        for _ in 0..3 {
            w.mission.tick_particles(&w.stage, &w.data, view, &mut || {
                draws += 1;
                0
            });
        }
        assert_eq!(draws, samples);
        let mut quads = vec![];
        render::draw(&w, view, w.player.actor.position, |page, _, shape| {
            if let (Texture::Page(page), Primitive::Quad(q)) = (page, shape) {
                assert!(q.iter().all(|v| v.position.is_finite()));
                quads.push(page);
            }
        });
        if layers.is_empty() {
            assert!(quads.is_empty());
        } else if attribute == 13 {
            assert_eq!(quads, [6; 8]);
        } else {
            assert_eq!(quads, [5, 5, 5, 4, 4]);
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_bone_particles() {
    let assets = assets();
    let mut w = World::load(
        &assets,
        Hero::Rin,
        0,
        Mission::new(20, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    for (selector, motion, frame, bone, layers, samples) in [
        (0, 83, 43, 4, [54, 55], 155),
        (6, 87, 4, 19, [215, 216], 524),
    ] {
        // Advance each source clip to the relevant command in isolation.
        w.mission = Mission::new(20, 1);
        let player = &mut w.player;
        *player = Player::new(&w.data, w.stage.start).unwrap();
        let entry = assets.character(selector).unwrap().motions[motion].unwrap();
        let bank = assets.motions(entry.resource).unwrap().unwrap();
        let clip = bank.clip(entry.id).unwrap();
        player.actor.step = 2;
        player.actor.motion = 0;
        player.selected_motion = entry;
        player
            .model
            .select(clip, player.actor.position, player.actor.rotation, 0);
        while player.model.index < frame {
            player.model.commands(clip, &mut player.actor.action_flags2);
            assert!(!player.model.tick(clip, false));
        }
        let origin = player.model.bone_position(bone);
        player
            .tick(
                &w.data,
                &w.stage,
                &Port::default(),
                Control::default(),
                &mut w.mission,
                &mut || 0,
            )
            .unwrap();
        let view = Projection::player(
            View {
                eye: origin + Vec3::new(0., -100., 350.),
                target: origin,
                ..Default::default()
            },
            450.,
        );
        let m = &mut w.mission;
        let anchor = origin + Vec3::X * 30.;
        m.combat.poses.entry(player.actor.id).or_default().bones[bone].w_axis = anchor.extend(1.);
        let mut draws = 0;
        for _ in 0..2 {
            m.tick_particles(&w.stage, &w.data, view, &mut || {
                draws += 1;
                0
            });
        }
        let ids: Vec<_> = m
            .particles
            .tasks
            .iter()
            .map(|task| {
                let Task::Animation(a) = task else { panic!() };
                assert_eq!(a.position, origin);
                a.kind
            })
            .collect();
        assert_eq!(ids, layers, "{:?}", player.events);
        assert_eq!(draws, samples);
        if selector == 0 {
            continue;
        }
        for frame in 1..=26 {
            m.tick_particles(&w.stage, &w.data, view, &mut || 0);
            let Task::Animation(trail) = &m.particles.tasks[0] else {
                panic!()
            };
            assert_eq!(trail.position, origin);
            assert_eq!(trail.particles[0].position, anchor);
            assert_eq!(trail.particles[0].life, 26 - frame);
            let Task::Animation(sparks) = &m.particles.tasks[1] else {
                panic!()
            };
            assert_eq!(sparks.particles[0].life, 26 - frame);
            if frame == 12 {
                assert_eq!(sparks.position, anchor);
            }
        }
        m.tick_particles(&w.stage, &w.data, view, &mut || 0);
        assert!(m.particles.tasks.is_empty());
    }
}
