use crate::math::Position;
use crate::{Result, camera::Mode, game::Game, ids::ATTR_SUSPEND, math::Math};
use tenchu_assets::audio::voice::{CombatSound, Dialect, Sourced};

pub use tenchu_assets::audio::context::Context as SoundContext;

// The serialized pair stays compatible with existing saves and rewind frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EffectSound(
    pub Position,
    pub i16,
    #[serde(skip)] pub Option<SoundContext>,
);

impl From<(Position, i16)> for EffectSound {
    fn from((position, id): (Position, i16)) -> Self {
        Self(position, id, None)
    }
}

impl EffectSound {
    pub fn contextual(position: Position, id: i16, context: SoundContext) -> Self {
        Self(position, id, Some(context))
    }
}

// Retain the attack's sound source when it ends before audio is presented.
const UNARMED_IMPACT: i16 = 0x4000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sound {
    pub id: i16,
    pub volume: u8,
    pub pan: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct BurningSound {
    pub spatial: bool,
    pub volume: u16,
    pub range: u16,
}

impl Default for BurningSound {
    fn default() -> Self {
        Self {
            spatial: true,
            volume: 35,
            range: 6000,
        }
    }
}

impl BurningSound {
    pub fn sound(
        self,
        listener: Listener,
        math: &Math,
        position: Position,
    ) -> Result<Option<Sound>> {
        if self.volume == 0 {
            return Ok(None);
        }
        let mut sound = Sound::local(0x39);
        if self.spatial {
            let delta = position.wrapping_sub(listener.position);
            let distance = math.length(delta);
            let range = i32::from(self.range.max(1));
            if distance >= range {
                return Ok(None);
            }
            // Preserve retail panning; attenuate in three dimensions, including near the source.
            sound.pan = listener
                .sound(math, Some(position), 0x39)?
                .map_or(64, |s| s.pan);
            let gain = f64::from(range - distance) / f64::from(range);
            sound.volume = (126.0 * gain * gain) as u8;
        }
        sound.volume = (u32::from(sound.volume) * u32::from(self.volume.min(100)) / 100) as u8;
        Ok((sound.volume > 0).then_some(sound))
    }
}

impl Sound {
    pub fn local(id: i16) -> Self {
        Self {
            id,
            volume: if id == 0x12 { 62 } else { 126 },
            pan: 64,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Listener {
    pub position: Position,
    pub yaw: i16,
    pub direction: Option<i16>,
}

impl Listener {
    pub(crate) fn new(position: Position, yaw: i16, camera: &crate::camera::Camera) -> Self {
        Self {
            position,
            yaw,
            direction: (camera.mode == Mode::Direction).then_some(camera.direction[1]),
        }
    }

    pub fn sound(&self, math: &Math, position: Option<Position>, id: i16) -> Result<Option<Sound>> {
        let Some(position) = position else {
            return Ok(Some(Sound::local(id)));
        };
        let [dx, dy, dz] = std::array::from_fn(|i| position[i].wrapping_sub(self.position[i]));
        let distance = math.length(Position::new(dx, 0, dz));
        let dy = dy.wrapping_abs();
        if distance >= 18000 || dy >= 10000 {
            return Ok(None);
        }
        let (direction, volume) = if distance < 2000 && dy < 2000 {
            (0, 127)
        } else {
            let volume = (127 - distance.wrapping_shl(7) / 18000)
                .wrapping_mul(10000i32.wrapping_sub(dy))
                / 10000;
            let mut direction =
                i32::from(math.atan2(dx.wrapping_neg(), dz.wrapping_neg())?) - i32::from(self.yaw);
            if let Some(yaw) = self.direction {
                direction -= i32::from(yaw);
            }
            if direction > 2048 {
                direction = 4096 - direction;
            } else if direction <= -2048 {
                direction += 4096;
            }
            (direction, volume)
        };
        let packed = direction.wrapping_shl(8) | volume;
        let direction = (packed >> 8) as i16;
        let pan = if direction > 0 {
            64 + ((packed >> 8) & 1023) / 16
        } else if direction < 0 {
            64 - i32::from(direction.wrapping_abs() & 1023) / 16
        } else {
            64
        };
        Ok(Some(Sound {
            id,
            volume: (((packed & 127) * 127) >> 7) as u8,
            pan: pan as u8,
        }))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Voice {
    pub actor: usize,
    pub id: i16,
    pub position: Position,
    pub listener: Listener,
    // Presentation metadata is not part of the source event or checkpoint format.
    #[serde(skip)]
    pub combat: Option<CombatSound>,
    #[serde(skip)]
    pub context: Option<SoundContext>,
}

impl Voice {
    pub(crate) fn new(
        actor: &crate::actor::Actor,
        player: &crate::actor::Actor,
        camera: &crate::camera::Camera,
        id: i16,
    ) -> Self {
        Self {
            actor: actor.id,
            id: if actor.id == player.id && actor.unarmed_attack() && matches!(id, 2 | 4 | 5) {
                id | UNARMED_IMPACT
            } else {
                id
            },
            position: actor.position,
            listener: Listener::new(player.position, player.rotation[1], camera),
            combat: None,
            context: if (crate::ids::MOT_ATTACK_STEALTH_BACK..=0x71f).contains(&actor.motion.action)
                || (crate::ids::MOT_DEAD_STEALTH_BACK..=0x111f).contains(&actor.motion.action)
                || crate::game::moveset::stealth::attack(actor.motion.action)
                || crate::game::moveset::stealth::death(actor.motion.action)
            {
                Some(SoundContext::StealthKill)
            } else {
                match id {
                    0 => Some(SoundContext::DrawWeapon),
                    1 => Some(SoundContext::SheatheWeapon),
                    0x13 => {
                        use crate::ids::*;
                        match actor.motion.action {
                            MOT_SQUAT_ROLL_F..=MOT_SQUAT_ROLL_L => Some(SoundContext::CrouchRoll),
                            MOT_MOVE_DASH_FWD..=MOT_MOVE_DASH_LEFT
                            | MOT_CHASE_DASH_BACK..=MOT_CHASE_DASH_FWD => Some(SoundContext::Feint),
                            MOT_STATE_CLIMB => Some(SoundContext::StepUp),
                            _ => None,
                        }
                    }
                    _ => None,
                }
            },
        }
    }
}

impl Game {
    pub fn voice_event(&self, actor: usize, id: i16) -> Voice {
        Voice::new(self.roster.get(actor), self.player(), &self.camera, id)
    }

    pub fn sounds(&self) -> Result<Vec<Sound>> {
        self.sounds_with_effects(self.effects.sounds.iter().copied())
    }

    pub fn sounds_with_effects(
        &self,
        effects: impl IntoIterator<Item = EffectSound>,
    ) -> Result<Vec<Sound>> {
        self.sounds_with_burning(effects, None)
    }

    pub fn sounds_with_burning(
        &self,
        effects: impl IntoIterator<Item = EffectSound>,
        burning: Option<BurningSound>,
    ) -> Result<Vec<Sound>> {
        Ok(self
            .audio_with_burning(effects, burning)?
            .into_iter()
            .map(|event| event.sound)
            .collect())
    }

    pub fn audio_with_burning(
        &self,
        effects: impl IntoIterator<Item = EffectSound>,
        burning: Option<BurningSound>,
    ) -> Result<Vec<Sourced<Sound>>> {
        self.audio(None, effects, burning)
    }

    pub fn audio_with_listener(
        &self,
        listener: Listener,
        effects: impl IntoIterator<Item = EffectSound>,
        burning: Option<BurningSound>,
    ) -> Result<Vec<Sourced<Sound>>> {
        self.audio(Some(listener), effects, burning)
    }

    fn audio(
        &self,
        override_listener: Option<Listener>,
        effects: impl IntoIterator<Item = EffectSound>,
        burning: Option<BurningSound>,
    ) -> Result<Vec<Sourced<Sound>>> {
        let override_listener = override_listener.or_else(|| {
            self.coop.as_ref().map(|_| {
                Listener::new(
                    self.player().position,
                    self.player().rotation[1],
                    &self.camera,
                )
            })
        });
        let mut sounds = Vec::new();
        for event in self.voices() {
            if event.id & crate::game::moveset::stealth::SOUND_EVENT != 0 {
                if let Some(sound) = override_listener.unwrap_or(event.listener).sound(
                    &self.math,
                    (event.actor != self.player_id).then_some(event.position),
                    event.id & 0xff,
                )? {
                    sounds.push(Sourced {
                        sound,
                        bank: self
                            .mission
                            .moveset_voices
                            .get(&crate::game::moveset::stealth::sound_bank(event.id))
                            .map(|v| v.bank.clone()),
                        combat: None,
                        player_death: None,
                        campaign_sound: None,
                        context: event.context,
                    });
                }
                continue;
            }
            let id = event.actor;
            let unarmed = event.id & UNARMED_IMPACT != 0;
            let mut sound = event.id & !UNARMED_IMPACT;
            let mut player_death = (id == self.player_id && sound == 0x49).then_some(sound);
            let Some(actor) = self.roster.actors.get(id).and_then(Option::as_ref) else {
                continue;
            };
            let voice = (id == self.player_id)
                .then(|| {
                    if unarmed
                        && let Some(fists) = self
                            .mission
                            .moveset_voices
                            .get(&crate::game::moveset::CONNECTED_FISTS)
                    {
                        return Some(fists);
                    }
                    let key = if unarmed
                        && sound == 2
                        && self
                            .mission
                            .moveset_voices
                            .get(&crate::game::moveset::UNARMED_VOICE)
                            .is_none_or(|v| !v.has_unarmed_swing())
                    {
                        crate::game::moveset::UNARMED_SWING_FALLBACK
                    } else if unarmed {
                        crate::game::moveset::UNARMED_VOICE
                    } else if sound <= 5 {
                        crate::game::moveset::SELECTED_WEAPON_VOICE
                    } else {
                        crate::game::moveset::SELECTED_VOICE
                    };
                    self.mission.moveset_voices.get(&key).or_else(|| {
                        self.moveset
                            .kind
                            .and_then(|kind| self.mission.moveset_voices.get(&kind))
                    })
                })
                .flatten()
                .filter(|voice| sound & 0xf0 == 0 || voice.gaisen_player_cue(sound));
            let campaign_sound = (!unarmed
                && (0..=5).contains(&sound)
                && voice.is_some_and(|voice| voice.dialect == Dialect::Tenchu2))
            .then(|| {
                self.mission
                    .moveset_voices
                    .get(&crate::game::moveset::CAMPAIGN_WEAPON_VOICE)
            })
            .flatten()
            .map(|voice| {
                (
                    voice.bank.clone(),
                    voice.cue(Dialect::Gaisen, sound as u8, false),
                )
            });
            if sound & 0xf0 == 0 {
                if sound > 5 && (self.cinematic.frame || actor.attribute & ATTR_SUSPEND != 0) {
                    continue;
                }
                let weapon_program = actor
                    .sheathing
                    .as_ref()
                    .and_then(|s| s.weapon_program)
                    .filter(|_| {
                        sound <= 1
                            && matches!(
                                actor.motion.action,
                                crate::ids::MOT_STATE_DRAW | crate::ids::MOT_STATE_SHEATHE
                            )
                    });
                let program = if let Some(program) = weapon_program.or(actor.voice_program) {
                    program
                } else if (actor.kind as u16) < 2 {
                    5
                } else {
                    6 + self
                        .sound_appearance
                        .iter()
                        .position(|&kind| kind == actor.kind)
                        .unwrap_or(self.sound_appearance.len()) as i16
                };
                if id == self.player_id && sound == 8 && actor.health == 0 {
                    player_death = Some(sound | program << 4);
                }
                sound = if let Some(voice) = voice {
                    voice.cue(Dialect::Gaisen, sound as u8, actor.health == 0)
                } else {
                    sound | program << 4
                };
            }
            if let Some(sound) = override_listener.unwrap_or(event.listener).sound(
                &self.math,
                (id != self.player_id).then_some(event.position),
                sound,
            )? {
                sounds.push(Sourced {
                    sound,
                    bank: voice.map(|v| v.bank.clone()),
                    combat: event
                        .combat
                        .or((event.id == 0x36).then_some(CombatSound::Clash)),
                    player_death,
                    campaign_sound,
                    context: event.context,
                });
            }
        }
        let listener = override_listener.unwrap_or_else(|| {
            Listener::new(
                self.player().position,
                self.player().rotation[1],
                &self.camera,
            )
        });
        for EffectSound(position, sound, context) in effects {
            let position =
                (!matches!(sound, 0x0b | 0x0e | 0x27 | 0x39 | 0x41 | 0x43)).then_some(position);
            if let Some(sound) = listener.sound(&self.math, position, sound)? {
                let voice = self
                    .mission
                    .moveset_voices
                    .get(&crate::game::moveset::SELECTED_VOICE)
                    .or_else(|| {
                        self.moveset
                            .kind
                            .and_then(|kind| self.mission.moveset_voices.get(&kind))
                    })
                    .filter(|voice| voice.gaisen_player_cue(sound.id));
                sounds.push(Sourced {
                    sound,
                    bank: voice.map(|v| v.bank.clone()),
                    combat: (sound.id == 0x36).then_some(CombatSound::Clash),
                    player_death: None,
                    campaign_sound: None,
                    context,
                });
            }
        }
        for &position in &self.effects.burning_sounds {
            let sound = if let Some(settings) = burning {
                settings.sound(listener, &self.math, position)?
            } else {
                listener.sound(&self.math, Some(position), 0x39)?
            };
            if let Some(sound) = sound {
                sounds.push(sound.into());
            }
        }
        Ok(sounds)
    }
}

#[cfg(test)]
mod tests;
