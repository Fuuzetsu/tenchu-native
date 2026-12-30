use super::{Hero, Vec3, assets};
use tenchu_kurenai::{
    combat::{Opponent, Strike},
    items::Rack,
    mission::Mission,
    particles::render::{self, Blend, Primitive, Texture},
    player::{Control, Player},
    projection::Projection,
    world::World,
};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_impact_distortion() {
    let mut w = World::load(
        &assets(),
        Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    w.mission = Mission::new(0, 1);
    let mut start = w.stage.start;
    start.yaw = 0.;
    w.player = Player::new(&w.data, start).unwrap();
    w.player.actor.guard.remaining = 100;
    let mut control = Control::default();
    let center = w.player.actor.position;
    control.view.eye = center + Vec3::Z * 500.;
    control.view.target = center;
    w.mission.items.eye = control.view.eye;
    let view = Projection::player(control.view, 450.);
    w.player.actor.last_hit = Some(1);
    w.player.actor.hit_confirmed = 1;
    w.mission.combat.targets.push(Opponent {
        id: 1,
        category: 1000,
        position: center - Vec3::Z * 80.,
        strike: Strike {
            id: 1,
            damage: 10.,
            impact_time: 20,
            flags: 0x402001,
            ..Default::default()
        },
        ..Default::default()
    });
    w.player
        .tick(
            &w.data,
            &w.stage,
            &Default::default(),
            control,
            &mut w.mission,
            &mut || 7,
        )
        .unwrap();
    let capture = |w: &World| {
        let mut geometry = Vec::new();
        render::draw(w, view, center, |texture, blend, primitive| {
            if let Texture::Distortion { capture } = texture {
                assert_eq!(capture, geometry.is_empty());
                assert_eq!(blend, Blend::Alpha);
                let Primitive::Quad(q) = primitive else {
                    panic!()
                };
                geometry.push(q);
            }
        });
        geometry
    };
    let mut paused = None;
    for tick in 0..20 {
        let mut draws = 0;
        w.mission.tick_particles(&w.stage, &w.data, view, &mut || {
            draws += 1;
            32767
        });
        let requests = capture(&w);
        let saved = w.mission.random;
        assert_eq!(requests, capture(&w));
        assert_eq!(w.mission.random, saved);
        assert_eq!(draws, if tick == 1 { 357 } else { 0 });
        if !(2..18).contains(&tick) {
            assert!(requests.is_empty());
            continue;
        }
        assert_eq!(requests.len(), 25);
        assert_eq!(requests[0][0].color[3], 0);
        assert_eq!(requests[0][3], requests[6][0]);
        let inner = requests[12][0];
        let offset = inner.position.x - (1792. + inner.uv[0] * (513. / 256.));
        match tick {
            2 => {
                assert_eq!(inner.color, [255, 255, 255, 205]);
                assert!(offset.abs() <= 0.0625);
            }
            8 => {
                w.mission.game.paused = true;
                let pose = capture(&w);
                assert_eq!(pose, capture(&w));
                assert_ne!(pose, requests);
                assert_eq!(w.mission.random, saved);
                paused = Some(pose);
                w.mission.game.paused = false;
            }
            9 => assert_eq!(requests, paused.take().unwrap()),
            17 => {
                assert_eq!(inner.color, [114, 114, 114, 59]);
                assert!(offset > 10.);
            }
            _ => (),
        }
    }
}
