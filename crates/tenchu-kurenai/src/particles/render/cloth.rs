//! The model list flushes stealth cloth immediately before group 4 shadows.
use super::{Blend, Primitive, Vertex};
use crate::{particles::Effects, projection::Projection};

pub fn cloth(effects: &Effects, view: Projection, mut emit: impl FnMut(Blend, Primitive)) {
    for task in effects.cloths.iter().rev().filter(|c| c.visible).take(8) {
        let mut clip = [false; 4];
        let mut index = 0;
        for rows in task.positions.windows(2) {
            let mut strip = [None; 3];
            for x in 0..9 {
                for row in rows {
                    let point = view.project_visible(row[x]);
                    clip[index & 3] = point.is_some_and(|(_, visible)| visible);
                    index += 1;
                    strip.rotate_left(1);
                    strip[2] = point.map(|(p, _)| Vertex {
                        position: super::quantize(p).with_w(1.),
                        uv: [0.; 2],
                        color: 0x40100210u32.to_le_bytes(),
                    });
                    // The fourth clip slot is written but never tested.
                    if x != 0
                        && clip[0]
                        && clip[1]
                        && clip[2]
                        && let [Some(a), Some(b), Some(c)] = strip
                    {
                        let triangle = if index & 1 == 1 { [a, b, c] } else { [b, a, c] };
                        emit(Blend::Subtract, Primitive::Triangle(triangle));
                    }
                }
            }
        }
    }
}

#[test]
fn cloth_strip_cycles_four_clip_slots_but_tests_three() {
    use glam::{Mat4, Vec3};

    let mut effects = Effects::default();
    effects.stealth_cloth(1, true);
    let task = &mut effects.cloths[0];
    task.visible = true;
    task.positions = [[Vec3::new(2048., 2048., 10.); 9]; 9];
    task.positions[1][1].x = 5000.;
    let mut triangles = 0;
    let mut outside = 0;
    cloth(
        &effects,
        Projection {
            matrix: Mat4::IDENTITY,
            ..Default::default()
        },
        |_, shape| {
            let Primitive::Triangle(vertices) = shape else {
                panic!()
            };
            if vertices.iter().any(|v| v.position.x == 5000.) {
                outside += 1;
            }
            triangles += 1;
        },
    );
    // In the first strip the clipped point lands in slot three. On
    // the next row it lands in slot zero and suppresses four triangles.
    assert_eq!((outside, triangles), (3, 124));
}
