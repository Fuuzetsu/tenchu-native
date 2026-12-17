use super::*;

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Trails {
    tick: Option<u64>,
    feet: BTreeMap<Part, Track>,
    bodies: BTreeMap<usize, Track>,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Track {
    position: Vec3,
    stamped: Vec3,
    wet: u8,
}

#[derive(Clone)]
pub(super) struct Coverage {
    min: Vec3,
    max: Vec3,
    range: std::ops::Range<usize>,
}

impl Coverage {
    pub fn new(vertices: &[Vertex], range: std::ops::Range<usize>) -> Self {
        let [min, max] = vertices[range.clone()].iter().fold(
            [Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)],
            |[a, b], v| {
                let p = Vec3::from(v.position);
                [a.min(p), b.max(p)]
            },
        );
        Self { min, max, range }
    }

    pub fn wet(&self, vertices: &[Vertex], point: Vec3) -> bool {
        if !point.cmpge(self.min - Vec3::Y * 8.0).all()
            || !point.cmple(self.max + Vec3::Y * 8.0).all()
        {
            return false;
        }
        vertices[self.range.clone()].chunks_exact(3).any(|t| {
            let [a, b, c] = [t[0], t[1], t[2]].map(|v| Vec3::from(v.position));
            let normal = (b - a).cross(c - a);
            if normal.y.abs() < 0.55 * normal.length() {
                return false;
            }
            let Some(hit) = surfaces::intersect(
                &[t[0], t[1], t[2]],
                point - Vec3::Y * 8.0,
                point + Vec3::Y * 8.0,
            ) else {
                return false;
            };
            let area = normal.length_squared();
            if area <= f32::EPSILON {
                return false;
            }
            let p = hit.position;
            let u = (b - p).cross(c - p).dot(normal) / area;
            let v = (c - p).cross(a - p).dot(normal) / area;
            let w = 1.0 - u - v;
            if t[0].opacity * u + t[1].opacity * v + t[2].opacity * w < 0.15 {
                return false;
            }
            if t[0].flags & render_mesh::SOFT != 0 {
                let color = Vec3::from(t[0].color) * u
                    + Vec3::from(t[1].color) * v
                    + Vec3::from(t[2].color) * w;
                color.truncate().length_squared() < 0.65
            } else {
                // Retained authored textures: use the interior, away from transparent corners.
                let half = (self.max - self.min) * 0.5;
                let center = (self.max + self.min) * 0.5;
                let delta = (p - center) / half.max(Vec3::ONE);
                delta.x * delta.x + delta.z * delta.z < 0.65
            }
        })
    }
}

impl Kind {
    pub(super) fn wets(self) -> bool {
        matches!(self.base(), Self::Ground | Self::Death { .. })
    }
}

impl Blood {
    fn wet(&self, point: Vec3) -> bool {
        let tick = self.tick.unwrap_or_default();
        self.marks.wet(point, tick)
            || self.pools.values().any(|pool| {
                pool.mark.0.iter().filter(|p| p.part.is_none()).any(|p| {
                    Coverage::new(&p.vertices, 0..p.vertices.len()).wet(&p.vertices, point)
                })
            })
    }

    pub(crate) fn trail_tick(
        &mut self,
        tick: u64,
        surfaces: &Surfaces,
        feet: Vec<(Part, Vec3, Vec3)>,
        bodies: Vec<(usize, Vec3)>,
    ) {
        if self.trails.tick == Some(tick) {
            return;
        }
        if self.trails.tick.is_some_and(|old| old + 1 != tick) {
            self.trails = Default::default();
        }
        self.trails.tick = Some(tick);
        let mut state = std::mem::take(&mut self.trails);
        if self.settings.footprints && self.settings.amount != 0 {
            state
                .feet
                .retain(|key, _| feet.iter().any(|(part, _, _)| part == key));
            for (key, position, forward) in feet {
                let previous = state.feet.get(&key).copied();
                if let Some(next) = self.track(surfaces, previous, position, forward, false) {
                    state.feet.insert(key, next);
                } else {
                    state.feet.remove(&key);
                }
            }
        } else {
            state.feet.clear();
        }
        if self.settings.smears && self.settings.amount != 0 {
            state
                .bodies
                .retain(|key, _| bodies.iter().any(|(id, _)| id == key));
            for (key, position) in bodies {
                let previous = state.bodies.get(&key).copied();
                let forward = previous.map_or(Vec3::Z, |p| position - p.position);
                if let Some(next) = self.track(surfaces, previous, position, forward, true) {
                    state.bodies.insert(key, next);
                } else {
                    state.bodies.remove(&key);
                }
            }
        } else {
            state.bodies.clear();
        }
        self.trails = state;
    }

    fn track(
        &mut self,
        surfaces: &Surfaces,
        previous: Option<Track>,
        position: Vec3,
        forward: Vec3,
        smear: bool,
    ) -> Option<Track> {
        let hit = surfaces.cast(position - Vec3::Y * 80.0, position + Vec3::Y * 100.0)?;
        if hit.normal.y > -0.55 || hit.flags & render_mesh::WATER != 0 {
            return None;
        }
        let mut track = previous.unwrap_or(Track {
            position: hit.position,
            stamped: hit.position,
            wet: 0,
        });
        let delta = hit.position - track.position;
        if delta.length_squared() > 1000.0_f32.powi(2)
            || delta.y.abs() > 200.0
            || surfaces.blocked(
                track.position - Vec3::Y * 25.0,
                hit.position - Vec3::Y * 25.0,
            )
        {
            return None;
        }
        track.position = hit.position;
        if self.wet(hit.position) {
            track.wet = 8;
        }
        let distance = hit.position.distance(track.stamped);
        let spacing = if smear { 100.0 } else { 360.0 };
        if distance < spacing {
            return Some(track);
        }
        if track.wet != 0 {
            let strength = f32::from(track.wet) / 8.0;
            let axis = Vec3::new(forward.x, 0.0, forward.z)
                .try_normalize()
                .unwrap_or(Vec3::Z);
            if smear {
                let center = (track.stamped + hit.position) * 0.5;
                self.trail_stamp(
                    surfaces,
                    center,
                    hit.normal,
                    axis,
                    distance * 0.5 + 120.0,
                    160.0,
                    strength,
                    true,
                );
            } else {
                self.trail_stamp(
                    surfaces,
                    hit.position - axis * 85.0,
                    hit.normal,
                    axis,
                    65.0,
                    50.0,
                    strength,
                    false,
                );
                self.trail_stamp(
                    surfaces,
                    hit.position + axis * 55.0,
                    hit.normal,
                    axis,
                    105.0,
                    60.0,
                    strength,
                    false,
                );
            }
            track.wet -= 1;
        }
        track.stamped = hit.position;
        Some(track)
    }

    #[allow(clippy::too_many_arguments)]
    fn trail_stamp(
        &mut self,
        surfaces: &Surfaces,
        center: Vec3,
        normal: Vec3,
        axis: Vec3,
        length: f32,
        width: f32,
        strength: f32,
        smear: bool,
    ) {
        let mut vertices = surfaces.project(&Stamp {
            center,
            normal,
            radius: length,
            depth: 25.0,
            seed: 0,
            shape: Some((axis, width / length)),
        });
        let across = normal.cross(axis).normalize_or_zero();
        for v in &mut vertices {
            let delta = Vec3::from(v.position) - center;
            let light = Vec3::from(v.color).dot(Vec3::new(0.2126, 0.7152, 0.0722));
            v.color = [delta.dot(axis) / length, delta.dot(across) / width, light];
            v.opacity *= strength;
            v.flags = (v.flags & !render_mesh::SCREEN) | render_mesh::SOFT | render_mesh::SCENERY;
        }
        let ticks = if self.settings.ground == BloodStyle::Modern || self.settings.retain_original {
            0
        } else {
            if self.settings.fade_seconds == 0 {
                90
            } else {
                self.settings.fade_seconds * 30
            }
        };
        self.marks.insert(
            Mark(
                vec![Patch {
                    vertices,
                    ..Default::default()
                }],
                Kind::Trail {
                    smear,
                    started: self.tick.unwrap_or_default(),
                    ticks,
                },
            ),
            self.settings.mark_limit(),
            self.settings.vertex_limit(),
        );
    }

    pub(super) fn game_trails(&mut self, game: &Game, models: &Models, surfaces: &Surfaces) {
        if !self.settings.footprints && !self.settings.smears {
            return;
        }
        let mut soles = BTreeMap::new();
        if self.settings.footprints {
            for actor in game
                .roster
                .actors
                .iter()
                .flatten()
                .filter(|a| a.health > 0 && a.map.height.abs() <= 160)
            {
                if let Some(parts) = game.mission.models.get(&actor.rendered_mesh_kind) {
                    for (index, sole) in super::super::footprints::feet(parts) {
                        if let Some(&model) = actor.parts.get(index) {
                            soles.insert((actor.root_model, model), sole);
                        }
                    }
                }
            }
        }
        let mut feet = Vec::new();
        let mut bodies = Vec::new();
        appearance::visit_parts(game, true, Some(models), None, |key, _, matrix| {
            if let Part::Actor { root, model, .. } = key
                && let Some(&sole) = soles.get(&(root, model))
            {
                feet.push((
                    key.canonical(),
                    Vec3::from(matrix.transform(sole).map(|n| n as f32).to_array()),
                    rotation(matrix) * Vec3::Z,
                ));
            }
        });
        if self.settings.smears {
            for actor in game
                .roster
                .actors
                .iter()
                .flatten()
                .filter(|a| corpse_ready(a, None))
            {
                let center = actor
                    .motion
                    .pose
                    .matrices(&game.math, actor.root(&game.math))
                    .first()
                    .copied()
                    .map(translation)
                    .unwrap_or_else(|| Vec3::from(actor.position.to_array().map(|v| v as f32)));
                bodies.push((
                    actor.root_model,
                    Vec3::new(center.x, actor.position.y as f32, center.z),
                ));
            }
        }
        self.trail_tick(game.tick, surfaces, feet, bodies);
    }
}

#[cfg(test)]
mod tests;
