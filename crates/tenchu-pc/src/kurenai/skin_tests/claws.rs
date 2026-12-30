use super::{Hero, Vec3, assets};
use tenchu_kurenai::{
    combat::{Opponent, Pose},
    input::{Pad, Port, SQUARE, TRIANGLE},
    items::Rack,
    mission::{HitEvent, Mission},
    particles::Task,
    player::{Player, Resources},
    world::World,
};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_claw_attachment() {
    let data = assets();
    for kick in [false, true] {
        let mut w = World::load(
            &data,
            Hero::Ayame,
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
        let mut port = Port::default();
        for _ in 0..7 {
            w.tick(&port, Default::default(), &mut || 7).unwrap();
        }
        w.mission.game.flags = 0;
        let p = &mut w.player;
        p.actor.inventory.add(0x274e, 1);
        // The claw request only replaces the camera heading after a ceiling throw.
        p.item.side = 8;
        p.camera_dummy_height = Some(-1500.);
        // Fall beside an episode-zero wall. The collision pass finds the
        // wall and its normal, then the following update tests eye height.
        let pos = Vec3::new(4955., -2025., -1450.);
        p.actor.position = pos;
        p.actor.stage_position = pos;
        p.actor.previous_stage_position = pos;
        p.model.set_position(pos);
        p.actor.change_action(0x19);
        p.actor.step = 1;
        p.actor.action_flags = 4;
        p.actor.action_flags2 = 0x40;
        for tick in 0..105 {
            let mut buttons = if tick < 45 { TRIANGLE } else { 0 };
            if kick && tick == 37 {
                buttons |= SQUARE;
            }
            port.update(Pad {
                buttons,
                ..Default::default()
            });
            w.tick(&port, Default::default(), &mut || 7).unwrap();
            let p = &w.player;
            let a = &p.actor;
            let state = (a.action, a.step, a.motion);
            let item = w.mission.items.items.iter().find(|a| a.code == 0x274e);
            match tick {
                0 => assert_eq!(a.action_flags2 & 0x400, 0x400),
                1 => {
                    assert_eq!(state, (0x61, 1, 0xe6));
                    assert_eq!(p.wall_camera_yaw(), Some(-4. * f32::EPSILON));
                    assert_eq!(p.attachment_camera_height(), None);
                    assert!(w.mission.score.no_items);
                }
                3 => {
                    let item = item.unwrap();
                    assert_eq!(item.attached_bone, 7);
                    let model = w.item_models(pos, pos).find(|m| m.id == item.id).unwrap();
                    assert_eq!((model.slot, model.index), (78, 0));
                    let sparks = w
                        .mission
                        .particles
                        .tasks
                        .iter()
                        .filter_map(|t| match t {
                            Task::Animation(a) => Some((a.kind, a.position)),
                            _ => None,
                        })
                        .collect::<Vec<_>>();
                    assert_eq!(
                        sparks,
                        [45, 46, 47, 48].map(|kind| (kind, p.model.bone_position(19)))
                    );
                }
                20 => {
                    assert_eq!(state, (0x61, 2, 0xe7));
                    assert_eq!(p.camera_action, 20);
                    assert_eq!(p.climb_stamina, 6000);
                }
                37 if kick => {
                    assert_eq!(state, (0x61, 10, 0x92));
                    assert_ne!(item.unwrap().body.flags & 8, 0);
                }
                46 if kick => assert_eq!(state, (0x61, 11, 0x93)),
                51 if kick => {
                    assert_eq!(state, (0x61, 12, 0x94));
                    assert_eq!(p.move_speed, 8.);
                }
                65 if kick => assert_eq!(state, (0x61, 13, 0x95)),
                45 if !kick => {
                    assert_eq!(state, (0x61, 3, 0xe7));
                    assert_eq!(p.climb_stamina, 5875);
                }
                53 if !kick => assert_eq!(state, (0x61, 5, 0xe8)),
                72 if !kick => {
                    assert_eq!(state, (0x19, 0, 0x45));
                    assert_eq!(p.camera_action, 6);
                }
                104 => {
                    assert_eq!(a.action, 1);
                    assert_eq!(p.climb_stamina, 6000);
                    assert_eq!(a.inventory.count(0x274e), 1);
                    assert_eq!(p.wall_camera_yaw(), None);
                    assert!(item.is_none());
                }
                _ => (),
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_claw_regrip() {
    let data = assets();
    let stage = data.stage(0).unwrap();
    let resources = Resources::load(&data, Hero::Ayame).unwrap();
    let mut start = stage.start;
    start.position = [4955., -2125., -1450.];
    let mut p = Player::new(&resources, start).unwrap();
    let mut m = Mission::new(0, 1);
    p.climb_stamina = 50;
    p.actor.change_action(0x61);
    p.actor.action_flags = 4;
    p.item.code = 0x274e;
    let mut port = Port::default();
    for tick in 0..36 {
        let buttons = if (21..23).contains(&tick) {
            0
        } else {
            TRIANGLE
        };
        port.update(Pad {
            buttons,
            ..Default::default()
        });
        p.tick(
            &resources,
            &stage,
            &port,
            Default::default(),
            &mut m,
            &mut || 7,
        )
        .unwrap();
        match tick {
            20 => {
                assert_eq!(p.climb_stamina, 45);
                assert!(m.hit_events.iter().any(|e| matches!(
                    e,
                    HitEvent::Rumble {
                        large: 50,
                        frames: 30,
                        ..
                    }
                )));
            }
            21 => assert_eq!(p.actor.step, 3),
            23 => assert_eq!(p.actor.step, 2),
            // One release tick elapsed, leaving a drain of seven.
            24 => assert_eq!(p.climb_stamina, 33),
            29 => assert_eq!(p.actor.step, 4),
            35 => assert_eq!(p.climb_stamina, -2),
            _ => (),
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_claw_kick_lock() {
    let data = assets();
    let stage = data.stage(0).unwrap();
    let resources = Resources::load(&data, Hero::Ayame).unwrap();
    let mut start = stage.start;
    start.position = [4955., -2425., -1650.];
    start.yaw = 0.;
    let mut p = Player::new(&resources, start).unwrap();
    let mut m = Mission::new(0, 1);
    p.actor.change_action(0x61);
    p.actor.action_flags = 4;
    p.item.code = 0x274e;
    p.actor.step = 2;
    let origin = p.actor.stage_position;
    for (id, offset) in [
        (20, Vec3::new(0., 0., -100.)),
        (21, Vec3::new(120., 0., 160.)),
        (22, Vec3::new(0., 0., 50.)),
    ] {
        let position = origin + offset;
        m.combat.targets.push(Opponent {
            id,
            category: 1000,
            life: 50.,
            position,
            stage_position: position,
            ..Default::default()
        });
        let mut pose = Pose::default();
        pose.bones[1] = glam::Mat4::from_translation(position);
        m.combat.poses.insert(id, pose);
    }
    let mut port = Port::default();
    for tick in 0..16 {
        port.update(Pad {
            buttons: if tick == 0 { SQUARE | TRIANGLE } else { 0 },
            ..Default::default()
        });
        p.tick(
            &resources,
            &stage,
            &port,
            Default::default(),
            &mut m,
            &mut || 7,
        )
        .unwrap();
        if tick == 0 {
            assert_eq!(p.actor.step, 10);
            assert!((p.actor.rotation.y - 0.6435011).abs() < 0.00001);
        }
    }
    // The first target inside the forward cone wins. The lower vertical
    // bound is applied after normalization and is not normalized again.
    assert_eq!(p.actor.step, 12);
    assert!(p.actor.movement.distance(Vec3::new(4.8, 4., 6.4)) < 0.00025);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_claw_probe() {
    let data = assets();
    let stage = data.stage(0).unwrap();
    let mut start = stage.start;
    start.position = [4955., -2025., -1450.];
    for hero in [Hero::Rin, Hero::Ayame] {
        let resources = Resources::load(&data, hero).unwrap();
        for (normal, count, stamina, flags, attach) in [
            (-Vec3::Z, 1, 5, 0x440, true),
            (Vec3::Z, 1, 5, 0x440, false),
            (-Vec3::Z, 0, 5, 0x440, false),
            (-Vec3::Z, 1, 0, 0x440, false),
            (-Vec3::Z, 1, 5, 0x20440, false),
        ] {
            let mut p = Player::new(&resources, start).unwrap();
            let mut m = Mission::new(0, 1);
            p.climb_stamina = stamina;
            p.actor.change_action(0x19);
            p.actor.step = 1;
            p.actor.action_flags = 4;
            p.actor.action_flags2 = flags;
            p.actor.wall_normal = normal;
            if count > 0 {
                p.actor.inventory.add(0x274e, count);
            }
            let mut port = Port::default();
            port.update(Pad {
                buttons: TRIANGLE,
                ..Default::default()
            });
            p.tick(
                &resources,
                &stage,
                &port,
                Default::default(),
                &mut m,
                &mut || 7,
            )
            .unwrap();
            assert_eq!(
                p.actor.action == 0x61,
                hero == Hero::Ayame && attach,
                "{hero:?} {normal:?} {count} {stamina} {flags}"
            );
        }
    }
}
