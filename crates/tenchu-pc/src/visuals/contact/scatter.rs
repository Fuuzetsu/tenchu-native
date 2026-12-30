use super::*;

impl Contact {
    pub fn scatter(
        &mut self,
        actors: impl Iterator<Item = StepActor> + Clone,
        surfaces: &Surfaces,
        graphics: &Graphics,
        weather: crate::visuals::weather::SurfaceWeather,
        eye: Vec3,
    ) {
        self.scatter_on(actors, surfaces, graphics, weather, &[eye], false)
    }
    pub(crate) fn scatter_on(
        &mut self,
        actors: impl Iterator<Item = StepActor> + Clone,
        surfaces: &Surfaces,
        graphics: &Graphics,
        weather: crate::visuals::weather::SurfaceWeather,
        eyes: &[Vec3],
        snow_material: bool,
    ) {
        if graphics.effects.scatter {
            let contacts = self.steps.update(actors, surfaces, eyes);
            for contact in contacts {
                let p = contact.hit.position;
                let strength = contact.strength;
                for leaf in self.particles.iter_mut().filter(|p| p.ground.is_some()) {
                    let delta = leaf.position - p;
                    if delta.length_squared() < 700.0_f32.powi(2) {
                        leaf.ground = None;
                        leaf.velocity =
                            delta.normalize_or_zero() * strength * 20.0 - Vec3::Y * strength * 18.0;
                    }
                }
                if let Some(tree) = self
                    .canopies
                    .iter()
                    .filter(|t| {
                        p.x > t.min.x - 400.0
                            && p.x < t.max.x + 400.0
                            && p.z > t.min.z - 400.0
                            && p.z < t.max.z + 400.0
                            && p.y >= t.min.y
                    })
                    .min_by(|a, b| {
                        ((a.min + a.max) * 0.5)
                            .distance_squared(p)
                            .total_cmp(&((b.min + b.max) * 0.5).distance_squared(p))
                    })
                    .copied()
                {
                    self.burst(
                        if tree.blossom {
                            Kind::Petal
                        } else {
                            Kind::Leaf
                        },
                        p - Vec3::Y * 12.0,
                        28.0 * strength,
                        (3.0 * strength) as usize,
                        tree.color,
                    );
                }
                let exposed = surfaces.exposed(p - Vec3::Y * 5.0, graphics.weather.direction());
                if snow_material && contact.hit.flags & render_mesh::SNOW != 0
                    || weather.snow > 0.03 && exposed
                {
                    self.weather_burst(p, strength, true);
                } else if weather.puddles > 0.04 && weather.wet > 0.2 && exposed {
                    self.weather_burst(p, strength, false);
                }
            }
        }
    }

    fn weather_burst(&mut self, position: Vec3, strength: f32, snow: bool) {
        if snow {
            self.burst(
                Kind::Snow,
                position - Vec3::Y * 15.0,
                25.0 * strength,
                (6.0 * strength) as usize,
                [0.82, 0.86, 0.92],
            );
        } else {
            self.burst(
                Kind::Drop,
                position - Vec3::Y * 8.0,
                30.0 * strength,
                (4.0 * strength) as usize,
                [0.57, 0.72, 0.85],
            );
            self.ripple(position, strength * 0.6);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn sample_scatter(
        &mut self,
        floor: &Surfaces,
        position: Vec3,
        fields: u32,
        strength: f32,
        snow: bool,
        wind: Vec3,
    ) {
        let first = self.particles.len();
        let ring = self.rings.len();
        self.seed_at(position);
        self.weather_burst(position, strength, snow);
        if let Some(r) = self.rings.get_mut(ring) {
            r.age = fields as f32 / 60.;
        }
        let gravity = if snow { 2. } else { 7. };
        self.sample_flight(
            first,
            fields,
            Vec3::Y * gravity + wind * 0.015,
            |from, to| {
                floor
                    .cast_excluding(from, to, render_mesh::FOLIAGE)
                    .is_some()
            },
        );
    }
}
