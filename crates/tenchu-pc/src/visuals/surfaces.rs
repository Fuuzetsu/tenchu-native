use crate::render_mesh::Vertex;
use glam::Vec3;
use std::{
    ops::{ControlFlow, Range},
    sync::{Arc, OnceLock},
};

mod projected;
mod water;
pub(crate) use projected::{Projected, Source, SourceRange};

pub(crate) const DECAL_LIFT: f32 = 0.5;

#[derive(Clone, Copy)]
struct Bounds {
    min: Vec3,
    max: Vec3,
}

impl Bounds {
    fn overlaps(self, other: Self) -> bool {
        self.min.cmple(other.max).all() && self.max.cmpge(other.min).all()
    }

    fn intersects_segment(self, start: Vec3, inverse: Vec3) -> bool {
        let a = (self.min - start) * inverse;
        let b = (self.max - start) * inverse;
        // The bounding-box overlap already checks parallel axes, including
        // rays exactly on a face where multiplying zero by infinity gives NaN.
        let parallel = inverse.abs().cmpeq(Vec3::splat(f32::INFINITY));
        let near = Vec3::select(parallel, Vec3::splat(f32::NEG_INFINITY), a.min(b));
        let far = Vec3::select(parallel, Vec3::splat(f32::INFINITY), a.max(b));
        near.max_element().max(0.0) <= far.min_element().min(1.0) + 8.0 * f32::EPSILON
    }
}

struct Node {
    bounds: Bounds,
    triangles: Range<usize>,
    subtree_end: usize,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Hit {
    pub position: Vec3,
    pub normal: Vec3,
    pub fraction: f32,
    pub flags: u32,
}

/// The height grid uses uniform shading and has no texture or UVs.
pub(crate) struct GridFace {
    pub positions: [Vec3; 3],
    pub flags: u32,
}

impl GridFace {
    pub fn vertices(&self) -> [Vertex; 3] {
        use bytemuck::Zeroable;
        self.positions.map(|p| Vertex {
            position: p.to_array(),
            color: [1.; 3],
            flags: self.flags,
            ..Vertex::zeroed()
        })
    }
}

/// Presentation geometry only; never used by game collision or AI.
#[derive(Default)]
pub struct Surfaces {
    grid: Vec<GridFace>,
    top: f32,
    triangles: Vec<[Vertex; 3]>,
    sources: Vec<OnceLock<Arc<Source>>>,
    nodes: Vec<Node>,
    flags: u32,
    flows: Vec<water::Flow>,
}

impl Surfaces {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn grid_positions(&self) -> impl Iterator<Item = [f32; 3]> + '_ {
        self.grid
            .iter()
            .flat_map(|face| face.positions.map(|p| p.to_array()))
    }

    pub fn stage(
        mission: &tenchu_assets::stage::MissionAssets,
        math: &tenchu_core::math::Math,
        models: Option<&super::models::Models>,
    ) -> Self {
        // Blended TMD faces can be solid ground (Mission 4), so use all casters.
        let mut vertices = crate::render_mesh::shadow_stage(mission, math, models);
        for vertex in &mut vertices {
            vertex.flags |= crate::render_mesh::FOG;
        }
        let mut surfaces = Self::new(&vertices);
        if surfaces.contains(crate::render_mesh::WATER) {
            let original = crate::render_mesh::stage(mission, math, None);
            for spawn in &mission.misc.spawns {
                if let tenchu_assets::misc::Kind::TextureScroll { rect, velocity, .. } = spawn.kind
                {
                    surfaces.add_water_flow(&original, rect, velocity.map(|v| f32::from(v) / 16.0));
                }
            }
        }
        surfaces
    }

    pub fn contains(&self, flags: u32) -> bool {
        self.flags & flags == flags
    }

    pub fn top(&self) -> f32 {
        self.top
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn bottom(&self) -> f32 {
        let mut bottom = self.top;
        let mut index = 0;
        while let Some(node) = self.nodes.get(index) {
            bottom = bottom.max(node.bounds.max.y);
            index = node.subtree_end;
        }
        bottom
    }

    pub fn exposed(&self, position: Vec3, velocity: Vec3) -> bool {
        let rise = (position.y - self.top() + 100.0).max(100.0);
        let start = position - velocity * (rise / velocity.y.max(0.001));
        !self.blocked(start, position)
    }

    pub fn new(vertices: &[Vertex]) -> Self {
        Self::with_grid(vertices, Vec::new())
    }

    pub(crate) fn with_grid(vertices: &[Vertex], grid: Vec<GridFace>) -> Self {
        let mut out = Self {
            top: 0.,
            grid,
            triangles: vertices
                .chunks_exact(3)
                .map(|t| [t[0], t[1], t[2]])
                .collect(),
            sources: Vec::new(),
            nodes: Vec::new(),
            flows: Vec::new(),
            flags: vertices
                .iter()
                .filter(|v| v.flags & crate::render_mesh::FOLIAGE == 0)
                .fold(0, |flags, v| flags | v.flags),
        };
        let count = out.triangles.len();
        if count != 0 {
            out.partition(0..count);
            out.top = out.nodes[0].bounds.min.y;
        }
        if !out.grid.is_empty() {
            let bounds = out.index_grid(0..out.grid.len());
            out.top = if count == 0 {
                bounds.min.y
            } else {
                out.top.min(bounds.min.y)
            };
        }
        out.sources
            .resize_with(count + out.grid.len(), OnceLock::new);
        out
    }

    // Independent retained geometry can join the same ray queries without
    // rebuilding the terrain or losing its surface material lookup.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn extend_grid(&mut self, faces: Vec<GridFace>) {
        if faces.is_empty() {
            return;
        }
        let first = self.grid.len();
        self.grid.extend(faces);
        let bounds = self.index_grid(first..self.grid.len());
        self.top = self.top.min(bounds.min.y);
        self.sources
            .resize_with(self.triangles.len() + self.grid.len(), OnceLock::new);
    }

    // Consecutive faces are already neighbours in the height grid. Bound
    // runs directly, then merge their bounds on the way back up the tree.
    // Both trees share the same traversal and decal source indices.
    fn index_grid(&mut self, range: Range<usize>) -> Bounds {
        let index = self.nodes.len();
        let mut bounds = Bounds {
            min: Vec3::splat(f32::INFINITY),
            max: Vec3::splat(f32::NEG_INFINITY),
        };
        self.nodes.push(Node {
            bounds,
            triangles: 0..0,
            subtree_end: 0,
        });
        if range.len() <= 16 {
            for face in &self.grid[range.clone()] {
                self.flags |= face.flags;
                for p in face.positions {
                    bounds.min = bounds.min.min(p);
                    bounds.max = bounds.max.max(p);
                }
            }
            let base = self.triangles.len();
            self.nodes[index].triangles = base + range.start..base + range.end;
        } else {
            let mid = range.start + range.len() / 2;
            let a = self.index_grid(range.start..mid);
            let b = self.index_grid(mid..range.end);
            bounds.min = a.min.min(b.min);
            bounds.max = a.max.max(b.max);
        }
        self.nodes[index].bounds = bounds;
        self.nodes[index].subtree_end = self.nodes.len();
        bounds
    }

    fn partition(&mut self, range: Range<usize>) {
        let mut bounds = Bounds {
            min: Vec3::splat(f32::INFINITY),
            max: Vec3::splat(f32::NEG_INFINITY),
        };
        for v in self.triangles[range.clone()].iter().flatten() {
            let p = Vec3::from(v.position);
            bounds.min = bounds.min.min(p);
            bounds.max = bounds.max.max(p);
        }
        let index = self.nodes.len();
        self.nodes.push(Node {
            bounds,
            triangles: range.clone(),
            subtree_end: 0,
        });
        if range.len() > 12 {
            let size = bounds.max - bounds.min;
            let axis = if size.x > size.y && size.x > size.z {
                0
            } else if size.y > size.z {
                1
            } else {
                2
            };
            let middle = range.len() / 2;
            self.triangles[range.clone()].select_nth_unstable_by(middle, |a, b| {
                let center = |t: &[Vertex; 3]| t.iter().map(|v| v.position[axis]).sum::<f32>();
                center(a).total_cmp(&center(b))
            });
            let middle = range.start + middle;
            self.nodes[index].triangles = 0..0;
            self.partition(middle..range.end);
            self.partition(range.start..middle);
        }
        self.nodes[index].subtree_end = self.nodes.len();
    }

    fn visit(
        &self,
        intersects: impl Fn(Bounds) -> bool,
        mut visit: impl FnMut(usize, &[Vertex; 3]) -> ControlFlow<()>,
    ) -> ControlFlow<()> {
        let mut index = 0;
        while let Some(node) = self.nodes.get(index) {
            if !intersects(node.bounds) {
                index = node.subtree_end;
                continue;
            }
            for index in node.triangles.clone() {
                if let Some(face) = self.triangles.get(index) {
                    visit(index, face)?;
                } else {
                    visit(index, &self.grid[index - self.triangles.len()].vertices())?;
                }
            }
            index += 1;
        }
        ControlFlow::Continue(())
    }

    pub fn blocked(&self, start: Vec3, end: Vec3) -> bool {
        let bounds = Bounds {
            min: start.min(end),
            max: start.max(end),
        };
        let inverse = (end - start).recip();
        self.visit(
            |node| node.overlaps(bounds) && node.intersects_segment(start, inverse),
            |_, triangle| {
                if intersect(triangle, start, end).is_some() {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            },
        )
        .is_break()
    }

    pub fn cast(&self, start: Vec3, end: Vec3) -> Option<Hit> {
        self.cast_excluding(start, end, 0)
    }
    pub fn cast_excluding(&self, start: Vec3, end: Vec3, excluded: u32) -> Option<Hit> {
        let mut nearest: Option<Hit> = None;
        let bounds = Bounds {
            min: start.min(end),
            max: start.max(end),
        };
        let inverse = (end - start).recip();
        let _ = self.visit(
            |node| node.overlaps(bounds) && node.intersects_segment(start, inverse),
            |_, triangle| {
                if triangle[0].flags & excluded == 0
                    && let Some(hit) = intersect(triangle, start, end)
                    && nearest.is_none_or(|old| hit.fraction < old.fraction)
                {
                    nearest = Some(hit);
                }
                ControlFlow::Continue(())
            },
        );
        nearest
    }

    pub fn project(&self, stamp: &Stamp) -> Vec<Vertex> {
        self.project_with(&stamp.prepare(), |_, _, _| {})
    }

    pub fn project_rectangle(
        &self,
        stamp: &Stamp,
        tangent: Vec3,
        half_size: glam::Vec2,
    ) -> Vec<Vertex> {
        let tangent = (tangent - stamp.normal * tangent.dot(stamp.normal)).normalize_or_zero();
        let bitangent = stamp.normal.cross(tangent);
        self.project_axes(stamp, tangent, bitangent, half_size)
    }

    /// Opposite edge pairs of a parallelogram can use non-orthogonal
    /// normals. Both the clip planes and texture coordinates use these axes.
    pub(crate) fn project_axes(
        &self,
        stamp: &Stamp,
        tangent: Vec3,
        bitangent: Vec3,
        half_size: glam::Vec2,
    ) -> Vec<Vertex> {
        let projection = StampProjection {
            stamp,
            tangent,
            bitangent,
            planes: std::array::from_fn(|i| match i % 4 {
                0 => (tangent, half_size.x),
                1 => (-tangent, half_size.x),
                2 => (bitangent, half_size.y),
                _ => (-bitangent, half_size.y),
            }),
            rotation: Some(glam::Mat2::IDENTITY),
        };
        let mut vertices = self.project_with(&projection, |_, _, _| {});
        for v in &mut vertices {
            v.color[0] *= stamp.radius / half_size.x.max(0.001);
            v.color[1] *= stamp.radius / half_size.y.max(0.001);
        }
        vertices
    }

    pub(crate) fn project_decal(&self, stamp: &Stamp) -> Projected {
        let mut sources = Vec::new();
        let vertices = self.project_with(&stamp.prepare(), |index, triangle, vertices| {
            if stamp.shape.is_none()
                && stamp.normal == Vec3::NEG_Y
                && triangle.iter().all(|v| {
                    v.position[1] == triangle[0].position[1]
                        && v.flags & crate::render_mesh::FOLIAGE == 0
                })
            {
                sources.push(SourceRange {
                    vertices,
                    source: self.sources[index]
                        .get_or_init(|| Arc::new(Source::new(triangle)))
                        .clone(),
                });
            }
        });
        Projected { vertices, sources }
    }

    fn project_with(
        &self,
        projection: &StampProjection<'_>,
        mut record: impl FnMut(usize, &[Vertex; 3], Range<usize>),
    ) -> Vec<Vertex> {
        let stamp = projection.stamp;
        let extent = Vec3::splat(stamp.radius + stamp.depth);
        let mut out = Vec::new();
        let bounds = Bounds {
            min: stamp.center - extent,
            max: stamp.center + extent,
        };
        let _ = self.visit(
            |node| node.overlaps(bounds),
            |index, triangle| {
                let first = out.len();
                projection.project(triangle, &mut out);
                if out.len() > first {
                    record(index, triangle, first..out.len());
                }
                ControlFlow::Continue(())
            },
        );
        out
    }
}

pub fn intersect(triangle: &[Vertex; 3], start: Vec3, end: Vec3) -> Option<Hit> {
    intersect_points(
        triangle.map(|v| Vec3::from(v.position)),
        start,
        end,
        triangle[0].flags,
    )
}

pub(crate) fn intersect_points(
    [a, b, c]: [Vec3; 3],
    start: Vec3,
    end: Vec3,
    flags: u32,
) -> Option<Hit> {
    let direction = end - start;
    let ab = b - a;
    let ac = c - a;
    let cross = direction.cross(ac);
    let determinant = ab.dot(cross);
    if determinant.abs() < 0.00001 {
        return None;
    }
    let inverse = determinant.recip();
    let offset = start - a;
    let u = offset.dot(cross) * inverse;
    let q = offset.cross(ab);
    let v = direction.dot(q) * inverse;
    let fraction = ac.dot(q) * inverse;
    if u < 0.0 || v < 0.0 || u + v > 1.0 || !(0.0..=1.0).contains(&fraction) {
        return None;
    }
    let mut normal = ab.cross(ac).normalize_or_zero();
    if normal.dot(direction) > 0.0 {
        normal = -normal;
    }
    Some(Hit {
        position: start + direction * fraction,
        normal,
        fraction,
        flags,
    })
}

pub fn closest(triangle: &[Vertex; 3], point: Vec3) -> Vec3 {
    closest_point(triangle.map(|v| Vec3::from(v.position)), point)
}

pub(crate) fn closest_point([a, b, c]: [Vec3; 3], point: Vec3) -> Vec3 {
    let normal = (b - a).cross(c - a).normalize_or_zero();
    let projected = point - normal * (point - a).dot(normal);
    let edges = [(a, b), (b, c), (c, a)];
    if normal != Vec3::ZERO
        && edges
            .iter()
            .all(|&(a, b)| (b - a).cross(projected - a).dot(normal) >= -0.001)
    {
        return projected;
    }
    edges
        .map(|(a, b)| {
            let edge = b - a;
            a + edge * ((point - a).dot(edge) / edge.length_squared().max(0.0001)).clamp(0.0, 1.0)
        })
        .into_iter()
        .min_by(|a, b| {
            a.distance_squared(point)
                .total_cmp(&b.distance_squared(point))
        })
        .unwrap()
}

pub struct Stamp {
    pub center: Vec3,
    pub normal: Vec3,
    pub radius: f32,
    pub depth: f32,
    pub seed: u32,
    pub shape: Option<(Vec3, f32)>,
}

pub struct StampProjection<'a> {
    stamp: &'a Stamp,
    tangent: Vec3,
    bitangent: Vec3,
    planes: [(Vec3, f32); 12],
    rotation: Option<glam::Mat2>,
}

impl Stamp {
    pub fn prepare(&self) -> StampProjection<'_> {
        let mut tangent = self.shape.map_or_else(
            || self.normal.any_orthonormal_vector(),
            |(forward, _)| (forward - self.normal * forward.dot(self.normal)).normalize_or_zero(),
        );
        if tangent.length_squared() < 0.5 {
            tangent = self.normal.any_orthonormal_vector();
        }
        let bitangent = self.normal.cross(tangent);
        let planes = std::array::from_fn::<_, 12, _>(|side| {
            let angle =
                (side as f32 + (self.seed % 32) as f32 / 32.0) * std::f32::consts::TAU / 12.0;
            let normal = tangent * angle.cos() + bitangent * angle.sin();
            let radius = self.radius
                * self.shape.map_or_else(
                    || 0.85 + 0.15 * ((side as u32 * 7 + self.seed) % 11) as f32 / 10.0,
                    |(_, width)| (angle.cos().powi(2) + (angle.sin() * width).powi(2)).sqrt(),
                );
            (normal, radius)
        });
        StampProjection {
            stamp: self,
            tangent,
            bitangent,
            planes,
            rotation: self.shape.is_none().then(|| {
                glam::Mat2::from_angle((self.seed % 1024) as f32 * std::f32::consts::TAU / 1024.0)
            }),
        }
    }
}

impl StampProjection<'_> {
    pub fn project(&self, triangle: &[Vertex; 3], out: &mut Vec<Vertex>) {
        self.project_surface(triangle, out, false);
    }

    pub(crate) fn project_body(&self, triangle: &[Vertex; 3], out: &mut Vec<Vertex>) {
        self.project_surface(triangle, out, true);
    }

    fn project_surface(&self, triangle: &[Vertex; 3], out: &mut Vec<Vertex>, body: bool) {
        let stamp = self.stamp;
        if triangle[0].flags & crate::render_mesh::WATER != 0 {
            return;
        }
        let [a, b, c] = triangle.map(|v| Vec3::from(v.position));
        let face_normal = (b - a).cross(c - a).normalize_or_zero();
        let facing = face_normal.dot(stamp.normal);
        // A body stain wraps across seams and folds, including faces nearly
        // perpendicular to the nearest face at the impact.
        if !body && facing.abs() < 0.3 || stamp.radius <= 0.0 {
            return;
        }
        let mut polygon = triangle.to_vec();
        for (normal, radius) in self.planes {
            clip(&mut polygon, normal, normal.dot(stamp.center) + radius);
            if polygon.is_empty() {
                return;
            }
        }
        clip(
            &mut polygon,
            stamp.normal,
            stamp.normal.dot(stamp.center) + stamp.depth,
        );
        clip(
            &mut polygon,
            -stamp.normal,
            -stamp.normal.dot(stamp.center) + stamp.depth,
        );
        if polygon.len() < 3 {
            return;
        }
        let mut center = polygon[0];
        for (i, &vertex) in polygon.iter().enumerate().skip(1) {
            center = interpolate(center, vertex, 1.0 / (i + 1) as f32);
        }
        let finish = |mut v: Vertex| {
            let delta = Vec3::from(v.position) - stamp.center;
            let depth = (stamp.depth - delta.dot(stamp.normal).abs()) / (stamp.depth * 0.4);
            if let Some(rotation) = self.rotation {
                // Analytic blood uses tint for stamp coordinates and luminance; UVs still sample the receiver.
                let uv = glam::Vec2::new(delta.dot(self.tangent), delta.dot(self.bitangent))
                    / stamp.radius;
                let uv = rotation * uv;
                let luminance = Vec3::from(v.color).dot(Vec3::new(0.2126, 0.7152, 0.0722));
                v.color = [uv.x, uv.y, luminance];
                v.opacity = depth.clamp(0.0, 1.0) * 0.92;
                v.flags |= crate::render_mesh::SOFT;
            } else {
                let margin = self
                    .planes
                    .iter()
                    .map(|(normal, radius)| radius - delta.dot(*normal))
                    .fold(f32::INFINITY, f32::min);
                v.opacity =
                    (margin / (stamp.radius * 0.3)).clamp(0.0, 1.0) * depth.clamp(0.0, 1.0) * 0.92;
            }
            if !body {
                v.position = (Vec3::from(v.position) + stamp.normal * DECAL_LIFT).to_array();
            }
            v.flags = (v.flags & !crate::render_mesh::EMITTER)
                | crate::render_mesh::ALPHA
                | crate::render_mesh::STAIN;
            v
        };
        for i in 0..polygon.len() {
            stamp_triangle(
                [center, polygon[i], polygon[(i + 1) % polygon.len()]],
                0,
                if body {
                    2
                } else if stamp.shape.is_some() {
                    1
                } else {
                    0
                },
                &finish,
                out,
            );
        }
    }
}

// Sample the opacity field inside clipped triangles; interpolating only their
// boundary values creates pale wedges where a decal crosses terrain edges.
fn stamp_triangle(
    triangle: [Vertex; 3],
    depth: u8,
    max_depth: u8,
    finish: &impl Fn(Vertex) -> Vertex,
    out: &mut Vec<Vertex>,
) {
    let vertices = triangle.map(finish);
    if depth >= max_depth {
        out.extend(vertices);
        return;
    }
    let middle =
        std::array::from_fn::<_, 3, _>(|i| interpolate(triangle[i], triangle[(i + 1) % 3], 0.5));
    let center = interpolate(
        interpolate(triangle[0], triangle[1], 0.5),
        triangle[2],
        1.0 / 3.0,
    );
    let error =
        (finish(center).opacity - vertices.iter().map(|v| v.opacity).sum::<f32>() / 3.0).abs();
    let split = error > 0.04
        || middle.iter().enumerate().any(|(i, &v)| {
            (finish(v).opacity - (vertices[i].opacity + vertices[(i + 1) % 3].opacity) * 0.5).abs()
                > 0.04
        });
    if split {
        let [a, b, c] = triangle;
        let [ab, bc, ca] = middle;
        for triangle in [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]] {
            stamp_triangle(triangle, depth + 1, max_depth, finish, out);
        }
    } else {
        out.extend(vertices);
    }
}

fn interpolate(a: Vertex, b: Vertex, t: f32) -> Vertex {
    let mut out = a;
    out.position = std::array::from_fn(|i| a.position[i] + (b.position[i] - a.position[i]) * t);
    out.color = std::array::from_fn(|i| a.color[i] + (b.color[i] - a.color[i]) * t);
    out.uv = std::array::from_fn(|i| a.uv[i] + (b.uv[i] - a.uv[i]) * t);
    out.normal = std::array::from_fn(|i| a.normal[i] + (b.normal[i] - a.normal[i]) * t);
    out.opacity = a.opacity + (b.opacity - a.opacity) * t;
    out
}

pub(crate) fn clip(polygon: &mut Vec<Vertex>, normal: Vec3, limit: f32) {
    let Some(&last) = polygon.last() else {
        return;
    };
    let distance = |v: Vertex| Vec3::from(v.position).dot(normal) - limit;
    let mut previous = last;
    let mut d0 = distance(previous);
    let inside = d0 <= 0.0;
    if polygon[..polygon.len() - 1]
        .iter()
        .all(|&v| (distance(v) <= 0.0) == inside)
    {
        if !inside {
            polygon.clear();
        }
        return;
    }
    let mut clipped = Vec::with_capacity(polygon.len() + 1);
    for &next in polygon.iter() {
        let d1 = distance(next);
        if (d0 <= 0.0) != (d1 <= 0.0) {
            clipped.push(interpolate(previous, next, d0 / (d0 - d1)));
        }
        if d1 <= 0.0 {
            clipped.push(next);
        }
        previous = next;
        d0 = d1;
    }
    *polygon = clipped;
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;

    #[test]
    fn body_stain_wraps_perpendicular_faces_without_lifting_off_the_surface() {
        let triangle = [Vec3::ZERO, Vec3::Y * 20., Vec3::Z * 20.].map(|p| Vertex {
            position: p.to_array(),
            ..Vertex::zeroed()
        });
        let stamp = Stamp {
            center: Vec3::ZERO,
            normal: Vec3::Y,
            radius: 50.,
            depth: 50.,
            seed: 1,
            shape: None,
        };
        let projection = stamp.prepare();
        let mut vertices = Vec::new();
        projection.project(&triangle, &mut vertices);
        assert!(vertices.is_empty());
        projection.project_body(&triangle, &mut vertices);
        assert!(vertices.iter().any(|v| v.opacity > 0.));
        assert!(
            vertices
                .iter()
                .all(|v| v.position[0] == 0. && v.position[1] + v.position[2] <= 20.)
        );
        let mut polygon = triangle.to_vec();
        polygon[1].opacity = 1.;
        clip(&mut polygon, Vec3::Y, 10.);
        assert!(
            polygon
                .iter()
                .filter(|v| v.position[1] == 10.)
                .all(|v| v.opacity == 0.5)
        );
    }

    fn plane(y: f32) -> Vec<Vertex> {
        let points = [
            [-10., y, -10.],
            [10., y, -10.],
            [-10., y, 10.],
            [10., y, 10.],
        ];
        [0, 1, 2, 1, 3, 2]
            .map(|i| Vertex {
                position: points[i],
                uv: [points[i][0], points[i][2]],
                ..Vertex::zeroed()
            })
            .to_vec()
    }

    #[test]
    fn grid_and_mesh_share_rays_and_decal_receivers() {
        use crate::render_mesh::{SNOW, WATER};
        let mut water = plane(-5.);
        for v in &mut water {
            v.flags = WATER;
        }
        let mut grid = Vec::new();
        let mut triangles = water.clone();
        for x in -12..=12 {
            for t in plane(0.).as_chunks::<3>().0 {
                let face = GridFace {
                    positions: t.map(|v| Vec3::from(v.position) + Vec3::X * (x as f32 * 20.)),
                    flags: SNOW,
                };
                triangles.extend(face.vertices());
                grid.push(face);
            }
        }
        let mesh = Surfaces::new(&triangles);
        let mixed = Surfaces::with_grid(&water, grid);
        assert_eq!(mixed.top(), mesh.top());
        assert!(mixed.contains(SNOW) && mixed.contains(WATER));
        for x in [-245., -115., 0., 75., 245.] {
            let point = Vec3::new(x, 0., 2.);
            let cast = |s: &Surfaces, mask| {
                let dy = Vec3::Y * 20.;
                let hit = s.cast_excluding(point - dy, point + dy, mask).unwrap();
                (hit.position, hit.normal, hit.flags)
            };
            for mask in [0, WATER] {
                assert_eq!(cast(&mixed, mask), cast(&mesh, mask));
            }
            let stamp = Stamp {
                center: point,
                normal: Vec3::NEG_Y,
                radius: 1.,
                depth: 1.,
                seed: 7,
                shape: None,
            };
            let a = mesh.project_decal(&stamp);
            let b = mixed.project_decal(&stamp);
            assert!(!a.sources.is_empty());
            assert!(a.sources[0].source == b.sources[0].source);
            assert_eq!(
                bytemuck::cast_slice::<_, u8>(&a.vertices),
                bytemuck::cast_slice::<_, u8>(&b.vertices)
            );
        }
    }

    #[test]
    fn overlapping_decals_share_receiver_geometry() {
        let triangle = [
            [-100.0, 0.0, -100.0],
            [100.0, 0.0, -100.0],
            [0.0, 0.0, 100.0],
        ]
        .map(|position| Vertex {
            position,
            ..bytemuck::Zeroable::zeroed()
        });
        let surfaces = Surfaces::new(&triangle);
        let stamp = Stamp {
            center: Vec3::ZERO,
            normal: Vec3::NEG_Y,
            radius: 10.0,
            depth: 1.0,
            seed: 1,
            shape: None,
        };
        let a = surfaces.project_decal(&stamp);
        let b = surfaces.project_decal(&stamp);
        assert!(!a.sources.is_empty());
        assert!(Arc::ptr_eq(&a.sources[0].source, &b.sources[0].source));
        assert_eq!(
            bytemuck::cast_slice::<_, u8>(&a.vertices),
            bytemuck::cast_slice::<_, u8>(&b.vertices)
        );
    }

    #[test]
    fn decal_sources_survive_rebuilding_but_distinguish_receiver_changes() {
        let vertices = plane(0.0);
        let stamp = Stamp {
            center: Vec3::ZERO,
            normal: Vec3::NEG_Y,
            radius: 5.0,
            depth: 1.0,
            seed: 7,
            shape: None,
        };
        let sources = |vertices: &[Vertex], stamp: &Stamp| {
            let projected = Surfaces::new(vertices).project_decal(stamp);
            assert_eq!(
                bytemuck::cast_slice::<_, u8>(&projected.vertices),
                bytemuck::cast_slice::<_, u8>(&Surfaces::new(vertices).project(stamp)),
            );
            projected
                .sources
                .into_iter()
                .map(|range| range.source)
                .collect::<Vec<_>>()
        };
        let original = sources(&vertices, &stamp);
        assert_eq!(original.len(), 2);
        let restored: Vec<Arc<Source>> =
            postcard::from_bytes(&postcard::to_allocvec(&original).unwrap()).unwrap();
        assert!(restored == sources(&vertices, &Stamp { seed: 31, ..stamp }));
        for change in 0..4 {
            let mut changed = vertices.clone();
            for vertex in &mut changed {
                match change {
                    0 => vertex.position[1] = 0.25,
                    1 => vertex.uv[0] += 1.0,
                    2 => vertex.color = [0.8; 3],
                    _ => vertex.normal = [0.0, -1.0, 0.0],
                }
            }
            assert!(
                sources(&changed, &stamp)
                    .iter()
                    .all(|source| !original.contains(source))
            );
        }
        for change in 0..3 {
            let mut changed = vertices.clone();
            let mut stamp = Stamp { ..stamp };
            match change {
                0 => stamp.shape = Some((Vec3::Z, 0.5)),
                1 => changed
                    .iter_mut()
                    .for_each(|v| v.position[1] = v.position[0] * 0.1),
                _ => changed
                    .iter_mut()
                    .for_each(|v| v.flags |= crate::render_mesh::FOLIAGE),
            }
            assert!(sources(&changed, &stamp).is_empty());
        }
    }

    #[test]
    fn projected_stain_preserves_uvs_and_does_not_reach_parallel_surfaces() {
        let mut vertices = plane(0.);
        vertices.extend(plane(2.));
        let surface = Surfaces::new(&vertices);
        let hit = surface.cast(Vec3::NEG_Y * 20., Vec3::Y * 20.).unwrap();
        assert!(hit.position.length() < 0.001);
        assert_eq!(hit.normal, Vec3::NEG_Y);
        let stamp = Stamp {
            center: hit.position,
            normal: hit.normal,
            radius: 5.,
            depth: 0.2,
            seed: 1,
            shape: None,
        };
        let projected = surface.project(&stamp);
        assert!(!projected.is_empty());
        for v in projected {
            assert!((v.position[1] + 0.5).abs() < 0.001);
            assert!((v.uv[0] - v.position[0]).abs() < 0.001);
            assert!((v.uv[1] - v.position[2]).abs() < 0.001);
            assert!((0.0..=1.0).contains(&v.opacity));
        }
    }

    #[test]
    fn spatial_index_matches_exhaustive_segment_intersections() {
        assert!(!Surfaces::default().blocked(Vec3::ZERO, Vec3::Y));
        let mut vertices = Vec::new();
        for i in 0..40 {
            vertices.extend(plane(i as f32 * 3.).into_iter().map(|mut v| {
                if i % 2 == 0 {
                    v.flags |= crate::render_mesh::WATER;
                }
                v
            }));
        }
        let surface = Surfaces::new(&vertices);
        let check = |start, end, excluded| {
            let exhaustive = vertices
                .chunks_exact(3)
                .filter(|t| t[0].flags & excluded == 0)
                .filter_map(|t| intersect(&[t[0], t[1], t[2]], start, end))
                .min_by(|a, b| a.fraction.total_cmp(&b.fraction));
            if excluded == 0 {
                assert_eq!(
                    surface.blocked(start, end),
                    exhaustive.is_some(),
                    "{start:?} -> {end:?}"
                );
            }
            assert_eq!(
                surface
                    .cast_excluding(start, end, excluded)
                    .map(|h| h.fraction),
                exhaustive.map(|h| h.fraction),
                "{start:?} -> {end:?}, excluded {excluded}"
            );
        };
        for x in [-10.0, -0.0, 0.0, 10.0] {
            for z in [-10.0, 0.0, 10.0] {
                let start = Vec3::new(x, 0.0, z);
                for end in [start, start + Vec3::Y * 130.0, start - Vec3::Y * 5.0] {
                    check(start, end, 0);
                    check(end, start, crate::render_mesh::WATER);
                }
            }
        }
        let mut seed = 1_u32;
        let mut random = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / 16777216.0
        };
        for i in 0..2048 {
            let start = Vec3::new(
                random() * 60.0 - 30.0,
                random() * 140.0 - 10.0,
                random() * 60.0 - 30.0,
            );
            let end = Vec3::new(
                random() * 60.0 - 30.0,
                random() * 140.0 - 10.0,
                random() * 60.0 - 30.0,
            );
            check(
                start,
                end,
                if i % 2 == 0 {
                    crate::render_mesh::WATER
                } else {
                    0
                },
            );
        }
    }
}
