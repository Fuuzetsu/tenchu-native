//! Sweep a rope along the points in the submitted Xbox line strip.
//! Project the previous ring axis onto each tangent plane to avoid
//! flipping the braid when a segment crosses a coordinate axis.
use super::Draw;
use crate::{EffectLayer, effects::Point};
use glam::Vec3;
use std::f32::consts::TAU;

const SIDES: usize = 18;

/// Sweep a three-strand braid along a line strip in centimetres, Y up.
/// Pass positions and packed ARGB colors to the target vertex constructor.
/// Fall back to the original line if the mesh cannot use 16-bit indices.
pub fn braided_rope<V>(
    path: &[Vec3],
    mut vertex: impl FnMut(Vec3, u32) -> V,
) -> Option<(Vec<V>, Vec<u16>)> {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let mut previous = None;
    let mut distance = 0.;
    for (i, &start) in path.iter().enumerate() {
        let next = path.get(i + 1);
        let mut tangent = Vec3::ZERO;
        if i != 0 {
            tangent += (start - path[i - 1]).normalize_or_zero();
        }
        if let Some(&end) = next {
            tangent += (end - start).normalize_or_zero();
        }
        let direction = tangent
            .try_normalize()
            .or_else(|| (next.copied()? - start).try_normalize())?;
        let end = next.copied().unwrap_or(start);
        let length = start.distance(end);
        let steps = length.ceil().max(1.) as usize;
        if steps > (65536 - vertices.len()) / SIDES {
            return None;
        }
        for j in 0..steps {
            let t = j as f32 / steps as f32;
            let center = start.lerp(end, t);
            let axis = if j == 0 {
                direction
            } else {
                (end - start).normalize_or_zero()
            };
            let right = previous
                .and_then(|v: Vec3| (v - axis * axis.dot(v)).try_normalize())
                .unwrap_or_else(|| axis.any_orthonormal_vector());
            previous = Some(right);
            let up = axis.cross(right);
            let base = vertices.len() as u16;
            // Three rounded strands wind together. Share the vertices in
            // the grooves to keep the tube closed even at sharp bends.
            let twist = (distance + t * length) * TAU / 13.;
            for k in 0..SIDES {
                let angle = TAU * k as f32 / SIDES as f32 + twist;
                let normal = right * angle.cos() + up * angle.sin();
                let phase = TAU * (k % 6) as f32 / 6.;
                let ridge = 0.5 - 0.5 * phase.cos();
                let face = (normal - axis.cross(normal) * phase.sin() * 0.65).normalize();
                let light =
                    (0.76 + 0.24 * face.dot(Vec3::new(-0.48, 0.8, 0.36))) * (0.48 + 0.52 * ridge);
                let color = 0xff000000
                    | ((126. * light) as u32) << 16
                    | ((94. * light) as u32) << 8
                    | (56. * light) as u32;
                vertices.push(vertex(center + normal * (0.74 + 0.32 * ridge), color));
                if base != 0 {
                    let a = base + k as u16;
                    let b = base + ((k + 1) % SIDES) as u16;
                    let n = SIDES as u16;
                    indices.extend([a - n, b - n, a, a, b - n, b]);
                }
            }
        }
        distance += length;
    }
    (!indices.is_empty()).then_some((vertices, indices))
}

fn tube(path: &[Vec3]) -> Option<(Vec<Point>, Vec<u16>)> {
    braided_rope(path, |position, color| Point {
        position: position.to_array(),
        color,
        uv: [0.; 2],
    })
}

pub(super) fn detailed(draw: &Draw) -> Option<Box<Draw>> {
    if draw.layer != EffectLayer::Rope || draw.primitive != 4 || draw.strides[0] != 24 {
        return None;
    }
    let mut path = Vec::with_capacity(draw.indices.len());
    for &i in &draw.indices {
        let start = usize::from(i) * 24;
        let vertex: Point = bytemuck::pod_read_unaligned(draw.streams[0].get(start..start + 24)?);
        let p = Vec3::from(vertex.position);
        if !p.is_finite() {
            return None;
        }
        if path.last() != Some(&p) {
            path.push(p);
        }
    }
    let (vertices, indices) = tube(&path)?;
    let mut device = draw.device;
    device.textures[0] = 0;
    device.stage[0][12] = 3;
    device.stage[0][16] = 3;
    device.render[59] = 0;
    device.render[60] = 0;
    device.render[64] = 1;
    device.render[147] = 0;
    Some(Box::new(Draw {
        device,
        primitive: 5,
        indices,
        streams: [
            bytemuck::cast_slice(&vertices).to_vec(),
            Vec::new(),
            Vec::new(),
        ],
        strides: [24, 0, 0],
        queue_slot: None,
        letterbox: false,
        background: false,
        culled: false,
        layer: draw.layer,
        skin: None,
        resting_eyes: Vec::new(),
    }))
}

#[test]
fn bent_rope_preserves_the_corner_and_both_endpoints() {
    let path = [Vec3::ZERO, 6. * Vec3::Y, 6. * Vec3::Y + 3. * Vec3::X];
    let (vertices, indices) = tube(&path).unwrap();
    for (ring, center) in [0, 6, 9].into_iter().zip(path) {
        let mut sum = Vec3::ZERO;
        for v in &vertices[ring * SIDES..(ring + 1) * SIDES] {
            let p = Vec3::from(v.position);
            assert!((0.73..1.07).contains(&p.distance(center)));
            sum += p;
        }
        assert!((sum / SIDES as f32).distance(center) < 0.0001);
    }
    assert!(indices.iter().all(|&i| usize::from(i) < vertices.len()));
    assert!(tube(&[Vec3::ZERO]).is_none());
    assert!(tube(&[Vec3::ZERO, Vec3::X * 100000.]).is_none());
}
