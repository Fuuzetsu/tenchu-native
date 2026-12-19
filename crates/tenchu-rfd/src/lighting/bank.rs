use super::Volume;
use bytemuck::{Pod, Zeroable, bytes_of, bytes_of_mut};
use glam::Vec3;
use tenchu_assets::darkness::lighting::{Light as Preset, Stage};

pub(super) const FIRST_AREA: usize = 4;
pub(super) const AREA_END: usize = 26;
pub(super) const DYNAMIC: usize = 48;
type Vector = [f32; 4];

#[derive(Clone, Copy, Pod, Zeroable, Default)]
#[repr(C)]
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Light {
    pub position: Vector,
    pub color: Vector,
    pub radius: f32,
    pub enabled: i32,
    pub kind: u32,
    pub flags: u32,
}

impl Light {
    pub fn new(
        position: [f32; 3],
        color: [f32; 3],
        radius: f32,
        enabled: bool,
        flags: u32,
    ) -> Self {
        Self {
            position: Vec3::from(position).extend(1.).to_array(),
            color: Vec3::from(color).extend(0.).to_array(),
            radius,
            enabled: i32::from(enabled),
            kind: flags & 255,
            flags: flags & !255,
        }
    }
}

impl From<Preset> for Light {
    fn from(p: Preset) -> Self {
        Self::new(
            p.position,
            p.color,
            p.radius,
            p.enabled != 0,
            p.flags.into(),
        )
    }
}

// The seventeenth dynamic light overlaps the update flag and the first
// two volumes on Xbox. Use the same bytes without indexing past lights.
#[repr(C)]
#[derive(Clone, Copy, Default, Pod, Zeroable, serde::Serialize, serde::Deserialize)]
pub(super) struct Volumes {
    pub update: i32,
    padding: u32,
    pub entries: [Volume; 32],
}

impl Volumes {
    fn overflow(&self) -> Light {
        bytemuck::pod_read_unaligned(&bytes_of(self)[..size_of::<Light>()])
    }
    fn set_overflow(&mut self, light: Light) {
        bytes_of_mut(self)[..size_of::<Light>()].copy_from_slice(bytes_of(&light));
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Bank {
    #[serde(with = "serde_big_array::BigArray")]
    pub(super) lights: [Light; 64],
    #[serde(with = "serde_big_array::BigArray")]
    pub(crate) ambient: [Vector; 64],
    pub(super) volumes: Volumes,
    pub(super) dynamic: usize,
}

impl Default for Bank {
    fn default() -> Self {
        Self {
            lights: [Light::default(); 64],
            ambient: [[0.; 4]; 64],
            volumes: Volumes::default(),
            dynamic: 0,
        }
    }
}

impl Bank {
    pub(crate) fn cave_switch(&mut self) {
        self.volumes.entries[0].mask |= 0x80000000;
    }
    pub(crate) fn inside(&self, position: [f32; 3]) -> bool {
        super::inside(position, &self.volumes.entries)
    }

    pub(super) fn reset(&mut self) {
        let origin = [0., 0., 0., 1.];
        for light in &mut self.lights {
            *light = Light {
                position: origin,
                color: origin,
                radius: 1.,
                flags: light.flags,
                ..Default::default()
            };
        }
        self.ambient.fill(origin);
        self.volumes.update = 0;
        for volume in &mut self.volumes.entries {
            *volume = Volume {
                position: origin,
                radius_squared: volume.radius_squared,
                ..Default::default()
            };
        }
    }

    pub(super) fn load(&mut self, stage: &Stage, id: usize) {
        self.ambient[0] = Vec3::from(stage.ambient).extend(1.).to_array();
        for (i, &light) in stage.lights.iter().enumerate() {
            self.set(i, light.into());
        }
        if let Some(volumes) = &stage.volumes {
            for (v, p) in self.volumes.entries.iter_mut().zip(volumes) {
                *v = Volume {
                    position: Vec3::from(p.position).extend(1.).to_array(),
                    radius: p.radius,
                    min_y: p.min_y,
                    mask: p.mask,
                    radius_squared: (p.radius * p.radius) as i32,
                };
            }
        }
        if id == 16 {
            self.ambient[1] = [0.02, 0.02, 0.02, 1.];
        }
    }

    pub(crate) fn torch(&mut self, index: usize, alpha: u8) {
        if let Some(light) = self.lights.get(index) {
            let amount = f32::from(alpha) * (1. / 256.) + 0.64;
            self.color(index, light.color.map(|value| value * amount));
        }
    }

    pub(super) fn clear_dynamic(&mut self) {
        for light in &mut self.lights[DYNAMIC..] {
            light.enabled = 0;
        }
        self.dynamic = 0;
    }

    pub(crate) fn enemy_light(&mut self, eye: [f32; 3]) {
        self.set(30, Light::new(eye, [0.8, 0.8, 0.82], 800., true, 1));
    }

    pub(crate) fn flash(&mut self, position: [f32; 3], color: [f32; 3], radius: f32) {
        self.add(Light::new(position, color, radius, true, 0));
    }

    pub(super) fn add(&mut self, light: Light) -> bool {
        let index = DYNAMIC + self.dynamic;
        if index > self.lights.len() {
            return false;
        }
        self.dynamic += 1;
        if index == self.lights.len() {
            self.volumes.set_overflow(light);
        } else {
            self.lights[index] = light;
        }
        self.volumes.update = 2;
        true
    }

    pub(crate) fn set(&mut self, index: usize, light: Light) -> bool {
        let Some(slot) = self.lights.get_mut(index) else {
            return false;
        };
        *slot = light;
        self.volumes.update = 2;
        true
    }

    pub(super) fn color(&mut self, index: usize, mut value: Vector) -> bool {
        let Some(slot) = self.lights.get_mut(index) else {
            return false;
        };
        value[3] = 0.;
        slot.color = value;
        self.volumes.update = 2;
        true
    }

    pub(crate) fn ambient(&mut self, index: usize, value: Vector) -> bool {
        let Some(slot) = self.ambient.get_mut(index) else {
            return false;
        };
        *slot = value;
        self.volumes.update = 2;
        true
    }

    pub(crate) fn enable(&mut self, index: usize, enabled: bool) -> bool {
        let Some(slot) = self.lights.get_mut(index) else {
            return false;
        };
        slot.enabled = enabled.into();
        self.volumes.update = 2;
        true
    }

    pub(super) fn disable_from(&mut self, index: usize) {
        for i in index..AREA_END {
            self.enable(i, false);
        }
    }

    pub(super) fn get(&self, index: usize) -> Light {
        match index {
            0..64 => self.lights[index],
            64 => self.volumes.overflow(),
            _ => Light::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extra_dynamic_slot_aliases_the_update_and_volume_fields() {
        let mut bank = Bank::default();
        let light = Light::new([2., 3., 4.], [5., 6., 7.], 123., true, 0x108);
        for _ in 0..16 {
            assert!(bank.add(light));
        }
        assert_eq!(bank.volumes.entries[0].mask, 0);
        assert!(bank.add(light));
        assert!(!bank.add(light));
        assert_eq!(bank.get(64).position[0].to_bits(), 2);
        assert_eq!(bank.volumes.entries[0].mask, 123f32.to_bits());
        assert_eq!(bank.volumes.entries[0].radius_squared, 1);
        assert_eq!(bank.volumes.entries[1].position[0].to_bits(), 8);
        bank.clear_dynamic();
        assert_eq!(bank.volumes.entries[0].mask, 123f32.to_bits());
        assert_eq!(bank.dynamic, 0);
    }
}
