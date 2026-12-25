use super::*;

pub(super) fn level(
    map: &AreaMap,
    cursor: &mut Cursor,
    position: Position,
    mode: u16,
) -> Result<i32> {
    let source = map.darkness.as_ref().unwrap();
    let (x, z) = (position.x / 10, position.z / 10);
    let y = position.y / 10 - if mode & STEP_DOWN != 0 { 150 } else { 0 };
    cursor.last_y = y;
    cursor.attribute = 0x81;
    let Some(row) = map.grid.as_ref().and_then(|g| g.cell(x, z)) else {
        return Ok(NONE);
    };
    let bounds = &map.rows[row];
    let mut selected = None;
    for index in 0..bounds.count {
        let at = bounds.list + index * 16;
        let node = map.node(at)?;
        if !node.contains(x, z) {
            continue;
        }
        let Some(height) = source.height(at, x, y, z) else {
            continue;
        };
        let height = height as i32;
        if height < y || selected.is_some_and(|(_, previous, _)| previous <= height) {
            continue;
        }
        selected = Some((at, height, node.attributes));
        if node.attributes & 0x2000 != 0 {
            break;
        }
    }
    let Some((area, height, attributes)) = selected else {
        return Ok(NONE);
    };
    cursor.row = row;
    cursor.area = area;
    cursor.attribute = attributes;
    if attributes & 2 != 0 {
        return Ok(NONE);
    }
    let height = height * 10;
    let delta = height.wrapping_sub(position.y);
    if delta < -1000 && mode & ALLOW_DEEP == 0 {
        return Ok(NONE);
    }
    Ok(if mode & RETURN_DELTA != 0 {
        delta
    } else {
        height
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_assets::darkness::{
        collision::{Collision, Ground, Triangle},
        terrain as imported,
    };

    #[test]
    fn diagonal_roofs_and_walls_keep_native_probe_semantics() {
        let ground = Ground {
            origin: [0.0, 1000.0],
            dimensions: [10, 10],
            cell_size: 100.0,
            heights: vec![0.0; 121],
            materials: vec![0; 121],
        };
        let roof = Triangle {
            points: [
                [0.0, -200.0, 0.0],
                [500.0, -100.0, 0.0],
                [0.0, -100.0, 500.0],
            ],
            normal: [-0.19245, 0.96225, -0.19245],
            attributes: 0x20100,
        };
        let wall = |points| Triangle {
            points,
            normal: [-1.0, 0.0, 0.0],
            attributes: 0x740000,
        };
        let map = imported::build(
            Collision {
                grounds: vec![ground],
                selector: Default::default(),
                triangles: vec![
                    roof,
                    wall([
                        [800.0, -400.0, 0.0],
                        [800.0, 0.0, 0.0],
                        [800.0, 0.0, 1000.0],
                    ]),
                    wall([
                        [800.0, -400.0, 0.0],
                        [800.0, 0.0, 1000.0],
                        [800.0, -400.0, 1000.0],
                    ]),
                ],
            },
            [0.0, 0.0, 999.0, 999.0],
        )
        .unwrap();
        let mut cursor = Cursor::new(&map);
        let point = Position::new(1000, -3000, 1000);
        assert_eq!(
            super::super::level(&map, &mut cursor, point, 0).unwrap(),
            -1600
        );
        assert_eq!(
            super::super::level(&map, &mut cursor, Position::new(4000, -3000, 4000), 0).unwrap(),
            0
        );
        let probe = vector(
            &map,
            &mut cursor,
            Position::new(7500, 0, 5000),
            1000,
            STEP_DOWN,
        )
        .unwrap();
        assert_eq!(probe.level, 0);
        assert_eq!(probe.vector, 0b1010);
        assert_eq!(
            super::super::level(&map, &mut cursor, Position::new(10000, 0, 5000), 0).unwrap(),
            NONE
        );
        let native = tenchu_assets::tenchu2::collision::Collision::from_gaisen(&map).unwrap();
        let mut native_cursor = crate::tenchu2::terrain::Cursor::default();
        assert_eq!(
            crate::tenchu2::terrain::level(
                &native,
                &mut native_cursor,
                point,
                crate::tenchu2::terrain::Query::Uncached
            )
            .unwrap(),
            Some(-1600)
        );
        assert!(native_cursor.current.is_some());
        let math = crate::math::Math {
            tables: tenchu_assets::executable::MathTables {
                trig: Vec::new(),
                atan: Vec::new(),
                sqrt: Vec::new(),
                normal: Vec::new(),
                hermite: [[0; 4]; 33],
            },
        };
        for y in [-2000, -5000] {
            let from = Position::new(7000, y, 5000);
            for ray in [
                crate::tenchu2::terrain::passage,
                crate::tenchu2::terrain::traverse,
            ] {
                let hit = ray(
                    &native,
                    &mut native_cursor,
                    from,
                    [100, 0, 0].into(),
                    20,
                    &math,
                )
                .unwrap();
                assert_eq!(
                    hit.is_some(),
                    y == -2000,
                    "wall must block rays at its height only"
                );
                if let Some(hit) = hit {
                    assert!((7000..=8000).contains(&hit.x));
                }
            }
        }
        assert!(map.darkness.as_ref().unwrap().blocked(
            &map,
            [1000, -2000, 5000],
            [9000, -2000, 5000]
        ));
        let restored: AreaMap = serde_json::from_slice(&serde_json::to_vec(&map).unwrap()).unwrap();
        assert_eq!(restored, map);
    }
}
