use crate::session::Options;
use serde::{Deserialize, Serialize};
use tenchu_assets::Result;

pub const VERSION: u16 = 10;
pub const CHAT_LIMIT: usize = 1024;

pub const PACKET_LIMIT: usize = 64 * 1024;
pub const PLAYER_LIMIT: u16 = 64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Title {
    #[default]
    Gaisen,
    Tenchu2,
    Darkness,
    Kurenai,
}

impl Title {
    pub fn name(self) -> &'static str {
        match self {
            Self::Gaisen => "Tenchu 1",
            Self::Tenchu2 => "Tenchu 2",
            Self::Darkness => "Return from Darkness",
            Self::Kurenai => "Tenchu Kurenai",
        }
    }

    pub fn validate(self, configuration: &Configuration) -> Result<()> {
        if self == Self::Gaisen {
            return configuration.validate();
        }
        if let Some(run) = &configuration.randomizer {
            run.document.validate_format()?;
            use crate::randomizer::Source;
            if !matches!(
                (self, run.document.source()?),
                (Self::Tenchu2, Source::Tenchu2) | (Self::Kurenai, Source::Kurenai)
            ) {
                return Err("The randomizer must match the room's game".into());
            }
        }
        if self == Self::Kurenai {
            configuration.kurenai_request()?;
            configuration.kurenai_equipment()?;
        }
        if self == Self::Darkness {
            configuration.rfd_coop_stage()?;
        } else if configuration.rfd_waves.is_some() {
            return Err("Custom waves require an RFD room".into());
        }
        if let Some(arena) = &configuration.rfd_arena {
            if self != Self::Darkness {
                return Err("RFD arenas require an RFD room".into());
            }
            arena.validate()?;
            if usize::from(configuration.players) != arena.fighters.len()
                || configuration.delay > 12
            {
                return Err(
                    "RFD arena capacity must match its fighters, with 0–12 ticks of input delay"
                        .into(),
                );
            }
            return Ok(());
        }
        if configuration.players != 2 || configuration.delay > 12 {
            return Err("This game requires two players and 0–12 ticks of input delay".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Configuration {
    #[serde(default)]
    pub randomizer: Option<std::sync::Arc<crate::randomizer::Run>>,
    #[serde(default)]
    pub rfd_arena: Option<tenchu_assets::darkness::arena::Arena>,
    #[serde(default)]
    pub rfd_waves: Option<tenchu_assets::darkness::waves::Mission>,
    pub options: Options,
    pub players: u16,
    pub seed: u32,
    pub delay: u8,
    pub prediction: u8,
    pub inventory: [u8; 20],
    pub simulation: super::simulation::Simulation,
    pub arena: tenchu_core::game::arena::Settings,
    pub coop: tenchu_core::game::coop::Rules,
}

const GAISEN_INVENTORY: [u8; 20] = [
    255, 10, 5, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

/// Fresh stock intersected with the JP item screen and its normal carry limits.
pub(crate) const KURENAI_SUPPLIES: [(usize, u8); 4] = [(1, 2), (3, 5), (4, 5), (8, 5)];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct KurenaiEquipment {
    pub bags: [[u8; 9]; 2],
    pub outfits: [u8; 2],
}

impl Default for Configuration {
    fn default() -> Self {
        Self {
            randomizer: None,
            rfd_arena: None,
            rfd_waves: None,
            options: Options::default(),
            players: 4,
            seed: 1,
            delay: 1,
            prediction: 12,
            inventory: GAISEN_INVENTORY,
            simulation: Default::default(),
            coop: Default::default(),
            arena: Default::default(),
        }
    }
}

impl Configuration {
    pub(crate) fn kurenai_request(&self) -> Result<tenchu_kurenai::menu::Request> {
        use tenchu_assets::kurenai::player::Hero;
        use tenchu_core::ai::Difficulty;
        use tenchu_kurenai::{menu::Request, mission::GameMode};

        let zero_based = |id: usize| id.checked_sub(1).and_then(|i| u8::try_from(i).ok());
        let episode = zero_based(self.options.mission).ok_or("Invalid Kurenai stage.")?;
        let layout = zero_based(self.options.layout).ok_or("Invalid Kurenai layout.")?;
        let lead = match self.options.character {
            0 => None,
            1 => Some(Hero::Rin),
            2 => Some(Hero::Ayame),
            _ => return Err("Choose the default hero, Rin or Ayame.".into()),
        };
        let mut request = Request::quick(episode, layout, lead)?;
        if episode >= 21 && self.randomizer.is_some() {
            return Err("Kurenai randomizer rooms use story missions.".into());
        }
        request.difficulty = match self.options.difficulty {
            Difficulty::Easy => 0,
            Difficulty::Normal => 1,
            Difficulty::Hard => 2,
        };
        if matches!(request.mode, GameMode::Survival | GameMode::Tutorial)
            && request.difficulty != 1
        {
            return Err("Kurenai Survival and Training use Normal difficulty.".into());
        }
        Ok(request)
    }

    /// Slots 0 to 8 in each half keep their player’s item IDs. Slot 9
    /// was unused in both halves. Outfits follow Rin and Ayame, in that
    /// order, even when player one switches heroes.
    pub(crate) fn kurenai_equipment(&self) -> Result<KurenaiEquipment> {
        let mut equipment = KurenaiEquipment::default();
        if self.inventory == GAISEN_INVENTORY {
            return Ok(equipment);
        }
        for (i, slot) in self.inventory.chunks_exact(10).enumerate() {
            let (items, outfit) = slot.split_at(9);
            equipment.outfits[i] = outfit[0];
            let bag = &mut equipment.bags[i];
            bag.copy_from_slice(items);
            for (id, &count) in bag.iter().enumerate() {
                if count > 0
                    && !KURENAI_SUPPLIES
                        .iter()
                        .any(|&(item, max)| id == item && count <= max)
                {
                    return Err("Unavailable Kurenai starting item or quantity.".into());
                }
            }
            if bag.iter().sum::<u8>() > 7 {
                return Err("Each Kurenai player can bring up to seven items.".into());
            }
        }
        if !matches!(equipment.outfits, [0..=2, 0..=4]) {
            return Err("Invalid Kurenai outfit for this hero.".into());
        }
        if self.randomizer.is_some() && equipment.outfits != [0; 2] {
            return Err("Kurenai randomizer rooms use the roll’s outfits.".into());
        }
        Ok(equipment)
    }

    pub(crate) fn set_kurenai_equipment(&mut self, equipment: KurenaiEquipment) {
        for (i, slot) in self.inventory.chunks_exact_mut(10).enumerate() {
            slot[..9].copy_from_slice(&equipment.bags[i]);
            slot[9] = equipment.outfits[i];
        }
    }

    /// RFD uses the shared mission field for a disc co-op stage ID. The
    /// original two-pad menu and expanded arena rooms keep the default.
    pub fn rfd_coop_stage(&self) -> Result<Option<u8>> {
        if let Some(mission) = &self.rfd_waves {
            if self.options.mission != usize::from(tenchu_assets::darkness::waves::STAGE)
                || self.rfd_arena.is_some()
                || self.players != 2
                || self.randomizer.is_some()
            {
                return Err("Custom waves require two-player RFD co-op on stage 21".into());
            }
            mission.validate()?;
        }
        if self.options.mission == Options::default().mission {
            return Ok(None);
        }
        let stage = u8::try_from(self.options.mission).ok().filter(|id| {
            self.rfd_arena.is_none()
                && tenchu_assets::darkness::campaign::MULTIPLAYER_STAGES[0].contains(id)
        });
        stage
            .map(Some)
            .ok_or_else(|| "Choose an RFD two-player co-op mission.".into())
    }

    pub fn mission_label(&self) -> String {
        if let Some(mission) = &self.rfd_waves {
            return format!("RFD · {} · Waves {}", mission.name, mission.waves.len());
        }
        if let Some(arena) = &self.rfd_arena {
            if let Some(mission) = arena.mission {
                return format!(
                    "RFD co-op · {} · {}",
                    tenchu_assets::darkness::campaign::stage_name(mission.stage),
                    mission.hero.name()
                );
            }
            return format!(
                "RFD arena {} · {} fighters",
                arena.stage - 9,
                arena.fighters.len()
            );
        }
        self.randomizer.as_ref().map_or_else(
            || format!("Mission {}", self.options.mission),
            |run| {
                format!(
                    "Randomizer · roll {} · {}",
                    u64::from(run.round) + 1,
                    run.document.fingerprint()
                )
            },
        )
    }

    pub fn next_mission(&self) -> Result<Option<Self>> {
        let mut next = self.clone();
        if let Some(run) = &self.randomizer {
            next.randomizer = Some(run.next()?.into());
        } else if self.options.mission < 10 {
            next.options.mission += 1;
        } else {
            return Ok(None);
        }
        Ok(Some(next))
    }

    #[cfg(any(test, not(target_arch = "wasm32")))]
    pub fn load(
        &self,
        assets: &tenchu_assets::game::GameAssets<crate::source::DiscSource>,
    ) -> Result<tenchu_core::game::Game> {
        self.load_mission(assets).map(|(game, _)| game)
    }

    pub(super) fn load_mission(
        &self,
        assets: &tenchu_assets::game::GameAssets<crate::source::DiscSource>,
    ) -> Result<(tenchu_core::game::Game, Option<crate::randomizer::Plan>)> {
        self.validate()?;
        let mut simulation = self.simulation;
        let (mut game, plan) = if let Some(run) = &self.randomizer {
            let library = crate::visuals::appearance::library::Library::load(assets)?;
            let (game, plan) = run.load(assets, &library)?;
            simulation.keep_enemies_active = run.document.rules.keep_active;
            simulation.sight_percent = plan.sight;
            (game, Some(plan))
        } else {
            (
                self.options
                    .load_equipped(assets, self.seed, self.inventory)?,
                None,
            )
        };
        simulation.apply(&mut game, assets)?;
        game.enable_coop(usize::from(self.players))?;
        if let Some(health) = plan.as_ref().and_then(|p| p.health) {
            for slot in 1..game.player_count() {
                let id = game.player_actor(slot).ok_or("Missing co-op player")?;
                let actor = game.roster.get_mut(id);
                actor.max_health = health as i16;
                actor.health = health as i16;
            }
        }
        game.roster.coop_rules = Some(self.coop);
        game.configure_arena(self.arena)?;
        Ok((game, plan))
    }

    pub fn validate(&self) -> Result<()> {
        if self.rfd_arena.is_some() || self.rfd_waves.is_some() {
            return Err("RFD arenas and waves require an RFD room".into());
        }
        if let Some(run) = &self.randomizer {
            run.document.validate_format()?;
            if run.document.source()? != crate::randomizer::Source::Gaisen
                || self.arena.mode != tenchu_core::game::arena::Mode::Coop
            {
                return Err("Use a Gaisen randomizer with co-op missions".into());
            }
        }
        if !(1..=PLAYER_LIMIT).contains(&self.players)
            || self.randomizer.is_none() && self.options.mission > 10
            || !(0..=1).contains(&self.options.character)
            || self.options.layout > 3
            || self.delay > 6
            || !(8..=30).contains(&self.prediction)
        {
            return Err("Invalid multiplayer mission configuration".into());
        }
        self.arena.validate()?;
        self.simulation.validate()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    #[default]
    Lobby,
    Loading,
    Playing,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Member {
    pub id: u16,
    pub name: String,
    pub ready: bool,
    pub team: u8,
    pub ping_ms: Option<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Lobby {
    pub epoch: u32,
    pub phase: Phase,
    pub capacity: u16,
    pub configuration: Configuration,
    pub members: Vec<Member>,
    /// Dense simulation handles mapped to stable room member IDs.
    pub roster: Vec<u16>,
    pub notice: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LogEntry {
    pub sequence: u64,
    /// Relay-assigned UTC Unix milliseconds, independent of simulation ticks.
    pub utc_ms: i64,
    pub name: Option<String>,
    pub text: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ClientMessage {
    Join {
        version: u16,
        title: Title,
        build: String,
        room: String,
        name: String,
        create: Option<Configuration>,
    },
    Rename(String),
    Chat(String),
    Team {
        epoch: u32,
        team: u8,
    },
    Configure {
        epoch: u32,
        configuration: Configuration,
    },
    Launch {
        epoch: u32,
        configuration: Option<Configuration>,
    },
    Return {
        epoch: u32,
    },
    Ready {
        epoch: u32,
        checksum: [u8; 32],
    },
    LoadFailed {
        epoch: u32,
        reason: String,
    },
    Ping {
        nonce: u64,
        previous_ms: Option<u64>,
    },
    Packet {
        epoch: u32,
        to: u16,
        bytes: Vec<u8>,
    },
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ServerMessage {
    Welcome {
        id: u16,
        history: Vec<LogEntry>,
    },
    Log(LogEntry),
    Lobby(Box<Lobby>),
    Start {
        epoch: u32,
    },
    Pulse,
    Pong(u64),
    Packet {
        epoch: u32,
        from: u16,
        bytes: Vec<u8>,
    },
    Left {
        epoch: u32,
        slot: u16,
    },
    Rejected(String),
}

pub fn valid_name(name: &str) -> bool {
    name.trim() == name
        && !name.is_empty()
        && name.chars().count() <= 24
        && name.len() <= 96
        && !name.chars().any(char::is_control)
}

pub fn encode(value: &impl Serialize) -> Result<Vec<u8>> {
    let bytes = postcard::to_allocvec(value).map_err(|e| e.to_string())?;
    if bytes.len() > PACKET_LIMIT {
        return Err("Multiplayer packet is too large".into());
    }
    Ok(bytes)
}

pub fn decode<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> Result<T> {
    if bytes.len() > PACKET_LIMIT {
        return Err("Multiplayer packet is too large".into());
    }
    let (value, remainder) = postcard::take_from_bytes(bytes).map_err(|e| e.to_string())?;
    if !remainder.is_empty() {
        return Err("Trailing multiplayer packet data".into());
    }
    Ok(value)
}

pub fn valid_room(room: &str) -> bool {
    (3..=48).contains(&room.len())
        && room
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}

pub fn valid_chat(message: &str) -> bool {
    message.trim() == message
        && !message.is_empty()
        && message.len() <= CHAT_LIMIT
        && !message.chars().any(char::is_control)
}

impl LogEntry {
    pub fn local_time(&self) -> String {
        use chrono::TimeZone;
        chrono::Local
            .timestamp_millis_opt(self.utc_ms)
            .single()
            .map_or_else(
                || "--:--:--".into(),
                |date| date.format("%H:%M:%S").to_string(),
            )
    }
    pub fn local_label(&self) -> String {
        let author = self
            .name
            .as_ref()
            .map_or(String::new(), |name| format!("{name}: "));
        format!("[{}] {author}{}", self.local_time(), self.text)
    }
}

#[cfg(test)]
mod arena_tests {
    use super::*;
    #[test]
    fn custom_waves_are_checked_and_shared_with_the_room() -> Result<()> {
        use tenchu_assets::darkness::waves::*;
        let mut mission = Mission::default();
        let pair = mission.waves[0].clone();
        mission.waves = vec![pair; MAX_WAVES];
        assert_eq!(mission.total(), MAX_ENEMIES);
        let mut c = Configuration {
            players: 2,
            rfd_waves: Some(mission),
            ..Default::default()
        };
        assert!(Title::Darkness.validate(&c).is_err());
        c.options.mission = STAGE.into();
        Title::Darkness.validate(&c)?;
        assert_eq!(decode::<Configuration>(&encode(&c)?)?, c);
        assert!(Title::Tenchu2.validate(&c).is_err());
        assert!(Title::Gaisen.validate(&c).is_err());
        c.rfd_arena = Some(Default::default());
        assert!(Title::Darkness.validate(&c).is_err());
        c.rfd_arena = None;
        c.rfd_waves.as_mut().unwrap().waves[0].enemies[1].kind = 255;
        assert!(Title::Darkness.validate(&c).is_err());
        Ok(())
    }

    #[test]
    fn rfd_pair_can_share_only_native_coop_stages() -> Result<()> {
        let mut config = Configuration {
            players: 2,
            ..Default::default()
        };
        assert_eq!(config.rfd_coop_stage()?, None);
        for id in tenchu_assets::darkness::campaign::MULTIPLAYER_STAGES[0] {
            config.options.mission = usize::from(id);
            Title::Darkness.validate(&config)?;
            let received: Configuration = decode(&encode(&config)?)?;
            assert_eq!(received.rfd_coop_stage()?, Some(id));
        }
        config.players = 3;
        assert!(Title::Darkness.validate(&config).is_err());
        config.players = 2;
        for id in [0, 3, 13, 26, 256 + 23] {
            config.options.mission = id;
            assert!(Title::Darkness.validate(&config).is_err());
        }
        config.options.mission = 23;
        config.rfd_arena = Some(Default::default());
        config.players = 9;
        assert!(Title::Darkness.validate(&config).is_err());
        Ok(())
    }

    #[test]
    fn story_room_checks_hero_stage_layout_and_roster_before_loading() {
        use tenchu_assets::darkness::{
            arena::Arena,
            campaign::{Hero, Mission},
        };
        let mut config = Configuration {
            players: 9,
            rfd_arena: Some(Arena {
                mission: Some(Mission::default()),
                ..Default::default()
            }),
            ..Default::default()
        };
        assert!(Title::Darkness.validate(&config).is_ok());
        assert!(config.mission_label().contains("Echigoya"));
        let encoded = serde_json::to_vec(&config).unwrap();
        assert_eq!(
            serde_json::from_slice::<Configuration>(&encoded).unwrap(),
            config
        );
        for mission in [
            Mission {
                stage: 13,
                ..Default::default()
            },
            Mission {
                layout: 3,
                ..Default::default()
            },
            Mission {
                difficulty: 3,
                ..Default::default()
            },
            Mission {
                hero: Hero::Tesshu,
                stage: 9,
                ..Default::default()
            },
            Mission {
                hero: Hero::Ayame,
                ..Default::default()
            },
        ] {
            config.rfd_arena.as_mut().unwrap().mission = Some(mission);
            assert!(Title::Darkness.validate(&config).is_err());
        }
        config.rfd_arena.as_mut().unwrap().mission = Some(Mission::default());
        config.rfd_arena.as_mut().unwrap().fighters.push(0);
        config.players = 10;
        assert!(Title::Darkness.validate(&config).is_err());
    }

    #[test]
    fn arena_capacity_and_content_must_match_the_room_title() {
        let mut config = Configuration {
            players: 9,
            rfd_arena: Some(Default::default()),
            ..Default::default()
        };
        assert!(Title::Darkness.validate(&config).is_ok());
        assert!(Title::Gaisen.validate(&config).is_err());
        assert!(Title::Tenchu2.validate(&config).is_err());
        config.players = 2;
        assert!(Title::Darkness.validate(&config).is_err());
        config.rfd_arena.as_mut().unwrap().fighters.truncate(2);
        assert!(Title::Darkness.validate(&config).is_ok());
        config.rfd_arena.as_mut().unwrap().fighters[1] = 255;
        assert!(Title::Darkness.validate(&config).is_err());
        config.rfd_arena = None;
        assert!(Title::Darkness.validate(&config).is_ok());
        config.players = 9;
        assert!(Title::Darkness.validate(&config).is_err());
    }
}
