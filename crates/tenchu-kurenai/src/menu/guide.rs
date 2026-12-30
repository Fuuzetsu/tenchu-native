//! Optional English navigation help. Read the active controls from the same
//! state that receives the next field, including both item bags in co-op.
use super::{Hero, Menu, Save, State};

pub struct Guide {
    pub selection: String,
    pub controls: &'static [&'static str],
}

impl Guide {
    pub(super) fn new(selection: impl Into<String>, controls: &'static [&'static str]) -> Self {
        Self {
            selection: selection.into(),
            controls,
        }
    }

    pub(super) fn prompt(question: &str) -> Self {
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
