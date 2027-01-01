//! Optional English text for the same selector state as the disc sprites.
//! Sizes are cap heights in PS2 field coordinates.
use super::{Art, Guide, Menu, Quad, Save, State, guide::objective};
use crate::{
    pause::{Pause, entries},
    world::World,
};

#[derive(Debug)]
pub struct Label {
    pub text: String,
    pub commands: bool,
    pub center: [f32; 2],
    pub width: f32,
    pub height: f32,
    pub color: [u8; 4],
}

impl Label {
    pub fn new(text: impl Into<String>, x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            text: text.into(),
            commands: false,
            center: [x, y],
            width,
            height,
            color: [128; 4],
        }
    }
    pub(crate) fn row(text: impl Into<String>, y: f32, selected: bool) -> Self {
        let mut label = Self::new(text, 256., y, 416., if selected { 10. } else { 8.5 });
        label.color = if selected {
            [128, 103, 51, 128]
        } else {
            [115, 112, 106, 118]
        };
        label
    }
    pub(crate) fn controls(items: &[&str]) -> Self {
        Self {
            commands: true,
            ..Self::new(items.join("     "), 256., 207., 464., 6.5)
        }
    }
    pub(crate) fn prompt(labels: &mut Vec<Self>, guide: Guide) {
        labels.push(Self::new(guide.selection, 256., 99., 448., 11.));
        labels.push(Self {
            center: [256., 130.],
            width: 448.,
            height: 8.,
            ..Self::controls(guide.controls)
        });
    }
}

impl Menu {
    pub fn draw_english(&self, save: &Save, art: &Art, coop: bool) -> (Vec<Quad>, Vec<Label>) {
        let mut labels = Vec::new();
        if art.screen != self.screen() {
            return (Vec::new(), labels);
        }
        let mut quads = self.draw_labels(save, art, Some(&mut labels));
        match &self.state {
            State::Card(card, ..) => {
                if let Some(guide) = card.guide() {
                    quads.clear();
                    Label::prompt(&mut labels, guide);
                }
            }
            State::Title(title) => title.english(save, &mut quads, &mut labels),
            State::Options(page, _) => page.english(save, &mut quads, &mut labels),
            State::Players(players) if !quads.is_empty() => {
                quads.retain(|q| !q.glyph);
                labels.push(Label::new("Choose a ninja", 256., 30., 280., 13.));
                labels.push(Label::row(format!("{:?}", players.hero()), 191., true));
                labels.push(Label::controls(&Guide::hero(players.hero()).controls[1..]));
            }
            State::Items(items, lead) => {
                if let Some(guide) = items.guide(coop && lead.is_none()) {
                    quads.retain(|q| !q.glyph || q.page == art.page(3));
                    labels.push(Label::new("Choose supplies", 256., 25., 246., 10.));
                    labels.push(Label::new(
                        guide.controls.join("    "),
                        256.,
                        166.,
                        442.,
                        6.,
                    ));
                    labels.push(Label::new(guide.selection, 278., 180., 400., 8.));
                    if let Some(stock) = guide.objective {
                        labels.push(Label::new(stock, 278., 192., 400., 6.));
                    }
                }
            }
            _ => {}
        }
        (quads, labels)
    }
}

pub(crate) fn pause_text(world: &World, pause: &Pause, online: bool, labels: &mut Vec<Label>) {
    let choices = entries(world.mission.mode);
    if pause.confirming {
        if let Some(&(_, action)) = choices.get(pause.line) {
            Label::prompt(
                labels,
                Guide::prompt(&format!("{}?", super::guide::pause_action(action, online))),
            );
        }
        return;
    }
    if pause.blink {
        labels.push(Label::new("Paused", 256., 32., 240., 12.));
    }
    if let Some(goal) = objective(world) {
        labels.push(Label::new(goal, 256., 60., 454., 8.5));
    }
    for (row, &(_, action)) in choices.iter().enumerate() {
        labels.push(Label::row(
            super::guide::pause_action(action, online),
            94. + row as f32 * 21.,
            row == pause.line,
        ));
    }
    labels.push(Label::controls(&["Circle  Select", "Start  Resume"]));
}
