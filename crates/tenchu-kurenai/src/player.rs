//! Scalar player update, starting at the character task boundary.
use crate::{
    Assets, Stage,
    character::Character,
    combat::weapon::Weapons,
    input::{CommandHistory, Controls, L1, PlayerInput, Port, R2, Restrictions},
    math::{sin_cos, wrap},
    motion::Model,
};
use glam::Vec3;
use std::{
    collections::{BTreeMap, btree_map::Entry},
    f32::consts::{FRAC_PI_4, TAU},
    sync::Arc,
};
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{
        Start,
        character::Definition,
        input::InputTables,
        motion::{Bank, Clip, Rig, SoleReferences},
        patrol::Layout,
        player::{
            ComboMotion, EnemyRates, Hero, Jump, Motion, PlayerDefinition, Weapon, costume_archive,
        },
        sequence::Event,
    },
};

mod attack;
pub use attack::Attack;
mod attachment;
mod carry;
mod ceiling;
mod clash;
pub use clash::Clash;
mod crawl;
mod enemy;
mod hanging;
mod item;
pub use item::{Grapple, ItemUse};
mod jump;
mod lock;
mod locomotion;
pub use lock::LockGauge;
mod paralysis;
mod pickup;
mod reaction;
pub use reaction::Cord;
mod sequence;
mod skills;
mod sound;
mod status;
mod stealth;
pub use stealth::{KillEvent, SecondTarget, Stealth, StealthTarget};
mod substitution;
mod swim;
pub use swim::Swim;
mod warp;
pub use skills::{Effect, unlocked_abilities};
pub use warp::Warp;

pub struct Resources {
    pub definition: PlayerDefinition,
    style_id: String,
    style: BTreeMap<u16, Clip>,
    fists: [(ComboMotion, Motion); 3],
    pub(crate) player_archive: u16,
    pub items: tenchu_assets::kurenai::items::Items,
    pub effects: Vec<tenchu_assets::kurenai::effects::Recipe>,
    pub stealth: tenchu_assets::kurenai::stealth::Tables,
    pub tables: InputTables,
    pub camera: tenchu_assets::kurenai::camera::Presets,
    pub jumps: [Jump; 13],
    pub enemy_jumps: [Jump; 13],
    pub bs04_jump: Jump,
    ambush_sole: u16,
    soles: SoleReferences,
    pub dog_release: Vec<[i16; 4]>,
    pub guard_weights: Vec<Option<tenchu_assets::kurenai::character::AttackWeights>>,
    pub weapons: [Weapon; 38],
    pub rates: EnemyRates,
    pub timing: [tenchu_assets::kurenai::patrol::Timing; 3],
    pub sounds: [[u16; 4]; 23],
    disguises: [[u16; 4]; 41],
    pub(crate) rigs: BTreeMap<u16, Rig>,
    pub(crate) characters: BTreeMap<u8, Definition>,
    banks: BTreeMap<u16, Arc<Bank>>,
}

impl Resources {
    pub fn load(assets: &Assets<impl ReadAt>, hero: Hero) -> Result<Self> {
        Self::with_costume(assets, hero, 0)
    }

    pub(crate) fn with_costume(
        assets: &Assets<impl ReadAt>,
        hero: Hero,
        costume: u8,
    ) -> Result<Self> {
        Self::with_banks(assets, hero, costume, BTreeMap::new())
    }

    fn with_banks(
        assets: &Assets<impl ReadAt>,
        hero: Hero,
        costume: u8,
        mut banks: BTreeMap<u16, Arc<Bank>>,
    ) -> Result<Self> {
        let definition = assets.player(hero)?;
        let tables = assets.input_tables()?;
        let disguises = assets.disguises()?;
        for entry in definition.all_motions() {
            let bank = Self::load_bank(assets, &mut banks, entry)?;
            if bank.clip(entry.id).is_none() {
                return Err(format!("Missing {hero:?} motion {entry:?}"));
            }
        }
        // _sceneModelSetDirectCh_ID loads the costume into the original
        // resource slot. Each hero's costumes share one motion and sequence bank.
        let player_archive = costume_archive(definition.model, costume);
        let mut rigs = BTreeMap::from([(definition.model, Self::rig(assets, player_archive)?)]);
        for id in disguises
            .into_iter()
            .flatten()
            .chain(definition.all_motions().map(|m| m.sole))
        {
            Self::load_rig(assets, &mut rigs, id)?;
        }
        // Rin's first three standing attacks use only the body. The later
        // branches explicitly draw a weapon or start a paired attack.
        let rin = (hero != Hero::Rin)
            .then(|| assets.player(Hero::Rin))
            .transpose()?;
        let style = rin.as_ref().unwrap_or(&definition);
        let fist = |i: usize| -> Result<_> {
            let combo = style.combo[i];
            Ok((combo, style.motion(combo.id, false)?))
        };
        let fists = [fist(0)?, fist(1)?, fist(2)?];
        for (_, entry) in &fists {
            Self::load_rig(assets, &mut rigs, entry.sole)?;
            if Self::load_bank(assets, &mut banks, entry)?
                .clip(entry.id)
                .is_none()
            {
                return Err(format!("Missing Rin combo motion {entry:?}"));
            }
        }
        let mut soles = assets.sole_references()?;
        soles.load_player(definition.model);
        let ambush_sole = assets.ambush_bind_sole()?;
        Self::load_rig(assets, &mut rigs, ambush_sole)?;
        Ok(Self {
            ambush_sole,
            soles,
            definition,
            fists,
            player_archive,
            camera: assets.camera(hero)?,
            items: assets.items()?,
            effects: assets.effects()?,
            stealth: assets.stealth_tables()?,
            jumps: assets.jumps()?,
            enemy_jumps: assets.enemy_jumps()?,
            bs04_jump: assets.bs04_jump()?,
            dog_release: assets.dog_release()?,
            guard_weights: (0..53)
                .map(|i| assets.guard_weights(i))
                .collect::<Result<_>>()?,
            weapons: assets.weapons()?,
            rates: assets.enemy_rates()?,
            timing: [
                assets.enemy_timing(0)?,
                assets.enemy_timing(1)?,
                assets.enemy_timing(2)?,
            ],
            sounds: assets.enemy_sounds()?,
            tables,
            disguises,
            characters: BTreeMap::new(),
            rigs,
            banks,
            style_id: String::new(),
            style: BTreeMap::new(),
        })
    }

    fn rig(assets: &Assets<impl ReadAt>, id: u16) -> Result<Rig> {
        assets
            .rigs(id)?
            .into_iter()
            .flatten()
            .next()
            .ok_or_else(|| format!("Missing Kurenai rig {id}"))
    }

    pub(crate) fn bind_cast(
        &mut self,
        assets: &Assets<impl ReadAt>,
        cast: &crate::cutscene::cast::Cast,
    ) -> Result<()> {
        // The bosses in episodes 0, 7 and 8 share the cutscene's resident skin.
        for member in &cast.members {
            if matches!(member.resource, 16 | 19)
                && member.resource != member.archive
                && let Some(rig) = self.rigs.get_mut(&member.resource)
            {
                *rig = Self::rig(assets, member.archive)?;
            }
        }
        Ok(())
    }

    fn load_rig(
        assets: &Assets<impl ReadAt>,
        rigs: &mut BTreeMap<u16, Rig>,
        id: u16,
    ) -> Result<()> {
        if let Entry::Vacant(slot) = rigs.entry(id) {
            slot.insert(Self::rig(assets, id)?);
        }
        Ok(())
    }

    fn load_bank<'a>(
        assets: &Assets<impl ReadAt>,
        banks: &'a mut BTreeMap<u16, Arc<Bank>>,
        motion: &Motion,
    ) -> Result<&'a Bank> {
        Ok(match banks.entry(motion.resource) {
            Entry::Occupied(slot) => slot.into_mut(),
            Entry::Vacant(slot) => slot.insert(Arc::new(
                assets
                    .motions(motion.resource)?
                    .ok_or("Missing Kurenai motion bank")?,
            )),
        })
    }

    pub fn load_enemies(&mut self, assets: &Assets<impl ReadAt>, layout: &Layout) -> Result<()> {
        let companion = (self.definition.hero == Hero::Ayame).then_some(49);
        for selector in layout
            .placements
            .iter()
            .filter(|row| row.guard_mode != 0)
            .map(|row| row.selector)
            .chain(companion)
        {
            self.load_character(assets, selector)?;
        }
        Ok(())
    }

    fn load_character(&mut self, assets: &Assets<impl ReadAt>, selector: u8) -> Result<()> {
        if let Entry::Vacant(slot) = self.characters.entry(selector) {
            let def = assets.character(u16::from(selector))?;
            Self::load_rig(assets, &mut self.rigs, def.model)?;
            for entry in def.motions.iter().flatten() {
                Self::load_bank(assets, &mut self.banks, entry)?;
                Self::load_rig(assets, &mut self.rigs, entry.sole)?;
            }
            slot.insert(def);
        }
        Ok(())
    }

    pub(crate) fn load_partner(
        &mut self,
        assets: &Assets<impl ReadAt>,
        layout: &Layout,
        costume: u8,
    ) -> Result<Self> {
        let hero = self.definition.hero.other();
        let mut partner = Self::with_banks(assets, hero, costume, self.banks.clone())?;
        partner.load_enemies(assets, layout)?;
        // Victims can still be playing the initiator's animation after the
        // pair is released. Both views of the roster need both hero tables
        // and Semimaru, even when AI has already chosen a different target.
        partner.load_character(assets, self.definition.hero as u8)?;
        partner.load_character(assets, 49)?;
        self.banks.clone_from(&partner.banks);
        self.load_character(assets, hero as u8)?;
        self.load_character(assets, 49)?;
        // Both selected costumes occupy their original slots. A shared
        // motion must see the same active reference from either port.
        self.bind_partner(&partner);
        partner.bind_partner(self);
        Ok(partner)
    }

    fn bind_partner(&mut self, partner: &Self) {
        let slot = partner.definition.model;
        self.soles.load_player(slot);
        self.rigs.insert(slot, partner.rigs[&slot].clone());
    }

    pub(crate) fn character(&self, c: &Character) -> &Definition {
        match c.selector {
            Some(selector) => &self.characters[&selector],
            None => &self.definition,
        }
    }

    pub(crate) fn motion(&self, c: &Character, motion: i32) -> Result<Motion> {
        if c.selector.is_none() {
            return self.definition.motion(motion, c.status & 0x80 != 0);
        }
        self.character(c)
            .motions
            .get(motion as usize)
            .copied()
            .flatten()
            .ok_or_else(|| format!("Unavailable character {} motion {motion:#x}", c.definition))
    }

    pub fn clip(&self, motion: i32) -> Result<&Clip> {
        self.resolve(self.definition.motion(motion, false)?)
    }

    pub fn moveset(&self) -> &str {
        &self.style_id
    }

    pub fn set_moveset(&mut self, id: String, clips: BTreeMap<u16, Clip>) {
        self.style_id = id;
        self.style = clips;
    }

    fn player_clip(&self, c: &Character, motion: i32, entry: Motion) -> Result<&Clip> {
        if c.selector.is_none()
            && c.status & 0x80 == 0
            && c.model_resource == self.definition.model
            && let Some(clip) = self.style.get(&(motion as u16))
            && self.definition.motion(motion, false).ok() == Some(entry)
        {
            return Ok(clip);
        }
        self.resolve(entry)
    }

    pub(crate) fn resolve(&self, entry: Motion) -> Result<&Clip> {
        self.banks
            .get(&entry.resource)
            .and_then(|bank| bank.clip(entry.id))
            .ok_or_else(|| format!("Missing Kurenai motion {entry:?}"))
    }
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Target {
    pub id: usize,
    pub position: Vec3,
}

#[derive(Clone, Copy, Default)]
pub struct View {
    pub eye: Vec3,
    pub target: Vec3,
    pub yaw: f32,
    pub direct: bool,
}

impl View {
    fn heading(self) -> f32 {
        let v = self.target - self.eye;
        if v.x == 0.0 && v.z == 0.0 {
            self.yaw
        } else {
            wrap(crate::math::atan2(v.x, v.z))
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Control {
    pub pad: Controls,
    pub observe_death: bool,
    pub view: View,
    pub game_flags: u32,
    pub port: u8,
    pub precaution: u8,
    pub pending_precaution: u8,
    pub cutscene_status: u32,
    pub stage_read_status: u32,
    pub stage_load_paused: bool,
    pub gimmick_flags: u32,
    pub judgment: i16,
    pub primary_position: Option<Vec3>,
}

pub use Actor as Player;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Actor {
    pub actor: Character,
    pub model: Model,
    pub input: PlayerInput,
    pub history: CommandHistory,
    pub matched_commands: u32,
    pub weapons: Weapons,
    pub selected_motion: Motion,
    lance_blends: bool,
    pub attack: Attack,
    pub item: ItemUse,
    pub cord: Option<Cord>,
    pub reticle: Option<bool>,
    pub lock_target: Option<Target>,
    pub move_direction: f32,
    pub camera_dummy_height: Option<f32>,
    pub camera_action: u16,
    pub events: Vec<Event>,
    pub effects: Vec<Effect>,
    substitution: substitution::Substitution,
    knockdown: reaction::Knockdown,
    air: jump::Air,
    crawl: crawl::Crawl,
    wall: attachment::WallPose,
    pub whistle_requested: bool,
    pub climb_stamina: i16,
    pub quake_requests: u8,
    warning: ceiling::Warning,
    temporary_parts: Vec<sequence::PartChange>,
    hang_turn: hanging::Turn,
    pub motion_event: i8,
    pub move_heading: f32,
    pub previous_stick: f32,
    pub hold_heading: bool,
    pub action_facing: f32,
    pub move_speed: f32,
    swim_speed: u8,
    swim_delay: i16,
    pub aligned: bool,
    move_mode: u8,
    pub secondary_stealth_target: Option<usize>,
    pub stealth_bonus_disabled: bool,
    stealth_effect_shown: bool,
    stealth_cancel: Option<i32>,
    blend_frames: i16,
    previous_target: Option<usize>,
    relative_heading: f32,
    pub offset_prohibition: i16,
    pub offset_state: i8,
}

impl Player {
    pub fn new(data: &Resources, start: Start) -> Result<Self> {
        let def = &data.definition;
        let actor = Character::player(start, def);
        let mut model = Model::new(&data.rigs[&def.model]);
        model.set_direction(actor.rotation);
        model.set_position(actor.position);
        model.select(data.clip(0)?, actor.position, actor.rotation, 0);
        let mut weapons = Weapons::new(def.weapon)?;
        weapons.event(Event::Weapon(def.hero == Hero::Ayame), &actor, &mut model);
        weapons.restore = u16::from(def.hero == Hero::Rin);
        weapons.attach(&actor);
        Ok(Self::from_parts(
            actor,
            model,
            weapons,
            def.motion(0, false)?,
        ))
    }

    pub(crate) fn from_parts(
        actor: Character,
        mut model: Model,
        weapons: Weapons,
        selected_motion: Motion,
    ) -> Self {
        // CmnJob_CharactorOptionSetting follows weapon setup for all actors.
        match actor.definition {
            0 | 2 | 3 | 7 | 33 => model.parts |= 1,
            16 | 17 | 20 | 21 | 23 | 26 => model.parts |= 0x80,
            _ => (),
        }
        // player_init and enemy_init select a pose but submit no skin.
        // The first main task calls motionMatrixUpdateFinal on request.
        model.skipped_request = true;
        Self {
            actor,
            model,
            input: PlayerInput::default(),
            history: CommandHistory::default(),
            matched_commands: 0,
            weapons,
            selected_motion,
            lance_blends: false,
            attack: Attack::default(),
            item: ItemUse::default(),
            cord: None,
            reticle: None,
            lock_target: None,
            camera_dummy_height: None,
            move_direction: 0.0,
            camera_action: 0,
            events: Vec::new(),
            effects: Vec::new(),
            substitution: substitution::Substitution::default(),
            knockdown: reaction::Knockdown::default(),
            air: jump::Air::default(),
            crawl: crawl::Crawl::default(),
            wall: attachment::WallPose::default(),
            whistle_requested: false,
            climb_stamina: 6000,
            quake_requests: 0,
            warning: ceiling::Warning::default(),
            temporary_parts: Vec::new(),
            hang_turn: hanging::Turn::default(),
            motion_event: 0,
            move_heading: 0.0,
            previous_stick: 0.0,
            hold_heading: false,
            action_facing: 0.0,
            move_speed: 0.0,
            swim_speed: 0,
            swim_delay: 0,
            aligned: false,
            move_mode: 0,
            secondary_stealth_target: None,
            stealth_bonus_disabled: false,
            stealth_effect_shown: false,
            stealth_cancel: None,
            blend_frames: 0,
            previous_target: None,
            relative_heading: 0.0,
            offset_prohibition: 0,
            offset_state: 0,
        }
    }

    pub(crate) fn change_motion(
        &mut self,
        data: &Resources,
        motion: i32,
        blend: i16,
    ) -> Result<()> {
        let anchor = self.actor.action_flags & 0x44 == 4;
        self.select_motion(data, motion, blend, anchor)
    }

    fn select_motion(
        &mut self,
        data: &Resources,
        motion: i32,
        blend: i16,
        anchor: bool,
    ) -> Result<()> {
        let entry = data.motion(&self.actor, motion)?;
        self.select_entry(data, motion, blend, anchor, entry)
    }

    fn target_motion(&mut self, data: &Resources, motion: i32, blend: i16) -> Result<()> {
        self.select_target_motion(data, motion, blend, self.actor.action_flags & 4 != 0)
    }

    fn select_target_motion(
        &mut self,
        data: &Resources,
        motion: i32,
        blend: i16,
        anchor: bool,
    ) -> Result<()> {
        let id = self
            .actor
            .damage
            .target_motions
            .ok_or("Missing Kurenai partner")?;
        if id == 23 && motion == 189 && anchor {
            // Invalid selection retains the previous clip pointer and clock.
            let rig = &data.rigs[&self.actor.model_resource];
            self.actor.position.y += self.model.select_bind_anchored(
                rig,
                data.resolve(self.selected_motion)?,
                self.actor.position,
            );
            self.selected_motion.sole = data.ambush_sole;
            self.actor.motion = motion;
            self.motion_event = 0;
            self.actor.action_flags2 = (self.actor.action_flags2 & !4) | 0x20000000;
            return Ok(());
        }
        let definition = if id == data.definition.id {
            &data.definition.base
        } else {
            data.characters
                .values()
                .find(|d| d.id == id)
                .ok_or_else(|| format!("Missing Kurenai partner {id}"))?
        };
        let entry = definition
            .motions
            .get(motion as usize)
            .copied()
            .flatten()
            .ok_or_else(|| format!("Missing Kurenai partner {id} motion {motion}"))?;
        self.select_entry(data, motion, blend, anchor, entry)?;
        self.actor.action_flags2 |= 0x20000000;
        Ok(())
    }

    fn select_entry(
        &mut self,
        data: &Resources,
        motion: i32,
        blend: i16,
        anchor: bool,
        entry: Motion,
    ) -> Result<()> {
        let clip = data.player_clip(&self.actor, motion, entry)?;
        self.selected_motion = entry;
        let c = &mut self.actor;
        if anchor {
            c.position.y += self
                .model
                .select_anchored(clip, c.position, self.model.rotation, 1);
        } else {
            self.model
                .select(clip, c.position, self.model.rotation, blend);
        }
        c.motion = motion;
        c.action_flags2 &= !0x20000004;
        self.motion_event = 0;
        Ok(())
    }

    fn motion_end(&mut self) -> bool {
        let end = self.actor.action_flags2 & 4 != 0;
        self.actor.action_flags2 &= !4;
        end
    }

    pub(crate) fn set_yaw(&mut self, yaw: f32) {
        self.actor.rotation.y = yaw;
        self.actor.action_flags2 |= 0x800;
    }

    pub(crate) fn turn(&mut self, step: f32) {
        self.set_yaw(wrap(self.actor.rotation.y + step));
    }

    fn add_movement(&mut self, angle: f32, speed: f32) {
        let (sin, cos) = sin_cos(angle);
        self.actor.movement.x -= speed * sin;
        self.actor.movement.z -= speed * cos;
    }

    fn read_input(&mut self, port: &Port, control: Control, remote_read: bool) {
        use crate::input::{CIRCLE, CROSS, DOWN, LEFT, R1, RIGHT, UP};

        let c = &mut self.actor;
        // A wall turn or passage in the other room can lift this pad's lock.
        // Keep the crawler low through the exit and let a swimmer keep
        // breathing or moving without opening normal combat or item input.
        let mut pad = control.pad;
        if remote_read && matches!(c.action, 8..=10 | 12) {
            pad.toggle_lock = false;
        }
        self.input.update(
            port,
            pad,
            Restrictions {
                disabled: control.game_flags & (1 << control.port) != 0,
                direct_camera: control.view.direct,
                limit_actions: control.game_flags & 0x20 != 0,
                disable_attack: !self.crawl.task && c.status & 0x10 != 0,
            },
        );
        if remote_read {
            match c.action {
                0..=2 | 8 | 9 => {
                    let allowed = match c.action {
                        0 => CIRCLE | R2,
                        1 | 2 => R2,
                        _ => R1,
                    };
                    self.input.buttons.disable(!allowed);
                    self.input.axes = [4; 4];
                    self.input.level = 0;
                }
                10 | 12 => self.input.buttons.disable(!(UP | DOWN | LEFT | RIGHT | R1)),
                0x5b | 0x5c => self.input.buttons.disable(!(CROSS | R1 | R2 | L1)),
                _ => (),
            }
        }
        if self.input.lock_on {
            c.action_flags2 |= 0x1000000000;
        } else {
            c.action_flags2 &= !0x1000000000;
        }
        c.action_flags2 &= !0x800;
        c.previous_stage_position = c.stage_position;
        c.movement = Vec3::ZERO;
        c.rotation = self.model.rotation;
        if self.crawl.task {
            self.move_heading = control.view.yaw;
            self.previous_stick = port.angle;
        } else if !self.hold_heading
            || wrap(self.previous_stick - port.angle).abs() > FRAC_PI_4
            || self.input.level == 0
        {
            self.hold_heading = false;
            self.move_heading = control.view.heading();
            self.previous_stick = port.angle;
        }
        self.move_direction = if port.angle == TAU {
            c.rotation.y
        } else {
            wrap(self.move_heading - port.angle)
        };
    }

    fn command_check(&mut self, data: &Resources, port: &Port, control: Control) {
        let c = &mut self.actor;
        if control.port < 2 {
            self.matched_commands = self.history.recognize(
                &data.tables,
                &self.input,
                port.angle,
                self.move_heading,
                c.rotation.y,
                c.abilities & 0x80 != 0 && self.weapons.primary.kind == 2,
            );
        }
        if c.action_flags & 4 != 0 || c.action_flags2 & 8 != 0 || self.input.buttons.held & L1 != 0
        {
            return;
        }
        let locked = self.input.buttons.held & R2 != 0;
        let has = &data.definition.actions;
        let mut matches = self.matched_commands;
        while matches != 0 {
            let bit = 1u32 << matches.trailing_zeros();
            matches &= !bit;
            let action = match bit {
                1 | 2 if has[0x35] => 0x35,
                4 if has[0x34] && !locked => 0x34,
                0x10 if has[0x34] => 0x34,
                0x80 => 0x3d,
                0x100 if has[0x16] => 0x16,
                0x200 if has[0x15] => 0x15,
                _ => continue,
            };
            if !locked && !matches!(bit, 0x10 | 0x80) {
                c.rotation.y = self.move_direction;
            }
            c.change_action(action);
            break;
        }
    }
}

impl Player {
    fn set_world_position(&mut self, data: &Resources) {
        let c = &mut self.actor;
        let [minimum, maximum] = self.model.world_bounds;
        c.body_offset = Vec3::ZERO;
        if c.action_flags & 0x80000000 == 0 {
            if c.action_flags & 0x200000000 != 0 {
                let (s, cos) = sin_cos(self.model.angles.y);
                c.body_offset = Vec3::new(-50.0 * s, 0.0, -50.0 * cos);
            } else if c.action_flags & 0x40 != 0 {
                if maximum.y > c.position.y {
                    let (s, cos) = sin_cos(c.ledge.facing);
                    c.body_offset.x = 30.0 * s;
                    c.body_offset.z = 30.0 * cos;
                }
                c.body_offset.y = if 20.0 + maximum.y > c.position.y {
                    maximum.y - c.position.y
                } else {
                    20.0 + maximum.y - c.position.y
                };
            } else if c.action_flags & 0x80 != 0 {
                c.body_offset = self.model.bone_position(20) - c.position;
                c.body_offset.y = maximum.y - c.position.y;
            }
        }
        let height = minimum.y - (c.position.y + c.body_offset.y);
        c.height = match c.action {
            _ if c.control_type != 0 => height,
            0x13..=0x18 => height.min(-90.0),
            0x64 => height.min(-50.0),
            0x66 => self.model.translation.y - c.position.y,
            _ => height,
        };
        c.radius = if c.action_flags & 0x8081c020 != 0 {
            (minimum.x - maximum.x)
                .abs()
                .max((minimum.z - maximum.z).abs())
                * 0.5
        } else if (1..8).contains(&c.behavior_state) {
            0.6 * data.character(c).radius
        } else {
            data.character(c).radius
        };
        c.body_disabled = false;
    }

    pub fn tick(
        &mut self,
        data: &Resources,
        stage: &Stage,
        port: &Port,
        mut control: Control,
        mission: &mut crate::mission::Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        control.game_flags |= mission.game.flags;
        self.tick_actor(data, stage, (port, control), mission, timer)?;
        self.check_bow(data)?;
        self.weapons
            .update_owner(&self.actor, &self.model, &data.weapons, mission.total_count);
        self.update_cord(false);
        Ok(())
    }

    fn align_aim(&mut self, previous_camera: u16, view: View) {
        // Manual look recenters on the L1 press, eight fields before the
        // direct view. Aimable items request their camera after the wind-up.
        let look = self.input.buttons.pressed & L1 != 0
            && matches!(self.actor.action, 1 | 3 | 8 | 9)
            && self.camera_action <= 3;
        let item = self.actor.action == 0x61
            && self.item.side == 0
            && matches!(self.camera_action, 0x24..=0x26)
            && self.camera_action != previous_camera;
        if (look || item) && self.actor.action_flags & 0x20000000 == 0 {
            let d = view.target - view.eye;
            if d.x != 0. || d.z != 0. {
                self.set_yaw(crate::math::between(d.x, d.z, 0.));
            }
        }
    }

    pub(crate) fn check_bow(&mut self, data: &Resources) -> Result<()> {
        if self.item.bow && self.actor.action != 0x61 {
            self.restore_bow(data)?;
        }
        Ok(())
    }

    pub(crate) fn tick_actor(
        &mut self,
        data: &Resources,
        stage: &Stage,
        (port, mut control): (&Port, Control),
        mission: &mut crate::mission::Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let first_event = mission.hit_events.len();
        if mission.master.precaution != 0 {
            control.precaution = mission.master.precaution;
            control.pending_precaution = mission.pending_precaution;
        }
        control.cutscene_status |= mission.game.cutscene_status;
        if control.port == 0 {
            mission.primary_pressed = port.analog.pressed;
            mission.items.eye = control.view.eye;
            mission.items.camera_target = control.view.target;
        }
        self.actor.control_type = control.port;
        self.model.lod = 1;
        self.actor
            .read_contact(&mut mission.combat, control.port == 0);
        self.events.clear();
        self.reticle = None;
        self.effects.clear();
        self.whistle_requested = false;
        self.quake_requests = 0;
        let crawling = self.crawl.task;
        let substituting = self.substitution.task;
        if substituting {
            let c = &mut self.actor;
            c.previous_stage_position = c.stage_position;
            c.movement = Vec3::ZERO;
            c.rotation = self.model.rotation;
        } else {
            let remote_read = mission.game.flags & !control.game_flags & 1 != 0;
            self.read_input(port, control, remote_read);
            self.actor.tick_wound(mission, &mut self.input.buttons);
        }
        self.actor.recover();
        if self.actor.action_flags & 0x4080000004 == 0 && self.climb_stamina < 6000 {
            self.climb_stamina = 6000;
        }
        if !crawling && !substituting {
            mission.stow_input(self);
            self.actor.guard.input(self.input.buttons);
        }
        self.update_status(data, mission);
        if crawling {
            self.check_pickup(mission, false);
        } else if !substituting
            && !self.abyss_check(stage, mission)
            && self.actor.action_flags & 0x200 == 0
            && !mission.damage_hit(
                &mut self.actor,
                &mut self.model,
                stage,
                self.input.buttons.held,
                &data.rates,
                timer,
            )
            && !self.actor.check_paralysis(control, mission.in_cutscene)
            && !self.swimming_check(data, stage)?
            && !self.check_pickup(mission, false)
            && !self.try_clash(stage, mission, timer)
        {
            self.command_check(data, port, control);
        }
        if !crawling && !substituting {
            self.lock_on(mission);
        }
        if self.stealth_cancel != Some(self.actor.action) {
            self.stealth_cancel = None;
        }
        let combat = &mut mission.combat;
        match self.actor.action {
            _ if self.actor.death_cause == 1 => (),
            _ if self.actor.swim != Swim::Idle => self.swim(data, control, mission, timer)?,
            0xe => self.swim_exit(data)?,
            0 => self.guard(data, stage, control)?,
            1 => self.neutral(data, stage, control, mission, timer)?,
            2 => self.lock_run(data, stage, control, mission, timer)?,
            3 => self.run(data, stage, port, control, mission, timer)?,
            8 => self.squat_idle(data, stage, control, mission, timer)?,
            9 => self.squat_move(data, stage, control, mission, timer)?,
            10 | 12 => self.crawl(data, stage, control, mission, timer)?,
            0xb => self.step(data, stage, mission, timer)?,
            0xf..=0x12 => self.roll(data, stage, control, mission, timer)?,
            0x3e => self.squat_turn(data)?,
            0x3a => self.jump(data, stage, mission, timer)?,
            0x1c => self.attached(data, control, mission, timer)?,
            0x40 => self.carry(data, mission, control.cutscene_status)?,
            0x46 if self.actor.definition == 0 => self.cord_attack(data, mission)?,
            0x32 => self.jump_attack(data)?,
            0x33..=0x37 => self.melee(data, stage, control, mission, timer)?,
            0x38 => self.conceal(data, mission)?,
            0x39 => self.hide_run(data, stage, mission, timer)?,
            0x3b => self.search_or_whistle(data, mission, timer)?,
            0x3d if data.definition.hero == Hero::Rin => self.aerial_attack(data)?,
            0x3d => self.arcana(data, combat)?,
            _ if self.stealth_cancel.is_some() => self.cancel_stealth(data, stage, mission)?,
            0x4b | 0x4d | 0x4f | 0x51 | 0x53 | 0x55 => self.single_stealth(data, mission)?,
            0x57 | 0x59 => self.double_stealth(data, mission)?,
            0x61 => (),
            _ => self.shared_action(data, stage, control, mission, timer)?,
        }
        let previous_camera = self.camera_action;
        // Selecting an item calls its first step immediately, before the sequence pass.
        if self.actor.action == 0x61 && self.actor.death_cause != 1 {
            self.use_item(data, stage, control, mission, timer)?;
        }
        if mission.practice.actions.align_aim {
            self.align_aim(previous_camera, control.view);
        }
        self.actor.release_hands(&mut self.model);
        if !crawling && !substituting {
            self.sequence(data, stage, mission, timer)?;
        }
        self.advance_motion(data, mission)?;
        if !substituting {
            self.set_world_position(data);
            self.actor.player_bodies(&mut mission.combat, control.port);
        }
        if self.actor.action_flags2 & 0x800 != 0 {
            self.model.set_direction(self.actor.rotation);
        }
        if !substituting {
            self.falling_into_abyss(data, mission, timer);
            self.resolve_movement(data, stage, control, mission, 0)?;
        }
        // A landing or ledge contact can also change the action after the clip.
        self.actor.release_hands(&mut self.model);
        self.model.set_position(self.actor.position);
        self.model.skipped_request = true;
        if !crawling && !substituting && self.actor.action_flags2 & 0x100000000000 == 0 {
            self.model.finish_pose(true);
        }
        self.weapons.finish_action(&mut self.actor, &mut self.model);
        if substituting && self.actor.action_flags & 0x100 == 0 {
            self.model.finish_pose(true);
        }
        self.actor
            .update_contact(&mut mission.combat, control.port == 0);
        self.store_pose(data, mission);
        mission.enemy_signals(first_event);
        if substituting {
            return Ok(());
        }
        if crawling {
            if self.actor.action_flags & 0x40000 == 0 {
                self.crawl.task = false;
                self.actor.action_flags2 &= !0x10800000;
            }
            return Ok(());
        }
        self.check_offset();
        self.actor.action_flags2 &= !0x100000000000;
        Ok(())
    }

    fn shared_action(
        &mut self,
        data: &Resources,
        stage: &Stage,
        control: Control,
        mission: &mut crate::mission::Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        match self.actor.action {
            _ if self.actor.grab_recovery.is_some() => {
                self.grab_recover(data, stage, mission, timer)?
            }
            0x5b | 0x5c => self.swim(data, control, mission, timer)?,
            0x5d => self.swim_damage(data, mission, control.cutscene_status, timer)?,
            0x13..=0x17 | 0x5f | 0x60 => self.jump(data, stage, mission, timer)?,
            0x18 => self.triangle_jump(data, stage, mission, timer)?,
            0x19 => self.fall(data, stage, mission, timer)?,
            0x1a => self.hanging(data, stage)?,
            0x1b => self.drop_ledge(data, stage, mission, timer)?,
            0x62 => self.pickup(data, mission)?,
            0x64 => self.pull_rope(data, stage, control, mission)?,
            0x65 => self.substitute(data, stage, mission, timer)?,
            0x66 => self.ceiling(data, mission, timer)?,
            0x68 => self.paralysis_attack(data, mission)?,
            0x4a if self.actor.control_type == 0 => self.player_clash(data, mission, timer)?,
            0x4a => self.enemy_clash(data, mission, timer)?,
            0x42 if matches!(self.actor.definition, 0 | 1 | 8 | 11 | 13 | 14) => {
                self.hero_grab(data, mission)?
            }
            0x43 if matches!(
                self.actor.damage.target_motions,
                Some(0 | 1 | 8 | 11 | 13 | 14)
            ) =>
            {
                self.hero_receiver(data, stage, mission, timer)?
            }
            0x42 | 0x44 | 0x46 | 0x4d => self.guard_grab(data, mission)?,
            0x47 if self.actor.damage.target_motions == Some(0) => {
                self.cord_victim(data, stage, mission, timer)?
            }
            0x43 | 0x45 | 0x47 | 0x4e => self.guard_receiver(data, stage, mission, timer)?,
            0x1d..=0x1f | 0x31 | 0x3c | 0x48 | 0x49 => self.guard_hit(data, mission)?,
            0x20 | 0x21 => self.death(data, mission, control.cutscene_status, timer)?,
            0x22 | 0x23 | 0x2a | 0x6c => {
                self.ailment(data, stage, mission, control.cutscene_status, timer)?
            }
            0x25 => self.heat(data, mission, timer)?,
            0x27 => self.freeze(data, mission, timer)?,
            0x24 | 0x28 => self.light_damage(data, mission, timer)?,
            0x26 | 0x2b => {
                self.poison_damage(data, stage, mission, control.cutscene_status, timer)?
            }
            0x29 | 0x2c | 0x2d | 0x67 => {
                self.knockback(data, stage, mission, control.cutscene_status, timer)?
            }
            0x2e => self.crash(data, stage, mission, control.cutscene_status, timer)?,
            0x2f => self.upper(data, stage, mission, control.cutscene_status, timer)?,
            0x30 | 0x6b => {
                self.pull_or_upper(data, stage, mission, control.cutscene_status, timer)?
            }

            0x6a => self.top_hold(data, mission, timer)?,
            0x5e => self.drown(data, mission, control.cutscene_status, timer)?,
            action => {
                return Err(format!(
                    "Unimplemented Kurenai character {} action {action:#x}",
                    self.actor.definition
                ));
            }
        }
        Ok(())
    }

    fn check_offset(&mut self) {
        if self.offset_state == 1 {
            if self.actor.action_flags & 0x10 == 0 {
                self.offset_state = 0;
            }
        } else if self.actor.action_flags & 0x10 != 0 {
            self.offset_prohibition = 20;
            self.offset_state = self.offset_state.wrapping_add(1);
        }
    }

    fn advance_motion(
        &mut self,
        data: &Resources,
        mission: &crate::mission::Mission,
    ) -> Result<()> {
        if self.model.tick(
            data.player_clip(&self.actor, self.actor.motion, self.selected_motion)?,
            false,
        ) {
            self.actor.action_flags2 |= 4;
        }
        self.actor.position = self.model.position;
        if self.actor.action_flags & 4 == 0 {
            // Equipment can change between selecting the clip and looking up the sole.
            let sole = if self.actor.action_flags2 & 0x20000000 != 0 {
                self.selected_motion.sole
            } else {
                data.motion(&self.actor, self.actor.motion)?.sole
            };
            // motionGetSoleOffset compares the live skin (including Henge)
            // and leaves compatible pairs in the motion's original pose.
            let model = self.actor.model_resource;
            if model == sole
                || (mission.mode == crate::mission::GameMode::Survival && mission.episode != 33)
                || matches!(
                    (sole, model),
                    (5, 27 | 29 | 33 | 19 | 21 | 22)
                        | (0, 16)
                        | (23, 25)
                        | (26, 28)
                        | (27, 5 | 19 | 21 | 22 | 29 | 33)
                )
            {
                return Ok(());
            }
            let reference = data
                .soles
                .fallback(mission.episode, sole)
                .unwrap_or_else(|| &data.rigs[&sole]);
            self.model.adjust_sole(reference);
        }
        Ok(())
    }

    pub(crate) fn store_pose(&self, data: &Resources, mission: &mut crate::mission::Mission) {
        if self.actor.action_flags2 & 0x1000 != 0 {
            if self.actor.life < 1. && self.actor.control_type != 0 {
                self.actor.write_contact(
                    mission.combat.off_list.entry(self.actor.id).or_default(),
                    false,
                );
            } else if !self.actor.pitfall {
                return;
            }
            // CmnJob_AbyssCheck unlinks the hit entry. Offset release and
            // attached items still read the moving model throughout the fall.
        }
        mission.combat.poses.insert(
            self.actor.id,
            crate::combat::Pose {
                status: self.actor.status,
                guard_mode: self.actor.guard.mode,
                poisoned: self.actor.poison_flags & 3 != 0,
                weapon_flags: self.weapons.flags,
                height: self.actor.height,
                body_bottom: data.character(&self.actor).bottom,
                world_bounds: self.model.world_bounds,
                rotation: self.actor.rotation,
                object_yaw: self.model.rotation.y,
                angles: self.model.angles,
                grab_delay: self.offset_prohibition,
                translation: self.model.translation,
                bones: std::array::from_fn(|i| self.model.bone(i)),
            },
        );
    }

    fn resolve_movement(
        &mut self,
        data: &Resources,
        stage: &Stage,
        control: Control,
        mission: &mut crate::mission::Mission,
        placement: usize,
    ) -> Result<()> {
        if self.actor.action_flags2 & 0x10000000 != 0 {
            self.actor.action_flags |= 1;
            self.actor.position += self.actor.movement;
        } else {
            // Player_FloorHitCheck dispatches once. Losing footing on the
            // ground starts the airborne probes on the following field.
            let floor_mode = self.actor.action_flags & 0x80000044;
            self.actor.move_to_floor(
                stage,
                mission.total_count.wrapping_add(placement as u32),
                Some((&mut self.model, mission, &mut self.camera_action)),
            );
            match floor_mode {
                4 => self.air_floor(data, stage, control)?,
                0x44 => self.actor.hanging_floor(stage, &self.model),
                _ => (),
            }
            self.actor.position = self.actor.stage_position - self.actor.body_offset;
        }
        Ok(())
    }
}
