//! Point-light selection, model-space falloff and shadow direction.
use super::bank::{Bank, DYNAMIC, FIRST_AREA};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;

type Vector = [f32; 4];
type Matrix = [Vector; 4];

#[derive(Clone, Copy, Pod, Zeroable, Default)]
#[repr(C)]
pub(super) struct Model {
    pub ambient: Vector,
    pub colors: [Vector; 4],
    pub positions: [Vector; 4],
    pub light_scale: f32,
    pub specular: f32,
    pub radius_scale: f32,
    pub nearest: [i32; 4],
}

fn transform(p: Vec3, m: &Matrix) -> Vec3 {
    let [x, y, z, w]: Vector =
        std::array::from_fn(|i| p.x * m[0][i] + p.y * m[1][i] + p.z * m[2][i] + m[3][i]);
    Vec3::new(x / w, y / w, z / w)
}

impl Bank {
    pub(super) fn nearest(&self, position: Vec3) -> ([u16; 2], f32) {
        let mut ids = [0u16; 2];
        let mut closest = [1e10; 2];
        for index in (0..32).chain(DYNAMIC..DYNAMIC + self.dynamic) {
            let light = self.get(index);
            if light.enabled == 0 || light.kind != 0 {
                continue;
            }
            let mut squared = (position - Vec3::from_slice(&light.position)).length_squared();
            let limit = light.radius * 2.5;
            if squared < limit * limit {
                let mut id = index as u16;
                for i in 0..2 {
                    if squared < closest[i] {
                        std::mem::swap(&mut squared, &mut closest[i]);
                        std::mem::swap(&mut id, &mut ids[i]);
                    }
                }
            }
        }
        // A failed search still uses light zero. The strength is not clamped.
        let light = self.get(usize::from(ids[0]));
        let distance = (position - Vec3::from_slice(&light.position)).length();
        let range = light.radius * 1.5;
        let strength = if distance <= range {
            1.
        } else {
            1. - (distance - range) / range
        };
        (ids, strength)
    }

    pub(super) fn shadow(
        &self,
        area_count: usize,
        position: Vec3,
        scale: f32,
        mut inverse: Matrix,
    ) -> Vec3 {
        let mut direction = Vec3::ZERO;
        for i in (FIRST_AREA..FIRST_AREA + area_count).chain(DYNAMIC..DYNAMIC + self.dynamic) {
            let light = self.get(i);
            if light.radius <= 0. {
                continue;
            }
            let [x, y, z, _] = light.position;
            let mut delta = position - Vec3::new(x, -y, z);
            let mut distance = delta.length();
            let range = light.radius * scale;
            if distance != 0. {
                delta *= 1. / distance;
            }
            if distance > range {
                distance = range;
            }
            delta.y = 0.;
            direction += delta * (1. - distance / range);
        }
        direction.y -= 0.75;
        inverse[3][..3].fill(0.);
        transform(direction, &inverse)
    }
}

impl Model {
    pub fn transform(&mut self, bank: &Bank, mode: u32, inverse: &Matrix) {
        let mut sum = Vec3::ZERO;
        for i in 0..3 {
            let light = bank.get(self.nearest[i] as usize);
            let [x, y, z, _] = light.position;
            let point = transform(Vec3::new(x, -y, z), inverse);
            let mut radius = light.radius * self.radius_scale;
            let mut color = Vec3::from_slice(&light.color);
            if i == 2 && matches!(mode, 2 | 3 | 5) {
                radius = 1_000_000.;
                color *= 0.8;
            } else {
                color *= self.light_scale;
                let mut attenuation = point.length() / radius;
                if attenuation > 1. {
                    attenuation = 1.;
                }
                attenuation = 1. - attenuation;
                attenuation *= attenuation;
                sum += color * attenuation;
            }
            self.positions[i] = point.extend(radius).to_array();
            self.colors[i][..3].copy_from_slice(&color.to_array());
        }
        for (ambient, total) in self.ambient.iter_mut().zip(sum.to_array()) {
            let mut excess = total - *ambient;
            if excess < 0. {
                excess = 0.;
            }
            *ambient -= excess * 0.05;
            if *ambient < 0. {
                *ambient = 0.;
            }
        }
    }
}
