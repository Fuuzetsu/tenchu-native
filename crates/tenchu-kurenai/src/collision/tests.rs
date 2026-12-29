use super::*;

fn wall(distance: f32) -> Group {
    let sphere = Sphere {
        center: [0.0, 0.0, distance],
        radius: 200.0,
    };
    let face = Face {
        vertices: [
            [-100.0, -100.0, distance],
            [100.0, -100.0, distance],
            [0.0, 100.0, distance],
        ],
        flags: 0x40020,
        plane_offset: -distance,
        normal_squared: 1.0,
        normal: Vec3::Z.to_array(),
        sphere,
    };
    Group {
        flags: 0,
        object: 0,
        index: 0,
        minimum: [-100.0, -100.0, distance],
        maximum: [100.0, 100.0, distance],
        sphere,
        origin: [0.0; 3],
        faces: vec![face, face],
    }
}

const QUERY: Query = Query {
    mask: 0x40000,
    exclude: 0,
    player: false,
};

#[test]
fn first_face_last_group_and_eye_order_are_distinct() {
    let mut groups = [wall(10.0), wall(10.0), wall(14.0), wall(4.0)];
    groups[3].flags = 0x10;
    let line = QUERY.search(&groups, Vec3::ZERO, 20.0 * Vec3::Z, Search::Line);
    let hit = line.line.unwrap();
    assert_eq!(line.groups, 3);
    assert_eq!((hit.group, hit.face, hit.distance), (1, 0, 11.0));
    assert_eq!(hit.normal(&groups), Vec3::NEG_Z);
    let eyes = QUERY.search(&groups, Vec3::ZERO, 20.0 * Vec3::Z, Search::Eyes);
    assert_eq!(eyes.line.unwrap().group, 2);
    let filtered = Query {
        exclude: 0x20,
        ..QUERY
    };
    assert_eq!(
        filtered
            .search(&groups, Vec3::ZERO, 20.0 * Vec3::Z, Search::Line)
            .groups,
        0
    );
}

#[test]
fn parallel_ray_keeps_near_projection_in_directory_order() {
    let groups = [wall(10.0), wall(4.0)];
    let motion = Vec3::X * 30.0;
    let hits = QUERY.search(
        &groups,
        Vec3::ZERO,
        motion,
        Search::Nearest { radius: 10.0 },
    );
    assert!(hits.line.is_none());
    assert_eq!(hits.near.unwrap().distance, 5.0);
    let hits = QUERY.search(
        &groups,
        Vec3::ZERO,
        motion,
        Search::Many {
            radius: 10.0,
            capacity: 3,
        },
    );
    assert_eq!(
        hits.contacts
            .iter()
            .map(|hit| hit.distance)
            .collect::<Vec<_>>(),
        [11.0, 11.0, 5.0]
    );
    assert_eq!(hits.groups, 0);
    assert_eq!(hits.count(), 1);
}

#[test]
fn player_margin_is_strict_and_ball_extents_move_after_correction() {
    let groups = [wall(10.0), wall(8.0)];
    let origin = Vec3::new(51.0, 0.0, 0.0);
    let player = Query {
        player: true,
        ..QUERY
    };
    assert_eq!(
        player
            .search(&groups, origin, 20.0 * Vec3::Z, Search::Line)
            .groups,
        0
    );
    assert_eq!(
        QUERY
            .search(&groups, origin, 20.0 * Vec3::Z, Search::Line)
            .groups,
        2
    );
    let mut center = Vec3::ZERO;
    let hit = QUERY.ball(&groups, &mut center, 0.0, 12.0).unwrap();
    assert_eq!(center, Vec3::Z * (-3.0));
    assert_eq!((hit.group, hit.face, hit.distance), (1, 0, 10.0));
}
