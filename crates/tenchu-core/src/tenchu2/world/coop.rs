//! Native two-player missions use GAME.EXE's two player programs. Keep one
//! actor list and one update order, switching only the per-hero working state.
use super::{Assets, World, controls::Controls};
use crate::{
    Result,
    tenchu2::{camera::Camera, horizontal_distance, items::aim::Aim, physics::Water},
};
use std::mem::swap;

#[derive(Clone, Debug, serde::Serialize)]
pub struct Partner {
    pub index: usize,
    controls: Controls,
    camera: Camera,
    aim: Aim,
    water: Water,
    tracking: Option<usize>,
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
            controls: Controls {
                camera_actor: index,
                ..self.controls.clone()
            },
            camera: Camera::new(&assets.camera),
            aim: Default::default(),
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
        swap(&mut self.water, &mut other.water);
        swap(&mut self.tracking, &mut other.tracking);
    }

    pub(super) fn follows_partner(&self, index: usize, assets: &Assets) -> bool {
        let Some(partner) = &self.partner else {
            return false;
        };
        if index == 0 || index == partner.index {
            return index == partner.index;
        }
        let actor = &self.actors[index].actor;
        let other = &self.actors[partner.index].actor;
        let lead = &self.actors[0].actor;
        if lead.health <= 0 || other.health <= 0 {
            return other.health > 0;
        }
        if let Some(target) = actor.target
            && (target == 0 || target == partner.index)
        {
            return target == partner.index;
        }
        let distance =
            |position| horizontal_distance(actor.position, position, &assets.resources.math);
        distance(other.position) < distance(lead.position)
    }
}
