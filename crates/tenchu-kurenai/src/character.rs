//! Character state shared by action processing and stage collision.
use crate::{Stage, collision::Hits, ground::Ground};
use glam::{Vec2, Vec3};
use tenchu_assets::kurenai::{Start, character::Definition, player::PlayerDefinition};

mod attachment;
mod bodies;
pub use attachment::Attachment;
mod floor;
mod guard;
pub use guard::Guard;
mod hanging;
mod landing;
mod ledge;
pub use ledge::Ledge;
mod walls;

#[derive(Debug, Copy, Clone, serde::Serialize, serde::Deserialize)]
pub enum GrabRecovery {
    FinishMotion,
    StandUp,
}

/// Only sequence command 52 ties a hand pose to the current action.
#[derive(Debug, Copy, Clone, Default, serde::Serialize, serde::Deserialize)]
pub enum HandPose {
    #[default]
    Free,
    Held,
    Release,
}

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Character {
    pub id: usize,
    pub position: Vec3,
    pub stage_position: Vec3,
    pub previous_stage_position: Vec3,
    pub rotation: Vec3,
    pub movement: Vec3,
    pub command_move: Option<i32>,
    pub command_angle: f32,
    pub command_speed: f32,
    pub command_damping: f32,
    pub body_offset: Vec3,
    pub radius: f32,
    pub height: f32,
    pub pitfall: bool,
    pub death_cause: u8,
    pub life: f32,
    pub previous_life: f32,
    pub wound: crate::wounds::Wound,
    pub maximum_life: f32,
    pub control_type: u8,
    pub model_resource: u16,
    pub think: u8,
    pub previous_think: u8,
    pub status: u16,
    pub status_time: i16,
    pub status_delay: i16,
    pub status_repeat: i16,
    pub rebound_facing: f32,
    pub drop_step: i16,
    pub drop_code: i16,
    pub target: Option<usize>,
    pub target_distance: f32,
    pub abilities: u32,
    pub can_carry: bool,
    pub poison_flags: u8,
    pub poison_owner: Option<usize>,
    pub poison_duration: i16,
    pub poison_interval: i16,
    pub power_time: i16,
    pub disguise_time: i16,
    pub alternate_grab: bool,
    pub offset_partner: Option<usize>,
    pub offset_action: i32,
    pub offset_release: i8,
    pub grab_recovery: Option<GrabRecovery>,
    pub paired_motion: u8,
    pub clash: crate::player::Clash,
    pub clash_frames: i16,
    pub communication_move: i16,
    pub hold_partner: Option<usize>,
    pub hold_frames: i16,
    pub hold_presses: i16,
    pub paired_combo: bool,
    pub behavior_state: u16,
    pub behavior_step: i16,
    pub item_evasion_cooldown: i32,
    pub chase_exempt: bool,
    pub kaiden_points: i16,
    pub guard: Guard,
    pub damage: crate::mission::Damage,
    pub strike: crate::combat::Strike,
    pub inventory: crate::items::Inventory,
    pub category: i16,
    pub definition: u16,
    pub selector: Option<u8>,
    pub collision_class: i8,
    pub last_hit: Option<usize>,
    pub hit_confirmed: u8,
    pub collision_flags: u16,
    pub ledge: Ledge,
    pub body_disabled: bool,
    pub body_radius: f32,
    pub attachment: Attachment,
    pub action: i32,
    pub previous_action: i32,
    pub hand_poses: [HandPose; 2],
    pub step: i16,
    pub time: i16,
    pub motion: i32,
    pub swim: crate::player::Swim,
    /// Initial stack byte if both the swim lookahead and map height miss.
    pub swim_attribute_fallback: u8,
    /// Initial stack byte if the first enemy water-edge probe misses.
    pub edge_attribute_fallback: u8,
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
    pub footstep_count: i8,
}

impl Character {
    pub fn player(start: Start, definition: &PlayerDefinition) -> Self {
        let mut inventory = crate::items::Inventory::default();
        inventory.equipped = match definition.hero {
            tenchu_assets::kurenai::player::Hero::Rin => 0x2762,
            tenchu_assets::kurenai::player::Hero::Ayame => 0x2763,
        };
        Self {
            inventory,
            can_carry: true,
            action: 1,
            action_flags2: 0x1003,
            behavior_state: 17,
            flags: 0x8000,
            ..Self::at(start, definition)
        }
    }

    pub(crate) fn at(start: Start, definition: &Definition) -> Self {
        let position = start.position.into();
        Self {
            position,
            stage_position: position,
            previous_stage_position: position,
            rotation: Vec3::Y * start.yaw,
            guard: Guard {
                enabled: definition.actions[29],
                duration: definition.guard_duration,
                cling_duration: definition.cling_duration,
                rate: definition.guard_rate,
                ..Default::default()
            },
            life: definition.life,
            previous_life: definition.life,
            maximum_life: definition.life,
            model_resource: definition.model,
            category: definition.category,
            definition: definition.id,
            collision_class: definition.collision_class,
            radius: definition.radius,
            body_radius: definition.radius,
            height: -definition.bottom,
            ..Self::default()
        }
    }

    pub fn command_move_on(&mut self, speed: f32, damping: f32, angle: f32) {
        self.command_move = Some(self.motion);
        self.command_speed = speed;
        self.command_damping = damping;
        self.command_angle = angle;
    }

    pub fn think(&mut self, state: u8) {
        self.previous_think = self.think;
        self.think = state;
    }

    pub fn change_action(&mut self, action: i32) {
        self.previous_action = self.action;
        self.set_action(action);
        for pose in &mut self.hand_poses {
            if matches!(pose, HandPose::Held) {
                *pose = HandPose::Release;
            }
        }
    }

    pub(crate) fn release_hands(&mut self, model: &mut crate::motion::Model) {
        for (pose, hand) in self.hand_poses.iter_mut().zip(&mut model.shapes[2..]) {
            if matches!(pose, HandPose::Release) {
                hand.set(0, 1.);
                *pose = HandPose::Free;
            }
        }
    }

    pub(crate) fn set_action(&mut self, action: i32) {
        self.swim = Default::default();
        self.action = action;
        self.alternate_grab = false;
        self.grab_recovery = None;
        self.step = 0;
        self.time = 0;
    }

    pub(crate) fn move_to_floor(
        &mut self,
        stage: &Stage,
        floor_tick: u32,
        actor: Option<(
            &mut crate::motion::Model,
            &mut crate::mission::Mission,
            &mut u16,
        )>,
    ) {
        self.action_flags &= !1;
        self.action_flags2 &= !0x21e000000000;
        self.stage_position = self.position + self.body_offset;
        let ground = Ground::new(stage);
        let mission = if let Some((model, m, camera)) = actor {
            if !self.paired_move(stage, &ground, model.translation, m, camera) {
                self.normal_move(stage, &ground, Some(model));
            }
            Some(m)
        } else {
            self.normal_move(stage, &ground, None);
            None
        };
        if self.action_flags & 0x80000004 == 0 {
            self.floor_on_ground(&stage.groups, &ground, floor_tick);
            if self.action_flags & 4 != 0
                && let Some(m) = mission
            {
                self.end_pair(m, false);
            }
        }
    }

    pub fn move_on_ground(&mut self, stage: &Stage) {
        self.move_to_floor(stage, 0, None);
        self.position = self.stage_position - self.body_offset;
    }
}

#[cfg(test)]
mod tests;
