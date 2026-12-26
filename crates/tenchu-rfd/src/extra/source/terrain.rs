//! Convert authored floor footprints into native RFD collision planes. Scene
//! walls, objects and interactive geometry are supplied separately by the remake.
use crate::extra::Surface;
use tenchu_assets::{
    Result,
    tenchu2::collision::Collision,
    terrain::{AreaMap, Node},
};

fn surfaces(node: Node, t2: bool, texture: &str, out: &mut Vec<Surface>) {
    let [x1, z1, x2, z2] = node.bounds.map(f32::from);
    let inclusive = if t2 { 0. } else { 1. };
    let (width, depth) = (x2 - x1 + inclusive, z2 - z1 + inclusive);
    if width <= 0. || depth <= 0. {
        return;
    }
    let blocked = if t2 {
        node.attributes & 0xf00 == 0x100
    } else {
        node.attributes & 2 != 0
    };
    if blocked {
        return;
    }
    let full = node.division == u16::MAX;
    for cell in 0..if full { 1 } else { 16 } {
        if node.division & (1 << cell) == 0 {
            continue;
        }
        let (x, z, scale) = if full {
            (0, 0, 1.)
        } else {
            (cell % 4, cell / 4, 0.25)
        };
        let point = |x: i32, z: i32| {
            let (dx, dz) = (width * x as f32 * scale, depth * z as f32 * scale);
            let slope = match (t2, node.attributes & 0xc000) {
                (false, 0x4000) | (true, 0x8000) => dx * f32::from(node.dy) / width,
                (false, 0x8000) | (true, 0xc000) => dz * f32::from(node.dy) / depth,
                _ => 0.,
            };
            [x1 + dx, f32::from(node.y) + slope, z1 + dz]
        };
        let corners = [
            point(x, z),
            point(x + 1, z),
            point(x, z + 1),
            point(x + 1, z + 1),
        ];
        for indices in [[0, 2, 1], [1, 2, 3]] {
            let points = indices.map(|i| corners[i]);
            out.push(Surface {
                points,
                uv: points.map(|p| [p[0] / 100., p[2] / 100.]),
                colors: [0xffff_ffff; 3],
                flags: 0x20000,
                texture: texture.to_owned(),
                visible: true,
            });
        }
    }
}

pub fn gaisen_surfaces(map: &AreaMap, texture: &str) -> Result<Vec<Surface>> {
    let mut out = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for row in &map.rows {
        for i in 0..row.count {
            let at = row.list + i * 16;
            if seen.insert(at) {
                surfaces(map.node(at)?, false, texture, &mut out);
            }
        }
    }
    Ok(out)
}

pub fn tenchu2_surfaces(map: &Collision, texture: &str) -> Vec<Surface> {
    let mut out = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for node in map.cells.iter().flat_map(|c| &c.nodes) {
        let key = (node.y, node.dy, node.bounds, node.attributes, node.division);
        if seen.insert(key) {
            surfaces(*node, true, texture, &mut out);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn masks_slopes_and_source_units_retain_distinct_t1_t2_edges() -> Result<()> {
        let mut node = Node {
            y: -100,
            dy: 80,
            bounds: [0, 0, 399, 399],
            attributes: 0x4001,
            division: 1 << 5,
        };
        let mut out = Vec::new();
        surfaces(node, false, "floor", &mut out);
        assert_eq!(out.len(), 2);
        assert_eq!(
            out[0].points,
            [[100., -80., 100.], [100., -80., 200.], [200., -60., 100.]]
        );
        assert_eq!(tenchu_core::terrain::node_level(node, 150, 150)?, -70);
        node.attributes = 0x8000;
        node.bounds = [0, 0, 400, 400];
        let mut second = Vec::new();
        surfaces(node, true, "floor", &mut second);
        assert_eq!(out[0].points, second[0].points);
        node.attributes |= 0x100;
        let mut blocked = Vec::new();
        surfaces(node, true, "floor", &mut blocked);
        assert!(blocked.is_empty());
        Ok(())
    }
}
