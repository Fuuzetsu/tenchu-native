//! WidthLine, EasyBSpline and the projected ribbon strip.
use super::{Blend, Draw, Texture, quad};
use crate::{math::normalized, particles::Particle};
use glam::Vec3;

pub(super) fn sample([a, b, c, d]: [Vec3; 4], t: f32) -> Vec3 {
    let s = t * t;
    let cube = t * s;
    let sixth = 1. / 6.;
    let left = cube * -sixth + s * 0.5 + t * (-0.5) + sixth;
    let mid = cube * 0.5 - s + 2. / 3.;
    let right = cube * -0.5 + s * 0.5 + t * 0.5 + sixth;
    a * left + b * mid + c * right + d * (cube * sixth)
}

fn smooth(p: &[[Vec3; 2]], subdivisions: usize) -> Vec<[Vec3; 2]> {
    let mut out = Vec::with_capacity((p.len() - 1) * subdivisions);
    let step = 1. / subdivisions as f32;
    for i in 0..p.len() - 1 {
        let mut t = 0.;
        let index = [i.saturating_sub(1), i, i + 1, (i + 2).min(p.len() - 1)];
        for _ in 0..subdivisions {
            out.push(std::array::from_fn(|side| {
                sample(index.map(|j| p[j][side]), t)
            }));
            t += step;
        }
    }
    out
}

pub(super) fn width(
    mut points: impl ExactSizeIterator<Item = Vec3>,
    normal: Vec3,
    width: f32,
) -> Vec<[Vec3; 2]> {
    let mut previous = Vec3::ZERO;
    let mut positions = Vec::with_capacity(points.len());
    let Some(mut start) = points.next() else {
        return positions;
    };
    for (i, end) in points.enumerate() {
        let tangent = normalized(end - start);
        let side = normalized(tangent.cross(normal));
        let offset = if i == 0 {
            side
        } else {
            normalized(previous + side)
        } * width;
        positions.push([start + offset, start - offset]);
        start = end;
        previous = side;
    }
    let offset = previous * width;
    positions.push([start + offset, start - offset]);
    positions
}

impl Draw<'_> {
    pub(super) fn spline(
        &mut self,
        texture: Texture,
        blend: Blend,
        particles: &[Particle],
        kind: u16,
        extent: [f32; 2],
    ) {
        if particles.len() < 3 {
            return;
        }
        let subdivisions = match kind {
            242 | 228 | 12 => 1,
            13 | 14 | 345 | 346 | 250 | 252 | 232 => 3,
            _ => 2,
        };
        let positions = width(
            particles.iter().map(|p| p.position),
            self.normal(),
            particles[0].size.x,
        );
        let samples = smooth(&positions, subdivisions);
        let src = &particles[0];
        let [u, mut v] = src.uv.map(f32::from);
        let step = extent[1] / samples.len() as f32;
        // EasyBSpline fills (N-1)*subdivisions points. The display
        // routine omits the last segment of its nominal sample count.
        for pair in samples.windows(2) {
            if let Some(points) = self.corners([pair[0][0], pair[0][1], pair[1][0], pair[1][1]]) {
                (self.emit)(
                    texture,
                    blend,
                    quad(points, [u, v], [extent[0], step], src.color),
                );
            }
            v += step;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retail_spline_repeats_control_points_without_an_extra_endpoint() {
        let points = [[Vec3::ZERO; 2], [Vec3::X * 6.; 2], [Vec3::X * 12.; 2]];
        let samples = smooth(&points, 2);
        assert_eq!(samples.len(), 4);
        assert_eq!(samples[0][0].x, 1.);
        assert_eq!(samples[2][0].x, 6.);
        assert!((samples[3][1].x - 8.875).abs() < 0.00001);
    }
}
