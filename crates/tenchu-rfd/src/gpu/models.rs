//! Presentation meshes keep the Xbox palettes and position keys. Splits
//! are confined to shared edges with identical skinning at both ends.
use super::{Draw, HashMap};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct ModelOptions {
    pub smooth: bool,
    pub contours: u16,
    pub surfaces: u16,
    pub heroes: bool,
    pub grapple: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Style {
    smooth: bool,
    contours: u16,
    surfaces: u16,
    player: bool,
}

impl Style {
    fn levels(self) -> u16 {
        if self.player {
            2
        } else {
            self.surfaces.max(self.contours).min(2)
        }
    }
}

pub(super) struct Mesh {
    pub indices: Vec<u16>,
    pub streams: [Vec<u8>; 3],
    pub origins: Vec<(usize, [[f32; 2]; 3])>,
}

struct Cached {
    input: Mesh,
    output: Option<Mesh>,
    used: bool,
}

#[derive(Default)]
pub(super) struct Cache {
    grapple: bool,
    characters: HashMap<usize, Style>,
    meshes: HashMap<(u32, u32, Style), Cached>,
}

impl Cache {
    pub fn begin(
        &mut self,
        options: ModelOptions,
        characters: impl Iterator<Item = crate::Character>,
    ) {
        self.grapple = options.grapple;
        self.characters.clear();
        if options == ModelOptions::default() {
            self.meshes.clear();
            return;
        }
        self.meshes
            .retain(|_, entry| std::mem::take(&mut entry.used));
        for character in characters {
            let style = Style {
                smooth: options.smooth,
                contours: options.contours,
                surfaces: options.surfaces,
                player: character.player && options.heroes,
            };
            if style.smooth || style.levels() != 0 {
                self.characters.insert(character.model, style);
            }
        }
    }

    pub fn get(&mut self, d: &Draw) -> Option<&Mesh> {
        let (address, style) = if self.grapple
            && d.layer == crate::EffectLayer::GrappleHook
            && d.strides[0] == 32
            && matches!(d.device.shader, 0x1006 | 0x1007)
        {
            (
                0,
                Style {
                    smooth: true,
                    contours: 2,
                    surfaces: 2,
                    player: false,
                },
            )
        } else {
            let (_, address) = d.skin?;
            let style = *self.characters.get(&d.skin()?.model)?;
            if d.strides[..2] != [32, 20]
                || !matches!(d.device.shader, 0x1000 | 0x1001 | 0x1003..=0x1005)
            {
                return None;
            }
            (address, style)
        };
        let key = (address, d.primitive, style);
        let build = || Cached {
            input: Mesh {
                indices: d.indices.clone(),
                streams: d.streams.clone(),
                origins: Vec::new(),
            },
            output: refine(d, style),
            used: true,
        };
        // The same material can be drawn in both views and by several
        // actors. Key changes and reused model slots replace the streams.
        let entry = self.meshes.entry(key).or_insert_with(build);
        if entry.input.indices != d.indices || entry.input.streams != d.streams {
            *entry = build();
        }
        entry.used = true;
        entry.output.as_ref()
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertex {
    position: [f32; 3],
    normal: [f32; 3],
    uv: [f32; 2],
}

// Only deform the copied upload, after refinement. Two instances can
// share the same cached surface while their joints move independently.
pub(super) fn deform(stream: &mut [u8], joints: &[u8], motion: &dyn crate::Deformation) {
    for (bytes, blend) in stream
        .chunks_exact_mut(size_of::<Vertex>())
        .zip(joints.chunks_exact(20))
    {
        let mut v: Vertex = bytemuck::pod_read_unaligned(bytes);
        let (p, n) = motion.vertex(
            v.position.into(),
            v.normal.into(),
            crate::JointWeights::read(blend),
        );
        v.position = p.into();
        v.normal = n.into();
        bytes.copy_from_slice(bytemuck::bytes_of(&v));
    }
}

#[derive(Clone, Copy)]
struct Point {
    keys: [Vertex; 2],
    joints: [u8; 20],
}

fn position_key(v: [f32; 3]) -> [u32; 3] {
    v.map(|x| if x == 0. { 0 } else { x.to_bits() })
}

fn refine(draw: &Draw, style: Style) -> Option<Mesh> {
    let [first, weights, second] = &draw.streams;
    let keyed = !second.is_empty();
    let rigid = draw.layer == crate::EffectLayer::GrappleHook;
    if (!rigid && first.len() / 32 != weights.len() / 20) || keyed && second.len() != first.len() {
        return None;
    }
    let mut points = Vec::with_capacity(first.len() / 32);
    for (i, v) in first.chunks_exact(32).enumerate() {
        let joints = if rigid {
            [0; 20]
        } else {
            weights.get(i * 20..i * 20 + 20)?.try_into().ok()?
        };
        let a: Vertex = bytemuck::pod_read_unaligned(v);
        let b = if keyed {
            bytemuck::pod_read_unaligned(&second[32 * i..32 * i + 32])
        } else {
            a
        };
        points.push(Point {
            keys: [a, b],
            joints,
        });
    }
    let mut faces: Vec<_> = draw.triangle_indices().collect();
    let step = if draw.primitive == 6 { 1 } else { 3 };
    let first_face = draw.skin.map_or(0, |(_, first)| first as usize);
    let mut origins: Vec<_> = draw
        .indices
        .windows(3)
        .step_by(step)
        .enumerate()
        .filter(|(_, t)| t[0] != t[1] && t[1] != t[2] && t[2] != t[0])
        .map(|(i, _)| (first_face + i * step * 2, [[0., 0.], [1., 0.], [0., 1.]]))
        .collect();
    if faces.is_empty() || faces.iter().flatten().any(|&i| i as usize >= points.len()) {
        return None;
    }
    for _ in 0..style.levels().max(1) {
        let mut welded = HashMap::new();
        let mut owners = Vec::with_capacity(points.len());
        let mut normals = Vec::<[Vec3; 2]>::new();
        for p in &points {
            let key = (p.keys.map(|k| position_key(k.position)), p.joints);
            let id = *welded.entry(key).or_insert_with(|| {
                normals.push([Vec3::ZERO; 2]);
                normals.len() - 1
            });
            owners.push(id);
        }
        let mut edges = HashMap::<[usize; 2], Edge>::new();
        for &tri in &faces {
            let nodes = tri.map(|i| owners[i as usize]);
            let [a, b, c] = nodes;
            if a == b || b == c || c == a {
                continue;
            }
            let mut planes = [Vec3::ZERO; 2];
            for k in 0..2 {
                let [x, y, z] = tri.map(|i| Vec3::from(points[i as usize].keys[k].position));
                let normal = (y - x).cross(z - x);
                planes[k] = normal.normalize_or_zero();
                for i in tri {
                    let v = Vec3::from(points[i as usize].keys[k].normal);
                    let dot = v.dot(planes[k]);
                    if dot.abs() > 0.55 {
                        normals[owners[i as usize]][k] += planes[k] * dot.signum();
                    }
                }
            }
            if style.levels() == 0 {
                continue;
            }
            for i in 0..3 {
                let mut pair = [nodes[i], nodes[(i + 1) % 3]];
                pair.sort_unstable();
                let opposite = tri[(i + 2) % 3];
                edges.entry(pair).or_default().record(opposite, planes);
            }
        }
        if style.smooth || style.surfaces != 0 || style.player {
            for (point, &id) in points.iter_mut().zip(&owners) {
                for (v, n) in point.keys.iter_mut().zip(normals[id]) {
                    let n = n.normalize_or_zero();
                    let authored = Vec3::from(v.normal);
                    if authored.dot(n) > 0.65 {
                        v.normal = authored.lerp(n, 0.45).normalize_or_zero().to_array();
                    }
                }
            }
        }
        if style.levels() == 0 {
            break;
        }
        let mut midpoints = HashMap::new();
        let mut next = Vec::with_capacity(faces.len() * 4);
        let mut next_origins = Vec::with_capacity(origins.len() * 4);
        for (tri, (origin, coordinates)) in faces.into_iter().zip(origins) {
            let mut mid = [None; 3];
            for i in 0..3 {
                let mut pair = [tri[i], tri[(i + 1) % 3]];
                pair.sort_unstable();
                let [a, b] = pair.map(|j| points[j as usize]);
                if a.joints != b.joints {
                    continue;
                }
                let mut edge = pair.map(|j| owners[j as usize]);
                edge.sort_unstable();
                let Some(side) = edges.get(&edge).filter(|e| e.count == 2) else {
                    continue;
                };
                if let Some(&index) = midpoints.get(&pair) {
                    mid[i] = Some(index);
                } else {
                    let index = u16::try_from(points.len()).ok()?;
                    let [p, q] = side.opposite.map(|j| points[j as usize]);
                    let keys = std::array::from_fn(|k| {
                        midpoint(
                            a.keys[k],
                            b.keys[k],
                            p.keys[k],
                            q.keys[k],
                            pair.map(|v| normals[owners[v as usize]][k]),
                            style,
                        )
                    });
                    points.push(Point {
                        keys,
                        joints: a.joints,
                    });
                    midpoints.insert(pair, index);
                    mid[i] = Some(index);
                }
            }
            let start = next.len();
            split(&mut next, tri, mid);
            for face in &next[start..] {
                let uv = face.map(|index| {
                    if let Some(i) = tri.iter().position(|&v| v == index) {
                        coordinates[i]
                    } else {
                        let i = mid.iter().position(|&v| v == Some(index)).unwrap();
                        std::array::from_fn(|k| {
                            (coordinates[i][k] + coordinates[(i + 1) % 3][k]) * 0.5
                        })
                    }
                });
                next_origins.push((origin, uv));
            }
        }
        faces = next;
        origins = next_origins;
    }
    let mut streams: [Vec<u8>; 3] = Default::default();
    for p in points {
        streams[0].extend_from_slice(bytemuck::bytes_of(&p.keys[0]));
        if !rigid {
            streams[1].extend_from_slice(&p.joints);
        }
        if keyed {
            streams[2].extend_from_slice(bytemuck::bytes_of(&p.keys[1]));
        }
    }
    Some(Mesh {
        indices: faces.into_flattened(),
        streams,
        origins,
    })
}

#[derive(Default)]
struct Edge {
    count: u8,
    opposite: [u16; 2],
    planes: [Vec3; 2],
}

impl Edge {
    fn record(&mut self, other: u16, planes: [Vec3; 2]) {
        if self.count == 0 {
            self.opposite[0] = other;
            self.planes = planes;
            self.count = 1;
        } else if self.count == 1
            && self
                .planes
                .into_iter()
                .zip(planes)
                .all(|(p, q)| p.dot(q) > 0.35)
        {
            self.opposite[1] = other;
            self.count = 2;
        } else {
            // Either a crease or more than two faces touch this edge.
            self.count = 3;
        }
    }
}

fn midpoint(
    a: Vertex,
    b: Vertex,
    p: Vertex,
    q: Vertex,
    normals: [Vec3; 2],
    style: Style,
) -> Vertex {
    let [x, y, r, s] = [a, b, p, q].map(|v| Vec3::from(v.position));
    let [u, v] = normals.map(Vec3::normalize_or_zero);
    let center = (x + y) * 0.5;
    let edge = y - x;
    // Use the tangent planes at the welded endpoints for the cubic
    // midpoint. A seam can have two UV pairs, but only one curve.
    let curve = (v * edge.dot(v) - u * edge.dot(u)) * 0.125;
    let bend = match style.contours {
        0 => 0.,
        1 => 0.35,
        _ => 0.7,
    };
    let surface = if style.player {
        curve * 0.85
    } else if style.surfaces != 0 {
        // Loop edge mask with the original corners pinned.
        (r + s - (x + y)) * 0.0625 + curve * bend
    } else {
        curve * bend
    };
    let limit = (edge.length() * 0.1).min(0.6);
    Vertex {
        position: (center + surface.clamp_length_max(limit)).into(),
        normal: (Vec3::from(a.normal) + Vec3::from(b.normal))
            .normalize_or_zero()
            .into(),
        uv: std::array::from_fn(|i| (a.uv[i] + b.uv[i]) * 0.5),
    }
}

fn split(out: &mut Vec<[u16; 3]>, mut tri: [u16; 3], mut mid: [Option<u16>; 3]) {
    for _ in 0..3 {
        let [a, b, c] = tri;
        match mid {
            [None, None, None] => out.push(tri),
            [Some(x), None, None] => out.extend([[a, x, c], [x, b, c]]),
            [Some(x), Some(y), None] => out.extend([[x, b, y], [a, x, y], [a, y, c]]),
            [Some(x), Some(y), Some(z)] => out.extend([[a, x, z], [b, y, x], [c, z, y], [x, y, z]]),
            _ => {
                tri.rotate_left(1);
                mid.rotate_left(1);
                continue;
            }
        }
        return;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_skinning_splits_keep_area_and_winding() {
        let positions = [[0, 0], [8, 0], [0, 8], [4, 0], [4, 4], [0, 4]];
        for bits in 0..8 {
            let mut out = Vec::new();
            split(
                &mut out,
                [0, 1, 2],
                std::array::from_fn(|i| (bits & (1 << i) != 0).then_some(i as u16 + 3)),
            );
            let mut sum = 0;
            for tri in out {
                let [[x, y], [a, b], [c, d]] = tri.map(|i| positions[i as usize]);
                let area = (a - x) * (d - y) - (b - y) * (c - x);
                assert!(area > 0);
                sum += area;
            }
            assert_eq!(sum, 64);
        }
    }

    #[test]
    fn texture_seam_keeps_separate_uvs_and_identical_positions_in_both_keys() {
        let mut draw = Draw {
            device: crate::Device::zeroed(),
            primitive: 5,
            indices: vec![0, 1, 2, 3, 4, 5],
            streams: Default::default(),
            strides: [32, 20, 32],
            queue_slot: None,
            letterbox: false,
            background: false,
            culled: false,
            layer: Default::default(),
            skin: None,
            resting_eyes: Vec::new(),
        };
        for (i, [x, y, z]) in [
            [0., 0., 0.],
            [1., 0., 0.],
            [0., 1., 0.],
            [1., 0., 0.],
            [0., 0., 0.],
            [0., -1., 0.5],
        ]
        .into_iter()
        .enumerate()
        {
            let mut vertex = Vertex {
                position: [x, y, z],
                normal: [0., 0., 1.],
                uv: [if i < 3 { 0. } else { 1. }, y],
            };
            draw.streams[0].extend_from_slice(bytemuck::bytes_of(&vertex));
            vertex.position[0] += x;
            draw.streams[2].extend_from_slice(bytemuck::bytes_of(&vertex));
            draw.streams[1].extend_from_slice(&[0; 20]);
        }
        let style = Style {
            smooth: true,
            contours: 0,
            surfaces: 1,
            player: false,
        };
        let result = refine(&draw, style).unwrap();
        assert_eq!(result.indices.len(), 12);
        for source in [0, 6] {
            let area: f32 = result
                .origins
                .iter()
                .filter(|(id, _)| *id == source)
                .map(|(_, uv)| {
                    let [a, b, c] = uv.map(glam::Vec2::from_array);
                    let area = (b - a).perp_dot(c - a);
                    assert!(area > 0.);
                    area
                })
                .sum();
            assert_eq!(area, 1.);
        }
        for stream in [0, 2] {
            let vertices: Vec<Vertex> = result.streams[stream]
                .chunks_exact(32)
                .map(bytemuck::pod_read_unaligned)
                .collect();
            assert_eq!(vertices[6].position, vertices[7].position);
            assert_ne!(vertices[6].uv, vertices[7].uv);
            assert!(vertices[6].position[2] > 0.);
        }
        // A shared edge across a joint transition must stay unsplit.
        draw.streams[1][20] = 27;
        draw.streams[1][60] = 27;
        let result = refine(&draw, style).unwrap();
        assert_eq!(result.indices, draw.indices);
        // Degenerate strip connectors keep the original face addresses.
        draw.primitive = 6;
        draw.indices = vec![0, 1, 2, 2, 3, 3, 4, 5];
        let result = refine(&draw, style).unwrap();
        assert_eq!(
            result.origins.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            [0, 10]
        );
    }
}
