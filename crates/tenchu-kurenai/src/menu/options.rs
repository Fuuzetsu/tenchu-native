use super::{Event, Preview, Tick};
use crate::{
    game::Fade,
    input::{CIRCLE, CROSS, DOWN, LEFT, RIGHT, START, UP},
    particles::menu::{Task, option_view},
};
mod draw;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    Continue,
    Tutorial,
    Load,
    Save,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Page {
    #[default]
    Top,
    Sound,
    Display,
    Bright,
    Config,
    Memory,
}

#[derive(Default, PartialEq, Eq)]
enum State {
    #[default]
    Load,
    Start,
    Fade,
    Intro,
    Top,
    Select,
    Prompt,
    Confirm,
    Defaults,
    Hide,
    ShowPage,
    Page,
    HidePage,
    SaveLoad,
    End,
    Leave,
    SavePrompt,
    Saving,
    Tutorial,
    AskTutorial,
    StartTutorial,
    Done,
}

#[derive(Default)]
pub(super) struct Options {
    pub fade: Fade,
    pub(super) card: Option<super::card::Card>,
    initial: bool,
    story: bool,
    state: State,
    page: Page,
    timer: i16,
    row: usize,
    sub: usize,
    mapping: Option<usize>,
    completion: (i32, i32),
    preview_delay: u8,
    petals: Option<Task>,
}

fn select(tick: &mut Tick, mut row: usize, count: usize, buttons: [u16; 2]) -> usize {
    for (i, b) in buttons.into_iter().enumerate() {
        if tick.port.menu_repeat & b != 0 {
            tick.events.push(Event::Sound(21, 1));
            row = (row + if i == 0 { count - 1 } else { 1 }) % count;
        }
    }
    row
}

fn toggle(tick: &mut Tick, old: bool, reverse: bool) -> bool {
    let pressed = tick.port.digital.pressed | tick.port.analog.pressed;
    let mut new = old;
    for (mask, value) in [(LEFT, !reverse), (RIGHT, reverse)] {
        if pressed & mask != 0 {
            new = value;
            if value != old {
                tick.events.push(Event::Sound(21, 1));
            }
        }
    }
    new
}

impl Options {
    pub(super) fn new(story: bool) -> Self {
        Self {
            story,
            ..Default::default()
        }
    }

    fn page_input(&mut self, tick: &mut Tick) {
        let pressed = tick.port.digital.pressed;
        let held = tick.port.digital.held | tick.port.analog.held;
        if pressed & CROSS != 0 {
            tick.sound(3);
            if self.mapping.take().is_none() {
                self.timer = 15;
                if self.page == Page::Bright {
                    self.fade.start(15, 0x40000000, 0);
                }
                self.state = State::HidePage;
            }
            return;
        }
        if let Some(button) = self.mapping {
            let button = select(tick, button, 8, [LEFT, RIGHT]);
            if pressed & CIRCLE != 0 {
                tick.save.settings.remap(button, self.sub as u8);
                tick.sound(22);
                self.mapping = None;
            } else {
                self.mapping = Some(button);
            }
            return;
        }
        let count = match self.page {
            Page::Sound | Page::Display => 4,
            Page::Config => 11,
            Page::Memory => 3,
            _ => return,
        };
        self.sub = select(tick, self.sub, count, [UP, DOWN]);
        let ok = pressed & CIRCLE != 0;
        match (self.page, self.sub) {
            (Page::Sound, 0 | 1) => {
                let s = &mut tick.save.settings;
                let volume = if self.sub == 0 {
                    &mut s.music_volume
                } else {
                    &mut s.effects_volume
                };
                let old = *volume;
                if held & LEFT != 0 {
                    *volume = (*volume as i8).wrapping_sub(1).max(0) as u8;
                }
                if held & RIGHT != 0 {
                    *volume = (*volume as i8).wrapping_add(1).min(100) as u8;
                }
                if self.sub == 1 && held & (LEFT | RIGHT) != 0 && self.preview_delay == 0 {
                    self.preview_delay = 19;
                    tick.events.push(Event::Sound(30, 3));
                }
                if *volume != old {
                    tick.events.push(Event::SetSoundOption);
                }
            }
            (Page::Sound, 2) => {
                tick.save.settings.surround = toggle(tick, tick.save.settings.surround, true)
            }
            (Page::Sound, 3) if ok => {
                tick.sound(22);
                let s = &mut tick.save.settings;
                s.music_volume = 100;
                s.effects_volume = 100;
                s.surround = false;
                tick.events.push(Event::SetSoundOption);
            }
            (Page::Display, 0) => {
                tick.save.settings.subtitles = toggle(tick, tick.save.settings.subtitles, false)
            }
            (Page::Display, 1) => {
                tick.save.settings.restricted_content =
                    toggle(tick, tick.save.settings.restricted_content, false)
            }
            (Page::Display, 2) => {
                tick.save.settings.stealth_kills =
                    toggle(tick, tick.save.settings.stealth_kills, false)
            }
            (Page::Display, 3) if ok => {
                tick.sound(22);
                let s = &mut tick.save.settings;
                s.subtitles = true;
                s.restricted_content = true;
                s.stealth_kills = true;
            }
            (Page::Config, 0..=7) if ok => {
                tick.sound(22);
                self.mapping =
                    Some(tick.save.settings.controls().mapping.buttons_by_action()[self.sub]);
            }
            (Page::Config, 8) => {
                let old = tick.save.settings.vibration;
                let next = toggle(tick, old, false);
                if next && !old {
                    tick.events.push(Event::Vibration(1, 100, 10));
                }
                tick.save.settings.vibration = next;
            }
            (Page::Config, 9) => {
                tick.save.settings.toggle_lock = toggle(tick, tick.save.settings.toggle_lock, true)
            }
            (Page::Config, 10) if ok => {
                tick.sound(22);
                let s = &mut tick.save.settings;
                s.button_mapping = [0, 1, 2, 3, 4, 5, 6, 7];
                s.vibration = true;
                s.toggle_lock = false;
            }
            (Page::Memory, 0 | 1) if ok => {
                tick.sound(22);
                self.timer = 15;
                self.state = State::SaveLoad;
            }
            (Page::Memory, 2) => {
                tick.save.settings.auto_save = toggle(tick, tick.save.settings.auto_save, false)
            }
            _ => (),
        }
    }

    fn top_input(&mut self, tick: &mut Tick) {
        let pressed = tick.port.digital.pressed;
        if self.initial && pressed & START != 0 {
            tick.sound(3);
            self.timer = 10;
            self.state = State::Prompt;
        } else if !self.initial && pressed & CROSS != 0 {
            tick.sound(3);
            self.state = State::End;
        } else {
            self.row = select(tick, self.row, 6, [UP, DOWN]);
            if self.initial && self.row == 4 {
                tick.save.settings.auto_save = toggle(tick, tick.save.settings.auto_save, false);
            } else if pressed & CIRCLE != 0 {
                tick.sound(22);
                if self.row == 5 {
                    self.state = State::Confirm;
                    self.timer = 10;
                } else {
                    if self.row == 2 {
                        self.fade.start(15, 0x40000000, 0);
                    }
                    self.timer = 15;
                    self.state = State::Hide;
                }
            }
        }
    }

    pub(super) fn animate(&mut self, tick: &mut Tick) {
        if let Some(petals) = &mut self.petals {
            petals.tick(tick, option_view(), glam::Vec3::ZERO);
        }
    }

    pub(super) fn preview(&self) -> Option<Preview<'_>> {
        let layer = self.petals.as_ref()?.layer()?;
        Some(Preview {
            projection: option_view(),
            water: &[],
            actors: Vec::new(),
            behind: if self.page == Page::Bright { 0 } else { 2 },
            light: None,
            layers: vec![layer],
        })
    }

    pub(super) fn tick(&mut self, tick: &mut Tick) -> Option<Outcome> {
        if let Some(card) = &mut self.card {
            if card.tick(tick) {
                self.card = None;
            }
            return None;
        }
        let pressed = tick.port.digital.pressed;
        self.preview_delay = self.preview_delay.saturating_sub(1);
        let mut outcome = None;
        match self.state {
            State::Load => {
                tick.events.push(Event::SetSoundOption);
                self.timer = i16::from(super::scene_read_fields(7)) - 1;
                self.state = State::Start;
            }
            State::Start if self.timer != 0 => self.timer -= 1,
            State::Start => {
                tick.events.push(Event::Music {
                    id: 7,
                    repeat: true,
                });
                self.initial = std::mem::take(&mut tick.save.settings.show_initial_options);
                self.completion = tick.save.game.completion(tick.tables);
                self.state = State::Fade;
            }
            State::Fade => {
                self.fade.start(7, 0x20000000, 0);
                self.state = State::Intro;
            }
            State::Intro if self.fade.finished() => {
                self.timer += 1;
                if self.timer > 60 {
                    self.petals = Some(Task::petals());
                    self.state = State::Top;
                }
            }
            State::Top if self.fade.finished() => self.state = State::Select,
            State::Select => self.top_input(tick),
            State::Prompt | State::Confirm => {
                if self.timer >= 0 {
                    self.timer -= 1;
                } else if pressed & CIRCLE != 0 {
                    tick.sound(22);
                    if self.state == State::Confirm {
                        tick.save.settings.restore_defaults();
                        tick.events.push(Event::SetSoundOption);
                        self.timer = 119;
                        self.state = State::Defaults;
                    } else {
                        self.state = State::End;
                    }
                } else if pressed & CROSS != 0 {
                    tick.sound(3);
                    self.state = State::Top;
                }
            }
            State::Defaults => {
                if self.timer == 0 {
                    self.state = State::Top;
                } else {
                    self.timer -= 1;
                }
            }
            State::Hide => {
                if self.row == 2 && self.fade.finished() || self.row != 2 && self.timer <= 0 {
                    self.page = [
                        Page::Sound,
                        Page::Display,
                        Page::Bright,
                        Page::Config,
                        Page::Memory,
                    ][self.row];
                    self.sub = 0;
                    self.timer = 0;
                    self.state = State::ShowPage;
                } else if self.row != 2 {
                    self.timer -= 1;
                }
            }
            State::ShowPage => {
                if self.page == Page::Bright {
                    self.fade.start(15, 0x20000000, 0);
                    self.state = State::Page;
                } else if self.timer < 15 {
                    self.timer += 1;
                } else if self.page == Page::Top {
                    self.state = State::Select;
                } else {
                    self.state = State::Page;
                    self.page_input(tick);
                }
            }
            State::Page if self.fade.finished() => self.page_input(tick),
            State::HidePage if self.page == Page::Bright => {
                if self.fade.finished() {
                    self.page = Page::Top;
                    self.fade.start(15, 0x20000000, 0);
                    self.state = State::Top;
                }
            }
            State::HidePage => {
                if self.timer > 0 {
                    self.timer -= 1;
                } else {
                    self.page = Page::Top;
                    self.state = State::ShowPage;
                }
            }
            State::SaveLoad => {
                self.timer -= 1;
                if self.timer == -3 {
                    outcome = Some(if self.sub == 1 {
                        Outcome::Load
                    } else {
                        Outcome::Save
                    });
                } else if self.timer < -3 {
                    self.completion = tick.save.game.completion(tick.tables);
                    tick.events.push(Event::SetSoundOption);
                    self.timer = 0;
                    self.state = State::ShowPage;
                }
            }
            State::End => {
                self.fade.start(15, 0x40000000, 0);
                self.state = State::Leave;
            }
            State::Leave if self.fade.finished() => {
                self.petals = None;
                tick.events.push(Event::StopMusic);
                self.state = State::SavePrompt;
            }
            State::SavePrompt if !self.initial => self.state = State::Done,
            State::SavePrompt => {
                self.fade.alpha = 0.;
                if pressed & CROSS != 0 {
                    tick.sound(3);
                    self.state = State::Tutorial;
                } else if pressed & CIRCLE != 0 {
                    tick.sound(22);
                    self.state = State::Saving;
                    self.timer = 0;
                }
            }
            State::Saving => {
                if self.timer == 0 {
                    self.timer = 1;
                    outcome = Some(Outcome::Save);
                } else {
                    self.state = State::Tutorial;
                }
            }
            State::Tutorial => {
                self.state = if self.story {
                    State::AskTutorial
                } else {
                    State::Done
                }
            }
            State::AskTutorial => {
                if pressed & CROSS != 0 {
                    tick.sound(3);
                    self.state = State::Done;
                } else if pressed & CIRCLE != 0 {
                    tick.sound(22);
                    self.state = State::StartTutorial;
                }
            }
            State::StartTutorial => outcome = Some(Outcome::Tutorial),
            State::Done => outcome = Some(Outcome::Continue),
            _ => (),
        }
        self.fade.tick(false);
        outcome
    }
}

impl Options {
    pub(super) fn guide(&self, save: &super::Save) -> Option<super::Guide> {
        use super::Guide;
        if let Some(card) = &self.card {
            return card.guide();
        }
        match self.state {
            State::Select => {
                let mut guide = self.row_text(save, self.row)?;
                if !(self.initial && self.row == 4) {
                    guide.selection.insert_str(0, "Options   /   ");
                }
                Some(guide)
            }
            State::Prompt => Some(Guide::prompt("Finish setup?")),
            State::Confirm => Some(Guide::prompt("Restore all defaults?")),
            State::SavePrompt if self.initial => Some(Guide::prompt("Save settings?")),
            State::AskTutorial => Some(Guide::prompt("Start training?")),
            State::Page if self.fade.finished() => self.row_text(save, self.sub),
            _ => None,
        }
    }

    fn row_text(&self, save: &super::Save, index: usize) -> Option<super::Guide> {
        use super::Guide;
        let s = &save.settings;
        let on = |v| if v { "On" } else { "Off" };
        let adjust: &[&str] = &["Up / Down  Choose", "Left / Right  Adjust", "Cross  Back"];
        let choose: &[&str] = &["Up / Down  Choose", "Circle  Select", "Cross  Back"];
        let (label, controls): (_, &[&str]) = match self.page {
            Page::Top => {
                if self.initial && index == 4 {
                    return Some(Guide::new(
                        format!("Auto-save   /   {}", on(s.auto_save)),
                        &[
                            "Up / Down  Choose",
                            "Left / Right  Adjust",
                            "Start  Finish setup",
                        ],
                    ));
                }
                let page = [
                    "Sound",
                    "Display",
                    "Brightness",
                    "Controls",
                    "Save data",
                    "Restore defaults",
                ][index];
                let controls: &[&str] = if self.initial {
                    &["Up / Down  Choose", "Circle  Select", "Start  Finish setup"]
                } else {
                    choose
                };
                (page.to_owned(), controls)
            }
            page => match (page, index) {
                (Page::Sound, 0) => (format!("Music volume   /   {}%", s.music_volume), adjust),
                (Page::Sound, 1) => (
                    format!("Effects volume   /   {}%", s.effects_volume),
                    adjust,
                ),
                (Page::Sound, 2) => (format!("Surround sound   /   {}", on(s.surround)), adjust),
                (Page::Sound, 3) => ("Restore sound defaults".into(), choose),
                (Page::Display, 0) => (format!("Subtitles   /   {}", on(s.subtitles)), adjust),
                (Page::Display, 1) => (
                    format!("Content restrictions   /   {}", on(s.restricted_content)),
                    adjust,
                ),
                (Page::Display, 2) => (
                    format!("Stealth kills   /   {}", on(s.stealth_kills)),
                    adjust,
                ),
                (Page::Display, 3) => ("Restore display defaults".into(), choose),
                (Page::Bright, _) => ("Brightness test".into(), &["Cross  Back"]),
                (Page::Memory, 0) => ("Save progress".into(), choose),
                (Page::Memory, 1) => ("Load progress".into(), choose),
                (Page::Memory, 2) => (format!("Auto-save   /   {}", on(s.auto_save)), adjust),
                (Page::Config, 0..=7) => {
                    let action = [
                        "Attack",
                        "Guard / grab",
                        "Use item",
                        "Jump",
                        "Crouch",
                        "Lock on",
                        "Look",
                        "Cycle items",
                    ][index];
                    let button = self
                        .mapping
                        .filter(|_| self.sub == index)
                        .unwrap_or_else(|| s.controls().mapping.buttons_by_action()[index]);
                    let name = Guide::BUTTONS[button];
                    let controls: &[&str] = if self.mapping.is_some() {
                        &["Left / Right  Button", "Circle  Assign", "Cross  Cancel"]
                    } else {
                        choose
                    };
                    (format!("{action}   /   {name}"), controls)
                }
                (Page::Config, 8) => (format!("Vibration   /   {}", on(s.vibration)), adjust),
                (Page::Config, 9) => (
                    format!(
                        "Lock on   /   {}",
                        if s.toggle_lock { "Toggle" } else { "Hold" }
                    ),
                    adjust,
                ),
                (Page::Config, 10) => ("Restore control defaults".into(), choose),
                _ => return None,
            },
        };
        Some(Guide::new(label, controls))
    }
}
