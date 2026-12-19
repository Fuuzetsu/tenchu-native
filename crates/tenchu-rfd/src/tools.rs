//! Mission inspection and optional edits. Edits run between ticks so opening
//! the panel never consumes input or advances a paused animation.
use crate::{
    AnimationClock, Game,
    host::{Memory, op},
};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
mod stow;
mod weapons;
use tenchu_assets::{ReadAt, Result};
pub use weapons::Weapon;

/// New gun effects and live spark segments on the latest logic tick, in Xbox stage coordinates.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Gunfire {
    Muzzle { position: Vec3, direction: Vec3 },
    Impact { position: Vec3, body: bool },
    Spark { head: Vec3, tail: Vec3, alpha: u8 },
}

/// Water effects that started on the latest logic tick.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum WaterContact {
    Ripple { position: Vec3, wide: bool },
    Spray { position: Vec3, spread: bool },
    FineSpray { position: Vec3 },
    StandingSpray { position: Vec3 },
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Actor {
    pub slot: i32,
    pub id: i32,
    pub category: i32,
    pub model: i32,
    pub position: [f32; 3],
    pub heading: f32,
    pub radius: f32,
    pub height: f32,
    pub health: f32,
    pub maximum: f32,
    pub flags: u32,
    pub state: u32,
    pub combat: u32,
    pub action: i32,
    pub animation: i32,
    pub phase: i32,
    /// Action phase timer. See [Game::actor_animation] for the clip frame.
    pub frame: i32,
    pub behavior: i32,
    pub alert: i32,
    pub sight: f32,
    pub horizontal_fov: f32,
    pub vertical_fov: f32,
    pub home: [f32; 3],
    pub target: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Tweaks {
    pub executions: tenchu_core::game::executions::Settings,
    pub execution_animations: Option<crate::campaign::Hero>,
    /// Read at the next stage load, independently of costume and voice.
    pub movesets: [Option<crate::campaign::Hero>; 2],
    pub god_mode: bool,
    pub armor: Option<bool>,
    pub stealth: bool,
    pub keep_active: bool,
    pub strict_corpse_sight: bool,
    pub attack_assist: bool,
    pub back_special: bool,
    pub subtitles: tenchu_assets::darkness::events::Subtitles,
    pub circle_action: tenchu_core::input::CircleAction,
    pub guard_controls: bool,
    pub guard_draw: bool,
    pub unarmed_guard: bool,
    pub multi_target_attacks: bool,
    pub independent_attacks: bool,
    pub quick_shuriken_dodge: bool,
    pub alternate_death_chance: u16,
    pub dismemberment: tenchu_core::game::dismemberment::Settings,
    pub bleeding: tenchu_core::game::bleeding::Settings,
    pub sheathing: tenchu_core::game::sheathing::Settings,
    pub behavior: tenchu_core::ai::profiles::Settings,
    pub reinforcement_call: tenchu_core::roster::ReinforcementCall,
    pub reinforcement_limit: u16,
    pub damage_escalation: tenchu_core::ai::escalation::Settings,
    pub sight_percent: u16,
    /// Optional run threshold as a percentage of the Xbox stick travel outside the dead zone.
    pub walk_threshold: Option<u16>,
    /// Front, left and right for Rikimaru, then Ayame. None reads the script thresholds.
    pub stealth_heads: Option<[u16; 6]>,
    pub fixed_items: Option<Loadout>,
}

impl Default for Tweaks {
    fn default() -> Self {
        Self {
            executions: Default::default(),
            execution_animations: None,
            movesets: [None; 2],
            god_mode: false,
            armor: None,
            stealth: false,
            keep_active: false,
            strict_corpse_sight: false,
            attack_assist: false,
            back_special: false,
            subtitles: Default::default(),
            circle_action: Default::default(),
            guard_controls: false,
            guard_draw: false,
            unarmed_guard: true,
            multi_target_attacks: false,
            independent_attacks: false,
            quick_shuriken_dodge: false,
            alternate_death_chance: 0,
            dismemberment: Default::default(),
            bleeding: Default::default(),
            sheathing: Default::default(),
            behavior: Default::default(),
            reinforcement_call: Default::default(),
            reinforcement_limit: 0,
            damage_escalation: Default::default(),
            sight_percent: 100,
            walk_threshold: None,
            stealth_heads: None,
            fixed_items: None,
        }
    }
}

// Normal player consumables with dispatch entries in stage/item_callbacks.cpp.
// Leave the grappling hook, special mission items and weapon swaps alone.
pub const EQUIPMENT: [(usize, &str); 30] = [
    (1, "Iron spike"),
    (2, "Retrieving hook"),
    (3, "Healing potion"),
    (4, "Antidote"),
    (5, "Shuriken"),
    (6, "Needle"),
    (7, "Blowpipe"),
    (8, "Caltrop"),
    (9, "Grenade"),
    (10, "Mine"),
    (11, "Smoke bomb"),
    (12, "Poisoned rice"),
    (13, "Colored rice"),
    (14, "Strength potion"),
    (15, "Karyu scroll"),
    (17, "Camouflage scroll"),
    (18, "Fire arrow"),
    (20, "Disguise"),
    (23, "Spread shot"),
    (24, "Dog whistle"),
    (25, "Magazine"),
    (26, "Bamboo gun"),
    (27, "Spread shot (27)"),
    (29, "Disguise (29)"),
    (30, "Pinwheel"),
    (41, "Trap"),
    (42, "Fireworks"),
    (43, "Charm"),
    (58, "Longevity potion"),
    (59, "Flash bomb"),
];
pub type Loadout = [Option<u8>; EQUIPMENT.len()];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Edit {
    kind: u32,
    slot: i32,
    position: [f32; 3],
    heading: f32,
    end: [f32; 3],
    items: [u8; 60],
    launch: [u8; 4],
}

#[derive(Clone, Copy, Debug)]
pub struct Character {
    pub model: usize,
    pub serial: i32,
    pub player: bool,
    pub health: f32,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Foot {
    pub actor: usize,
    pub joint: usize,
    pub model: u16,
    pub position: Vec3,
    pub forward: Vec3,
}

impl Foot {
    fn collect(out: &mut Vec<Self>, ram: &Memory<'_>, actor: u32, frame: u32) -> Result<()> {
        let model = actor + 160;
        if actor == 0
            || ram.read::<u32>(model + 40)? == 0
            || ram.read::<u16>(model + 362)? <= 30
            || frame.wrapping_sub(ram.read::<u32>(model + 376)?) > 1
        {
            return Ok(());
        }
        let (x, z) = ram.read::<f32>(model + 132)?.sin_cos();
        let id = ram.read::<u16>(model + 216)?;
        for joint in [25, 30] {
            out.push(Self {
                actor: actor as usize,
                model: id,
                joint: joint as usize,
                position: crate::model::joint(ram, model, joint)?,
                forward: Vec3::new(x, 0., z),
            });
        }
        Ok(())
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Sample {
    model: usize,
    serial: i32,
    clock: AnimationClock,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Tools {
    pub(crate) challenge: Option<Box<crate::challenge::Active>>,
    pub(crate) tweaks: Tweaks,
    pub(crate) actors: Vec<Actor>,
    pub(crate) arrivals: std::collections::BTreeMap<u16, [f32; 3]>,
    feet: Vec<Foot>,
    separations: Vec<crate::Separation>,
    samples: Vec<Option<Sample>>,
    heroes: [crate::campaign::Hero; 2],
    weapons: Vec<Weapon>,
    pub death_poses: [crate::model::motion::death::Choice; 2],
    pub stances: [stow::Stance; 2],
    pub wounds: [crate::wounds::Wound; 2],
    pub guards: crate::enemy::encounters::Guards,
    pub sightings: Vec<Option<crate::Sighting>>,
    pub event: crate::EventState,
    fixed: u64,
    #[serde(skip)]
    pub edit: Option<Edit>,
    pub error: Option<String>,
    hit: Option<[f32; 3]>,
}

impl Tweaks {
    pub(crate) fn sight_range(&self, range: f32) -> f32 {
        match self.sight_percent {
            100 => range,
            percent => range * (f32::from(percent.min(400)) * 0.01),
        }
    }
}

impl Tools {
    pub fn keep_item(&self, id: i16) -> bool {
        (0..60).contains(&id)
            && (self.fixed & (1 << id) != 0
                || self
                    .challenge
                    .as_ref()
                    .is_some_and(|challenge| challenge.rules.unlimited(id)))
    }

    pub fn request(
        &mut self,
        ram: &mut Memory<'_>,
        op: u32,
        [address, b, c, d]: [u32; 4],
        axes: crate::math::Matrix,
    ) -> Result<u32> {
        let t = self.tweaks;
        let options = [i32::from(t.stealth), i32::from(t.keep_active)];
        match op {
            op::Tweaks if b as usize == size_of_val(&options) => {
                ram.write(address, bytemuck::bytes_of(&options))?
            }
            op::Edit if b as usize == size_of::<Edit>() => ram.write(
                address,
                bytemuck::bytes_of(self.edit.as_ref().ok_or("No RFD edit pending")?),
            )?,
            op::Intersection => self.hit = Some(ram.read(address)?),
            op::Rejected => self.error = Some(ram.string(address)?),
            op::Feet => {
                let mut sample = |actor: u32| -> Result<()> {
                    self.samples.push(if actor == 0 {
                        None
                    } else {
                        Some(Sample {
                            serial: ram.read(actor + 948)?,
                            model: ram.read::<u32>(actor + 160 + 384)? as usize,
                            clock: AnimationClock::read(ram, actor)?,
                        })
                    });
                    crate::Separation::collect(&mut self.separations, ram, actor, axes)
                };
                for (i, (hero, actor)) in self
                    .heroes
                    .iter_mut()
                    .zip(ram.read::<[u32; 2]>(address)?)
                    .enumerate()
                {
                    if actor != 0 {
                        *hero = crate::campaign::Hero::ALL[crate::actors::hero(ram, actor)?];
                    }
                    sample(actor)?;
                    Foot::collect(&mut self.feet, ram, actor, c)?;
                    Weapon::collect(&mut self.weapons, ram, actor, Some(i))?;
                }
                for actor in &self.actors {
                    let ptr = ram.read::<u32>(b + 4 * actor.slot as u32)?;
                    sample(ptr)?;
                    Weapon::collect(&mut self.weapons, ram, ptr, None)?;
                    if actor.health > 0. {
                        Foot::collect(&mut self.feet, ram, ptr, c)?;
                    }
                }
            }
            op::Actors
                if b <= u32::from(crate::ACTOR_SLOTS) && c as usize == size_of::<Actor>() =>
            {
                self.event = ram.read(d)?;
                let data = ram.bytes(address, (b * c) as usize)?;
                self.actors.clear();
                self.feet.clear();
                self.separations.clear();
                self.samples.clear();
                self.heroes = Default::default();
                self.weapons.clear();
                let mut present = 0u128;
                for record in data.chunks_exact(c as usize) {
                    let mut actor: Actor = bytemuck::pod_read_unaligned(record);
                    actor.sight = t.sight_range(actor.sight);
                    present |= 1u128 << actor.slot;
                    self.actors.push(actor);
                }
                self.guards.retain(present);
                for (slot, observation) in self.sightings.iter_mut().enumerate() {
                    if present & (1u128 << slot) == 0 {
                        *observation = None;
                    }
                }
            }
            _ => return Err("Mismatched RFD tool interface".into()),
        }
        Ok(0)
    }
}

impl<S: ReadAt> Game<S> {
    pub fn sound_triggers(&self) -> impl Iterator<Item = crate::SoundTrigger> + '_ {
        self.host.ambience.triggers()
    }

    /// Player slots followed by the current actor roster, including corpses.
    pub fn characters(&self) -> impl Iterator<Item = Character> + '_ {
        let players = self.state().players.iter().map(|p| (true, p.health));
        let enemies = self.actors().iter().map(|a| (false, a.health));
        self.host
            .tools
            .samples
            .iter()
            .zip(players.chain(enemies))
            .filter_map(|(sample, (player, health))| {
                let sample = sample.as_ref()?;
                let model = sample.model;
                (model != 0).then_some(Character {
                    serial: sample.serial,
                    model,
                    player,
                    health,
                })
            })
    }

    pub fn player_animation(&self, player: usize) -> Option<AnimationClock> {
        self.state().players.get(player)?;
        Some(self.host.tools.samples.get(player)?.as_ref()?.clock)
    }

    pub fn actor_animation(&self, slot: i32) -> Option<AnimationClock> {
        let index = self.actors().iter().position(|actor| actor.slot == slot)?;
        let sample = self
            .host
            .tools
            .samples
            .get(self.state().players.len() + index)?;
        Some(sample.as_ref()?.clock)
    }

    pub fn gunfire(&self) -> &[Gunfire] {
        &self.host.gunfire
    }

    pub fn water_contacts(&self) -> &[WaterContact] {
        &self.host.water_contacts
    }

    pub fn impact_points(&self) -> &[glam::Vec3] {
        &self.host.impacts
    }

    pub fn weapons(&self) -> &[Weapon] {
        &self.host.tools.weapons
    }

    pub fn separations(&self) -> &[crate::Separation] {
        &self.host.tools.separations
    }

    pub fn feet(&self) -> &[Foot] {
        &self.host.tools.feet
    }

    pub fn actors(&self) -> &[Actor] {
        &self.host.tools.actors
    }

    /// Last sight test by a guard, even when the guard is between checks.
    pub fn sighting(&self, slot: i32) -> Option<crate::Sighting> {
        self.host
            .tools
            .sightings
            .get(slot as usize)
            .copied()
            .flatten()
    }

    /// Direct detections and extra health damage in percent for the current actor.
    pub fn detections(&self, slot: i32) -> Option<(u16, u16)> {
        let tools = &self.host.tools;
        let settings = tools.tweaks.damage_escalation;
        settings
            .enabled()
            .then(|| tools.guards.info(slot, settings))
    }

    pub fn set_tweaks(&mut self, mut tweaks: Tweaks) {
        tweaks.executions.chance = tweaks.executions.chance.min(100);
        tweaks.executions.range_percent = tweaks.executions.range_percent.clamp(25, 500);
        tweaks.executions.decapitation = tweaks.executions.decapitation.min(100);
        tweaks.alternate_death_chance = tweaks.alternate_death_chance.min(100);
        tweaks.dismemberment.validate();
        tweaks.bleeding.validate();
        tweaks.sheathing.validate();
        if !tweaks.sheathing.enabled {
            self.host.tools.stances = Default::default();
        }
        for (i, wound) in self.host.tools.wounds.iter_mut().enumerate() {
            wound.configure(tweaks.bleeding, self.host.rng.0 ^ i as u32);
        }
        tweaks.damage_escalation.validate();
        let previous = self.host.tools.tweaks;
        if previous.damage_escalation.enabled() && !tweaks.damage_escalation.enabled() {
            self.host.tools.guards.clear_detections();
        }
        if previous.quick_shuriken_dodge && !tweaks.quick_shuriken_dodge {
            self.host.tools.guards.clear_evasions();
        }
        let mut fixed = 0;
        if let Some(counts) = tweaks.fixed_items {
            for ((code, _), count) in EQUIPMENT.into_iter().zip(counts) {
                if count.is_some_and(|n| n > 0) {
                    fixed |= 1 << code;
                }
            }
        }
        if tweaks.multi_target_attacks != previous.multi_target_attacks {
            self.host.actors.swings = tweaks.multi_target_attacks.then(Default::default);
        }
        if tweaks.sight_percent != previous.sight_percent || tweaks.stealth != previous.stealth {
            self.host.tools.sightings.clear();
        }
        self.host.tools.fixed = fixed;
        self.host.tools.tweaks = tweaks;
    }

    pub(crate) fn launch_mission(&mut self, launch: [u8; 4]) -> Result<()> {
        self.edit(Edit {
            kind: 8,
            launch,
            ..Edit::zeroed()
        })
    }

    fn edit(&mut self, edit: Edit) -> Result<()> {
        if self.failed || self.exited() {
            return Err("The RFD game is no longer running.".into());
        }
        if !edit
            .position
            .into_iter()
            .chain(edit.end)
            .all(|x| x.abs() <= 320000.)
            || !edit.heading.is_finite()
        {
            return Err("Position outside the mission editor range.".into());
        }
        self.host.tools.hit = None;
        self.host.tools.edit = Some(edit);
        let result = self.runtime.run(&mut self.host, None);
        self.host.tools.edit = None;
        self.state = result.inspect_err(|_| self.failed = true)?;
        if let Some(error) = self.host.tools.error.take() {
            return Err(error);
        }
        if matches!(edit.kind, 2..=5 | 8) {
            self.host.tools.sightings.clear();
        }
        Ok(())
    }

    pub fn allows_extra(&self, player: usize, code: usize) -> bool {
        self.host
            .tools
            .heroes
            .get(player)
            .is_some_and(|hero| hero.allows_extra(code))
    }

    /// Apply all changes together. None leaves an item untouched. Zero removes it.
    pub fn set_inventory(&mut self, player: usize, counts: &Loadout) -> Result<()> {
        let mut edit = Edit {
            kind: 1,
            slot: player_slot(player)?,
            items: [255; 60],
            ..Edit::zeroed()
        };
        for ((code, _), &count) in EQUIPMENT.iter().zip(counts) {
            if let Some(count) = count {
                if count > 25 {
                    return Err("RFD stacks hold up to 25 items.".into());
                }
                if count != 0 && !self.allows_extra(player, *code) {
                    return Err("Only Tesshu can use the bamboo gun.".into());
                }
                edit.items[*code] = count;
            }
        }
        self.edit(edit)
    }

    pub fn move_player(&mut self, player: usize, position: [f32; 3]) -> Result<()> {
        self.move_to(player_slot(player)?, position)
    }

    pub fn move_actor(&mut self, slot: i32, position: [f32; 3]) -> Result<()> {
        self.move_to(enemy_slot(slot)?, position)
    }

    fn move_to(&mut self, slot: i32, position: [f32; 3]) -> Result<()> {
        self.edit(Edit {
            kind: 2,
            slot,
            position,
            ..Edit::zeroed()
        })
    }

    #[cfg(any(test, feature = "fixtures"))]
    pub fn defeat_player(&mut self) -> Result<()> {
        self.edit(Edit {
            kind: 4,
            slot: -1,
            ..Edit::zeroed()
        })
    }

    pub fn kill_actor(&mut self, slot: i32) -> Result<()> {
        self.edit(Edit {
            kind: 4,
            slot: enemy_slot(slot)?,
            ..Edit::zeroed()
        })
    }

    /// Use an existing mission actor as the source for the profile and AI.
    /// Like a scripted spawn, it enters the task list on the next tick.
    pub fn spawn_actor(&mut self, from: i32, position: [f32; 3], heading: f32) -> Result<i32> {
        let slot = self.state.actors;
        self.edit(Edit {
            kind: 5,
            slot: enemy_slot(from)?,
            position,
            heading,
            ..Edit::zeroed()
        })?;
        Ok(slot)
    }

    pub fn floor(&mut self, position: [f32; 3]) -> Result<Option<[f32; 3]>> {
        self.edit(Edit {
            kind: 6,
            position,
            ..Edit::zeroed()
        })?;
        Ok(self.host.tools.hit)
    }

    pub fn trace(&mut self, position: [f32; 3], end: [f32; 3]) -> Result<Option<[f32; 3]>> {
        if position == end {
            return Ok(None);
        }
        self.edit(Edit {
            kind: 7,
            position,
            end,
            ..Edit::zeroed()
        })?;
        Ok(self.host.tools.hit)
    }

    pub fn remove_actor(&mut self, slot: i32) -> Result<()> {
        self.edit(Edit {
            kind: 3,
            slot: enemy_slot(slot)?,
            ..Edit::zeroed()
        })
    }
}

fn enemy_slot(slot: i32) -> Result<i32> {
    (0..i32::from(crate::ACTOR_SLOTS))
        .contains(&slot)
        .then_some(slot)
        .ok_or_else(|| "Invalid RFD actor.".into())
}

fn player_slot(player: usize) -> Result<i32> {
    match player {
        0 => Ok(-1),
        1 => Ok(-2),
        _ => Err("Invalid player.".into()),
    }
}
