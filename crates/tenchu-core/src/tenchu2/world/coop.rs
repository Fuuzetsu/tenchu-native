//! Native two-player missions use GAME.EXE's two player programs. Keep one
//! actor list and one update order, switching only the per-hero working state.
use super::{Assets, World, controls::Controls};
use crate::{
    Result,
    tenchu2::{
        ai::{runtime::System, sight},
        camera::Camera,
        collision::Cover,
        horizontal_distance,
        items::aim::Aim,
        physics::Water,
    },
};
use std::mem::swap;

#[derive(Clone, Debug, serde::Serialize)]
pub struct Partner {
    pub index: usize,
    pub(super) detected_player: usize,
    controls: Controls,
    cover: Cover,
    player_held: u16,
    camera: Camera,
    aim: Aim,
    held: Option<u8>,
    markers: [Option<crate::scene::ModelId>; 5],
    return_point: crate::tenchu2::items::resurrection::ReturnPoint,
    water: Water,
    tracking: Option<usize>,
}

impl Partner {
    pub fn perception(&self) -> (&Cover, u16) {
        (&self.cover, self.player_held)
    }

    pub(super) fn swap_perception(&mut self, ai: &mut System) {
        swap(&mut ai.cover, &mut self.cover);
        swap(&mut ai.global.player_held, &mut self.player_held);
    }

    pub(super) fn show_spotter(&mut self, index: usize, camera: &Camera) {
        self.controls.camera_actor = index;
        self.camera = camera.clone();
    }
}

impl World {
    pub fn enable_coop(&mut self, assets: &Assets) -> Result<()> {
        if self.partner.is_some() || self.tick != 0 || self.player != 0 {
            return Err("Co-op requires a fresh Tenchu 2 mission".into());
        }
        self.keep_all_active = true;
        self.collision.allow_expansion();
        let lead = &self.actors[0].actor;
        let mut position = lead.position;
        position.y = position.y.wrapping_add(10);
        let inventory = lead.inventory.clone();
        let index = self.create_actor(lead.kind, position, lead.rotation.y, assets)?;
        self.actors[index].actor.inventory = inventory;
        self.actors[index]
            .behavior
            .assign(2, self.map, self.difficulty, &mut self.random)?;
        self.partner = Some(Box::new(Partner {
            index,
            detected_player: self.player,
            cover: self.ai.cover.clone(),
            player_held: 0,
            controls: Controls {
                camera_actor: index,
                ..self.controls.clone()
            },
            camera: Camera::new(&assets.camera),
            aim: Default::default(),
            held: None,
            markers: [None; 5],
            return_point: Default::default(),
            water: Default::default(),
            tracking: None,
        }));
        self.publish(index, assets);
        self.swap_hero();
        self.update_camera(assets, true)?;
        self.swap_hero();
        Ok(())
    }

    pub fn swap_hero(&mut self) {
        let Some(other) = &mut self.partner else {
            return;
        };
        self.player = if self.player == 0 { other.index } else { 0 };
        swap(&mut self.camera, &mut other.camera);
        swap(&mut self.controls, &mut other.controls);
        swap(&mut self.items.aim, &mut other.aim);
        swap(&mut self.items.held, &mut other.held);
        swap(&mut self.items.markers, &mut other.markers);
        swap(&mut self.items.return_point, &mut other.return_point);
        swap(&mut self.water, &mut other.water);
        swap(&mut self.tracking, &mut other.tracking);
    }

    pub fn held_items(&self) -> impl Iterator<Item = (usize, u8)> {
        let current = self.items.held.map(|item| (self.player, item));
        let other = self.partner.as_ref().and_then(|p| {
            let index = if self.player == 0 { p.index } else { 0 };
            p.held.map(|item| (index, item))
        });
        current.into_iter().chain(other)
    }

    // Probe without changing the real guard's sight history, the cover cache or
    // the terrain cursor. Its ordinary AI update commits just one observation.
    fn player_sight(&self, index: usize, player: usize, assets: &Assets) -> Result<u8> {
        use sight::{Body, Visibility};
        let agent = &self.actors[index];
        let actor = &agent.actor;
        let target = &self.actors[player].actor;
        let body = Body::from(target);
        let mut cover = if player == 0 {
            self.ai.cover.clone()
        } else {
            self.partner.as_ref().unwrap().cover.clone()
        };
        let range_percent = self.ai.exposure.adjust(
            target.sight_percent(self.ai.sight_percent),
            actor.position,
            target.position,
        );
        let result = agent.sight.clone().check(
            &sight::Observer::new(actor, agent.slot, agent.sight_range, &assets.resources)?,
            Some(&body),
            &mut sight::Context {
                tick: self.tick,
                player_position: body.position,
                player_yaw: body.yaw,
                script_mode: self.script,
                range_percent,
                hidden: self.ai.ignore_player,
                terrain: &self.terrain,
                math: &assets.resources.math,
                near_object: &mut || {
                    cover
                        .check(&self.collision, body.position, self.tick as i32)
                        .is_some()
                },
            },
            &mut self.ai.ranges.clone(),
            &mut self.cursor.clone(),
        )?;
        Ok(match result {
            Visibility::Recognized => 2,
            Visibility::Suspicious => 1,
            _ => 0,
        })
    }

    pub(super) fn follows_partner(&mut self, index: usize, assets: &Assets) -> Result<bool> {
        use crate::tenchu2::actor::State;
        let Some(partner) = &self.partner else {
            return Ok(false);
        };
        let second = partner.index;
        if index == 0 || index == second {
            return Ok(index == second);
        }
        let agent = &self.actors[index];
        let actor = &agent.actor;
        let other = &self.actors[second].actor;
        let lead = &self.actors[0].actor;
        if let Some(target) = actor.target
            && (target == 0 || target == second)
        {
            // Keep the current target on ties and during paired actions. Do not
            // override a script, a bait item or another non-player target.
            if self.script == 0
                && actor.flags & 0x10 != 0
                && actor.health > 0
                && !matches!(
                    actor.state,
                    State::Attack | State::Special | State::Hurt | State::Dead
                )
                && (self.actors[target].actor.health <= 0
                    || sight::scheduled(self.tick, agent.slot))
            {
                let alternative = if target == 0 { second } else { 0 };
                if self.actors[alternative].actor.health > 0
                    && (self.actors[target].actor.health <= 0
                        || self.player_sight(index, target, assets)?
                            < self.player_sight(index, alternative, assets)?)
                {
                    self.actors[index].actor.target = Some(alternative);
                    return Ok(alternative == second);
                }
            }
            return Ok(target == second);
        }
        if lead.health <= 0 || other.health <= 0 {
            return Ok(other.health > 0);
        }
        let distance =
            |position| horizontal_distance(actor.position, position, &assets.resources.math);
        Ok(distance(other.position) < distance(lead.position))
    }
}
