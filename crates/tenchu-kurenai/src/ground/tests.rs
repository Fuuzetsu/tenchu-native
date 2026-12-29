use super::*;

fn grid(heights: [f32; 4]) -> GroundBank {
    let mut bytes = vec![0; 64];
    bytes[..10].copy_from_slice(b"THIT\x01\0\x01\0\x01\0");
    bytes[24..28].copy_from_slice(&20f32.to_le_bytes());
    bytes[28..32].copy_from_slice(&100f32.to_le_bytes());
    bytes[36..40].copy_from_slice(&(-200f32).to_le_bytes());
    bytes[48] = 64;
    bytes[52] = 72;
    bytes[56] = 76;
    bytes.extend([2, 0, 0, 0, 3, 0, 1, 0]);
    bytes.extend([5, 6, 255, 8]);
    for index in [1, 3, 0, 2] {
        bytes.extend(heights[index].to_le_bytes());
    }
    assert!(GroundBank::parse(&bytes[..bytes.len() - 1]).is_err());
    GroundBank::parse(&bytes).unwrap()
}

#[test]
fn height_uses_the_first_plane_even_past_its_diagonal() {
    let ground = Ground {
        episode: 0,
        banks: &[grid([-50.0, -30.0, -10.0, 200.0])],
    };
    let p = Vec3::new(115.0, 0.0, -215.0);
    assert_eq!(
        ground.height(p),
        Height {
            y: -5.0,
            attribute: Some(-1)
        }
    );
    let q = ground.quad(p).unwrap();
    assert_eq!(q.attribute, 8);
    assert_eq!(q.vertices[3], Vec3::new(120.0, 200.0, -220.0));
    assert_eq!(ground.height(Vec3::new(99.0, 0.0, -199.0)).y, -53.0);
    for (x, z) in [(80.0, -200.0), (100.0, -220.0), (120.0, -200.0)] {
        assert_eq!(
            ground.height(Vec3::new(x, 0.0, z)),
            Height {
                y: 1.0,
                attribute: None
            }
        );
    }
}

#[test]
fn steep_cutoff_and_rain_bank() {
    let ground = Ground {
        episode: 13,
        banks: &[grid([-101.0, -2.0, -1.0, -80.0]), grid([-70.0; 4])],
    };
    let p = Vec3::new(110.0, 0.0, -210.0);
    assert_eq!(
        ground.height(p),
        Height {
            y: -1.0,
            attribute: None
        }
    );
    assert_eq!(ground.rain_height(p).y, -70.0);
}

#[test]
fn traces_choose_different_planes_and_keep_the_grid_exit_sample() {
    let ground = Ground {
        episode: 0,
        banks: &[grid([0.0, 0.0, 0.0, 20.0])],
    };
    let from = Vec3::new(110.0, -10.0, -210.0);
    let to = from + Vec3::Y * 40.0;
    let Trace::Hit { position, normal } = ground.trace(from, to, Diagonal::Fixed) else {
        panic!()
    };
    assert_eq!((position.y, normal), (0.0, Vec3::NEG_Y));
    let Trace::Hit { position, normal } = ground.trace(from, to, Diagonal::Adaptive) else {
        panic!()
    };
    assert!((position.y - 10.0).abs() < 0.0001);
    assert!(normal.y < 0.0 && normal.z < 0.0);
    assert_eq!(ground.trace(to, from, Diagonal::Adaptive), Trace::Miss);
    assert_eq!(
        ground.trace(from, from + Vec3::X * 11.0, Diagonal::Fixed),
        Trace::Exit {
            position: from + Vec3::X * 20.0,
            normal: Vec3::NEG_X
        }
    );
}

#[test]
fn sphere_resolves_motion_and_rejects_the_back_side_at_ten() {
    let ground = Ground {
        episode: 0,
        banks: &[grid([0.0; 4])],
    };
    let p = Vec3::new(110.0, -20.0, -210.0);
    assert_eq!(
        ground.ball_move(p, 10.0, Some(Vec3::Y * 15.0)),
        Some(p + Vec3::Y * 10.0)
    );
    assert_eq!(ground.ball_move(p, 10.0, Some(Vec3::Y * 30.0)), None);
}

#[test]
fn overlapping_bank_boundaries_preserve_branch_order() {
    let index = |episode, x, z| bank_index(episode, Vec3::new(x, 0.0, z), false);
    assert_eq!(index(4, 11000.0, -6300.0), 1);
    assert_eq!(index(7, 4450.0, -5000.0), 1);
    assert_eq!(index(8, 4451.0, -5000.0), 2);
    assert_eq!(index(8, 10700.0, -5100.0), 3);
    assert_eq!(index(8, 4500.0, -5150.0), 0);
    assert_eq!(index(15, 9000.0, 0.0), 0);
    assert_eq!(index(16, 9000.0, 0.0), 2);
    assert_eq!(index(17, 19000.0, 0.0), 1);
}

#[test]
fn altitude_selects_the_first_isolated_corner_and_clamps_extrapolation() {
    let ground = Ground {
        episode: 0,
        banks: &[grid([0.0, 100.0, 200.0, 0.0])],
    };
    let p = Vec3::new(115.0, 0.0, -205.0);
    let sample = ground.player_altitude(p);
    assert_eq!(
        sample.height,
        Height {
            y: 50.0,
            attribute: Some(8)
        }
    );
    assert!(sample.steep_normal.unwrap().y < 0.0);
    let above = ground.player_altitude(p - Vec3::Y);
    assert_eq!(above.height.y, 125.0);
    assert_eq!(above.steep_normal, None);
    assert_eq!(
        ground
            .player_altitude(Vec3::new(105.0, 0.0, -215.0))
            .height
            .y,
        0.0
    );
    assert_eq!(ground.player_altitude(Vec3::ZERO).height.attribute, None);
}

#[test]
fn altitude_at_sixty_and_inclusive_eye_steps() {
    let ground = Ground {
        episode: 0,
        banks: &[grid([0.0, 0.0, 0.0, 60.0])],
    };
    let p = Vec3::new(105.0, -20.0, -205.0);
    assert_eq!(
        ground.player_altitude(p + Vec3::Y * 20.0).steep_normal,
        None
    );
    assert_eq!(
        ground.player_eyes(p, Vec3::Y, 19.0),
        (false, p + Vec3::Y * 20.0)
    );
    assert_eq!(
        ground.player_eyes(p, Vec3::Y, 20.0),
        (true, p + Vec3::Y * 20.0)
    );
}
