//! HitCheckAll only records contacts. Each character task takes its own
//! pending hit after status recovery, before changing actions from input.
use super::Mission;
use crate::{
    Stage,
    character::Character,
    combat::Opponent,
    math::{between, sin_cos, wrap},
    motion::Model,
    player::Resources,
};
use glam::Vec3;
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::kurenai::player::EnemyRates;

mod classify;
pub(crate) use classify::{blocked, grab_blocked, visible};
mod dispatch;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum ItemResponse {
    Destroy,
    ReturnSpikes,
    Burn,
    Reflect(usize),
    Deflect(usize),
    Omen(usize),
    Koma(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum ActorResponse {
    GrabLock(bool),
    Clash(usize),
    ClashOutcome(i16),
    PairedMotion(u8),
    ClearThrow,
    AttackFlags(u32),
    Grapple {
        source: usize,
        target: usize,
        other: u16,
        special: bool,
    },
    Carry {
        source: usize,
        definition: u16,
    },
    Pair {
        source: usize,
        target: usize,
    },
    StealthPoint,
    Shift(Vec3),
    Unpair {
        reset_camera: bool,
    },
    DisguiseEnd,
    HoldDamage(f32),
    TechniqueTarget,
    Paralyze {
        source: usize,
        definition: u16,
    },
    Assassinate {
        source: usize,
        definition: u16,
        action: i32,
        motion: Option<u8>,
        points: i16,
        scored: bool,
    },
    Throw,
    Counter {
        defender: usize,
        flags: u32,
    },
    Caught {
        defender: usize,
        definition: u16,
    },
    Grab {
        target: usize,
        action: i32,
        by_item: bool,
    },
    Slow,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum HitEvent {
    ClashFlash(u8),
    Xray(u8),
    Ranbu(u16, u8),
    CancelStealth {
        actor: usize,
        multiple: bool,
    },
    StealthCut(u8, u8),
    StealthTrim,
    StealthBlur(u8),
    StealthFlash,
    Rumble {
        port: u8,
        pulse: crate::input::Pulse,
        small: i16,
        large: i16,
        frames: i32,
    },
    KillTechCamera(u32),
    EventCamera {
        owner: Option<usize>,
        scene: u8,
        event_group: bool,
        auto_finish: bool,
    },
    KillEventCamera(usize),
    RenewCamera(u8),
    Skin(usize, u16),
    Actor(usize, ActorResponse),
    Item(usize, ItemResponse),
    LifeGauge {
        actor: usize,
        life: f32,
        /// DamageWork resets the attacker's previous life to the current value.
        previous: Option<f32>,
        poison: bool,
    },
    Shape(usize),
    Effect {
        actor: usize,
        kind: u16,
        position: Vec3,
        angles: Vec3,
    },
    Noise {
        position: Vec3,
        range_squared: f32,
        kind: i16,
        difficulty: i16,
    },
    Injured(usize),
    GroundEffect {
        kind: u16,
        position: Vec3,
    },
    Drop {
        actor: usize,
        item: i16,
        action: i16,
        facing: f32,
        points: i16,
    },
    DropWeapon {
        actor: usize,
        item: i16,
        position: Vec3,
    },
    TechCamera {
        actor: usize,
        target: Option<usize>,
        action: i32,
        mode: u8,
    },
    Summon {
        actor: usize,
        position: Vec3,
        angles: Vec3,
    },
    Corpse(usize),
    ForgetCorpse(usize),
    // The request takes a copy before later callbacks move the source.
    Sound(usize, u16, Vec3),
    ObjectLoop {
        actor: usize,
        sound: u16,
        position: Vec3,
    },
    StopObjectLoop {
        actor: usize,
        sound: u16,
    },
    PositionSound(u16, Vec3),
    StopSound(u16),
    SimpleEffect(u16),
    EnemyMotion(usize, i32),
    Communication {
        sender: usize,
        target: Option<usize>,
        kind: u8,
        frames: i16,
    },
    LoopSound {
        item: usize,
        position: Vec3,
        channel: u8,
    },
    ItemEffect {
        item: usize,
        kind: u16,
    },
    FireworkLaunch(Vec3),
    FireworkBurst(Vec3),
    Quake {
        position: Vec3,
        quake: [f32; 3],
        horizontal_chance: i16,
    },
    Blast {
        position: Vec3,
        quake_origin: Vec3,
        wind: [f32; 3],
        quake: [f32; 3],
        horizontal_chance: i16,
    },
    BearDamage(usize, usize),
    KillPlayerTechCamera {
        player: usize,
        mode: u32,
    },
    RenewPlayerCamera {
        player: usize,
        mode: u8,
    },
    PlayerClashFlash {
        player: usize,
        alpha: u8,
    },
    DeathPool {
        actor: usize,
        position: Vec3,
    },
}

impl HitEvent {
    pub(crate) fn enemy_life(c: &Character) -> Self {
        Self::LifeGauge {
            actor: c.id,
            life: c.life,
            previous: Some(c.previous_life),
            poison: c.poison_flags & 3 != 0,
        }
    }
}

impl Character {
    fn face_source(&mut self, source: &Opponent) {
        let delta = self.stage_position - source.position;
        self.rotation.y = wrap(crate::math::atan2(delta.x, delta.z));
        self.action_flags2 |= 0x800;
    }

    fn respond(&mut self, action: i32) {
        self.change_action(action);
        self.think(6);
    }

    pub fn guard_sound(&self) -> Option<u16> {
        match self.damage.flags & 0x3f {
            1 | 2 => Some(0x26),
            3..=9 => Some(0x29),
            _ => None,
        }
    }
}

impl Mission {
    pub(crate) fn actor_response(&mut self, id: usize, response: ActorResponse) {
        self.hit_events.push(HitEvent::Actor(id, response));
    }

    fn item_response(&mut self, id: usize, response: ItemResponse) {
        if let ItemResponse::Reflect(owner) | ItemResponse::Deflect(owner) = response
            && let Some(contact) = self.combat.object_mut(Some(id))
        {
            contact.owner = Some(owner);
        }
        if let Some(item) = self.items.item_mut(id) {
            match response {
                ItemResponse::Omen(target) | ItemResponse::Koma(target) => {
                    item.attach_enemy_shot(target, &mut self.combat, &mut self.hit_events)
                }
                _ => item.respond(response),
            }
        }
        self.hit_events.push(HitEvent::Item(id, response));
    }

    fn consume(&mut self, source: &Opponent) {
        use ItemResponse::*;
        let action = match source.category {
            0x2713 | 0x2717 | 0x2714 | 0x2742 | 0x276c..=0x276e | 0x2748 | 0x2770 => Destroy,
            0x273a => ReturnSpikes,
            0x276a => Burn,
            _ => return,
        };
        self.item_response(source.id, action);
    }

    fn effect(&mut self, c: &Character, model: &Model, kind: u16, bone: usize, offset: f32) {
        let mut position = model.bone_position(bone);
        if offset != 0.0 {
            let (sin, cos) = sin_cos(c.rotation.y);
            position.x -= offset * sin;
            position.z -= offset * cos;
        }
        self.hit_events.push(HitEvent::Effect {
            actor: c.id,
            kind,
            position,
            angles: model.angles,
        });
    }

    pub(crate) fn change_damage(
        &mut self,
        c: &mut Character,
        model: &mut Model,
        id: usize,
        flags: u32,
    ) -> tenchu_assets::Result<()> {
        let source = self
            .combat
            .partner_mut(id)
            .ok_or("Missing Kurenai damage source")?;
        source.strike.flags = flags;
        let source = *source;
        self.actor_response(id, ActorResponse::AttackFlags(flags));
        self.start_damage(c, model, &source);
        Ok(())
    }

    fn start_damage(&mut self, c: &mut Character, model: &mut Model, source: &Opponent) {
        c.previous_life = c.life;
        self.damage_work(c, model, source, false);
        c.rotation.x = 0.;
        c.damage.successive = 0;
        c.think(6);
        c.change_action(match source.strike.flags & 0xfc0 {
            0x100 => 0x2e,
            0xc0 => 0x2f,
            0x40 => 0x2c,
            0x80 => 0x2d,
            0x140 => 0x2a,
            _ => 0x24,
        });
    }

    fn damage_work(
        &mut self,
        c: &mut Character,
        model: &mut Model,
        source: &Opponent,
        reverse: bool,
    ) {
        let pos = if source.category == 0x271f {
            source.effect_position
        } else {
            source.position
        };
        let delta = pos - c.stage_position;
        let d = &mut c.damage;
        d.position = pos;
        d.angle = wrap(between(delta.x, delta.z, c.rotation.y));
        if (-FRAC_PI_2..=FRAC_PI_2).contains(&d.angle) {
            c.flags |= 0x40000000;
        } else {
            c.flags &= !0x40000000;
        }
        d.flags = source.strike.flags;
        d.category = source.category;
        if reverse {
            d.source = Some(c.id);
            d.target = Some(source.id);
            d.owner = d.source;
        } else {
            d.source = Some(source.id);
            d.target = Some(c.id);
            d.owner = source.owner.or(d.source);
        }
        c.action_flags2 |= 8;
        if c.control_type == 0
            && let Some(owner) = self.combat.damage_owner(d.owner)
            && (1000..10000).contains(&owner.category)
        {
            self.hit_events.push(HitEvent::LifeGauge {
                actor: owner.id,
                life: owner.life,
                previous: None,
                poison: self
                    .combat
                    .poses
                    .get(&owner.id)
                    .is_some_and(|pose| pose.poisoned),
            });
        }
        model.shapes[0].animate(3, true);
        model.shapes[1].animate(5, true);
        model.relax_hands();
        self.hit_events.push(HitEvent::Shape(c.id));
    }

    fn stop_pair_attack(&mut self, c: &mut Character, victim: usize) {
        c.strike.slots = [None; 2];
        // Co-op queues both contacts before either player runs. Once the
        // first grab succeeds, the disabled strike cannot start a second
        // pair. Keep the other contact if the first hero evaded the grab.
        if let [Some(first), Some(other)] = &mut self.combat.players
            && first.id == victim
            && other.last_hit == Some(c.id)
            && other.hit_confirmed != 0
        {
            other.last_hit = None;
            other.hit_confirmed = 0;
            if c.strike.hit_object == Some(other.id) {
                c.strike.hit_object = Some(victim);
            }
        }
    }

    /// Apply the paired write to the other actor before the next task.
    pub fn apply_response(
        &mut self,
        c: &mut Character,
        model: &mut Model,
        response: ActorResponse,
    ) {
        use ActorResponse::*;
        match response {
            Clash(source) => {
                c.change_action(0x4a);
                c.damage.source = Some(source);
                c.damage.target = Some(c.id);
                c.flags |= 0x40;
                c.action_flags2 |= 0x200;
            }
            ClashOutcome(outcome) => c.clash.outcome = outcome,
            AttackFlags(flags) => c.strike.flags = flags,
            ClearThrow => c.action_flags2 &= !0x200000000,
            PairedMotion(motion) => c.paired_motion = motion,
            GrabLock(fixed) => {
                if fixed {
                    c.flags |= 0x800000;
                } else {
                    c.flags &= !0x800000;
                }
            }
            Grapple {
                source,
                target,
                other,
                special,
            } => {
                let attacker = c.id == source;
                c.think(6);
                c.flags = (c.flags | 0x40) & !0x400;
                model.bone10 = Default::default();
                c.action_flags = 0x2000;
                c.damage.source = Some(source);
                c.damage.target = Some(target);
                c.offset_release = i8::from(attacker);
                if special || !attacker {
                    c.damage.owner = Some(source);
                }
                if special == attacker {
                    c.set_action(if special { 0x44 } else { 0x43 });
                    c.damage.target_motions = Some(other);
                    c.action_flags2 |= 0x800020;
                } else {
                    c.change_action(if special { 0x45 } else { 0x42 });
                    c.action_flags2 &= !0x20;
                }
                // A special grab borrows the receiver's action table. A
                // strike can select the same IDs from the attacker's table.
                c.alternate_grab = special;
            }
            Carry { source, definition } => {
                c.set_action(0x41);
                c.damage.source = Some(source);
                c.damage.target = Some(c.id);
                c.damage.target_motions = Some(definition);
            }
            Pair { source, target } => {
                if c.id == source {
                    c.end_pair(self, false);
                }
                c.pair_with(source, target);
            }
            StealthPoint => c.kaiden_points = c.kaiden_points.wrapping_add(1),
            Shift(step) => {
                c.position += step;
                c.stage_position += step;
                model.translation += step;
                if let Some(pose) = self.combat.poses.get_mut(&c.id) {
                    pose.translation = model.translation;
                }
            }
            Unpair { .. } => c.offset_partner = None,
            Paralyze { source, definition } => {
                c.damage.target = Some(c.id);
                c.damage.source = Some(source);
                c.action_flags2 |= 8;
                c.damage.target_motions = Some(definition);
                c.flags &= !0x80000400;
                model.bone10 = Default::default();
                c.behavior_state = 1;
                c.behavior_step = 0;
                c.think(6);
                c.action_flags |= 0x40000000000;
                self.end_poison(c);
                c.set_action(0x69);
            }
            Assassinate {
                source,
                definition,
                action,
                motion,
                points,
                scored,
            } => {
                model.lod = 0;
                c.damage.source = Some(source);
                c.damage.target = Some(c.id);
                c.body_disabled = true;
                c.previous_life = c.life;
                c.life = 0.;
                c.action_flags2 = (c.action_flags2 | 8) & !0x200100;
                c.damage.target_motions = Some(definition);
                c.flags &= !0x80000400;
                model.bone10 = Default::default();
                c.think(6);
                c.action_flags |= 0x4000;
                self.end_poison(c);
                c.set_action(action);
                c.kaiden_points = points;
                if motion.is_none() {
                    c.offset_release = 13;
                }
                if scored {
                    c.action_flags2 |= 0x100000000;
                }
            }
            DisguiseEnd => c.disguise_time = 0,
            HoldDamage(damage) => {
                c.strike.flags = 1;
                c.strike.damage = damage;
            }
            TechniqueTarget => {
                c.flags &= !0x400;
                model.bone10 = Default::default();
            }
            Throw => c.action_flags2 |= 0x200000000,
            Counter { defender, flags } => {
                c.damage.source = Some(defender);
                c.damage.target = Some(c.id);
                c.damage.owner = Some(defender);
                if flags == 0 {
                    c.change_action(0x1f);
                } else if let Some(mut source) = self.combat.object(Some(defender)).copied() {
                    // An enemy can counter before its next contact update.
                    // ChangeDamageProcess writes the counter flags first.
                    source.strike.flags = flags;
                    self.start_damage(c, model, &source);
                    self.hit_events.push(c.sound_event(0x27));
                }
                c.think(6);
            }
            Caught {
                defender,
                definition,
            } => {
                c.think(6);
                c.set_action(0x47);
                c.damage.target_motions = Some(definition);
                c.flags |= 0x40;
                c.damage.target = Some(c.id);
                c.damage.source = Some(defender);
                self.stop_pair_attack(c, defender);
            }
            Grab {
                target,
                action,
                by_item,
            } => {
                c.respond(action);
                c.damage.target = Some(target);
                c.damage.source = Some(c.id);
                if !by_item {
                    c.flags |= 0x40;
                    c.action_flags2 |= 0x800000;
                    self.stop_pair_attack(c, target);
                }
            }
            Slow => model.set_slow_frames(4),
        }
        c.release_hands(model);
    }

    pub fn damage_hit(
        &mut self,
        c: &mut Character,
        model: &mut Model,
        stage: &Stage,
        held: u16,
        rates: &EnemyRates,
        timer: &mut impl FnMut() -> u16,
    ) -> bool {
        let Some(mut source) = c.incoming(self).copied() else {
            return false;
        };
        let guard = c.guard_response(&source, held, self, rates, timer);
        if guard != 0 {
            return self.block(c, &mut source, model, guard);
        }
        let response = self.classify(c, &source, model, stage, timer);
        if !matches!(response, -1 | 21) {
            self.damage_work(c, model, &source, false);
            self.consume(&source);
        }
        self.react(c, &source, model, response)
    }
}

impl Mission {
    pub(crate) fn injured(
        &mut self,
        data: &Resources,
        c: &mut Character,
    ) -> tenchu_assets::Result<()> {
        if c.control_type != 0 && !c.chase_exempt && c.life >= 1.0 {
            if c.behavior_state < 12 {
                c.behavior_state = 12;
                c.behavior_step = 0;
                c.item_evasion_cooldown = 0;
            }
            self.alert(data, c, 12, 0)?;
            self.hit_events.push(HitEvent::Injured(c.id));
        }
        Ok(())
    }

    pub fn poison(
        &mut self,
        c: &mut Character,
        model: &Model,
        seconds: i16,
        interval: i16,
        flags: u8,
        source: Option<usize>,
    ) {
        c.poison_duration = seconds.wrapping_add(2).wrapping_mul(60);
        c.poison_interval = interval;
        if c.poison_flags & flags == 0 {
            self.effect(c, model, 0x60, 11, 0.0);
        }
        c.poison_flags |= flags;
        c.poison_owner = source;
        if c.control_type == 0 {
            c.poison_owner = None;
            self.player_life.status = (self.player_life.status & !0x10) | 0x20;
        }
    }

    pub fn end_poison(&mut self, c: &mut Character) {
        c.poison_flags &= !3;
        c.poison_owner = None;
        c.poison_duration = 0;
        if c.control_type == 0 {
            self.player_life.status &= !0x20;
        }
    }
}

impl Character {
    pub(crate) fn hold_damage(
        &mut self,
        m: &mut Mission,
        damage: f32,
        timer: &mut impl FnMut() -> u16,
    ) {
        let c = self;
        // Em06_KomaDamageOffset restores damageSource from damageOwner.
        // The top can outlast its thrower's contact and model.
        let Some(source) = m.combat.damage_owner_mut(c.damage.source) else {
            return;
        };
        source.strike.flags = 1;
        source.strike.damage = damage;
        let source = *source;
        m.actor_response(source.id, ActorResponse::HoldDamage(damage));
        // CmnJob_LifeSetDirect assigns the owner at the actual hit. A
        // counter can enter 0x47 with the preceding attack's owner.
        c.damage.owner = Some(source.id);
        m.lose_life(c, c.armored_damage(&source), Some(&source), 0, timer);
        if c.control_type == 0 {
            m.hit_events.push(HitEvent::Rumble {
                port: 0,
                pulse: crate::input::Pulse::Grab,
                small: 1,
                large: 100,
                frames: 30,
            });
        } else {
            m.hit_events.push(HitEvent::enemy_life(c));
        }
    }
}
