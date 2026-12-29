use super::{difference, vector};
use crate::{Result, darkness::float, slice, u16_le, u32_le};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub ambient: [f32; 3],
    pub light: Light,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Light {
    pub position: [f32; 3],
    pub color: [f32; 3],
    pub radius: f32,
    pub enabled: bool,
    pub mode: u8,
    pub flags: u16,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModelLighting {
    pub ambient: [f32; 3],
    pub directions: [[f32; 3]; 3],
    pub colors: [[f32; 3]; 3],
    pub strength: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Darkness {
    pub position: [f32; 3],
    pub radius: f32,
    pub min_y: f32,
    pub mask: u32,
}

fn squared([x, y, z]: [f32; 3]) -> f32 {
    x * x + y * y + z * z
}

impl Darkness {
    pub fn check(volumes: &[Self], position: [f32; 3]) -> bool {
        let mut matched = false;
        for volume in volumes.iter().take(32) {
            if volume.mask & 0x8000_0000 == 0 {
                continue;
            }
            let offset = difference(position, volume.position);
            if offset[1] > volume.min_y && offset[1] < 0. {
                let [x, _, z] = offset.map(|v| v as i32);
                // The source keeps this flag even when the previous volume
                // failed its radius test.
                matched |= volume.mask & 1 != 0 && x <= 0 && z <= 0
                    || volume.mask & 2 != 0 && x <= 0 && z >= 0
                    || volume.mask & 4 != 0 && x >= 0 && z >= 0
                    || volume.mask & 8 != 0 && x >= 0 && z <= 0;
                let limit = (volume.radius * volume.radius) as i32;
                if matched && squared(offset) < limit as f32 {
                    return true;
                }
            }
        }
        false
    }
}

impl Light {
    // SetStgLightData leaves slots 0 and 2 enabled with a zero color.
    const FALLBACK: Self = Self {
        position: [0., 0., -1000.],
        color: [0.; 3],
        radius: 100.,
        enabled: true,
        mode: 0,
        flags: 1,
    };

    fn read(data: &[u8]) -> Result<Self> {
        let flags = u16_le(data, 30)?;
        Ok(Self {
            position: vector(data, 0)?,
            color: vector(data, 16)?,
            radius: float(data, 12)?,
            enabled: data[28] != 0,
            mode: data[29],
            flags,
        })
    }

    pub fn is_point(self) -> bool {
        self.enabled && self.flags & 0xff == 0
    }

    fn strength(self, position: [f32; 3]) -> f32 {
        let distance = squared(difference(position, self.position)).sqrt();
        let range = self.radius * 1.5;
        if distance <= range {
            1.
        } else {
            1. - (distance - range) / range
        }
    }

    /// lightNearLightGet uses a different radius from the pair assigned to a model.
    pub fn nearest(lights: &[Self], position: [f32; 3]) -> Option<(usize, f32)> {
        let mut best = 100_000_000.;
        let mut result = None;
        for (i, &light) in lights.iter().enumerate() {
            if light.is_point() {
                let distance = squared(difference(position, light.position));
                if distance < best && distance.sqrt() <= 3. * light.radius {
                    best = distance;
                    result = Some((i, light.strength(position)));
                }
            }
        }
        result
    }
}

impl Material {
    fn read(data: &[u8]) -> Result<Self> {
        let mut light = Light::read(&data[16..])?;
        // SetStgLightDataMaterial only copies the seven floating values.
        light.enabled = true;
        light.mode = 0;
        light.flags = 1;
        Ok(Self {
            ambient: vector(data, 0)?,
            light,
        })
    }

    /// Gameplay picks a pair of lights at the character's stage position.
    /// The draw packet normalizes their directions at the model origin.
    pub fn model_lighting(
        self,
        stage_position: [f32; 3],
        model_position: [f32; 3],
        lights: &[Light],
    ) -> ModelLighting {
        let mut pair = [(10_000_000_000., Light::FALLBACK); 2];
        for &light in lights {
            if !light.is_point() {
                continue;
            }
            let distance = squared(difference(stage_position, light.position));
            let range = 2.5 * light.radius;
            if distance < range * range {
                let mut candidate = (distance, light);
                for entry in &mut pair {
                    if candidate.0 < entry.0 {
                        std::mem::swap(entry, &mut candidate);
                    }
                }
            }
        }
        let mut result = ModelLighting::from_lights(
            self.ambient,
            model_position,
            [pair[0].1, pair[1].1, self.light],
        );
        result.strength = pair[0].1.strength(stage_position);
        result
    }
}

impl ModelLighting {
    /// _getModelLightMatrix3 attenuates the first two lights only.
    pub fn from_lights(ambient: [f32; 3], model_position: [f32; 3], lights: [Light; 3]) -> Self {
        let mut result = Self {
            ambient,
            colors: [[0.; 3]; 3],
            directions: [[0.; 3]; 3],
            strength: 1.,
        };
        for (i, light) in lights.into_iter().enumerate() {
            if !light.enabled {
                continue;
            }
            let delta = difference(light.position, model_position);
            let length = squared(delta).sqrt();
            let inverse = if length == 0. { 0. } else { 1. / length };
            result.directions[i] = delta.map(|v| v * inverse);
            let factor = if i == 2 || length == 0. {
                1.
            } else {
                (inverse * light.radius).clamp(0., 1.)
            };
            result.colors[i] = light.color.map(|v| v * (factor * factor));
        }
        result
    }
}

pub(super) struct Lighting {
    pub(super) materials: [Material; 2],
    groups: Vec<(u32, Vec<Light>)>,
}

impl Lighting {
    pub(super) fn read(data: &[u8]) -> Result<Self> {
        let materials = [
            Material::read(slice(data, 32, 48)?)?,
            Material::read(slice(data, 80, 48)?)?,
        ];
        let offset = u32_le(data, 4)?;
        let mut groups = Vec::new();
        if offset != u32::MAX {
            let count = u32_le(data, 20)? as usize;
            if count > 16 {
                return Err("Invalid Kurenai light groups".into());
            }
            let directory = data
                .get(offset as usize..)
                .ok_or("Invalid Kurenai light directory")?;
            for row in slice(directory, 112, count * 8)?.chunks_exact(8) {
                let block = u16_le(row, 2)?;
                let start = u32_le(row, 4)? as usize;
                let n = usize::from(u16_le(row, 0)?);
                let lights = slice(data, start, n * 32)?
                    .chunks_exact(32)
                    .map(Light::read)
                    .collect::<Result<_>>()?;
                groups.push((1u32.wrapping_shl(u32::from(block)), lights));
            }
        }
        Ok(Self { materials, groups })
    }

    pub(super) fn search(&self, viewer: [f32; 3], areas: u32, moving: &[Light]) -> Vec<Light> {
        let mut distances = [0.; 102];
        let mut result = Vec::new();
        for &light in self
            .groups
            .iter()
            .filter(|(mask, _)| mask & areas != 0)
            .flat_map(|(_, group)| group)
            .chain(moving)
        {
            let [x, _, z] = difference(light.position, viewer);
            let mut distance = x * x + z * z;
            if result.len() < distances.len() {
                distances[result.len()] = distance;
                result.push(light);
            } else {
                let mut replace = None;
                for (i, &current) in distances.iter().enumerate() {
                    if distance < current {
                        distance = current;
                        replace = Some(i);
                    }
                }
                // The displaced distance stays in the table.
                if let Some(i) = replace {
                    result[i] = light;
                }
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn darkness_keeps_an_earlier_quadrant_match_and_truncates_signs() {
        let mut first = Darkness {
            position: [100., 0., 100.],
            radius: 10.,
            min_y: -5.,
            mask: 0x8000_0001,
        };
        let second = Darkness {
            position: [0.; 3],
            ..first
        };
        let p = [1., -1., 1.];
        assert!(!Darkness::check(&[second], p));
        assert!(Darkness::check(&[first, second], p));
        assert!(Darkness::check(&[second], [0.9, -1., 0.9]));
        first.mask = 0;
        assert!(!Darkness::check(&[first, second], p));
        assert!(!Darkness::check(&[second], [-1., -5., -1.]));
    }

    #[test]
    fn search_retains_displaced_distance() {
        let make_light = |x| Light {
            position: [x, 0., 0.],
            flags: 0,
            ..Light::FALLBACK
        };
        let fill: Vec<_> = (1..=102).map(|i| make_light(i as f32)).collect();
        let lighting = Lighting {
            materials: [Material {
                ambient: [0.; 3],
                light: Light::FALLBACK,
            }; 2],
            groups: vec![(1, fill)],
        };
        let lights = lighting.search([0.; 3], 1, &[make_light(1.), make_light(101.5)]);
        assert_eq!(lights[101], make_light(101.5));
    }

    #[test]
    fn model_uses_strict_radius_and_nearest_query_includes_outer_edge() {
        let source = Light {
            position: [0.; 3],
            color: [2., 1., 1.],
            radius: 10.,
            flags: 0,
            ..Light::FALLBACK
        };
        let material = Material {
            ambient: [0.; 3],
            light: source,
        };
        let at = |x| material.model_lighting([x, 0., 0.], [x, 0., 0.], &[source]);
        assert_eq!(at(20.).colors[0], [0.5, 0.25, 0.25]);
        assert_eq!(at(20.).directions[0], [-1., 0., 0.]);
        assert_eq!(at(25.).colors[0], [0.; 3]);
        assert_eq!(at(25.).colors[2], source.color);
        assert_eq!(Light::nearest(&[source], [30., 0., 0.]), Some((0, 0.)));
    }
}
