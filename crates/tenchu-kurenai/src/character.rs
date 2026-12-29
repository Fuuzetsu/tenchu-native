//! Character state shared by action processing and stage collision.
use crate::{Stage, collision::Hits, ground::Ground};
use glam::{Vec2, Vec3};
use tenchu_assets::kurenai::{Start, player::PlayerDefinition};

mod attachment;
pub use attachment::Attachment;
mod floor;
mod hanging;
mod landing;
mod ledge;
pub use ledge::Ledge;
mod walls;

#[derive(Debug, Default)]
pub struct Character {
    pub position: Vec3,
    pub stage_position: Vec3,
    pub previous_stage_position: Vec3,
    pub rotation: Vec3,
    pub movement: Vec3,
    pub body_offset: Vec3,
    pub radius: f32,
    pub height: f32,
    pub life: f32,
    pub strike: crate::combat::Strike,
    pub collision_flags: u16,
    pub ledge: Ledge,
    pub body_radius: f32,
    pub attachment: Attachment,
    pub action: i32,
    pub previous_action: i32,
    pub step: i16,
    pub time: i16,
    pub motion: i32,
    pub action_flags: u64,
    pub action_flags2: u64,
    pub flags: u32,
    pub wall_normal: Vec3,
    pub wall_push: Vec2,
    pub contact_position: Vec3,
    pub floor_contact: Vec3,
    pub ceiling_height: f32,
    pub background_hit: Hits,
    pub ground_type: u8,
}

impl Character {
    pub fn player(start: Start, definition: &PlayerDefinition) -> Self {
        let position = start.position.into();
        Self {
            position,
            stage_position: position,
            previous_stage_position: position,
            rotation: Vec3::Y * start.yaw,
            life: definition.life,
            radius: definition.radius,
            body_radius: definition.radius,
            height: -definition.bottom,
            action: 1,
            action_flags2: 0x1003,
            flags: 0x8000,
            ..Self::default()
        }
    }

    pub fn change_action(&mut self, action: i32) {
        self.previous_action = self.action;
        self.action = action;
        self.step = 0;
        self.time = 0;
    }

    pub(crate) fn move_to_floor(
        &mut self,
        stage: &Stage,
        model: Option<&mut crate::motion::Model>,
    ) {
        self.action_flags &= !1;
        self.action_flags2 &= !0x21e000000000;
        self.stage_position = self.position + self.body_offset;
        let ground = Ground::new(stage);
        self.normal_move(stage, &ground, model);
        if self.action_flags & 0x80000004 == 0 {
            self.floor_on_ground(&stage.groups, &ground);
        }
    }

    pub fn move_on_ground(&mut self, stage: &Stage) {
        self.move_to_floor(stage, None);
        self.position = self.stage_position - self.body_offset;
    }
}

#[cfg(test)]
mod tests;
