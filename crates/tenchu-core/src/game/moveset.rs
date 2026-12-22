use super::Game;
use crate::{Result, actor::Context, ids::*, motion::Motion, scene::ModelId};
use std::collections::BTreeMap;
use tenchu_assets::{executable::Character, motion::Clip};
mod equipment;
pub mod stealth;
pub const SELECTED_WEAPON_VOICE: i16 = -1;
pub const SELECTED_VOICE: i16 = -2;
pub const UNARMED_VOICE: i16 = -3;
pub const UNARMED_SWING_FALLBACK: i16 = -5;
pub const CAMPAIGN_WEAPON_VOICE: i16 = -9;
pub const CONNECTED_FISTS: i16 = -10;

pub struct Imported {
    pub voice: Option<std::sync::Arc<tenchu_assets::audio::voice::VoiceSet>>,
    pub character: Character,
    pub clips: Vec<Clip>,
    pub weapon_frames: Vec<(i16, tenchu_assets::weapon::WeaponTransition)>,
    pub attacks: Vec<(
        tenchu_assets::weapon::Attack,
        tenchu_assets::weapon::ImportedAttack,
    )>,
    pub equipment: tenchu_assets::weapon::Equipment,
    pub stealth: Option<stealth::Imported>,
}

/// A move resolved against the connected discs, before conversion to either host.
/// Native contact indices refer to the shared Gaisen weapon table.
pub struct Move<'a> {
    pub clip: &'a Clip,
    pub imported: Option<&'a Imported>,
    pub weapon: i16,
    pub hitboxes: [Option<usize>; 2],
    pub stance_yaw: Option<i16>,
}

pub type Mix<'a> = BTreeMap<i16, Move<'a>>;

pub fn stance_yaw(character: &Character, clips: &[Clip]) -> Option<i16> {
    let stance = character
        .motions
        .iter()
        .find(|r| r.action == MOT_ENGAGE_STANCE)?;
    let clip = clips.iter().find(|c| c.id == stance.clip)?;
    Some(clip.bones.first()?.first()?.value[1])
}

/// Gaisen action, T2 action and source stance yaw for attacks that would
/// otherwise inherit a different waist angle from the selected stance.
pub fn mixed_attack_yaws(
    character: &Character,
    clips: &[Clip],
    mix: &Mix<'_>,
) -> impl Iterator<Item = (i16, i16, i16)> {
    let base = stance_yaw(character, clips);
    let stance = mix.get(&MOT_ENGAGE_STANCE).map_or(base, |m| m.stance_yaw);
    T2_ACTIONS.iter().filter_map(move |&(action, native)| {
        if !(0x900..0x916).contains(&native) {
            return None;
        }
        let source = mix.get(&action).map_or(base, |m| m.stance_yaw)?;
        (Some(source) != stance).then_some((action, native, source))
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Options {
    pub player_movement: bool,
    pub no_idle_taunts: bool,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct State {
    pub kind: Option<i16>,
    pub options: Options,
    mix: Vec<(i16, i16, i16, Option<i16>)>,
    original: Option<usize>,
    definition: Option<usize>,
    weapons: Vec<ModelId>,
    pub weapon_model: String,
    pub voice_model: String,
}

impl State {
    pub fn matches(&self, kind: Option<i16>, options: Options) -> bool {
        self.matches_style(kind, options, &Mix::new())
    }

    pub fn matches_style(&self, kind: Option<i16>, options: Options, mix: &Mix<'_>) -> bool {
        self.kind == kind
            && (kind.is_none() || self.options == options)
            && self.mix.iter().copied().eq(move_ids(mix))
    }
}

fn move_ids(mix: &Mix<'_>) -> impl Iterator<Item = (i16, i16, i16, Option<i16>)> {
    mix.iter()
        .map(|(&action, m)| (action, m.clip.id, m.weapon, m.stance_yaw))
}

impl Game {
    fn register_attacks(&mut self, source: &Imported, only: Option<i16>) {
        self.mission.weapons.imported_weapon_frames.extend(
            source
                .weapon_frames
                .iter()
                .copied()
                .filter(|(id, _)| only.is_none_or(|c| c == *id)),
        );
        for (attack, contacts) in &source.attacks {
            if only.is_some_and(|id| id != attack.clip) {
                continue;
            }
            let weapons = &mut self.mission.weapons;
            if let Some(existing) = weapons.attacks.iter_mut().find(|a| a.clip == attack.clip) {
                *existing = attack.clone();
            } else {
                weapons.attacks.push(attack.clone());
            }
            weapons
                .imported_attacks
                .insert(attack.clip, contacts.clone());
        }
    }

    pub fn set_imported_player_moveset(
        &mut self,
        source: &Imported,
        options: Options,
    ) -> Result<()> {
        self.set_player_style(
            Some(&source.character),
            &source.clips,
            Some(source),
            options,
            &Mix::new(),
        )
    }

    fn import_player_weapons(
        &mut self,
        equipment: &tenchu_assets::weapon::Equipment,
    ) -> Result<()> {
        use crate::actor::Weapon;
        use crate::math::Matrix;
        use std::sync::Arc;
        let actor = self.roster.get_mut(self.player_id);
        actor.weapons.fill(None);
        actor.imported_weapon_draw = Some(equipment.draw);
        for attachment in &equipment.attachments {
            let model = &attachment.model;
            let weapons = &mut self.mission.weapons;
            let kind = if let Some((&id, _)) = weapons
                .imported_models
                .iter()
                .find(|(_, m)| m.id == model.id)
            {
                id
            } else {
                let id = (i16::MIN..0)
                    .find(|id| !weapons.models.contains_key(id))
                    .ok_or("Too many imported weapons")?;
                Arc::make_mut(&mut weapons.models).insert(id, model.geometry.clone());
                weapons.names.insert(id, model.id.clone());
                Arc::make_mut(&mut weapons.imported_models).insert(id, model.clone());
                id
            };
            let parent = *actor
                .parts
                .get(attachment.part)
                .ok_or("Missing imported weapon attachment")?;
            let slot = attachment.slot;
            let model = *self
                .moveset
                .weapons
                .get(slot)
                .ok_or("Invalid imported weapon slot")?;
            self.scene.models[model].parent = Some(parent);
            self.scene.update(
                model,
                Matrix {
                    translation: attachment.position.map(i32::from).into(),
                    ..Default::default()
                },
            );
            actor.weapons[slot] = Some(Weapon {
                kind,
                model,
                rendered: Matrix::default(),
                imported_contact: Some(attachment.melee),
            });
        }
        if actor.attribute & ATTR_WEAPON_DRAWN != 0 {
            equipment.draw.swap(&mut actor.weapons);
        }
        actor.initialize_rendered(&self.scene, &self.math);
        Ok(())
    }

    pub fn set_player_moveset(
        &mut self,
        character: Option<&Character>,
        clips: &[Clip],
        options: Options,
    ) -> Result<()> {
        self.set_player_style(character, clips, None, options, &Mix::new())
    }

    pub fn set_player_style(
        &mut self,
        character: Option<&Character>,
        clips: &[Clip],
        imported: Option<&Imported>,
        options: Options,
        mix: &Mix<'_>,
    ) -> Result<()> {
        let kind = character.map(|c| c.kind);
        if self.moveset.matches_style(kind, options, mix) {
            return Ok(());
        }
        if self.cinematic.active
            || self.player().scripted
            || self.player().health <= 0
            || self.imported_kill_active()
        {
            return Err("Change movesets with a living player outside a cutscene".into());
        }
        let original = *self
            .moveset
            .original
            .get_or_insert(self.player().definition);
        let base = &self.mission.characters[original];
        let replacement = character.map(|source| {
            let mut result = base.clone();
            if !options.player_movement {
                result.turn = source.turn;
            }
            let owns_attack = source.motions.iter().any(|r| {
                r.action == MOT_ATTACK && clips.iter().any(|c| c.id == r.clip)
            });
            if owns_attack {
                result.weapon = source.weapon;
                result.motions.retain(|r| {
                    !matches!(r.action, MOT_ATTACK..=MOT_ATTACK_LUNGE | MOT_ATTACK_BACK..=MOT_ATTACK_TAUNT)
                });
            }
            for entry in &source.motions {
                // An imported full style historically kept the host aerial pair.
                if (imported.is_some() && matches!(entry.action, MOT_ATTACK_DIVE | MOT_ATTACK_DIVE_LAND))
                    || (options.player_movement && is_movement(entry.action))
                {
                    continue;
                }
                if clips.iter().any(|c| c.id == entry.clip) {
                    result.motions.retain(|r| r.action != entry.action);
                    result.motions.push(entry.clone());
                }
            }
            for (&action, m) in mix {
                result.motions.retain(|r| r.action != action);
                result.motions.push(tenchu_assets::executable::MotionRegistration {
                    action,
                    clip: m.clip.id,
                });
            }
            result
        });
        let actor = self.roster.get_mut(self.player_id);
        let mut ctx = Context {
            mission: &mut self.mission,
            math: &self.math,
            body: &self.body,
            cursor: &mut self.cursor,
            random: &mut self.random,
            effects: &mut self.effects,
            scene: &mut self.scene,
            collision: &mut self.collision,
            camera: &mut self.camera,
            drawing: &mut self.drawing,
        };
        actor.clear_attack(&mut ctx, 3)?;
        if let Some(replacement) = replacement {
            for registration in &replacement.motions {
                if !ctx.mission.clips.iter().any(|c| c.id == registration.clip)
                    && let Some(clip) = mix
                        .get(&registration.action)
                        .map(|m| m.clip)
                        .or_else(|| clips.iter().find(|c| c.id == registration.clip))
                {
                    std::sync::Arc::make_mut(&mut ctx.mission.clips).push(clip.clone());
                }
            }
            let index = *self.moveset.definition.get_or_insert_with(|| {
                ctx.mission.characters.push(replacement.clone());
                ctx.mission.characters.len() - 1
            });
            ctx.mission.characters[index] = replacement;
            actor.definition = index;
        } else {
            actor.definition = original;
            for (&action, movement) in mix {
                if matches!(action, MOT_STATE_DRAW | MOT_STATE_SHEATHE)
                    && !ctx
                        .mission
                        .clips
                        .iter()
                        .any(|clip| clip.id == movement.clip.id)
                {
                    std::sync::Arc::make_mut(&mut ctx.mission.clips).push(movement.clip.clone());
                }
            }
        }
        actor.mixed_attack_yaws.clear();
        if let Some(source) = character {
            actor.mixed_attack_yaws.extend(
                mixed_attack_yaws(source, clips, mix).map(|(action, _, yaw)| (action, yaw)),
            );
        }
        actor.mixed_weapons.clear();
        for (&action, m) in mix {
            if matches!(action, MOT_ATTACK..=MOT_ATTACK_TAUNT | MOT_UNARMED_FINISH) {
                actor.mixed_weapons.insert(action, (m.weapon, m.hitboxes));
            }
        }
        actor.sheathing_motions = character
            .into_iter()
            .flat_map(|source| &source.motions)
            .filter(|r| !mix.contains_key(&r.action))
            .filter(|r| kind.is_none_or(|kind| !placeholder_idle(kind, r.action)))
            .filter(|r| {
                !options.player_movement || !matches!(r.action, MOT_MOVE..=MOT_MOVE_DASH_LEFT)
            })
            .map(|r| (r.action, r.clip))
            .chain(mix.iter().map(|(&action, m)| (action, m.clip.id)))
            .filter(|&(action, _)| {
                matches!(
                    action,
                    MOT_NORMAL
                        | MOT_NORMAL_TURN_L
                        | MOT_NORMAL_TURN_R
                        | MOT_STATE_DRAW
                        | MOT_STATE_SHEATHE
                        | MOT_MOVE..=MOT_MOVE_DASH_LEFT
                )
            })
            .filter_map(|(action, id)| {
                ctx.mission
                    .clips
                    .iter()
                    .position(|clip| clip.id == id)
                    .map(|clip| (action, clip))
            })
            .collect();
        actor.rebuild_weapons(&mut ctx, &mut self.moveset.weapons)?;
        actor.imported_circle_guard = imported.is_some() || mix.contains_key(&MOT_ENGAGE_GUARD);
        self.moveset.weapon_model.clear();
        std::sync::Arc::make_mut(&mut ctx.mission.moveset_voices).remove(&SELECTED_WEAPON_VOICE);
        actor.motion = Motion::new(&ctx.mission.models[&actor.mesh_kind])?;
        let action = actor.return_normal(&mut ctx, self.player_id)?;
        actor.enter(&ctx, action, false);
        actor.velocity = [0; 3];
        actor.play_pose(&mut ctx)?;
        actor.initialize_rendered(ctx.scene, ctx.math);
        ctx.collision.compute(ctx.scene)?;
        self.moveset.kind = kind;
        self.moveset.options = if kind.is_some() {
            options
        } else {
            Options::default()
        };
        actor.suppress_idle_taunts = self.moveset.options.no_idle_taunts;
        self.moveset.mix = move_ids(mix).collect();
        if let Some(source) = imported {
            self.register_attacks(source, None);
            self.import_player_weapons(&source.equipment)?;
            if let Some(voice) = &source.voice {
                std::sync::Arc::make_mut(&mut self.mission.moveset_voices)
                    .insert(source.character.kind, voice.clone());
            }
        }
        for m in mix.values() {
            if let Some(source) = m.imported {
                self.register_attacks(source, Some(m.clip.id));
            }
        }
        Ok(())
    }
}

fn is_movement(action: i16) -> bool {
    matches!(action,
        MOT_NORMAL_TURN_R | MOT_NORMAL_TURN_L
        | MOT_MOVE..=MOT_MOVE_DASH_LEFT
        | MOT_SWIM..=MOT_SWIM_STROKE
        | MOT_KAGI..=MOT_KAGI_PULL
        | MOT_ENGAGE_TURN_R | MOT_ENGAGE_TURN_L
        | MOT_CHASE..=MOT_CHASE_DASH_FWD
        | MOT_STATE_CLIMB | MOT_STATE_FALL..=MOT_STATE_LAND_FLIP
        | MOT_JUMP..=MOT_JUMP_FLIP
        | MOT_HANG..=MOT_HANG_PULLUP
        | MOT_SQUAT..=MOT_SQUAT_BACKFLIP
        | MOT_STICKON..=MOT_STICKON_SLIDE_R
    )
}

pub fn placeholder_idle(kind: i16, action: i16) -> bool {
    // T1 heroes start armed; their neutral registration is a static attention pose.
    matches!(kind, 0 | 1) && action == MOT_NORMAL
}

/// Potential follow-ups in neutral, right, left order. The original source
/// filters these to its own registrations. A mix may supply additional branches.
pub fn combo(action: i16) -> [Option<i16>; 3] {
    match action {
        MOT_ATTACK => [
            Some(MOT_ATTACK_SLASH2),
            Some(MOT_ATTACK_SLASH2_RIGHT),
            Some(MOT_ATTACK_SLASH2_LEFT),
        ],
        MOT_ATTACK_SLASH2..=MOT_ATTACK_SLASH2_LEFT => [Some(MOT_ATTACK_SLASH3); 3],
        MOT_ATTACK_SLASH3 => [Some(MOT_ATTACK_SLASH4); 3],
        MOT_ATTACK_SLASH4 => [Some(MOT_UNARMED_FINISH); 3],
        MOT_ATTACK_RIGHT1 => [None, Some(MOT_ATTACK_RIGHT2), Some(MOT_ATTACK_RIGHT2_LEFT)],
        MOT_ATTACK_LEFT1 => [None, Some(MOT_ATTACK_LEFT2_RIGHT), Some(MOT_ATTACK_LEFT2)],
        _ => [None; 3],
    }
}

// Gaisen actions with an equivalent in T2's standing, crouch, jump and melee
// controllers. Paired kills and item scripts keep their host registrations.
pub const T2_ACTIONS: &[(i16, i16)] = &[
    (MOT_NORMAL, 0),
    (MOT_NORMAL_TURN_R, 1),
    (MOT_NORMAL_TURN_L, 2),
    (MOT_MOVE, 3),
    (MOT_MOVE_BACK, 4),
    (MOT_ENGAGE_STANCE, 0x100),
    (MOT_ENGAGE_TURN_R, 0x101),
    (MOT_ENGAGE_TURN_L, 0x102),
    (MOT_CHASE, 0x103),
    (MOT_CHASE_BACK, 0x104),
    (MOT_ENGAGE_GUARD, 0x110),
    (MOT_CHASE_DASH_FWD, 0x111),
    (MOT_CHASE_DASH_BACK, 0x112),
    (MOT_CHASE_DASH_RIGHT, 0x113),
    (MOT_CHASE_DASH_LEFT, 0x114),
    (MOT_SQUAT, 0x200),
    (MOT_SQUAT_WALK_F, 0x201),
    (MOT_SQUAT_WALK_B, 0x202),
    (MOT_SQUAT_WALK_R, 0x203),
    (MOT_SQUAT_WALK_L, 0x204),
    (MOT_SQUAT_ROLL_F, 0x210),
    (MOT_SQUAT_ROLL_B, 0x211),
    (MOT_SQUAT_ROLL_R, 0x212),
    (MOT_SQUAT_ROLL_L, 0x213),
    (MOT_SQUAT_BACKFLIP, 0x220),
    (MOT_STICKON, 0x300),
    (MOT_STICKON_SLIDE_L, 0x301),
    (MOT_STICKON_SLIDE_R, 0x302),
    (MOT_JUMP, 0x600),
    (MOT_JUMP_FORWARD, 0x601),
    (MOT_JUMP_BACK, 0x602),
    (MOT_JUMP_RIGHT, 0x603),
    (MOT_JUMP_LEFT, 0x604),
    (MOT_JUMP_WALLKICK, 0x605),
    (MOT_JUMP_RUN, 0x606),
    (MOT_JUMP_FLIP, 0x607),
    (MOT_STATE_DRAW, 0x700),
    (MOT_STATE_SHEATHE, 0x701),
    (MOT_ATTACK, 0x900),
    (MOT_ATTACK_SLASH2, 0x901),
    (MOT_ATTACK_SLASH2_RIGHT, 0x902),
    (MOT_ATTACK_SLASH2_LEFT, 0x903),
    (MOT_ATTACK_SLASH3, 0x904),
    (MOT_ATTACK_SLASH4, 0x905),
    (MOT_UNARMED_FINISH, 0x906),
    (MOT_ATTACK_RIGHT1, 0x907),
    (MOT_ATTACK_RIGHT2, 0x908),
    (MOT_ATTACK_RIGHT2_LEFT, 0x909),
    (MOT_ATTACK_LEFT1, 0x90a),
    (MOT_ATTACK_LEFT2, 0x90b),
    (MOT_ATTACK_LEFT2_RIGHT, 0x90c),
    (MOT_ATTACK_LUNGE, 0x910),
    (MOT_ATTACK_DIVE, 0x911),
    (MOT_ATTACK_DIVE_LAND, 0x912),
    (MOT_ATTACK_LUNGE_BACK, 0x913),
    (MOT_ATTACK_CROUCH, 0x914),
    (MOT_ATTACK_BACK, 0x915),
    (MOT_ENGAGE, 0x916),
];
