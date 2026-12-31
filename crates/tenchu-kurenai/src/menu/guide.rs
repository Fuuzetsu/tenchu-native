//! Optional English navigation help. Read the active controls from the same
//! state that receives the next field, including both item bags in co-op.
use super::{Hero, Menu, Save, State};
use crate::{mission::GameMode, world::World};

// Short English readings of the three lines below each JP pause heading.
const OBJECTIVES: [&str; 18] = [
    "Reach the mansion at the back of the ninja village.",
    "Escape the village. Swim across the water to the docks.",
    "Defeat every attacker before leaving the village.",
    "Find Juzo and follow him without being seen.",
    "Find the meeting beyond the main gate. Spare the townspeople.",
    "Follow the current to the bandit chief beyond the falls.",
    "Escape the cave. Watch for the beast and dead ends.",
    "Search the estate for Nasu. There is more than one way in.",
    "Reach Nasu without being seen. Look for another way in.",
    "Recover the bell from the Kuroya. Hug the walls to find a passage.",
    "Recover the bell from the Kuroya. Check the map for a passage.",
    "Deliver the secret message to Mimizuku. Watch for wild animals.",
    "Hurry to Rin. Stay alert in the first fight.",
    "Cross the broken trail and deliver the letter to Zennosuke.",
    "Turn the signs to mislead the enemy, then deliver the letter.",
    "Head to the theater and defeat the Kuroya.",
    "Meet the spy, then go after Juzo.",
    "Defeat Juzo of the Kuroya.",
];

pub(super) fn mission_label(episode: u8) -> Option<String> {
    use crate::save::{first_episode, mission_number};
    let number = mission_number(episode);
    let first = first_episode(number)?;
    let branch = if episode != first {
        "B"
    } else if mission_number(episode + 1) == number {
        "A"
    } else {
        ""
    };
    Some(format!("Mission {number}{branch}"))
}

pub fn stage_label(episode: u8) -> String {
    match episode {
        21..=31 => format!("{episode} · Boss {}", episode - 20),
        32 => "32 · Training".into(),
        33 => "33 · Boss Survival".into(),
        34..=39 => format!("{episode} · Survival {}", episode - 33),
        _ => mission_label(episode).map_or_else(
            || "Unknown stage".into(),
            |name| format!("Episode {episode:02} · {name}"),
        ),
    }
}

pub(super) fn objective(world: &World) -> Option<String> {
    let m = &world.mission;
    if !matches!(
        m.mode,
        GameMode::Story | GameMode::AllMissions | GameMode::Direct
    ) {
        return None;
    }
    let g = &m.game;
    let text = match m.episode {
        2 if g.elimination.count != 0 => match g.elimination.alive {
            0 => "The village is clear.",
            1 => "Defeat the last attacker in the village.",
            left => return Some(format!("Defeat all attackers.   /   {left} left")),
        },
        3 if g.episode_step >= 7 => "Head to the meeting place and finish the fight.",
        3 if g.episode_step == 4 => "Follow Juzo. Stay out of sight and keep him in view.",
        12 if g.episode_step >= 100 => "Hurry to Rin.",
        14 => match world.streaming.markers_left {
            0 => "All signs turned. Deliver the letter to Zennosuke.",
            1 => "Turn the last sign, then deliver the letter.",
            left => {
                return Some(format!("Turn the signs.   /   {left} left"));
            }
        },
        16 if g.judgment >= 2 => OBJECTIVES[17],
        episode => *OBJECTIVES.get(episode as usize)?,
    };
    Some(text.to_owned())
}

pub(super) fn pause_action(action: Option<crate::pause::Action>, online: bool) -> &'static str {
    use crate::pause::Action;
    match action {
        None => "Resume",
        Some(Action::Restart) => "Restart mission",
        Some(Action::RestartRound) => "Restart round",
        Some(_) if online => "Return to lobby",
        Some(Action::Title) => "Return to title",
        Some(Action::ItemSelect) => "Choose items",
        Some(Action::BossSelect) => "Choose a boss",
        Some(Action::SurvivalSelect) => "Choose a survival stage",
        Some(Action::TutorialSelect) => "Choose a lesson",
    }
}

pub struct Guide {
    pub selection: String,
    pub objective: Option<String>,
    pub controls: &'static [&'static str],
}

impl Guide {
    pub(crate) const BUTTONS: [&'static str; 8] = [
        "Square", "Circle", "Triangle", "Cross", "R1", "R2", "L1", "L2",
    ];

    pub(crate) fn new(selection: impl Into<String>, controls: &'static [&'static str]) -> Self {
        Self {
            selection: selection.into(),
            objective: None,
            controls,
        }
    }

    pub(crate) fn prompt(question: &str) -> Self {
        Self::new(question, &["Circle  Yes", "Cross  No"])
    }

    pub(super) fn hero(hero: Hero) -> Self {
        Self::new(
            format!("Choose a ninja   /   {hero:?}"),
            &["Left / Right  Choose", "Circle  Confirm", "Cross  Back"],
        )
    }

    pub(super) fn mission(mut self, episode: u8, locked: bool) -> Self {
        if !locked {
            self.objective = OBJECTIVES
                .get(usize::from(episode))
                .map(|s| (*s).to_owned());
        }
        self.locked(locked)
    }

    pub(super) fn locked(mut self, locked: bool) -> Self {
        if locked {
            self.selection.push_str("   /   Locked");
        }
        self
    }
}

pub(super) fn difficulty(level: i16) -> &'static str {
    match level {
        0 => "Easy",
        1 => "Normal",
        2 => "Hard",
        _ => "",
    }
}

impl Menu {
    pub fn guide(&self, save: &Save, coop: bool) -> Option<Guide> {
        match &self.state {
            State::Card(card, ..) => card.guide(),
            State::Title(title) => title.guide(save),
            State::Options(options, _) => options.guide(save),
            State::Transition { .. } => None,
            State::Players(players) => players.guide(),
            State::Missions(missions) => missions.guide(&self.request),
            State::Items(items, lead) => items.guide(coop && lead.is_none()),
            State::Round(round) => round.guide(&self.request, save),
            State::Gallery(gallery) => gallery.guide(save),
        }
    }
}

impl Guide {
    pub(crate) fn round(label: &str, online: bool) -> Self {
        let buttons: &[&str] = if online {
            &["Circle  Lobby", "Start  Retry"]
        } else {
            &["Circle  Stage select", "Start  Retry"]
        };
        Self::new(label, buttons)
    }

    pub fn game(
        world: &World,
        pause: &crate::pause::Pause,
        result: Option<&crate::results::RoundResult>,
        disconnected: bool,
        online: bool,
        mut controls: crate::input::Controls,
        key: impl Fn(&str) -> Option<String>,
    ) -> Option<Self> {
        use crate::{game::Screen, pause::entries, results::RoundStatus};
        let mission = &world.mission;
        let g = &mission.game;
        if g.paused {
            if !pause.visible {
                return None;
            }
            if disconnected {
                return Some(Self::new("Paused", &["Reconnect player one"]));
            }
            let action = entries(mission.mode).get(pause.line)?.1;
            let label = pause_action(action, online);
            return Some(if pause.confirming {
                Self::prompt(&format!("{label}?"))
            } else {
                let mut guide = Self::new(
                    label,
                    &["Up / Down  Choose", "Circle  Select", "Start  Resume"],
                );
                guide.objective = objective(world);
                guide
            });
        }
        if let Some(result) = result {
            return result.guide(online);
        }
        if let Some(round) = &world.round
            && round.awaiting_retry()
        {
            return Some(Self::round(
                if round.status == RoundStatus::Timeout {
                    "Time up"
                } else {
                    "Defeat"
                },
                online,
            ));
        }
        match g.screen {
            Screen::Continue if g.step == 2 && g.prompt_alpha >= 128. => Some(Self::new(
                "Continue?",
                &["Circle  Continue", "Cross  Give up"],
            )),
            Screen::GameOver if g.step == 106 && online => {
                Some(Self::new("Game over", &["Start or Cross  Lobby"]))
            }
            Screen::GameOver if g.step == 106 => Some(Self::new(
                "Game over",
                &["Start  Choose items", "Cross  Title"],
            )),
            Screen::Playing => {
                let tutorial = world.tutorial.as_ref()?;
                controls.mapping.practice(mission.practice.actions);
                tutorial.guide(controls, key)
            }
            _ => None,
        }
    }
}
