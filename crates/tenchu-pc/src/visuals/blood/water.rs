use super::*;

const CLOUD_LIMIT: usize = 128;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct Cloud {
    position: Vec3,
    normal: Vec3,
    velocity: Vec3,
    radius: f32,
    pub(super) started: u64,
    seed: u32,
}

impl Blood {
    pub(crate) fn water_contact(
        &mut self,
        surfaces: &Surfaces,
        position: Vec3,
        radius: f32,
        started: u64,
    ) -> bool {
        if !self.settings.water() {
            return false;
        }
        let Some(hit) = surfaces.water_at(position) else {
            return false;
        };
        self.water_hit(surfaces, hit, radius, started);
        true
    }

    pub(super) fn water_hit(
        &mut self,
        surfaces: &Surfaces,
        hit: surfaces::Hit,
        radius: f32,
        started: u64,
    ) {
        if !self.settings.water()
            || self.tick.unwrap_or(started).saturating_sub(started)
                >= u64::from(self.settings.water_seconds) * 30
        {
            return;
        }
        if let Some(cloud) = self.clouds.iter_mut().rev().find(|c| {
            started.saturating_sub(c.started) < 4
                && c.position.distance_squared(hit.position) < 150.0_f32.powi(2)
        }) {
            cloud.radius = (cloud.radius * cloud.radius + radius * radius * 0.2)
                .sqrt()
                .min(220.0);
            return;
        }
        self.random();
        self.clouds.push_back(Cloud {
            position: hit.position,
            normal: hit.normal,
            velocity: surfaces.water_flow(hit.position),
            radius: radius.clamp(40.0, 220.0),
            started,
            seed: self.seed,
        });
        while self.clouds.len() > CLOUD_LIMIT {
            self.clouds.pop_front();
        }
    }

    /// Rebuild transient clouds from nominal field contacts. The camera
    /// selects the available triangles, never the seed or age of a hit.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn water_from_fields(
        surfaces: &Surfaces,
        settings: &settings::Blood,
        contacts: impl Iterator<Item = (Vec3, f32, u32, u32)>,
    ) -> Vec<Vertex> {
        let tick = u64::from(settings.water_seconds) * 30;
        let mut effects = Self {
            settings: *settings,
            tick: Some(tick),
            ..Default::default()
        };
        for (position, radius, age, seed) in contacts {
            let Some(hit) = surfaces.water_at(position) else {
                continue;
            };
            effects.seed = seed;
            effects.water_hit(
                surfaces,
                hit,
                radius,
                tick.saturating_sub(u64::from(age / 2)),
            );
        }
        effects.water_geometry(surfaces, 0.).vertices
    }

    pub(crate) fn water_geometry(&self, surfaces: &Surfaces, alpha: f32) -> Geometry {
        let mut vertices = Vec::new();
        if self.settings.water() {
            let tick = self.tick.unwrap_or_default();
            let duration = f32::from(self.settings.water_seconds) * 30.0;
            for cloud in &self.clouds {
                let elapsed = tick.saturating_sub(cloud.started) as f32 + alpha.clamp(0.0, 1.0);
                let age = elapsed / duration;
                if age >= 1.0 {
                    continue;
                }
                let center = cloud.position
                    + cloud.velocity * (elapsed * f32::from(self.settings.water_flow) / 100.0);
                let radius = cloud.radius * (1.0 + 4.0 * age.sqrt());
                let phase = (cloud.seed % 1024) as f32 * std::f32::consts::TAU / 1024.0;
                for lobe in 0..5 {
                    let angle = phase + lobe as f32 * 2.399963 + age * 1.2;
                    let offset =
                        Vec3::new(angle.cos(), 0.0, angle.sin()) * radius * age.sqrt() * 0.45;
                    let at = center + offset;
                    let mut patch = surfaces.project_water(&Stamp {
                        center: at,
                        normal: cloud.normal,
                        radius,
                        depth: 30.0,
                        seed: cloud.seed,
                        shape: None,
                    });
                    for v in &mut patch {
                        let delta = Vec3::from(v.position) - at;
                        v.uv = [delta.x / radius, delta.z / radius];
                        v.color = [0.32, 0.012, 0.025];
                        v.opacity = 0.26 * (1.0 - age).powi(2) / (1.0 + age * 2.0);
                        v.flags = render_mesh::ALPHA
                            | render_mesh::SOFT
                            | render_mesh::DOUBLE_SIDED
                            | render_mesh::UNLIT
                            | render_mesh::FOG;
                        v.material = 0;
                    }
                    if vertices.len() + patch.len() <= 65_536 {
                        vertices.extend(patch);
                    }
                }
            }
        }
        Geometry {
            batches: vec![Batch {
                blend: 5,
                range: 0..vertices.len() as u32,
            }],
            vertices,
        }
    }
}

pub(crate) fn ground_sprite(graphic: &tenchu_core::effects::Graphic) -> bool {
    matches!(
        graphic,
        tenchu_core::effects::Graphic::Blood {
            airborne: false,
            ..
        }
    )
}

pub(crate) fn replaces_water_sprite(
    game: &Game,
    models: Option<&Models>,
    sprite: &tenchu_core::effects::Billboard,
) -> bool {
    ground_sprite(&sprite.graphic)
        && models.is_some_and(|m| {
            m.water_surfaces(game)
                .water_at(Vec3::from(sprite.position.to_array().map(|n| n as f32)))
                .is_some()
        })
}

#[cfg(test)]
mod tests;
