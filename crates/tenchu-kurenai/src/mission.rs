//! State shared by the mission's character and collision tasks.
use crate::{combat::Combat, random::Random, score::Score};

mod damage;
pub use damage::{ActorResponse, HitEvent, ItemResponse};
mod life;
pub use life::Damage;

#[derive(Default)]
pub struct Evaluation {
    pub stealth_kills: u16,
    pub combat_kills: u16,
    pub unjust_kills: u16,
}

#[derive(Default)]
pub struct Health {
    pub current: f32,
    pub previous: f32,
    pub maximum: f32,
    pub status: u32,
}

pub struct Mission {
    pub episode: i16,
    pub difficulty: i16,
    pub survival: bool,
    pub in_cutscene: bool,
    pub voice_cooldown: [i16; 12],
    pub pending_precaution: u8,
    pub enemy_control: u32,
    pub combat: Combat,
    pub hit_events: Vec<HitEvent>,
    pub semimaru_frames: i16,
    pub random: Random,
    pub score: Score,
    pub evaluation: Evaluation,
    pub player_life: Health,
    pub kaiden_bonus: i32,
    pub stealth_effects: u32,
    pub shuriken_facing_y: f32,
}

impl Mission {
    pub fn new(episode: i16, difficulty: i16) -> Self {
        Self {
            episode,
            difficulty,
            survival: false,
            in_cutscene: false,
            voice_cooldown: [0; 12],
            pending_precaution: 0,
            enemy_control: 0,
            combat: Combat::default(),
            hit_events: Vec::new(),
            semimaru_frames: 0,
            random: Random::default(),
            score: Score::default(),
            evaluation: Evaluation::default(),
            player_life: Health::default(),
            kaiden_bonus: 0,
            stealth_effects: 0,
            shuriken_facing_y: 0.0,
        }
    }
}
