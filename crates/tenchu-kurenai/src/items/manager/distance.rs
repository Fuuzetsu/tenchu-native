//! The item loop compares model distances at the point of the request.
//! The mouse and Omen call it before NinguModelDispRequest. Bomb fuses
//! and smoke run after that request in NinguMain's second callback.
use super::{Combat, Item, Manager, State, Update, Vec3, render::display_check};
use crate::{Stage, motion::orientation, projection::Projection, skin, world::World};
use tenchu_assets::kurenai::items::{BASE, LOOP_SOURCES};

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Distance {
    pub(super) squared: f32,
    // Batched hit events can precede or follow the item's model request.
    // Only the final display value survives into the next field.
    #[serde(skip)]
    request: Option<Request>,
}

#[derive(Debug)]
struct Request {
    after_hits: usize,
    prior: f32,
    squared: f32,
}

impl Distance {
    pub(super) fn begin(&mut self) {
        self.request = None;
    }

    pub(super) fn request(&mut self, after_hits: usize, squared: f32) {
        self.request = Some(Request {
            after_hits,
            prior: self.squared,
            squared,
        });
        self.squared = squared;
    }

    fn at(&self, hit: usize) -> f32 {
        match &self.request {
            Some(r) if hit < r.after_hits => r.prior,
            Some(r) => r.squared,
            None => self.squared,
        }
    }
}

impl Manager {
    pub(crate) fn loop_distance(&self, item: usize, hit: usize) -> f32 {
        if let Some(source) = self.item(item) {
            return source.distance.at(hit);
        }
        if let Some(swarm) = self.swarms.iter().find(|s| s.bees[0].id == item) {
            return swarm.distance.at(hit);
        }
        // The item pool keeps an unlinked slot until NinguInit reuses it.
        self.free
            .iter()
            .find(|slot| slot.id == item)
            .map_or(0., |slot| slot.distance)
    }
}

struct Camera<'a> {
    stage: &'a Stage,
    combat: &'a Combat,
    viewer: Vec3,
    eye: Vec3,
    scene: bool,
}

impl Item {
    /// Last cameraDistanceSquared in this item's LegacyModel.
    pub fn camera_distance_squared(&self) -> f32 {
        self.distance.squared
    }

    pub(super) fn request_loop(&mut self, ctx: &Update) {
        if self.visible && LOOP_SOURCES.contains(&self.code) {
            self.request_distance(
                &Camera {
                    stage: ctx.stage,
                    combat: ctx.combat,
                    viewer: if let Some(position) = ctx.scene_viewer {
                        position
                    } else if self.owner == Some(crate::coop::PARTNER) {
                        ctx.owner.actor.stage_position
                    } else {
                        ctx.primary.position
                    },
                    eye: ctx.eye,
                    scene: ctx.cutscene,
                },
                ctx.events.len(),
            );
        }
    }

    fn request_distance(&mut self, camera: &Camera, at: usize) {
        let (position, source) = self
            .mount()
            .and_then(|(id, _)| camera.combat.poses.get(&id))
            .map_or((self.body.position, self.body.position), |p| {
                (p.translation, p.bones[0].w_axis.truncate())
            });
        if display_check(
            camera.stage,
            camera.scene,
            camera.eye,
            camera.viewer,
            position,
        ) == Some(true)
        {
            self.distance
                .request(at, camera.eye.distance_squared(source));
        }
    }
}

impl World {
    // The request tests use the saved matrix. The display pass measures
    // again with DispCamera and uses the fixed 10000 for a mounted item.
    pub(crate) fn finish_loop_models(&mut self, main: &Projection, second: Option<&Projection>) {
        let eye = self.projection().eye;
        let partner = self.partner.as_deref().and_then(|p| {
            Some((
                second?,
                p.player.actor.stage_position,
                p.projection(&self.mission)?.eye,
            ))
        });
        let m = &mut self.mission;
        if m.game.shutdown() || m.game.event_active {
            return;
        }
        let paused = m.game.paused || m.game.player_pauses != 0;
        let hidden = m.game.fade.models_hidden();
        for item in &mut m.items.items {
            if !paused && item.distance.request.is_none() {
                continue;
            }
            let Some(bounds) = self
                .data
                .items
                .world
                .get(item.code.wrapping_sub(BASE) as usize)
                .and_then(|row| row.loop_bounds)
            else {
                continue;
            };
            let (view, viewer, display) = partner
                .filter(|_| item.owner == Some(crate::coop::PARTNER))
                .unwrap_or((main, self.player.actor.stage_position, eye));
            if paused {
                item.distance.begin();
                if item.body.flags & 0x8000 == 0
                    && !matches!(item.state, State::MapInit | State::Initialize | State::Kill)
                {
                    item.request_distance(
                        &Camera {
                            stage: &self.stage,
                            combat: &m.combat,
                            viewer,
                            eye: view.eye,
                            scene: m.game.cutscene_status & 1 != 0,
                        },
                        m.hit_events.len(),
                    );
                }
            }
            if item.distance.request.is_some() && !hidden {
                let matrix = item.mounted(&m.combat).map(|(m, _)| m);
                let transform =
                    matrix.unwrap_or_else(|| orientation(item.angles, item.body.position));
                if skin::rigid_in_view(view, bounds, transform, 0.) {
                    item.distance.squared = if matrix.is_some() {
                        10000.
                    } else {
                        display.distance_squared(item.body.position)
                    };
                }
            }
        }
        let Some(bounds) = self.data.items.world[14].loop_bounds else {
            return;
        };
        for swarm in &mut m.items.swarms {
            let bee = &swarm.bees[0];
            if paused && bee.visible {
                swarm
                    .distance
                    .request(m.hit_events.len(), main.eye.distance_squared(bee.position));
            }
            if !hidden
                && bee.visible
                && skin::rigid_in_view(
                    main,
                    bounds,
                    orientation(Vec3::Y * bee.yaw, bee.position),
                    0.,
                )
            {
                swarm.distance.squared = eye.distance_squared(bee.position);
            }
        }
    }
}
