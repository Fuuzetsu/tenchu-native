//! Optional English navigation help. Read the active controls from the same
//! state that receives the next field, including both item bags in co-op.
use super::{Hero, Menu, Save, State};

pub struct Guide {
    pub selection: String,
    pub controls: &'static [&'static str],
}

impl Guide {
    pub(crate) fn new(selection: impl Into<String>, controls: &'static [&'static str]) -> Self {
        Self {
            selection: selection.into(),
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
        world: &crate::world::World,
        pause: &crate::pause::Pause,
        result: Option<&crate::results::RoundResult>,
        disconnected: bool,
        online: bool,
    ) -> Option<Self> {
        use crate::{
            game::Screen,
            pause::{Action, entries},
            results::RoundStatus,
        };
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
            let label = match action {
                None => "Resume",
                Some(Action::Restart) => "Restart mission",
                Some(Action::RestartRound) => "Restart round",
                Some(_) if online => "Return to lobby",
                Some(Action::Title) => "Return to title",
                Some(Action::ItemSelect) => "Choose items",
                Some(Action::BossSelect) => "Choose a boss",
                Some(Action::SurvivalSelect) => "Choose a survival stage",
                Some(Action::TutorialSelect) => "Choose a lesson",
            };
            return Some(if pause.confirming {
                Self::prompt(&format!("{label}?"))
            } else {
                Self::new(
                    label,
                    &["Up / Down  Choose", "Circle  Select", "Start  Resume"],
                )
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
            Screen::Playing => world.tutorial.as_ref()?.guide(),
            _ => None,
        }
    }
}
