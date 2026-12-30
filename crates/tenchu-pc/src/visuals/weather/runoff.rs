use super::*;

#[cfg(not(target_arch = "wasm32"))]
#[path = "catchment.rs"]
mod catchment;
#[cfg(not(target_arch = "wasm32"))]
pub(super) use catchment::Catchment;

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub(super) struct Eave {
    position: Vec3,
    velocity: Vec3,
    cooldown: u16,
}

impl Weather {
    pub(super) fn update_runoff(
        &mut self,
        center: Vec3,
        surfaces: &Surfaces,
        settings: &Settings,
        landings: &mut Vec<Hit>,
    ) {
        if !self.mode.rain() || !settings.runoff || settings.runoff_amount == 0 {
            self.runoff.clear();
            self.eaves.clear();
            return;
        }
        let wind = runoff_wind(settings);
        let mut edges = Vec::new();
        self.runoff.retain_mut(|p| {
            match p.runoff_step(surfaces, wind) {
                Motion::Travel => (),
                Motion::Stop => return false,
                Motion::Edge => edges.push((p.position, p.velocity * 0.2)),
                Motion::Landed(hit) => {
                    landings.push(hit);
                    return false;
                }
            }
            p.life != 0 && p.position.distance_squared(center) < (RADIUS * 1.5).powi(2)
        });
        self.eaves
            .retain(|e| e.position.distance_squared(center) < RADIUS * RADIUS);
        for (position, velocity) in edges {
            if self.eaves.len() >= EAVE_LIMIT {
                break;
            }
            if self
                .eaves
                .iter()
                .any(|e| e.position.distance_squared(position) < 250.0 * 250.0)
            {
                continue;
            }
            // Only persist a drip if there is a real fall beneath the roof edge.
            if !surfaces.blocked(position, position + Vec3::Y * 350.0) {
                self.eaves.push(Eave {
                    position,
                    velocity,
                    cooldown: 0,
                });
            }
        }
        let flow = flow(settings);
        let interval = interval(flow, self.wet);
        for eave in &mut self.eaves {
            eave.cooldown = eave.cooldown.saturating_sub(1);
            if eave.cooldown != 0 || self.runoff.len() >= RUNOFF_LIMIT || flow == 0.0 {
                continue;
            }
            eave.cooldown = interval;
            self.runoff
                .push(Particle::drip(eave.position, eave.velocity, settings));
        }
        // Sample catchment independently of visible particles so eaves still drip
        // at low particle detail and when rain streaks are hidden.
        for _ in 0..(4 + usize::from(settings.quality.min(2)) * 4) {
            if self.runoff.len() >= RUNOFF_LIMIT * 3 / 4 || self.random() > flow * self.wet {
                continue;
            }
            let start = Vec3::new(
                center.x + (self.random() * 2.0 - 1.0) * RADIUS,
                surfaces.top() - 100.0,
                center.z + (self.random() * 2.0 - 1.0) * RADIUS,
            );
            let end = Vec3::new(start.x, center.y + HEIGHT, start.z);
            let Some(hit) = surfaces.cast(start, end) else {
                continue;
            };
            if hit.position.distance_squared(center) > RADIUS * RADIUS
                || !exposed_roof(&hit, surfaces, settings)
            {
                continue;
            }
            let size = 4.0 + self.random() * 3.0;
            self.runoff.push(Particle::flow(hit, size));
        }
    }
}

enum Motion {
    Travel,
    Edge,
    Landed(Hit),
    Stop,
}

impl Particle {
    fn flow(hit: Hit, size: f32) -> Self {
        let downhill = Vec3::Y - hit.normal * hit.normal.y;
        let position = hit.position + hit.normal * 5.0;
        Self {
            previous: position,
            position,
            velocity: downhill * 65.0,
            hit: Some(hit),
            life: 180,
            size,
        }
    }

    fn drip(position: Vec3, velocity: Vec3, settings: &Settings) -> Self {
        Self {
            previous: position,
            position,
            velocity: velocity + settings.velocity(45.0) * Vec3::new(0.1, 1.0, 0.1),
            hit: None,
            life: 90,
            size: 5.0,
        }
    }

    fn runoff_step(&mut self, surfaces: &Surfaces, wind: Vec3) -> Motion {
        self.previous = self.position;
        self.life = self.life.saturating_sub(1);
        if let Some(surface) = self.hit {
            let downhill = Vec3::Y - surface.normal * surface.normal.y;
            self.velocity = (self.velocity + downhill * 14.0).clamp_length_max(140.0);
            let next = self.position + self.velocity;
            if let Some(hit) = surfaces.cast(next - Vec3::Y * 100.0, next + Vec3::Y * 160.0) {
                self.position = hit.position + hit.normal * 5.0;
                self.hit = Some(hit);
                if hit.normal.y < -0.98 || hit.normal.y > -0.1 {
                    return Motion::Stop;
                }
            } else {
                self.position = next;
                self.hit = None;
                return Motion::Edge;
            }
        } else {
            self.velocity.x += (wind.x - self.velocity.x) * 0.04;
            self.velocity.z += (wind.z - self.velocity.z) * 0.04;
            self.velocity.y = (self.velocity.y + 12.0).min(300.0);
            self.position += self.velocity;
            if let Some(hit) = surfaces.cast(self.previous, self.position) {
                return Motion::Landed(hit);
            }
        }
        Motion::Travel
    }
}

fn runoff_wind(settings: &Settings) -> Vec3 {
    settings.velocity(380.0) * Vec3::new(0.06, 0.0, 0.06)
}

fn interval(flow: f32, wet: f32) -> u16 {
    (8.0 / (flow * wet).max(0.03)).clamp(4.0, 300.0) as u16
}

fn flow(settings: &Settings) -> f32 {
    f32::from(settings.amount) * f32::from(settings.runoff_amount) / 10000.0
}

fn exposed_roof(hit: &Hit, surfaces: &Surfaces, settings: &Settings) -> bool {
    hit.normal.y < -0.2
        && hit.normal.y > -0.98
        && hit.normal.dot(settings.direction()) < 0.0
        && surfaces.exposed(hit.position + hit.normal * 5.0, settings.direction())
}
