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
        Hero::Rin,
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
