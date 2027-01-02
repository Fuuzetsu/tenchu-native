//! Offline practice and read-only inspection of the live PSP actor roster.
use crate::{Game, data, field};
use glam::{Mat4, Vec3};
use tenchu_assets::Result;

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub enum Approach {
    #[default]
    Authored,
    Withdraw,
    Press,
    Defend,
    Flank,
    Hold,
}
#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub enum Patrol {
    #[default]
    Authored,
    Route,
    Stationary,
    Track,
}
#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct Orders {
    pub approach: Approach,
    pub patrol: Patrol,
    pub quick_turns: bool,
    pub sight: Option<u16>,
}
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Practice {
    pub invulnerable: bool,
    pub hidden: bool,
    pub sight: u16,
    pub active: bool,
    pub independent: bool,
    pub guards: Vec<Orders>,
    pub quick_dodge: bool,
    pub bonus: u16,
}
impl Default for Practice {
    fn default() -> Self {
        Self {
            invulnerable: false,
            hidden: false,
            sight: 100,
            active: false,
            independent: false,
            guards: Vec::new(),
            quick_dodge: false,
            bonus: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, serde::Serialize)]
pub struct Actor {
    pub slot: usize,
    pub id: i16,
    pub position: Vec3,
    pub center: Vec3,
    pub radius: f32,
    pub height: f32,
    pub health: f32,
    pub maximum: f32,
    pub yaw: f32,
    pub sight: f32,
    pub angle: f32,
    pub action: i32,
    pub mode: i8,
    pub reaction: u16,
    pub sees_player: bool,
    pub armor: bool,
}
#[derive(Clone, Copy)]
pub struct View {
    pub eye: Vec3,
    pub focus: Vec3,
    pub fov: f32,
    pub near: f32,
    pub far: f32,
}
impl View {
    pub fn matrix(self) -> Mat4 {
        let axes = Vec3::new(1., -1., -1.);
        Mat4::perspective_rh_gl(self.fov, 480. / 272., self.near, self.far)
            * Mat4::look_at_rh(self.eye * axes, self.focus * axes, Vec3::Y)
    }
    pub fn world(self) -> Mat4 {
        self.matrix() * Mat4::from_scale(Vec3::new(1., -1., -1.))
    }
}
impl Game {
    pub fn set_practice(&mut self, options: Practice) {
        self.practice = options;
    }
    pub fn view(&self) -> View {
        View {
            eye: self.vec3(data::viewEye),
            focus: self.vec3(data::viewFocus),
            fov: self.f32(data::fieldOfView),
            near: self.f32(data::viewNear),
            far: self.f32(data::viewFar),
        }
    }
    pub fn fires(&self) -> impl Iterator<Item = Vec3> + '_ {
        (0..10).filter_map(|i| {
            let burn = self.i32(data::burningTasks + 4 * i);
            if burn == 0
                || self.i16(data::burningActive + 2 * i) == 0
                || self.i16(burn + field::Burning_step) == 0
            {
                return None;
            }
            let p = self.vec3(burn + field::Burning_position);
            (p.is_finite() && p != Vec3::ZERO).then_some(p)
        })
    }
    pub fn blood_enabled(&self) -> bool {
        self.i8(data::profileData + field::SaveProfile_bloodEffects) != 0
    }
    pub fn mission_active(&self) -> bool {
        self.playing() && self.u32(data::gameFlags) & (1 << 31) == 0
    }
    pub(crate) fn actor_ptr(&self, slot: usize) -> Option<i32> {
        if !self.playing() {
            return None;
        }
        let p = if slot == 0 {
            self.i32(data::primaryPlayer)
        } else if slot
            <= self
                .i16(data::roster + field::ActorRoster_count)
                .clamp(0, 64) as usize
        {
            self.i32(data::roster + field::ActorRoster_actors + (slot as i32 - 1) * 4)
        } else {
            return None;
        };
        (p != 0 && self.i32(p + field::Actor_profile) != 0).then_some(p)
    }
    pub fn actor(&self, slot: usize) -> Option<Actor> {
        let p = self.actor_ptr(slot)?;
        let body = p + field::Actor_body;
        let profile = self.i32(p + field::Actor_profile);
        Some(Actor {
            slot,
            id: self.i16(p + field::Actor_id),
            position: self.vec3(p + field::Actor_position),
            center: self.vec3(body + field::Actor_collisionCenter)
                - Vec3::Y * self.f32(body + field::Actor_collisionOffset).abs() * 0.5,
            radius: self.f32(body + field::Actor_radius),
            height: self.f32(body + field::Actor_collisionOffset).abs(),
            health: self.f32(p + field::Actor_health),
            maximum: self.f32(p + field::Actor_maxHealth),
            yaw: self.f32(p + field::Actor_rotation + field::Vec4_y),
            angle: self.f32(profile + field::ActorProfile_sightYaw),
            sight: self.f32(profile + field::ActorProfile_sightRange)
                * f32::from(self.orders(p).sight.unwrap_or(self.practice.sight))
                / 100.,
            action: self.i32(p + field::Actor_action),
            mode: self.i8(p + field::Actor_mode),
            reaction: self.u16(p + field::Actor_reaction),
            sees_player: slot != 0
                && self.i16(p + field::Actor_awareness + field::PlayerAwareness_alert) > 0,
            armor: self.u16(p + field::Actor_modifiers) & 1 != 0,
        })
    }
    pub fn actors(&self) -> impl Iterator<Item = Actor> + '_ {
        (0..=64).filter_map(|i| self.actor(i))
    }
    fn target_actor(&self, slot: usize) -> Result<i32> {
        if self.menu_controls() || self.u32(data::missionRules) & 4 != 0 {
            return Err("Enter a solo mission and close the PSP pause menu first.".into());
        }
        self.actor_ptr(slot)
            .ok_or_else(|| "Actor is unavailable.".into())
    }
    pub fn refill_health(&mut self) -> Result<()> {
        let p = self.target_actor(0)?;
        if self.f32(p + field::Actor_health) < 1. {
            return Err("The player has already been defeated.".into());
        }
        self.recoverActorHealth(p, self.f32(p + field::Actor_maxHealth));
        Ok(())
    }
    pub fn set_armor(&mut self, on: bool) -> Result<()> {
        let flags = self.target_actor(0)? + field::Actor_modifiers;
        self.put_u16(flags, (self.u16(flags) & !1) | u16::from(on));
        Ok(())
    }
    pub fn move_actor(&mut self, slot: usize, mut point: Vec3, snap: bool) -> Result<()> {
        let p = self.target_actor(slot)?;
        if !point.is_finite() || point.abs().max_element() > 320000. {
            return Err("Position outside the coordinate range.".into());
        }
        let locals = self.locals(16);
        let temp = locals.at(0);
        self.defaultVector(temp);
        for (i, v) in point.to_array().into_iter().enumerate() {
            self.put_f32(temp + 4 * i as i32, v);
        }
        if snap {
            point.y = self.findGroundHeight(temp);
            if !point.y.is_finite() || point.y.abs() > 320000. {
                return Err("No ground at that point.".into());
            }
            self.put_f32(temp + field::Vec4_y, point.y);
        }
        let center = p + field::Actor_body + field::Actor_collisionCenter;
        let offset = self.vec3(center) - self.vec3(p + field::Actor_position);
        self.placeActor(p, temp, self.f32(p + field::Actor_rotation + field::Vec4_y));
        for (i, v) in (point + offset).to_array().into_iter().enumerate() {
            self.put_f32(center + 4 * i as i32, v);
        }
        self.put_f32(p + field::Actor_velocityY, 0.);
        Ok(())
    }
    pub fn defeat(&mut self, slot: usize) -> Result<()> {
        let p = self.target_actor(slot)?;
        if slot == 0 {
            return Err("Choose another actor first.".into());
        }
        let health = self.f32(p + field::Actor_health);
        if health < 1. {
            return Err("This actor is already defeated.".into());
        }
        // An explicit practice kill bypasses the next-hit, damage and nonlethal guards.
        let flags = p + field::Actor_damageFlags;
        let saved = self.u8(flags);
        self.put_u8(flags, saved & !(32 | 128));
        self.put_u32(
            p + field::Actor_flags,
            self.u32(p + field::Actor_flags) & !2,
        );
        let fatal = self.applyHitDamage(p, health * 4., 0, 32);
        self.put_u8(flags, saved);
        if fatal == 0 {
            return Err("Could not defeat this actor.".into());
        }
        Ok(())
    }
    pub fn inventory(&self) -> Vec<(i16, u8)> {
        let Some(p) = self.actor_ptr(0) else {
            return Vec::new();
        };
        let inv = p + field::Actor_inventory;
        (0..self.u8(inv + field::Inventory_count).min(7))
            .map(|i| {
                let item = inv + field::Inventory_items + i32::from(i) * 4;
                (
                    self.i16(item + field::ItemStack_id),
                    self.u8(item + field::ItemStack_quantity),
                )
            })
            .collect()
    }
    pub fn set_quantity(&mut self, id: i16, quantity: u8) -> Result<()> {
        let inv = self.target_actor(0)? + field::Actor_inventory;
        let slot = if let Some(i) = self.inventory().iter().position(|(i, _)| *i == id) {
            i
        } else {
            if quantity == 0 {
                return Ok(());
            }
            let n = self.u8(inv + field::Inventory_count);
            if !(0x2710..=0x2787).contains(&id)
                || n >= 7
                || self.canAddItem(
                    i32::from(id),
                    inv,
                    i32::from(self.player_character().unwrap_or(0)),
                ) != 1
                || self.addItem(i32::from(id), inv, i32::from(quantity.min(25))) != 1
            {
                return Err("There is no room for this item in the current loadout.".into());
            }
            usize::from(n)
        };
        let count = inv + field::Inventory_items + slot as i32 * 4 + field::ItemStack_quantity;
        self.put_u8(count, quantity.clamp(1, 25));
        if quantity == 0 {
            self.removeItem(i32::from(id), inv);
        }
        Ok(())
    }
}

impl Game {
    /// As in mesh_height, each collision face holds three Vec4s and a normal.
    pub fn terrain(&self, mut emit: impl FnMut([Vec3; 3], u32)) {
        if !self.playing() {
            return;
        }
        let mut seen = std::collections::HashSet::new();
        let cells = self.i32(data::cells);
        for index in 0..i32::from(self.i16(data::cellCount)) {
            let mut mesh = self.i32(cells + 4 * index);
            while mesh != 0 && seen.insert(mesh) {
                if self.u8(mesh + field::MeshBounds_group) & 16 == 0 {
                    let faces = self.i32(mesh + field::MeshBounds_triangles);
                    for i in 0..i32::from(self.u16(mesh + field::MeshBounds_count)) {
                        let triangle = faces + i * 64;
                        let tags = self.u32(triangle + field::Triangle_tags);
                        let vertices = [0, 16, 32].map(|offset| self.vec3(triangle + offset));
                        if vertices
                            .iter()
                            .all(|v| v.is_finite() && v.abs().max_element() < 1e6)
                        {
                            emit(vertices, tags);
                        }
                    }
                }
                mesh = self.i32(mesh + field::MeshBounds_next);
            }
        }
    }
}
impl Game {
    pub fn contacts(&self) -> Vec<(u8, Vec3)> {
        self.display.contacts.borrow().clone()
    }
    pub fn joint(&self, slot: usize, index: usize) -> Option<Mat4> {
        let m = self.actor_ptr(slot)? + field::Actor_model;
        let joints = self.i32(m + field::ActorModel_joints);
        if joints == 0 || index >= usize::from(self.u8(m + field::ActorModel_jointCount)).min(29) {
            return None;
        }
        let p = joints + index as i32 * 272 + field::ModelJoint_transform;
        let pose = self.matrix(p);
        pose.is_finite().then_some(pose)
    }
    pub fn bleed(&mut self, amount: u16) {
        if !self.practice.invulnerable
            && let Some(actor) = self.actor_ptr(0)
        {
            let hp = actor + field::Actor_health;
            if self.f32(hp) > 1. {
                self.put_f32(hp, (self.f32(hp) - f32::from(amount)).max(1.));
            }
        }
    }
}

impl Game {
    pub fn lobby_status(&self) -> Option<(i32, i32, bool)> {
        let task = self.task(data::updateNetworkMenu)?;
        Some((
            self.i32(task + field::NetworkMenu_page),
            self.i32(task + field::NetworkMenu_step),
            (0..6).any(|i| self.u8(data::lobbyPeers + field::NetworkPeer_address + i) != 0),
        ))
    }
}

impl Game {
    pub fn attacker(&self, slot: usize) -> Option<usize> {
        let actor = self.actor_ptr(slot)?;
        let owner = self.i32(actor + field::Actor_hitOwner);
        (0..=64).find(|&slot| self.actor_ptr(slot) == Some(owner))
    }
    pub fn blade(&self, slot: usize) -> Option<[Vec3; 2]> {
        let actor = self.actor_ptr(slot)?;
        let equipment = self.i32(actor + field::Actor_equipment);
        if equipment == 0 {
            return None;
        }
        let p = equipment + field::ActorEquipment_current;
        let blade = [field::BladeSegment_start, field::BladeSegment_end]
            .map(|offset| self.vec3(p + offset));
        (blade[0].distance_squared(blade[1]) > 1.).then_some(blade)
    }
    pub fn remove_actor(&mut self, slot: usize) -> Result<()> {
        let p = self.target_actor(slot)?;
        if slot == 0 || self.isPlayer(p) != 0 {
            return Err("Choose a non-player actor.".into());
        }
        self.queueEnemyRemoval(p);
        Ok(())
    }
}

// Choose from the existing PSP reaction table. Movement, ledge checks,
// hit detection, animations and turn rates stay in the retail handlers.
impl Game {
    pub(crate) fn orders(&self, p: i32) -> Orders {
        if self.practice.guards.is_empty() {
            return Orders::default();
        }
        let slot = usize::from(self.u16(p + field::Actor_instanceId)) + 1;
        let slot = if self.actor_ptr(slot) == Some(p) {
            Some(slot)
        } else {
            (1..self.practice.guards.len().min(65)).find(|&i| self.actor_ptr(i) == Some(p))
        };
        slot.and_then(|i| self.practice.guards.get(i))
            .copied()
            .unwrap_or_default()
    }
    pub(crate) fn combat_choice(&self, p: i32, original: i32) -> i32 {
        let choice = self.orders(p).approach;
        if matches!(choice, Approach::Authored) || !(0..=6).contains(&original) {
            return original;
        }
        let distance = self.f32(p + field::Actor_targetDistance);
        let close = self.f32(self.i32(p + field::Actor_profile) + field::ActorProfile_closeRange);
        match choice {
            Approach::Withdraw => 2,
            Approach::Press => {
                if distance <= close {
                    12
                } else {
                    1
                }
            }
            Approach::Flank => {
                if distance < close * 2. {
                    3
                } else {
                    original
                }
            }
            Approach::Defend => {
                if distance <= close {
                    2
                } else {
                    0
                }
            }
            Approach::Hold => {
                if distance <= close {
                    12
                } else {
                    0
                }
            }
            Approach::Authored => original,
        }
    }
    pub(crate) fn patrol_input(&self, actor: i32) -> Option<u32> {
        match self.orders(actor).patrol {
            Patrol::Authored | Patrol::Route => None,
            Patrol::Stationary => Some(0),
            Patrol::Track => {
                let player = self.actor_ptr(0)?;
                let d = self.vec3(player + field::Actor_position)
                    - self.vec3(actor + field::Actor_position);
                let yaw = self.wrapAngle(self.bearing(d.x, d.z) + std::f32::consts::PI);
                let difference =
                    self.wrapAngle(yaw - self.f32(actor + field::Actor_rotation + field::Vec4_y));
                Some(if difference.abs() < 0.1 {
                    0
                } else {
                    self.turnInputForYaw(actor, yaw) as u32
                })
            }
        }
    }
}
