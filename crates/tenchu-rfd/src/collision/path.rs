//! Sight, patrol and obstruction traces for actor decisions.
use super::{
    Scene, Stage, Vector,
    trace::{Search, Trace},
};
use crate::terrain::Terrain;
use glam::Vec3;

#[derive(PartialEq, Clone, Copy)]
pub(crate) enum Query {
    Actor,
    Object,
    Forward(f32),
}

pub(crate) struct Obstacle {
    pub point: Vector,
    pub index: Option<u32>,
}

impl Stage {
    pub(crate) fn obscured(&mut self, origin: Vec3, delta: Vec3) -> bool {
        let query = Trace {
            origin,
            delta,
            mask: 0xffffff,
            exclude: 16,
            mode: Search::Nearest,
            strict: false,
            radius: 0.,
            capacity: 0,
        };
        self.scene
            .trace(&query, &mut self.projection_w)
            .line
            .is_some()
    }

    pub(crate) fn obstruction(
        &mut self,
        terrain: &Terrain,
        origin: Vec3,
        delta: Vec3,
        query: Query,
    ) -> Option<Obstacle> {
        self.scene
            .obstruction(terrain, origin, delta, query, &mut self.projection_w)
    }

    pub(crate) fn guard_position(
        &mut self,
        terrain: &Terrain,
        point: Vec3,
        radius: f32,
        height: f32,
    ) -> Option<Vec3> {
        let origin = point - Vec3::Y * 330.;
        let scratch = self.projection_w;
        let floor = self.enemy_floor(origin);
        self.projection_w = scratch;
        let y = floor.or_else(|| {
            let (y, material) = terrain.height(origin, true);
            material.map(|_| y)
        })?;
        if (y - point.y).abs() > 50. {
            return None;
        }
        let base = Vec3::new(point.x, y, point.z);
        let head = Vec3::Y * height;
        if !self.clear_path(terrain, base + head * 0.1, base + head, Query::Object) {
            return None;
        }
        let center = base + head * 0.5;
        for offset in [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z] {
            if !self.clear_path(terrain, center, center + offset * radius, Query::Object) {
                return None;
            }
        }
        Some(base)
    }

    /// The extra visibility check must leave the game's projection scratch intact.
    pub(crate) fn clear_path(
        &self,
        terrain: &Terrain,
        eye: Vec3,
        root: Vec3,
        query: Query,
    ) -> bool {
        let mut scratch = self.projection_w;
        self.scene
            .obstruction(terrain, eye, root - eye, query, &mut scratch)
            .is_none()
    }
}

impl Scene {
    fn obstruction(
        &self,
        terrain: &Terrain,
        origin: Vec3,
        delta: Vec3,
        query: Query,
        projection_w: &mut f32,
    ) -> Option<Obstacle> {
        // THIT ignores the mask and flags. BOH uses both.
        let line = terrain.line(origin, origin + delta, false);
        if let Some(hit) = line.point {
            let w = match query {
                Query::Forward(w) if line.result == 2 => w,
                _ => 1.,
            };
            return Some(Obstacle {
                point: hit.extend(w).to_array(),
                index: None,
            });
        }
        let trace = Trace {
            origin,
            delta,
            mask: !16,
            exclude: if query == Query::Actor { 0x4010 } else { 16 },
            mode: if matches!(query, Query::Forward(_)) {
                Search::Nearest
            } else {
                Search::First
            },
            strict: false,
            radius: 0.,
            capacity: 0,
        };
        let hit = self.trace(&trace, projection_w).line?;
        Some(Obstacle {
            point: hit.point,
            index: Some(hit.index as u32),
        })
    }
}
