//! State shared by the mission's character and collision tasks.
use crate::{combat::Combat, random::Random, score::Score};

mod area;
mod damage;
pub(crate) use damage::{blocked, grab_blocked, visible};
mod death;
pub use damage::{ActorResponse, HitEvent, ItemResponse};
pub use death::Enemies;
mod life;
pub use life::Damage;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Evaluation {
    pub stealth_kills: u16,
    pub combat_kills: u16,
    pub unjust_kills: u16,
    pub stage_clear_ticks: u32,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Health {
    pub current: f32,
    pub previous: f32,
    pub maximum: f32,
    pub status: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(i16)]
pub enum GameMode {
    #[default]
    Story = 0,
    AllMissions = 1,
    BossPractice = 2,
    Survival = 3,
    Tutorial = 4,
    Direct = 5,
    Preview = 6,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Mission {
    #[serde(skip)]
    pub practice: crate::practice::Options,
    #[serde(skip)]
    pub(crate) stances: [crate::practice::Stance; 2],
    pub(crate) guards: std::collections::BTreeMap<usize, crate::practice::Guard>,
    pub game: crate::game::GameControl,
    pub total_count: u32,
    pub episode: i16,
    pub difficulty: i16,
    pub boss_status: [i8; 11],
    #[serde(with = "serde_big_array::BigArray")]
    pub cutscene_unlock: [i8; 64],
    pub stage_ticks: u32,
    pub costumes: [u8; 2],
    pub mode: GameMode,
    pub items: crate::items::Manager,
    pub particles: crate::particles::Effects,
    pub selection: crate::items::Selection,
    pub in_cutscene: bool,
    pub voice_cooldown: [i16; 12],
    pub pending_precaution: u8,
    pub enemies: Enemies,
    pub master: crate::enemy::Master,
    pub camera_flags: u32,
    pub quake: crate::camera::Quake,
    pub tech_camera_enabled: bool,
    pub enemy_control: u32,
    pub primary_pressed: u16,
    areas: area::Areas,
    pub combat: Combat,
    pub hit_events: Vec<HitEvent>,
    pub semimaru_frames: i16,
    pub random: Random,
    pub score: Score,
    pub evaluation: Evaluation,
    pub player_life: Health,
    pub kaiden_bonus: i32,
    pub stealth_effects: u32,
    pub stealth: crate::player::Stealth,
    pub lock_gauge: crate::player::LockGauge,
    pub shuriken_facing_y: f32,
}

impl Mission {
    pub fn register_player(&mut self, c: &mut crate::character::Character) {
        self.master.distance = 2000.;
        self.master.status = 2;
        self.player_life = Health {
            current: c.life,
            previous: c.life,
            maximum: c.maximum_life,
            status: 0,
        };
        c.enter_hit_list(&mut self.combat, true);
    }

    pub(crate) fn reaction_rates(
        &self,
        rates: &tenchu_assets::kurenai::player::EnemyRates,
    ) -> Option<[tenchu_assets::kurenai::player::ReactionRates; 2]> {
        let episode =
            tenchu_assets::kurenai::episode_index(u8::try_from(self.episode).ok()?).ok()?;
        Some([
            *rates.level.get(self.difficulty as usize)?,
            *rates.episode.get(episode)?,
        ])
    }

    pub fn new(episode: i16, difficulty: i16) -> Self {
        Self {
            game: crate::game::GameControl::default(),
            total_count: 0,
            episode,
            difficulty,
            boss_status: [-1; 11],
            cutscene_unlock: [-1; 64],
            stage_ticks: 0,
            costumes: [0; 2],
            mode: GameMode::Story,
            practice: Default::default(),
            stances: Default::default(),
            guards: Default::default(),
            items: crate::items::Manager::default(),
            particles: Default::default(),
            selection: crate::items::Selection::default(),
            in_cutscene: false,
            voice_cooldown: [0; 12],
            pending_precaution: 0,
            enemies: Enemies::default(),
            master: Default::default(),
            tech_camera_enabled: true,
            camera_flags: 0,
            quake: Default::default(),
            enemy_control: 0,
            primary_pressed: 0,
            areas: Default::default(),
            combat: Combat::default(),
            hit_events: Vec::new(),
            semimaru_frames: 0,
            random: Random::default(),
            score: Score::default(),
            evaluation: Evaluation::default(),
            player_life: Health::default(),
            kaiden_bonus: 0,
            stealth_effects: 0,
            lock_gauge: Default::default(),
            stealth: Default::default(),
            shuriken_facing_y: 0.0,
        }
    }
}
