use super::*;
use std::sync::Arc;
use tenchu_assets::{
    audio::voice::VoiceSet,
    executable::{DeathEvent, MotionRegistration},
    tenchu2::registry::{StealthEffect, StealthEvent},
};

// Each edition reserves a contiguous clip bank per hero, in registry order.
pub const JP_CLIPS: i16 = 0x3000;
pub const EU_CLIPS: i16 = 0x4800;
pub const HERO_CLIPS: i16 = 0x800;

pub fn unarmed_pair(kind: i16, action: i16, clip: i16) -> bool {
    matches!((kind, action), (0, 0x716) | (1, 0x719))
        || action == MOT_ATTACK_IMPORTED_LAST
            && [JP_CLIPS, EU_CLIPS]
                .into_iter()
                .any(|base| (base..base + 2 * HERO_CLIPS).contains(&clip))
}

pub const SOUND_BANK: i16 = -4;
pub const SOUND_EVENT: i16 = 0x2000;
const TABLES: usize = 6;
const VICTIM_VOICE: i16 = 0x20;
const BLOOD: i16 = 0x21;
const ATTACKER_CUE: i16 = 0x22;
const HOLD: i16 = 0x23;
const RELEASE: i16 = 0x24;
const FREEZE: i16 = 0x25;
const FINISH: i16 = 0x26;
const FOCUS: i16 = 0x27;

pub struct Imported {
    pub motions: Vec<MotionRegistration>,
    pub clips: Vec<Clip>,
    pub events: [Vec<StealthEvent>; 7],
    pub sound: Arc<VoiceSet>,
}

fn stored(event: StealthEvent) -> DeathEvent {
    let (action, payload) = match event.effect {
        StealthEffect::VictimVoice(id) => (VICTIM_VOICE, [i16::from(id), 0]),
        StealthEffect::Blood { joint, turn } => (BLOOD, [joint as i16, turn]),
        StealthEffect::AttackerCue(id) => (ATTACKER_CUE, [i16::from(id), 0]),
        StealthEffect::HoldWeapon => (HOLD, [0; 2]),
        StealthEffect::ReleaseWeapon => (RELEASE, [0; 2]),
        StealthEffect::FreezeRoot => (FREEZE, [0; 2]),
        StealthEffect::Finish => (FINISH, [0; 2]),
        StealthEffect::FocusVictim => (FOCUS, [0; 2]),
    };
    DeathEvent {
        frame: event.frame,
        action,
        payload,
    }
}

pub(crate) fn events(
    mission: &tenchu_assets::stage::MissionAssets,
    action: i16,
) -> Option<&[DeathEvent]> {
    let index = if (MOT_DEAD_IMPORTED_FRONT..=MOT_DEAD_IMPORTED_LAST).contains(&action) {
        let style = (action - MOT_DEAD_IMPORTED_FRONT) as usize;
        if style < 4 {
            TABLES + style
        } else {
            TABLES + 4 + 21 + style - 4
        }
    } else if (MOT_DEAD_ENEMY_T2..=MOT_DEAD_ENEMY_T2_LAST).contains(&action) {
        TABLES + 4 + (action - MOT_DEAD_ENEMY_T2) as usize
    } else {
        return None;
    };
    mission.death_events.get(index).map(Vec::as_slice)
}

pub(crate) fn effect(event: &DeathEvent) -> Result<StealthEffect> {
    Ok(match event.action {
        VICTIM_VOICE => StealthEffect::VictimVoice(event.payload[0] as u8),
        BLOOD => StealthEffect::Blood {
            joint: event.payload[0] as usize,
            turn: event.payload[1],
        },
        ATTACKER_CUE => StealthEffect::AttackerCue(event.payload[0] as u8),
        HOLD => StealthEffect::HoldWeapon,
        RELEASE => StealthEffect::ReleaseWeapon,
        FREEZE => StealthEffect::FreezeRoot,
        FINISH => StealthEffect::Finish,
        FOCUS => StealthEffect::FocusVictim,
        _ => return Err("Unknown imported stealth event".into()),
    })
}

pub(crate) fn attack(action: i16) -> bool {
    (MOT_ATTACK_IMPORTED_FRONT..=MOT_ATTACK_IMPORTED_LAST).contains(&action)
        || (MOT_ATTACK_ENEMY_T2..=MOT_ATTACK_ENEMY_T2_LAST).contains(&action)
}

pub(crate) fn death(action: i16) -> bool {
    (MOT_DEAD_IMPORTED_FRONT..=MOT_DEAD_IMPORTED_LAST).contains(&action)
        || (MOT_DEAD_ENEMY_T2..=MOT_DEAD_ENEMY_T2_LAST).contains(&action)
}

// The first four pairs retain their v0.43 action IDs; extra pairs follow them.
pub fn enemy_offset(hero: i16, style: i16) -> i16 {
    if style < 4 {
        hero * 4 + style
    } else {
        12 + hero * 3 + style - 4
    }
}

pub(crate) fn enemy_pair(offset: i16) -> (i16, i16) {
    if offset < 12 {
        (offset / 4, offset % 4)
    } else {
        ((offset - 12) / 3, 4 + (offset - 12) % 3)
    }
}

pub(crate) fn sound(action: i16, cue: i16) -> i16 {
    let bank = if (MOT_DEAD_ENEMY_T2..=MOT_DEAD_ENEMY_T2_LAST).contains(&action) {
        enemy_pair(action - MOT_DEAD_ENEMY_T2).0 + 1
    } else {
        0
    };
    SOUND_EVENT | bank << 8 | cue
}

pub(crate) fn sound_bank(event: i16) -> i16 {
    let source = (event >> 8) & 0xf;
    if source == 0 { SOUND_BANK } else { -5 - source }
}

pub(crate) fn install_events(
    mission: &mut tenchu_assets::stage::MissionAssets,
    source: &Imported,
    hero: Option<i16>,
) {
    let bank = hero.map_or(0, |hero| hero + 1);
    for (style, events) in source.events.iter().enumerate() {
        // Keep the four original registrations/event slots stable for existing saves.
        let index = if let Some(hero) = hero {
            TABLES + 4 + enemy_offset(hero, style as i16) as usize
        } else if style < 4 {
            TABLES + style
        } else {
            TABLES + 4 + 21 + style - 4
        };
        if mission.death_events.len() <= index {
            mission.death_events.resize_with(index + 1, Vec::new);
        }
        mission.death_events[index] = events.iter().copied().map(stored).collect();
    }
    Arc::make_mut(&mut mission.moveset_voices)
        .insert(sound_bank(SOUND_EVENT | bank << 8), source.sound.clone());
}

impl Game {
    pub fn imported_kill_active(&self) -> bool {
        (MOT_ATTACK_IMPORTED_FRONT..=MOT_ATTACK_IMPORTED_LAST)
            .contains(&self.player().motion.action)
            || self.roster.order.iter().any(|&id| {
                let actor = self.roster.get(id);
                death(actor.motion.action) && actor.motion.loops >= 0
            })
    }

    pub fn set_imported_player_kills(&mut self, source: Option<&Imported>) -> Result<bool> {
        let motions = &self.mission.characters[self.player().definition].motions;
        let current = motions
            .iter()
            .find(|m| m.action == MOT_ATTACK_IMPORTED_FRONT)
            .map(|m| m.clip);
        let desired = source
            .and_then(|s| {
                s.motions
                    .iter()
                    .find(|m| m.action == MOT_ATTACK_IMPORTED_FRONT)
            })
            .map(|m| m.clip);
        if current == desired
            && source.is_none_or(|source| {
                source.motions.iter().all(|new| {
                    motions
                        .iter()
                        .any(|old| old.action == new.action && old.clip == new.clip)
                })
            })
        {
            return Ok(false);
        }
        if self.cinematic.active
            || self.player().scripted
            || self.player().health <= 0
            || self.imported_kill_active()
        {
            return Err(
                "Change imported stealth kills after the current execution and outside a cutscene"
                    .into(),
            );
        }
        let definition = self.player().definition;
        let original = *self.moveset.original.get_or_insert(definition);
        let index = *self.moveset.definition.get_or_insert_with(|| {
            self.mission
                .characters
                .push(self.mission.characters[original].clone());
            self.mission.characters.len() - 1
        });
        if definition != index {
            self.mission.characters[index] = self.mission.characters[definition].clone();
        }
        let motions = &mut self.mission.characters[index].motions;
        motions.retain(|m| {
            !(MOT_ATTACK_IMPORTED_FRONT..=MOT_ATTACK_IMPORTED_LAST).contains(&m.action)
                && !(MOT_DEAD_IMPORTED_FRONT..=MOT_DEAD_IMPORTED_LAST).contains(&m.action)
        });
        if let Some(source) = source {
            motions.extend(source.motions.iter().cloned());
            for clip in &source.clips {
                if !self.mission.clips.iter().any(|c| c.id == clip.id) {
                    Arc::make_mut(&mut self.mission.clips).push(clip.clone());
                }
            }
            install_events(&mut self.mission, source, None);
        }
        self.roster.get_mut(self.player_id).definition = index;
        Ok(true)
    }

    pub(crate) fn imported_kill_focus(&self) -> Option<usize> {
        if !(MOT_ATTACK_IMPORTED_FRONT..=MOT_ATTACK_IMPORTED_LAST)
            .contains(&self.player().motion.action)
        {
            return None;
        }
        let target = self.player().target?;
        self.roster.order.iter().copied().find(|&id| {
            let actor = self.roster.get(id);
            actor.root_model == target
                && actor.motion.loops >= 0
                && events(&self.mission, actor.motion.action).is_some_and(|events| {
                    events
                        .iter()
                        .any(|event| event.action == FOCUS && event.frame < actor.motion.count)
                })
        })
    }
}
