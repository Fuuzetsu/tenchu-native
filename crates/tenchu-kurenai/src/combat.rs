//! Attack state shared by the character tasks and collision pass.
use crate::character::Character;
use glam::Vec3;
use std::collections::BTreeMap;
use tenchu_assets::kurenai::motion::BONES;
use tenchu_assets::{Result, kurenai::sequence::Attack};

mod contacts;
mod registry;
pub use registry::Registry;
mod shapes;
pub mod weapon;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Pose {
    pub status: u16,
    pub guard_mode: u16,
    pub poisoned: bool,
    pub weapon_flags: u16,
    pub height: f32,
    pub body_bottom: f32,
    pub world_bounds: [Vec3; 2],
    /// Stage rotation and the post-motion object heading can differ during a turn.
    pub rotation: Vec3,
    pub object_yaw: f32,
    pub angles: Vec3,
    pub grab_delay: i16,
    pub translation: Vec3,
    pub bones: [glam::Mat4; BONES],
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Combat {
    pub attack_id: u16,
    pub power_up: u8,
    pub targets: Vec<Opponent>,
    // The checkpoint stores divergent activity counts in the partner record.
    #[serde(skip)]
    pub(crate) rooms: crate::coop::RoomHolds,
    pub poses: BTreeMap<usize, Pose>,
    pub players: [Option<Opponent>; 2],
    pub breakables: Vec<Opponent>,
    pub spikes: Vec<Opponent>,
    pub corpses: Registry<64>,
    // Removing a hit-list node doesn't invalidate pointers from projectiles or poison.
    #[serde(rename = "fallen")]
    pub(crate) off_list: BTreeMap<usize, Opponent>,
    // Partner::selected restores both slots before a tick can be saved.
    #[serde(skip)]
    partner_selected: bool,
    range: [f32; 2],
}

impl Default for Combat {
    fn default() -> Self {
        Self {
            attack_id: 0,
            power_up: 0,
            players: [None; 2],
            targets: Vec::new(),
            rooms: Default::default(),
            poses: BTreeMap::new(),
            breakables: Vec::new(),
            spikes: Vec::new(),
            corpses: Default::default(),
            off_list: BTreeMap::new(),
            partner_selected: false,
            range: [300.0, 200.0],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Opponent {
    pub id: usize,
    pub category: i16,
    pub definition: u16,
    pub motion: i32,
    pub action: i32,
    pub offset_action: i32,
    pub step: i16,
    pub clash_presses: i16,
    pub model_resource: u16,
    pub item_flags: u32,
    pub position: Vec3,
    pub stage_position: Vec3,
    pub radius: f32,
    pub life: f32,
    pub flags: u32,
    pub priority: u8,
    pub yaw: f32,
    pub action_flags: u64,
    pub action_flags2: u64,
    pub abilities: u32,
    pub velocity: Vec3,
    pub effect_position: Vec3,
    pub body: Hit,
    pub strike: Strike,
    pub last_hit: Option<usize>,
    pub hit_confirmed: u8,
    pub collision_flags: u16,
    pub attack_filter: u8,
    pub owner: Option<usize>,
    pub chase_exempt: bool,
    pub spikes: [Option<usize>; 4],
}

pub(crate) fn human_category(category: i16) -> bool {
    matches!(category,100..10000|1..4)
}

impl Opponent {
    pub fn human(&self) -> bool {
        human_category(self.category)
    }
}

impl Combat {
    /// Restrict acquisition to the enemies the hero would see on the
    /// single-player hit list. Existing links still address the shared list.
    pub(crate) fn targets_for(&self, player: usize) -> impl Iterator<Item = &Opponent> {
        self.targets
            .iter()
            .filter(move |t| self.rooms.can_target(player, t.id))
    }

    /// The first co-op callback can change a guard's action a field before
    /// either actor installs its offset link. Do not let a second selector
    /// replace the pair or write its escape lock during that interval.
    pub(crate) fn pair_unavailable(&self, player: usize, index: usize) -> bool {
        let t = &self.targets[index];
        !self.rooms.can_target(player, t.id)
            || self.players[1].is_some() && matches!(t.action, 0x42..=0x47 | 0x4a)
    }

    pub fn near_target(&self, position: Vec3, mut range_squared: f32) -> Option<&Opponent> {
        let mut nearest = None;
        for o in self.players.iter().flatten().chain(&self.targets) {
            if !o.human() || o.definition == 0x33 || o.life < 1. {
                continue;
            }
            let d = (o.stage_position - position).length_squared();
            if d < range_squared {
                nearest = Some(o);
                range_squared = d;
            }
        }
        nearest
    }

    pub fn target(&self, id: Option<usize>) -> Option<&Opponent> {
        let id = id?;
        self.targets.iter().find(|target| target.id == id)
    }

    pub(crate) fn partner(&self, id: usize) -> Option<&Opponent> {
        self.object(Some(id)).or_else(|| self.retained(id))
    }

    pub(crate) fn corpse(&self, id: usize) -> Option<&Opponent> {
        self.retained(id).filter(|c| c.life < 1.)
    }

    fn retained(&self, id: usize) -> Option<&Opponent> {
        // Pairs, attachments, death and retirement can outlast the hit entry.
        self.poses.get(&id)?;
        self.off_list.get(&id)
    }

    pub(crate) fn switch_players(&mut self) {
        self.players.swap(0, 1);
        self.partner_selected = !self.partner_selected;
    }

    // LifeSet and enemyHitPadActuate compare with glbPlayer. Even when both
    // heroes leave the hit list, their traps can still land in either task.
    pub(crate) fn player_owners(&self) -> [Option<usize>; 2] {
        std::array::from_fn(|slot| {
            let id = slot ^ usize::from(self.partner_selected);
            self.players[slot]
                .as_ref()
                .or_else(|| self.off_list.get(&id))
                .map(|p| p.id)
        })
    }

    pub(crate) fn damage_owner(&self, id: Option<usize>) -> Option<&Opponent> {
        let id = id?;
        self.object(Some(id)).or_else(|| self.off_list.get(&id))
    }

    pub(crate) fn damage_owner_mut(&mut self, id: Option<usize>) -> Option<&mut Opponent> {
        let id = id?;
        if self.off_list.contains_key(&id) {
            self.off_list.get_mut(&id)
        } else {
            self.object_mut(Some(id))
        }
    }

    pub(crate) fn object_yaw(&self, object: &Opponent) -> f32 {
        self.poses
            .get(&object.id)
            .map_or(object.yaw, |pose| pose.object_yaw)
    }

    pub fn object(&self, id: Option<usize>) -> Option<&Opponent> {
        let id = id?;
        self.players
            .iter()
            .flatten()
            .chain(&self.targets)
            .chain(&self.breakables)
            .chain(&self.spikes)
            .find(|o| o.id == id)
    }

    pub(crate) fn partner_mut(&mut self, id: usize) -> Option<&mut Opponent> {
        if self.retained(id).is_some() {
            self.off_list.get_mut(&id)
        } else {
            self.object_mut(Some(id))
        }
    }

    pub fn object_mut(&mut self, id: Option<usize>) -> Option<&mut Opponent> {
        let id = id?;
        self.players
            .iter_mut()
            .flatten()
            .chain(&mut self.targets)
            .chain(&mut self.breakables)
            .chain(&mut self.spikes)
            .find(|o| o.id == id)
    }

    pub fn next_id(&mut self) -> u16 {
        self.attack_id = self.attack_id.wrapping_add(1);
        if self.attack_id >= 50000 {
            self.attack_id = 0;
        }
        self.attack_id
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Hit {
    #[default]
    None,
    Vector {
        start: Vec3,
        end: Vec3,
        radius: f32,
    },
    Sphere {
        center: Vec3,
        radius: f32,
    },
    Cylinder {
        center: Vec3,
        offset: Vec3,
        radius: f32,
        height: f32,
    },
    Box {
        center: Vec3,
        extent: Vec3,
    },
}

#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Strike {
    pub slots: [Option<Attack>; 2],
    pub hits: [Hit; 2],
    pub damage: f32,
    pub flags: u32,
    pub impact_time: i16,
    pub id: u16,
    pub hit_object: Option<usize>,
}

impl Strike {
    pub fn active(&self) -> bool {
        self.slots.iter().flatten().any(|a| a.shape as i8 != 0)
    }

    pub fn disable(&mut self, slot: i32) -> Result<()> {
        *self
            .slots
            .get_mut(slot as usize)
            .ok_or("Invalid Kurenai attack slot")? = None;
        Ok(())
    }
}

impl Character {
    pub fn attack_on(&mut self, attack: Attack, combat: &mut Combat, weapon: u16) -> Result<()> {
        let slot = self
            .strike
            .slots
            .get_mut(attack.slot as usize)
            .ok_or("Invalid Kurenai attack slot")?;
        let mut flags = attack.flags;
        let mut factor = 1.0;
        for (mask, boost) in [(2, 2.4), (4, 1.5), (0x40, 1.25), (0x100, 1.25)] {
            if self.status & mask != 0 {
                factor *= boost;
            }
        }
        if flags & 0x3f == 1 && weapon == 4 {
            flags |= 0x40000;
            factor *= 0.6;
        }
        let mut damage = f32::from(attack.damage);
        if self.control_type == 0 {
            if self.abilities & 0x200 != 0 && self.motion == 0x5d {
                flags = (flags & !0x40) | 0x380;
            }
            if combat.power_up & 1 != 0 {
                damage = 1000.0;
            }
        }
        self.collision_flags |= 4;
        self.strike.flags = flags;
        self.strike.damage = damage * factor;
        self.strike.impact_time = attack.impact << 3;
        self.strike.id = combat.next_id();
        *slot = Some(attack);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn swing(slot: i16) -> Attack {
        Attack {
            slot,
            shape: slot + 1,
            radius: 0,
            height: 0,
            damage: 8,
            impact: 20,
            offset: [0; 3],
            flags: 0x9041,
            bones: [0; 2],
        }
    }

    #[test]
    fn the_second_hand_replaces_damage_and_id_for_both_slots() {
        let mut c = Character {
            motion: 0x5d,
            ..Default::default()
        };
        let mut combat = Combat {
            attack_id: 49998,
            power_up: 1,
            ..Default::default()
        };
        c.status = 4;
        c.abilities = 0x200;
        c.attack_on(swing(0), &mut combat, 4).unwrap();
        assert_eq!(
            (c.strike.id, c.strike.flags, c.strike.impact_time),
            (49999, 0x49381, 160)
        );
        assert!((c.strike.damage - 900.0).abs() < 0.0001);
        c.status = 0;
        c.control_type = 1;
        c.attack_on(swing(1), &mut combat, 2).unwrap();
        assert_eq!(
            (c.strike.id, c.strike.flags, c.strike.damage),
            (0, 0x9041, 8.0)
        );
        c.strike.disable(1).unwrap();
        assert!(c.strike.active());
        assert_eq!(c.strike.id, 0);
        assert_eq!(c.collision_flags & 4, 4);
    }
}
