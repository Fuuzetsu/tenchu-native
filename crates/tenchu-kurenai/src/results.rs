//! Post-mission tasks in priority order with the scenes and sound banks resident.
mod abilities;
mod draw;
pub(crate) use draw::{ability_background, explanation};
mod effects;
mod panel;
mod preview;
mod rewards;
mod round;
pub(crate) use round::RoundSnapshot;
pub use round::{Round, RoundChoice, RoundResult, RoundStatus};

use crate::{
    game::Fade,
    input::{CIRCLE, CROSS, Port, START, TRIANGLE},
    items::Rack,
    mission::GameMode,
    random::Random,
    save::{Loadout, Save},
    score::MissionResult,
    world::World,
};
use tenchu_assets::{
    Result,
    kurenai::{
        menu::{Art, Screen},
        player::Hero,
        save::Tables,
    },
};

pub use abilities::{Abilities, Ability};
pub use effects::{Leaf, Letter, MonzenEffect};
pub use panel::Panel;
pub use rewards::Rewards;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Event {
    PlayMusic(u8),
    StopMusic,
    Sound(u16, u8),
    StopVoice,
    LoadAbility(u8),
    AbilityVoice(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Destination {
    NextEpisode(u8),
    ItemSelect,
    MissionSelect,
    PlayerSelect,
    TitleMovie,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Score,
    Items,
    Abilities,
    Destination,
    Leaving,
}

#[derive(Default)]
struct SceneRead {
    polls: usize,
}

impl SceneRead {
    // The reader at 4096 first runs one field after the 15000 task
    // submitted it. Resident reads still dispatch submit and completion
    // separately, then scene stage 100 and two final task callbacks.
    fn ready(&mut self, art: &Art) -> bool {
        self.polls += 1;
        // The middle ranks switch to the portrait tables on a separate field.
        let split = matches!(art.screen, Screen::Results { rank: 1..=3, .. });
        if self.polls < 2 * art.results.scene_textures + 3 + usize::from(split) {
            return false;
        }
        self.polls = 0;
        true
    }
}

pub struct Results {
    pub mode: GameMode,
    pub hero: Hero,
    pub episode: u8,
    pub layout: u8,
    pub difficulty: i16,
    pub next_episode: u8,
    pub score: MissionResult,
    pub random: Random,
    pub fade: Fade,
    pub panel: Panel,
    cast: Vec<crate::menu::preview::Actor>,
    water: Vec<crate::scenery::WaterRow>,
    pub rewards: Rewards,
    pub abilities: Abilities,
    pub events: Vec<Event>,
    pub improved: bool,
    rack: Rack,
    partner_rack: Option<Rack>,
    setup_pending: bool,
    scene: SceneRead,
    step: u16,
    child: i16,
    choice: Option<Destination>,
}

impl Results {
    /// Use after the game exit has latched its route, before discarding the player.
    pub fn new(world: &mut World, layout: u8, loadout: Loadout, save: &mut Save) -> Result<Self> {
        let mission = &mut world.mission;
        if !(0..18).contains(&mission.episode)
            || layout > 2
            || !(0..3).contains(&mission.difficulty)
            || !matches!(
                mission.mode,
                GameMode::Story | GameMode::AllMissions | GameMode::Direct
            )
            || world.data.definition.hero != loadout.hero
        {
            return Err("Invalid Kurenai story results".into());
        }
        let next_episode = match mission.game.next_episode {
            Some(next) => next,
            None if mission.mode == GameMode::Story => mission.next_episode(
                &world.roster,
                &world.player.actor,
                world.partner.as_deref(),
            )?,
            None => 100,
        };
        if !mission.game.players_removed() {
            mission.score.exit(mission.stage_ticks as i32);
        }
        let mut rack = loadout.rack;
        let mut partner_rack = None;
        if matches!(mission.mode, GameMode::Story | GameMode::AllMissions) {
            if mission.game.players_removed()
                && let Some(returned) = &world.rack
            {
                rack.clone_from(returned);
            } else {
                // Direct results entry and running checkpoints from before
                // the rack was retained through gameDirectGame step 201.
                rack.store_remaining(
                    &mut world.player.actor.inventory,
                    &mut mission.selection.acquired,
                )?;
            }
            if let Some(partner) = world.partner.as_deref_mut() {
                // As in Loadout::enable_partner, a quick launch can skip
                // the second supply selection and start with the default bag.
                let mut returned = loadout.partner.map_or_else(
                    || save.loadout(loadout.hero.other()).rack,
                    |items| items.rack,
                );
                returned.store_remaining(
                    &mut partner.player.actor.inventory,
                    &mut partner.selection.acquired,
                )?;
                partner_rack = Some(returned);
            } else if loadout.partner.is_some() {
                return Err("Missing Kurenai partner at results".into());
            }
        }
        save.game.collect(mission);
        let score = mission.score.result();
        Ok(Self {
            mode: mission.mode,
            hero: loadout.hero,
            episode: mission.episode as u8,
            layout,
            difficulty: mission.difficulty,
            next_episode,
            score,
            random: mission.random,
            fade: Fade::default(),
            panel: Panel::new(&score),
            cast: Vec::new(),
            water: Vec::new(),
            rewards: Rewards::default(),
            abilities: Abilities::default(),
            events: Vec::new(),
            improved: false,
            rack,
            partner_rack,
            // StaffRoll already runs ProcessResult step 0 on its return.
            setup_pending: !(mission.mode == GameMode::Story && next_episode == 100),
            scene: SceneRead::default(),
            step: 0,
            child: 0,
            choice: None,
        })
    }

    pub fn phase(&self) -> Phase {
        match self.step {
            0..=600 => Phase::Score,
            601 | 602 => Phase::Items,
            700..=702 => Phase::Abilities,
            703 => Phase::Destination,
            _ => Phase::Leaving,
        }
    }

    pub fn guide(&self) -> Option<crate::menu::Guide> {
        use crate::menu::Guide;
        let label = match self.phase() {
            Phase::Score if self.panel.awaiting_input() => "Mission results",
            Phase::Items if self.rewards.awaiting_input() => "Item rewards",
            Phase::Abilities if self.abilities.awaiting_input() => "Skills",
            Phase::Destination => {
                let controls: &[&str] = match self.choose(CIRCLE) {
                    Some(Destination::NextEpisode(_)) => &[
                        "Circle  Continue",
                        "Start  Choose items",
                        "Triangle  Missions",
                    ],
                    Some(Destination::PlayerSelect) => &[
                        "Circle  Choose ninja",
                        "Start  Choose items",
                        "Triangle  Missions",
                        "Cross  Title",
                    ],
                    _ => &["Cross  Title"],
                };
                return Some(Guide::new("Mission complete", controls));
            }
            _ => return None,
        };
        Some(Guide::new(label, &["Circle  Continue"]))
    }

    fn choose(&self, pressed: u16) -> Option<Destination> {
        if self.mode == GameMode::Direct
            || (self.mode == GameMode::Story && self.next_episode == 100)
        {
            return (pressed & CROSS != 0).then_some(Destination::TitleMovie);
        }
        if pressed & CIRCLE != 0 {
            Some(if self.mode == GameMode::Story {
                Destination::NextEpisode(self.next_episode)
            } else {
                Destination::PlayerSelect
            })
        } else if pressed & START != 0 {
            Some(Destination::ItemSelect)
        } else if pressed & TRIANGLE != 0 {
            Some(Destination::MissionSelect)
        } else if self.mode == GameMode::AllMissions && pressed & CROSS != 0 {
            Some(Destination::TitleMovie)
        } else {
            None
        }
    }

    fn main_task(
        &mut self,
        save: &mut Save,
        art: &Art,
        pressed: u16,
    ) -> Result<Option<Destination>> {
        if std::mem::take(&mut self.setup_pending) {
            return Ok(None);
        }
        match self.step {
            0 => {
                self.fade.mode = 0x20000000;
                self.fade.remaining = -1;
                self.fade.alpha = 128.;
                self.step = match self.score.rank() {
                    4 => 300,
                    0 => 100,
                    _ => 200,
                };
            }
            100 | 200 | 300 => self.step += 1,
            101 | 201 | 301 if self.scene.ready(art) => {
                self.panel.active = true;
                self.step += 1;
            }
            302 => {
                self.panel.letters.resize(64, Letter::default());
                self.step = 303;
            }
            102 | 202 | 303 if self.child != 0 => {
                self.events.push(Event::PlayMusic(5));
                self.fade.start(30, 0x20000000, 0);
                self.step = 600;
            }
            600 if self.child == 2 => {
                self.rewards.active = true;
                self.step = 601;
            }
            601 if self.child == 3 => {
                self.child = -1;
                self.step = 602;
            }
            602 if self.child == 4 => {
                self.child = -5;
                self.fade.alpha = 0.;
                save.game.characters[self.hero as usize].stock = self.rack.save();
                if let Some(rack) = &self.partner_rack {
                    save.game.characters[self.hero.other() as usize].stock = rack.save();
                }
                self.step = 700;
            }
            700 => self.step = 701,
            701 if self.scene.ready(art) => {
                self.child = 0;
                self.step = 702;
            }
            702 | 703 if self.child != 0 => {
                if self.step == 702 {
                    if matches!(self.mode, GameMode::Story | GameMode::AllMissions) {
                        self.improved = save.game.record(
                            self.episode,
                            self.hero,
                            self.layout,
                            self.difficulty,
                            &self.score,
                            (self.mode == GameMode::Story).then_some(self.next_episode),
                        )?;
                    }
                    self.step = 703;
                }
                self.choice = self.choose(pressed);
                if self.choice.is_some() {
                    self.events.push(Event::Sound(22, 2));
                    self.step = 999;
                }
            }
            999 => {
                self.fade.start(60, 0x40000000, 0);
                self.step = 1000;
            }
            1000 if self.fade.finished() => {
                if self.child == -2 {
                    self.events.push(Event::StopMusic);
                    self.step = 1001;
                } else {
                    self.child = -1;
                }
            }
            1001 => return Ok(self.choice),
            _ => (),
        }
        Ok(None)
    }

    pub fn tick(
        &mut self,
        save: &mut Save,
        tables: &Tables,
        art: &Art,
        port: &Port,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<Option<Destination>> {
        self.events.clear();
        let choice = self.main_task(save, art, port.digital.pressed)?;
        if self.panel.active {
            self.tick_panel(&tables.results, port, timer);
        }
        if self.rewards.active {
            self.tick_rewards(&tables.results, port.digital.pressed, timer)?;
        }
        if self.step >= 702 {
            self.tick_abilities(save, &tables.results, art, port.digital.pressed);
        }
        self.random.weapon_highlights(timer);
        self.tick_models(art, timer)?;
        self.fade.tick(false);
        Ok(choice)
    }
}
