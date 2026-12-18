//! Sight, patrol and obstruction traces for actor decisions.
use super::{
    Stage, Vector,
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
        let hit = self.scene.trace(&trace, &mut self.projection_w).line?;
        Some(Obstacle {
            point: hit.point,
            index: Some(hit.index as u32),
        })
    }
}
