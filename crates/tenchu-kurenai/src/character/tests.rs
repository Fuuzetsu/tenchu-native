use super::*;
use crate::fixtures::{grid, wall};

fn standing(heights: [f32; 4]) -> (Character, Stage) {
    let p = Vec3::new(110.0, 0.0, -210.0);
    let stage = Stage {
        episode: 0,
        spear: None,
        start: Start {
            position: p.into(),
            yaw: 0.0,
        },
        background: String::new(),
        ground: vec![grid(heights)],
        attributes: [0; 256],
        foot_sounds: [[0; 13]; 8],
        groups: Vec::new(),
        events: Vec::new(),
        object_visibility: [u32::MAX; 32],
        pitfalls: Vec::new(),
        crawl: Vec::new(),
        indoor: Default::default(),
        initial: Vec::new(),
    };
    (
        Character {
            action: 3,
            life: 100.0,
            radius: 10.0,
            position: p,
            previous_stage_position: p,
            stage_position: p,
            ..Character::default()
        },
        stage,
    )
}

fn add_platform(stage: &mut Stage) {
    let mut group = wall(-8.0);
    let face = &mut group.faces[0];
    face.flags = 0x205a0;
    let swap = |[x, y, z]: [f32; 3]| [x + 110.0, z, -210.0 - y];
    face.vertices = face.vertices.map(swap);
    face.normal = Vec3::Y.into();
    face.sphere.center = swap(face.sphere.center);
    group.minimum = [10.0, -8.0, -310.0];
    group.maximum = [210.0, -8.0, -110.0];
    group.faces.truncate(1);
    stage.groups.push(group);
}

#[test]
fn floor_keeps_terrain_contact_when_object_controls_height() {
    let (mut c, mut stage) = standing([0.0; 4]);
    add_platform(&mut stage);
    c.move_on_ground(&stage);
    assert_eq!(c.ground_type, 5);
    assert_eq!(c.action_flags2 & 0x4000, 0);
    assert_eq!(c.flags & 0x1000, 0x1000);
    assert_eq!(c.position.y, -8.0);
    assert_eq!(c.contact_position.y, 0.0);
}

#[test]
fn floor_step_limit_changes_at_ten_and_fall_begins_past_sixty() {
    for (speed, y, expected, action) in [
        (0.0, 60.0, 10.8, 3),
        (10.0, 60.0, 60.0, 3),
        (0.0, 60.1, 0.0, 0x19),
    ] {
        let (mut c, stage) = standing([y; 4]);
        c.position.x -= 5.0;
        c.previous_stage_position = c.position;
        c.movement.x = speed;
        c.move_on_ground(&stage);
        assert_eq!(c.position.y, expected);
        assert_eq!(c.action, action);
    }
    let (mut c, stage) = standing([61.0; 4]);
    c.life = 0.0;
    c.move_on_ground(&stage);
    assert_eq!(c.action_flags & 4, 4);
    assert_eq!(c.action, 3);
}

fn add_wall(stage: &mut Stage, z: f32) {
    let mut group = wall(z);
    group.faces.truncate(1);
    let face = &mut group.faces[0];
    for p in &mut face.vertices {
        p[0] += 110.0;
        p[1] -= 60.0;
    }
    face.sphere.center = [110.0, -60.0, z];
    group.minimum = [10.0, -160.0, z];
    group.maximum = [210.0, 40.0, z];
    stage.groups.push(group);
}

#[test]
fn opposing_wall_contact_averages_motion_and_keeps_line_and_near_normals() {
    let (mut c, mut stage) = standing([0.0; 4]);
    add_wall(&mut stage, -204.);
    c.movement = Vec3::Z * 4.0;
    c.move_on_ground(&stage);
    assert_eq!(c.movement.z, -1.5);
    assert_eq!(c.position.z, -211.5);
    assert_eq!(c.wall_normal, Vec3::Z * -2.0);
    assert_ne!(c.action_flags2 & 0x400, 0);
}

#[test]
fn deferred_wall_push_reenters_normal_movement_while_idle() {
    let (mut c, stage) = standing([0.0; 4]);
    c.wall_push = Vec2::new(8.0, 0.0);
    c.action_flags2 = 0x2000;
    c.move_on_ground(&stage);
    assert_eq!((c.position.x, c.wall_push.x), (115.0, 3.0));
    c.previous_stage_position = c.stage_position;
    c.movement = Vec3::ZERO;
    c.move_on_ground(&stage);
    assert_eq!((c.position.x, c.wall_push.x), (118.0, 0.0));
    assert_ne!(c.action_flags2 & 0x2000, 0);
    c.previous_stage_position = c.stage_position;
    c.movement = Vec3::ZERO;
    c.move_on_ground(&stage);
    assert_eq!(c.action_flags2 & 0x2000, 0);
}

#[test]
fn steep_landing_needs_zero_horizontal_displacement() {
    let (mut c, stage) = standing([-100.0, 0.0, -100.0, 0.0]);
    let ground = Ground::new(&stage);
    c.previous_stage_position.x -= 1.0;
    c.movement.y = 3.0;
    assert!(c.landing(&[], &ground));
    assert_eq!(c.action_flags2 & 0x2080, 0x2000);
    assert_eq!(c.movement.y, 0.0);
    assert_eq!(c.stage_position.y, 0.0);
    assert_ne!(c.wall_push.x, 0.0);
    c.previous_stage_position = c.stage_position;
    assert!(c.landing(&[], &ground));
    assert_eq!(c.action_flags2 & 0x2080, 0x2080);
    assert_eq!(c.stage_position.y, -50.0);
}

#[test]
fn climbing_checks_forward_clearance_beyond_the_body() {
    use tenchu_assets::kurenai::motion::{BONES, Rig};
    let (mut actor, mut stage) = standing([0.0; 4]);
    actor.stage_position = Vec3::ZERO;
    actor.rotation.y = std::f32::consts::PI;
    let model = crate::motion::Model::new(&Rig {
        parts: 0,
        parents: [None; BONES],
        translations: [[0.0; 3]; BONES],
        bind: [[0.0; 16]; BONES],
    });
    assert!(actor.can_climb(&stage, &model));
    stage.groups.push(wall(30.0));
    assert!(!actor.can_climb(&stage, &model));
    actor.rotation.y = 0.0;
    assert!(actor.can_climb(&stage, &model));
}

#[test]
fn crouch_stops_at_a_drop_only_beyond_the_clearance_limit() {
    for (height, expected) in [(30.0, 2.0), (30.01, 0.0)] {
        let (mut c, stage) = standing([height; 4]);
        c.action = 9;
        c.stage_position.x = 105.0;
        c.previous_stage_position = c.stage_position;
        c.movement.x = 2.0;
        c.normal_move(&stage, &Ground::new(&stage), None);
        assert_eq!(c.movement.x, expected);
    }
}

#[test]
fn sight_samples_the_highest_corner_at_whole_grid_steps() {
    use crate::collision::enemy_eyes;
    let (_, stage) = standing([0.0, 0.0, 0.0, -5.0]);
    let from = Vec3::new(90.0, -4.0, -210.0);
    assert!(enemy_eyes(&stage, from, 19.99 * Vec3::X, !0x10, 0x10));
    assert!(!enemy_eyes(&stage, from, 20.0 * Vec3::X, !0x10, 0x10));
    assert!(enemy_eyes(
        &stage,
        from - Vec3::Y,
        20.0 * Vec3::X,
        !0x10,
        0x10
    ));
    assert!(!enemy_eyes(
        &stage,
        from - Vec3::Y,
        40.0 * Vec3::X,
        !0x10,
        0x10
    ));
}

#[test]
fn item_sweep_uses_unmasked_attribute_and_leaves_map_before_position_update() {
    use crate::items::physics::{Body, DEEP_WATER, GROUND};
    let (_, mut stage) = standing([0.0; 4]);
    stage.attributes[8] = 15;
    let mut item = Body {
        position: Vec3::new(110.0, -6.0, -210.0),
        radius: 3.0,
        offset: 5.0,
        velocity: Vec3::Y * 2.0,
        flags: 0x40000,
        ..Default::default()
    };
    assert_eq!(item.sweep(&stage), GROUND | DEEP_WATER);
    assert_eq!((item.flags, item.position.y), (0, -5.0));
    item.velocity = Vec3::X * 14.0;
    assert_eq!(item.sweep(&stage), 0);
    assert_eq!(item.flags, 0x10);
    assert_eq!(item.position.x, 110.0);
}

#[test]
fn z_sweep_inside_an_x_face_reports_ground() {
    use crate::items::physics::{Body, GROUND};
    let (_, stage) = standing([0.0, 100.0, 0.0, 100.0]);
    let mut item = Body {
        position: Vec3::new(110.0, 60.0, -210.0),
        velocity: Vec3::Z * 2.0,
        ..Default::default()
    };
    assert_eq!(item.sweep(&stage), GROUND);
    assert_eq!(item.position.z, -210.0);
    assert_eq!(item.normal, (Vec3::X - Vec3::Z).normalize());
}

#[test]
fn material_noise_excludes_stealth_disguises_and_jump_motions() {
    let (mut c, mut stage) = standing([0.0; 4]);
    stage.attributes[2] = 15;
    c.ground_type = 2;
    assert_eq!(c.noise(&stage), 3);
    c.status = 0x20;
    assert_eq!(c.noise(&stage), 1);
    c.motion = 0x47;
    assert_eq!(c.noise(&stage), 0);
    c.motion = 0;
    c.action_flags = 2;
    assert_eq!(c.noise(&stage), 0);
}

#[test]
fn pair_wall_push_and_obstruction_use_different_origins() {
    use crate::{
        combat::{Opponent, Pose},
        mission::{ActorResponse, HitEvent, Mission},
    };
    for (wall, height, z, camera, response) in [
        (-180., 60., -231., 7, ActorResponse::Shift(-Vec3::Z * 25.)),
        (
            -204.,
            0.,
            -210.,
            0,
            ActorResponse::Unpair { reset_camera: true },
        ),
        (
            -180.,
            60.1,
            -210.,
            7,
            ActorResponse::Unpair {
                reset_camera: false,
            },
        ),
    ] {
        let (mut c, mut stage) = standing([0.; 4]);
        add_wall(&mut stage, wall);
        c.movement = Vec3::Z * 4.;
        c.offset_partner = Some(101);
        c.offset_action = c.action;
        c.action_flags2 = 0x2000;
        let mut m = Mission::new(0, 1);
        m.combat.targets.push(Opponent {
            id: 101,
            stage_position: c.stage_position + Vec3::Z * 40.,
            ..Default::default()
        });
        m.combat.poses.insert(
            101,
            Pose {
                translation: Vec3::Y * height,
                world_bounds: [-Vec3::X * 10., Vec3::X * 10.],
                ..Default::default()
            },
        );
        let mut mode = 7;
        let moved = c.paired_move(&stage, &Ground::new(&stage), Vec3::ZERO, &mut m, &mut mode);
        assert_eq!(
            (moved, c.action_flags2 & 0x2000 == 0),
            (height <= 60., height <= 60.)
        );
        assert_eq!((c.stage_position.z, mode), (z, camera));
        assert_eq!(m.hit_events, [HitEvent::Actor(101, response)]);
    }
}

#[test]
fn stationary_enemy_refreshes_a_moving_floor_one_tick_before_sight() {
    let (mut c, mut stage) = standing([0.; 4]);
    add_platform(&mut stage);
    c.control_type = 1;
    c.action_flags2 = 0x4000;
    c.move_to_floor(&stage, 14, None);
    assert_eq!(c.stage_position.y, 0.);
    c.move_to_floor(&stage, 15, None);
    assert_eq!(c.stage_position.y, -8.);
    assert_eq!(c.action_flags2 & 0x4000, 0);
    c.move_to_floor(&stage, 31, None);
    assert_eq!(c.stage_position.y, 0.);
    c.movement.x = 1.;
    c.move_to_floor(&stage, 32, None);
    assert_eq!(c.stage_position.y, -8.);
}

#[test]
fn enemy_reads_a_tall_wall_before_reaching_it() {
    let (mut c, mut stage) = standing([0.; 4]);
    add_wall(&mut stage, -170.);
    let face = &mut stage.groups[0].faces[0];
    face.flags &= !0x20;
    for v in &mut face.vertices[..2] {
        v[1] = -341.;
    }
    c.control_type = 1;
    c.movement.z = 4.;
    c.move_on_ground(&stage);
    assert_eq!(c.flags & 0x1010, 0x1010);
    assert!(c.wall_normal.abs_diff_eq(-Vec3::Z, 0.000001));
    assert_eq!(c.movement.z, 4.);
    c.flags = 0;
    c.action_flags |= 0x10;
    c.previous_stage_position = c.position;
    c.move_on_ground(&stage);
    assert_eq!(c.flags & 0x1010, 0);
    assert_eq!(c.wall_normal, Vec3::ZERO);
}

#[test]
fn enemy_stops_at_deep_water_except_on_supported_bridges() {
    for (episode, bridge, blocked) in [
        (0, true, true),
        (5, false, true),
        (5, true, false),
        (15, false, false),
    ] {
        let (mut c, mut stage) = standing([0.; 4]);
        stage.episode = episode;
        if bridge {
            add_platform(&mut stage);
        }
        stage.attributes[8] = 15;
        c.control_type = 1;
        c.position.x = 78.;
        c.previous_stage_position = c.position;
        c.movement.x = 2.;
        c.move_on_ground(&stage);
        assert_eq!(
            c.action_flags2 & 0x200000000000 != 0,
            blocked,
            "{episode} {bridge}"
        );
        assert_eq!(c.position.x, if blocked { 78. } else { 80. });
    }
}
