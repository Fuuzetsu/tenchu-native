//! Height-map collision keeps separate extrema for positive and negative
//! pushes. Corrections on opposite sides of the actor are averaged.
use super::{
    Terrain, Vec3,
    contact::{SLOPE, plane},
    grid::limits,
    normalize,
};
use crate::host::Memory;
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

type Vector = [f32; 4];
pub(crate) const OPPOSING: u32 = 0x10000;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub(crate) struct Push {
    x: [f32; 2],
    z: [f32; 2],
}

impl Push {
    pub(crate) fn add(&mut self, x: f32, z: f32) {
        for (axis, value) in [(&mut self.x, x), (&mut self.z, z)] {
            if axis[0] > value {
                axis[0] = value;
            } else if value > axis[1] {
                axis[1] = value;
            }
        }
    }
    pub(crate) fn merge(&mut self, other: Self) {
        self.add(other.x[0], other.z[0]);
        self.add(other.x[1], other.z[1]);
    }
    pub(crate) fn sum(&self) -> [f32; 2] {
        [self.x[0] + self.x[1], self.z[0] + self.z[1]]
    }
    pub(crate) fn shift(&self) -> [f32; 2] {
        [self.x, self.z].map(|[low, high]| {
            if low != 0. && high != 0. {
                (low + high) * 0.5
            } else {
                low + high
            }
        })
    }
    pub(crate) fn opposing(&self) -> bool {
        self.mask() & OPPOSING != 0
    }
    pub(crate) fn opposing_z(&self) -> bool {
        self.z[0] < 0. && self.z[1] > 0.
    }
    pub(crate) fn pinched(&self, radius: f32) -> bool {
        [self.x, self.z]
            .iter()
            .any(|&[low, high]| low != 0. && high != 0. && (-low + high) * 0.5 > radius)
    }
    fn mask(&self) -> u32 {
        let mut result = 0;
        for (axis, [lo, hi]) in [self.x, self.z].into_iter().enumerate() {
            if lo < 0. || hi > 0. {
                result |= 1 << axis;
            }
            if lo < 0. && hi > 0. {
                result |= OPPOSING;
            }
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Work {
    corners: [Vector; 4],
    sample: Vector,
    normal: Vector,
    projected: Vector,
    bounds: Push,
}

fn slope(spacing: f32) -> f32 {
    -spacing * -SLOPE
}

fn steep(corners: [Vec3; 4], y: f32, rise: f32) -> bool {
    let (min, max) = limits(corners);
    y >= min && -rise.max(60.) > min - max
}

impl Work {
    fn project(
        &mut self,
        corners: [Vec3; 4],
        position: Vector,
        radius: f32,
        rise: f32,
        accum: &mut Vector,
    ) {
        let [i, j, k] = plane(corners, rise);
        let a = corners[i] - corners[j];
        let b = corners[k] - corners[j];
        // Corner two doubles as the temporary vector in the packet buffer.
        self.corners[2] = b.extend(self.corners[k][3] - self.corners[j][3]).to_array();
        let n = a.cross(b);
        let normal = normalize(if n.y > 0. { -n } else { n });
        self.normal = normal.extend(0.).to_array();
        let center = Vec3::from_slice(&position);
        let delta = corners[0] - center;
        self.projected = delta.extend(self.corners[0][3] - position[3]).to_array();
        let distance = normal.dot(delta);
        if distance > 10. {
            return;
        }
        let span = normal * distance;
        self.corners[2] = span.extend(0.).to_array();
        let p = center + span;
        self.projected = p.extend(position[3] + 0.).to_array();
        if p.x >= corners[0].x - 20.
            && corners[1].x + 20. >= p.x
            && p.z >= corners[3].z - 20.
            && corners[0].z + 20. >= p.z
        {
            let d2 = span.x * span.x + span.z * span.z;
            if radius * radius > d2 {
                let push = radius - d2.sqrt();
                self.bounds.add(normal.x * push, normal.z * push);
                for (value, amount) in accum.iter_mut().zip(self.normal) {
                    *value += amount;
                }
            }
        }
    }

    fn scan(
        &mut self,
        terrain: &Terrain,
        position: Vector,
        radius: f32,
        spacing: f32,
        accum: &mut Vector,
    ) -> u32 {
        self.bounds = Push::default();
        self.sample = position;
        self.sample[2] -= radius;
        let rise = slope(spacing);
        let count = (radius * 2. / spacing) as i32;
        for _ in 0..count.wrapping_add(2) {
            self.sample[0] = position[0] - radius;
            for _ in 0..count.wrapping_add(2) {
                let Some(cell) = terrain.cell(Vec3::from_slice(&self.sample)) else {
                    return 0;
                };
                let corners = cell.corners();
                for (out, corner) in self.corners.iter_mut().zip(corners) {
                    out[..3].copy_from_slice(&corner.to_array());
                }
                if steep(corners, self.sample[1], rise) {
                    self.project(corners, position, radius, rise, accum);
                }
                self.sample[0] += spacing;
            }
            self.sample[2] += spacing;
        }
        self.bounds.mask()
    }
}

impl Terrain {
    pub(crate) fn push(
        &self,
        ram: &mut Memory<'_>,
        a: u32,
        address: u32,
        spacing: f32,
    ) -> Result<(u32, Push)> {
        let mut work = ram.read::<Work>(address)?;
        let mut normal = ram.read::<Vector>(a + 744)?;
        let result = work.scan(
            self,
            ram.read(a + 32)?,
            ram.read(a + 64)?,
            spacing,
            &mut normal,
        );
        ram.write(address, bytes_of(&work))?;
        ram.write(a + 744, bytes_of(&normal))?;
        if result != 0 {
            let [x, z] = work.bounds.shift();
            let mut step = ram.read::<Vector>(a + 632)?;
            step[0] += x;
            step[2] += z;
            ram.write(a + 632, bytes_of(&step))?;
        }
        Ok((result, work.bounds))
    }

    pub(crate) fn clip_pair(&self, start: Vector, delta: Vector, spacing: f32) -> (Vector, bool) {
        let v = Vec3::from_slice(&delta);
        let step = (normalize(v) * spacing).extend(delta[3]).to_array();
        let length = (v.x * v.x + v.z * v.z).sqrt();
        let count = (length / spacing) as i32;
        let rise = slope(spacing);
        let mut point = start;
        for _ in 0..=count {
            if let Some(cell) = self.cell(Vec3::from_slice(&point))
                && steep(cell.corners(), point[1], rise)
            {
                return (std::array::from_fn(|i| point[i] - step[i]), true);
            }
            for (p, inc) in point.iter_mut().zip(step) {
                *p += inc;
            }
        }
        (point, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_pinched_pair_averages_the_two_strongest_opposing_offsets() {
        let mut contacts = Push::default();
        contacts.add(-9., 3.);
        contacts.add(-3., 1.);
        let mut terrain = Push::default();
        terrain.add(5., 0.);
        contacts.merge(terrain);
        assert_eq!(contacts.shift(), [-2., 3.]);
        assert_eq!(contacts.mask(), OPPOSING | 3);
        assert!(!contacts.pinched(7.));
        assert!(contacts.pinched(6.99));
    }
}
