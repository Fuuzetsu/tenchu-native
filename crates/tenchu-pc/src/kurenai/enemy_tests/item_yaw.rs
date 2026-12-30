use super::*;
use std::f32::consts::PI;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_rival_shuriken_aim() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Rin).unwrap();
    for side in [-90., 0., 90.] {
        let (mut p, mut m, mut roster) =
            attacking_guard(&assets, &stage, &mut data, 13, 0x40, 350.);
        // The rival's empty-stock fallback releases a single shuriken on field 74.
        for tick in 1..=74 {
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            if tick < 74 {
                m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)
                    .unwrap();
            }
        }
        let rival = &roster.get(1).unwrap().unit;
        let item = &m.items.items[0];
        let launch = item.body.position;
        assert_eq!(
            (rival.actor.motion, item.code, item.owner),
            (121, 10003, Some(rival.actor.id))
        );
        assert_eq!(rival.actor.target, Some(p.actor.id));
        // Change the target pose between the rival's release and the item callback.
        p.actor.position.x += side;
        p.actor.stage_position = p.actor.position;
        p.model.set_position(p.actor.position);
        p.tick(
            &data,
            &stage,
            &Default::default(),
            Default::default(),
            &mut m,
            &mut || 0,
        )
        .unwrap();
        let target = p.model.bone_position(20) - launch;
        let heading = rival.model.rotation.y;
        m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)
            .unwrap();
        let v = m.items.items[0].body.velocity;
        assert!((v.length() - 23.9988).abs() < 0.0001);
        if side == 0. {
            assert!((v.normalize() - target.normalize()).length() < 0.00001);
        } else {
            // Off axis, pitch still follows bone 20, but yaw stops after two degrees.
            let yaw = (-v.x).atan2(-v.z) - heading;
            assert!(
                (yaw + side.signum() * PI / 90.).abs() < 0.00001,
                "side={side} yaw={yaw} heading={heading} v={v:?} target={target:?}"
            );
            assert!((v.normalize().y - target.normalize().y).abs() < 0.00001);
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_bomb_release_heading() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = 0.;
    let data = Resources::load(&assets, Hero::Rin).unwrap();
    let mut p = Player::new(&data, stage.start).unwrap();
    let mut m = Mission::new(0, 1);
    m.register_player(&mut p.actor);
    p.actor.change_action(0x61);
    p.item.code = 0x2715;
    for tick in 0..=32 {
        p.tick(
            &data,
            &stage,
            &Default::default(),
            Default::default(),
            &mut m,
            &mut || 0,
        )
        .unwrap();
        if tick < 32 {
            m.tick_items(&stage, &data, &mut p, &mut || 0);
        }
    }
    assert!(p.item.held.is_none());
    let launch = m.items.items[0].body.position;

    // Isolate KansyakuMove at release with the two headings from Rin's
    // squat turn. The animated heading plus the three-degree offset
    // selects the half-degree sine-table entry at 89.5 degrees.
    p.actor.rotation.y = 1.2506372;
    p.model.rotation.y = 1.5172592;
    m.tick_items(&stage, &data, &mut p, &mut || 0);
    let bomb = &m.items.items[0];
    let delta = bomb.body.position - launch;
    assert!((delta.x + 18.).abs() < 0.001);
    assert!((delta.z + 0.157).abs() < 0.001, "{delta:?}");
    assert_eq!(bomb.body.velocity.y, 1.5);
}
