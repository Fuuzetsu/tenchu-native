use super::*;
use tenchu_assets::darkness::terrain::{self, Terrain};

fn flags(triangle: &obj::Triangle) -> Result<u16> {
    match triangle.material.as_str() {
        "" | "floor" | "default" | "None" | "Material" | "wall" => Ok(0x81),
        "water" => Ok(0x85),
        "wood" => Ok(0x89),
        "damage" => Ok(0x181),
        "death" => Ok(0x281),
        "void" => Ok(0x83),
        "vertex_flags" => {
            let codes = triangle.corners.map(|v| {
                u16::from_le_bytes([v.color[0], v.color[1]].map(|n| (n * 255.).round() as u8))
            });
            if !codes.iter().all(|&n| n == codes[0]) {
                return Err("Use a single flag colour per collision triangle".into());
            }
            Ok(codes[0])
        }
        name => ["t1_", "wall_", "solid_"]
            .into_iter()
            .find_map(|prefix| name.strip_prefix(prefix))
            .filter(|s| s.len() == 4)
            .and_then(|s| u16::from_str_radix(s, 16).ok())
            .ok_or_else(|| format!("Unknown collision material {name}. Use floor, wall, water, wood, damage, death, void, vertex_flags or t1_XXXX")),
    }
}

fn triangle(points: [[f32; 3]; 3], flags: u16, wall: bool) -> Option<Triangle> {
    let [a, b, c] = points.map(Vec3::from);
    let mut normal = (b - a).cross(c - a).try_normalize()?;
    if normal.y < 0. {
        normal = -normal;
    }
    let role = if wall || normal.y < 0.0001 {
        WALL
    } else {
        FLOOR
    };
    Some(Triangle {
        points,
        normal: normal.to_array(),
        attributes: role | u32::from(flags),
    })
}

impl Imported {
    pub(super) fn read(data: &Payload) -> Result<Self> {
        let mut out = Vec::new();
        for t in triangles(data)? {
            let [a, b, c] = t.corners.map(|p| world(p.position));
            if let Some(mut surface) = triangle(
                [a?, b?, c?],
                flags(&t)?,
                t.material == "wall" || t.material.starts_with("wall_"),
            ) {
                if t.material.starts_with("solid_") {
                    surface.attributes |= WALL;
                }
                out.push(surface);
            }
        }
        Ok(Self { triangles: out })
    }

    pub(in crate::level_editor::campaign) fn nodes(&self) -> BTreeMap<[usize; 2], Node> {
        self.triangles
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let [a, b, c] = t.points.map(Vec3::from);
                let lo = a.min(b).min(c).floor();
                let hi = a.max(b).max(c).ceil();
                (
                    [0, i],
                    Node {
                        bounds: [lo.x, lo.z, hi.x, hi.z].map(|v| v as i16),
                        y: lo.y as i16,
                        dy: 0,
                        attributes: t.attributes as u16,
                        division: u16::MAX,
                    },
                )
            })
            .collect()
    }

    pub(super) fn spawn(&self) -> Result<[i32; 3]> {
        self.triangles
            .iter()
            .filter(|t| t.attributes & FLOOR != 0 && t.attributes & 2 == 0)
            .max_by(|a, b| {
                let area = |t: &Triangle| {
                    let [a, b, c] = t.points.map(Vec3::from);
                    (b - a).cross(c - a).y.abs()
                };
                let safe = |t: &Triangle| t.attributes & 0x304 == 0;
                safe(a)
                    .cmp(&safe(b))
                    .then_with(|| area(a).total_cmp(&area(b)))
            })
            .map(|t| {
                let [a, b, c] = t.points.map(Vec3::from);
                ((a + b + c) * (10. / 3.))
                    .round()
                    .to_array()
                    .map(|v| v as i32)
            })
            .ok_or("Collision OBJ has no walkable floor".into())
    }

    pub(super) fn edited(&self, edits: &[Edit]) -> Result<Vec<Triangle>> {
        let mut faces = self.triangles.clone();
        for edit in edits {
            if edit.key[0] != 0
                || (Node {
                    attributes: edit.node.attributes,
                    ..edit.original
                }) != edit.node
            {
                return Err("Edit imported triangle positions in the collision OBJ".into());
            }
            let t = faces.get_mut(edit.key[1]).ok_or("Invalid collision face")?;
            t.attributes = t.attributes & 0xffff0000 | u32::from(edit.node.attributes);
        }
        Ok(faces)
    }

    pub(in crate::level_editor::campaign) fn terrain(&self, edits: &[Edit]) -> Result<AreaMap> {
        terrain::studio(self.edited(edits)?)
    }

    pub(in crate::level_editor::campaign) fn from_stage(source: &Terrain) -> Result<Self> {
        let mut out = Vec::new();
        for t in &source.source.triangles {
            let floor = t.attributes & FLOOR != 0 && t.normal[1] > 0.0001;
            let wall = t.attributes & 0x840000 != 0;
            if !floor && !wall {
                continue;
            }
            if let Some(mut face) = triangle(
                t.points,
                if floor && t.normal[1] < 0.999 {
                    0x4081
                } else {
                    0x81
                },
                !floor,
            ) {
                if wall {
                    face.attributes |= WALL;
                }
                out.push(face);
            }
        }
        // THIT supplies a second set of floors. Follow the same area selector
        // as the sandbox and merge only flat, contiguous cells at equal height.
        let [left, back, right, front] = source.bounds;
        for (layer, g) in source.source.grounds.iter().enumerate() {
            let [width, height] = g.dimensions;
            let cell = |x, z| {
                let (p, _) = g.cell(x, z)?;
                if p[1][0] < left || p[0][0] > right || p[0][2] < back || p[2][2] > front {
                    return None;
                }
                let center = std::array::from_fn(|i| (p[0][i] + p[3][i]) * 0.5);
                (source.source.selector.index(center) == layer).then_some(p)
            };
            let mut used = vec![false; width * height];
            for z in 0..height {
                for x in 0..width {
                    if used[z * width + x] {
                        continue;
                    }
                    let Some(mut p) = cell(x, z) else {
                        continue;
                    };
                    let flat = |q: [[f32; 3]; 4]| q.iter().all(|v| v[1] == p[0][1]);
                    if flat(p) {
                        let available = |u: usize, v: usize| {
                            !used[v * width + u] && cell(u, v).is_some_and(flat)
                        };
                        let mut end = x + 1;
                        while end < width && available(end, z) {
                            end += 1;
                        }
                        let mut bottom = z + 1;
                        while bottom < height && (x..end).all(|u| available(u, bottom)) {
                            bottom += 1;
                        }
                        for v in z..bottom {
                            used[v * width + x..v * width + end].fill(true);
                        }
                        let xmax = p[0][0] + (end - x) as f32 * g.cell_size;
                        let zmin = p[0][2] - (bottom - z) as f32 * g.cell_size;
                        p[1][0] = xmax;
                        p[2][2] = zmin;
                        p[3] = [xmax, p[0][1], zmin];
                    }
                    for indices in [[0, 1, 2], [1, 3, 2]] {
                        if let Some(t) = triangle(indices.map(|i| p[i]), 0x81, false) {
                            out.push(t);
                        }
                    }
                }
            }
        }
        Ok(Self { triangles: out })
    }
}
