use super::*;
use glam::Vec4;

fn rig() -> Rig {
    let mut rig = Rig {
        parts: 0,
        parents: [Some(0); BONES],
        translations: [[0.0; 3]; BONES],
        bind: [[0.0; 16]; BONES],
    };
    rig.parents[0] = None;
    rig.parents[2] = Some(23);
    rig.parents[23] = Some(1);
    rig.translations[2] = [0., 4., 0.];
    rig.translations[23] = [0., 30., 0.];
    rig
}

fn clip() -> Clip {
    let mut frames = Vec::new();
    for i in 0..=2 {
        let mut frame = [[0, 0, 0, 4096]; BONES];
        frame[0] = [64 * i, 0, 0, 32];
        frame[2] = [0, -3200 + 320 * i, 0, 32];
        frame[4] = [0, 32 * i, 0, 32];
        frames.push(frame);
    }
    Clip {
        frames,
        end: 4,
        sequence: None,
    }
}

#[test]
fn nonunit_quaternion_keeps_magnitude_and_rotates_with_vu_winding() {
    let m = bones::quaternion_matrix(Vec4::new(0.0, 0.5, 0.0, 0.5));
    assert_eq!(m.z_axis, Vec4::NEG_X * 0.5);
    assert_eq!(m.x_axis, Vec4::Z * 0.5);
    assert_eq!(m.y_axis, Vec4::Y * 0.5);
}

#[test]
fn two_frame_keys_resolve_forward_parents_and_translation_only_bones() {
    let mut model = Model::new(&rig());
    let clip = clip();
    model.select(&clip, Vec3::ZERO, Vec3::ZERO, 0);
    assert_eq!(model.bone_position(2).y, -66.0);
    assert_eq!(model.bone_position(4).y, 1.0);
    for (i, x) in [0.0, 1.0, 2.0, 3.0].into_iter().enumerate() {
        assert_eq!(model.tick(&clip, false), i == 3);
        assert_eq!(model.position.x, x);
    }
    assert_eq!((model.index, model.frame), (0, 0.0));
    assert_eq!(model.translation.x, 3.0);
    model.tick(&clip, false);
    assert_eq!(model.position.x, 3.0);
}

#[test]
fn held_end_and_blend_have_separate_clocks() {
    let mut model = Model::new(&rig());
    let clip = clip();
    model.select(&clip, Vec3::ZERO, Vec3::ZERO, 0);
    model.hold(true);
    for _ in 0..4 {
        assert!(!model.tick(&clip, false));
    }
    assert!(model.tick(&clip, false));
    assert_eq!(model.position.x, 4.0);
    model.select(&clip, model.position, model.rotation, 3);
    for n in 0..3 {
        assert!(!model.tick(&clip, false));
        assert_eq!(model.blending(), n < 2);
        assert_eq!(model.index, -1);
    }
    model.tick(&clip, false);
    assert_eq!(model.index, 1);
}

#[test]
fn anchor_preserves_height_and_slow_motion_rounds_per_tick() {
    let mut model = Model::new(&rig());
    let clip = clip();
    model.select(&clip, Vec3::ZERO, Vec3::ZERO, 0);
    for _ in 0..2 {
        model.tick(&clip, false);
    }
    let before = model.bone_position(1);
    let offset = model.select_anchored(&clip, model.position, model.rotation, 1);
    assert_eq!(offset, 5.0);
    assert_eq!(model.bone_position(1).y, before.y);
    model.set_slow_frames(7);
    for expected in [0.01, 0.03, 0.06, 0.16, 0.36, 0.66, 1.06] {
        model.tick(&clip, false);
        assert!((model.frame - expected).abs() < 0.00001);
    }
}
