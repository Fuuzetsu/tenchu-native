//! Extras uses one task across the ranking, ability, media and costume pages.
use super::{Action, Art, Event, Fade, Hero, Quad, Save, Tick, mist::Backdrop};
use crate::{
    input::{CIRCLE, CROSS, DOWN, L1, LEFT, R1, RIGHT, UP},
    save::Extras,
};
use std::f32::consts::PI;
use tenchu_assets::kurenai::menu::GalleryPage;

mod draw;
mod media;

pub(super) enum Exit {
    Title,
    Survival,
    Host(Action),
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Section {
    #[default]
    Top,
    SaveWait,
    Ranking,
    Ability,
    Pictures,
    Movies,
    Cutscenes,
    Costumes,
}

#[derive(Default)]
struct Ability {
    list: bool,
    ids: [u8; 13],
    scroll: f32,
    background: f32,
}

#[derive(Default)]
struct Costumes {
    original: [usize; 2],
    selected: [usize; 2],
    stamp: Option<[f32; 2]>,
    blink: u8,
}

impl Costumes {
    fn current(save: &Save) -> [usize; 2] {
        std::array::from_fn(|h| {
            save.game.characters[h].selected_costume.clamp(0, [1, 3][h]) as usize
        })
    }
}

#[derive(Default)]
pub(super) struct Gallery {
    pub(super) fade: Fade,
    background: Backdrop,
    available: Option<Extras>,
    selected: usize,
    section: Section,
    step: u16,
    read: u8,
    dirty: bool,
    hero: usize,
    level: usize,
    row: usize,
    arrow: f32,
    glow: f32,
    ability: Ability,
    bank: crate::audio::BankRead,
    costumes: Costumes,
    media: media::Media,
}

fn music(tick: &mut Tick) {
    tick.events.push(Event::Music {
        id: 9,
        repeat: true,
    });
}

fn vertical(buttons: u16) -> i32 {
    i32::from(buttons & DOWN != 0) - i32::from(buttons & UP != 0)
}

fn movement(tick: &mut Tick) {
    tick.events.push(Event::Sound(21, 3));
}

impl Gallery {
    pub(super) fn new(from_survival: bool) -> Self {
        Self {
            selected: if from_survival { 6 } else { 0 },
            read: super::scene_read_fields(19) - 1,
            ..Self::default()
        }
    }

    pub(super) fn screen(&self) -> GalleryPage {
        match self.section {
            Section::Pictures => GalleryPage::Pictures,
            Section::Movies => GalleryPage::Movies,
            Section::Cutscenes => GalleryPage::Cutscenes,
            Section::Ability if self.explaining() => GalleryPage::Ability {
                hero: self.character(),
                id: self.ability.ids[self.row] + 2,
            },
            _ => GalleryPage::Menu,
        }
    }

    fn explaining(&self) -> bool {
        self.section == Section::Ability && (170..200).contains(&self.step)
    }

    fn visible(&self) -> bool {
        match self.section {
            Section::Top | Section::Pictures => self.step > 100,
            Section::SaveWait => false,
            Section::Movies | Section::Cutscenes => (101..301).contains(&self.step),
            _ => self.step >= 100,
        }
    }

    fn character(&self) -> Hero {
        if self.hero == 0 {
            Hero::Rin
        } else {
            Hero::Ayame
        }
    }

    fn unlocked(&self, save: &Save, row: usize) -> bool {
        save.game.characters[self.hero].unlocks & (1 << self.ability.ids[row]) != 0
    }

    fn locked(&self, index: usize) -> bool {
        match (index, self.available) {
            (5, Some(modes)) => !modes.costumes,
            (6, Some(modes)) => !modes.survival,
            _ => false,
        }
    }

    fn enter(&mut self) {
        self.fade.start(60, 0x20000000, 0);
        self.step = 101;
    }

    fn leave(&mut self, tick: &mut Tick, sound: u16) {
        tick.sound(sound);
        self.fade.start(30, 0x40000000, 0);
        self.step = 200;
    }

    fn top(&mut self, tick: &mut Tick) -> Option<Exit> {
        match self.step {
            0 => {
                self.available = Some(tick.save.game.extras());
                self.fade.alpha = 128.;
                self.fade.remaining = -1;
                self.step = 1;
            }
            1 if self.read != 0 => self.read -= 1,
            1 => self.step = 2,
            2 if self.bank.player(|| tick.events.push(Event::PlayerBank(0))) => self.step = 3,
            3 => {
                music(tick);
                self.enter();
            }
            100 => self.enter(),
            101 if self.fade.finished() => self.step = 102,
            102 => {
                let repeat = tick.port.menu_repeat;
                let buttons = tick.port.digital.pressed;
                self.selected = (self.selected as i32 + vertical(repeat)).rem_euclid(7) as usize;
                if buttons & CIRCLE != 0 {
                    if self.locked(self.selected) {
                        tick.sound(24);
                    } else if self.selected == 6 {
                        self.fade.start(30, 0x40000000, 0);
                        self.step = 210;
                        tick.sound(22);
                    } else {
                        self.section = [
                            Section::Ranking,
                            Section::Ability,
                            Section::Pictures,
                            Section::Movies,
                            Section::Cutscenes,
                            Section::Costumes,
                        ][self.selected];
                        self.step = 0;
                        tick.sound(22);
                    }
                } else if buttons & CROSS != 0 {
                    self.leave(tick, 3);
                } else if repeat & (UP | DOWN) != 0 {
                    movement(tick);
                }
            }
            200 | 210 if self.fade.finished() => {
                tick.events.push(Event::StopMusic);
                return Some(if self.step == 210 {
                    Exit::Survival
                } else {
                    Exit::Title
                });
            }
            _ => (),
        }
        None
    }

    fn ranking_input(&mut self, tick: &mut Tick) {
        let repeat = tick.port.menu_repeat;
        let mut changes = 0;
        let mut row = self.row as i32;
        if repeat & UP != 0 {
            row -= 1;
            changes += 1;
        }
        if repeat & DOWN != 0 {
            row += 1;
            if row <= 9
                && tick.save.game.missions[(row + 8) as usize..]
                    .iter()
                    .any(|m| m.available == 1)
            {
                changes += 1;
            } else {
                row -= 1;
            }
        }
        if repeat & (LEFT | RIGHT) != 0 {
            self.hero ^= 1;
            changes += 1;
        }
        if repeat & (L1 | R1) != 0 {
            let delta = i32::from(repeat & R1 != 0) - i32::from(repeat & L1 != 0);
            self.level = (self.level as i32 + delta).rem_euclid(3) as usize;
            changes += 1;
        }
        if row < 0 {
            row = 0;
            changes -= 1;
        }
        self.row = row as usize;
        if tick.port.digital.pressed & CROSS != 0 {
            self.leave(tick, 3);
        } else if changes != 0 {
            movement(tick);
        }
    }

    fn ability_input(&mut self, tick: &mut Tick) {
        let repeat = tick.port.menu_repeat;
        let buttons = tick.port.digital.pressed;
        match self.step {
            102 => {
                if repeat & (UP | DOWN) != 0 {
                    self.hero ^= 1;
                    self.ability.ids = tick.tables.results.heroes[self.hero].ability;
                }
                if buttons & CIRCLE != 0 {
                    tick.sound(22);
                    self.row = 0;
                    self.step = 103;
                    self.ability.list = true;
                } else if buttons & CROSS != 0 {
                    self.leave(tick, 22);
                }
            }
            103 => {
                self.row = (self.row as i32 + vertical(repeat)).clamp(0, 12) as usize;
                if buttons & CIRCLE != 0 {
                    if self.unlocked(tick.save, self.row) {
                        tick.sound(22);
                        self.fade.start(30, 0x40000000, 0);
                        self.step = 150;
                    } else {
                        tick.sound(24);
                    }
                }
                if buttons & CROSS != 0 {
                    tick.sound(3);
                    self.ability.list = false;
                    self.step = 102;
                }
            }
            _ => return,
        }
        if repeat & (UP | DOWN) != 0 {
            movement(tick);
        }
    }

    fn explain(&mut self, tick: &mut Tick) {
        match self.step {
            150 if self.fade.finished() => self.step = 171,
            171 => self.step = 172,
            172 => self.step = 173,
            173 => {
                let id = tick.tables.results.heroes[self.hero].voice[self.row];
                if self
                    .bank
                    .cutscene(|| tick.events.push(Event::AbilityVoice(id)))
                {
                    self.fade.start(60, 0x20000000, 0);
                    self.ability.scroll = 512.;
                    self.ability.background = 0.;
                    self.step = 174;
                    tick.events.push(Event::Sound(4001, 1));
                }
            }
            174 if tick.port.digital.pressed & CROSS != 0 => {
                tick.sound(22);
                tick.events.push(Event::StopVoice);
                self.fade.start(30, 0x40000000, 0);
                self.step = 175;
            }
            175 if self.fade.finished() => self.step = 100,
            _ => (),
        }
        if self.explaining() {
            self.ability.scroll = (self.ability.scroll - 0.75).max(0.);
            self.ability.background += 0.5;
            if self.ability.background > 512. {
                self.ability.background -= 512.;
            }
        }
    }

    fn costume_input(&mut self, tick: &mut Tick) {
        let repeat = tick.port.menu_repeat;
        let buttons = tick.port.digital.pressed;
        if self.step == 102 {
            if self.costumes.blink != 0 {
                return;
            }
            let change = repeat & (LEFT | RIGHT) != 0;
            if change {
                self.hero ^= 1;
            }
            self.costumes.stamp = Some([0.; 2]);
            if buttons & CIRCLE != 0 {
                tick.sound(22);
                self.step = 103;
                self.costumes.stamp = None;
            } else if buttons & CROSS != 0 {
                self.leave(tick, 3);
            }
            if change {
                movement(tick);
            }
        } else {
            let selected = &mut self.costumes.selected[self.hero];
            *selected = ((*selected as i32 + vertical(repeat)) & [1, 3][self.hero]) as usize;
            let costume = *selected as u8;
            if buttons & CIRCLE != 0 {
                if tick.save.game.select_costume(self.character(), costume) {
                    self.dirty = true;
                    tick.sound(22);
                    self.step = 102;
                    self.costumes.blink = 16;
                    self.costumes.stamp = Some([252., -441.]);
                } else {
                    tick.sound(24);
                }
            } else if buttons & CROSS != 0 {
                tick.sound(3);
                self.costumes.selected = Costumes::current(tick.save);
                self.costumes.stamp = None;
                self.step = 102;
            }
            if repeat & (UP | DOWN) != 0 {
                movement(tick);
            }
        }
    }

    fn initialize(&mut self, tick: &mut Tick) {
        self.hero = 0;
        self.row = 0;
        self.level = 1;
        self.glow = 0.;
        self.arrow = 0.;
        self.dirty = false;
        match self.section {
            Section::Ranking => self.enter(),
            Section::Costumes => {
                let selected = Costumes::current(tick.save);
                self.costumes = Costumes {
                    original: selected,
                    selected,
                    stamp: Some([0.; 2]),
                    blink: 0,
                };
                self.enter();
            }
            Section::Ability => {
                self.ability = Ability {
                    ids: tick.tables.results.heroes[0].ability,
                    scroll: 512.,
                    ..Default::default()
                };
                self.enter();
            }
            _ => self.initialize_media(tick),
        }
    }

    fn close(&mut self) -> Option<Exit> {
        let changed =
            self.section == Section::Costumes && self.costumes.original != self.costumes.selected;
        if self.dirty || changed {
            self.section = Section::SaveWait;
            Some(Exit::Host(Action::Save))
        } else {
            if matches!(
                self.section,
                Section::Ranking | Section::Costumes | Section::Ability
            ) {
                self.background.tick(true);
            }
            self.section = Section::Top;
            self.step = 100;
            None
        }
    }

    fn update(&mut self, tick: &mut Tick) -> Option<Exit> {
        if self.section == Section::Top {
            return self.top(tick);
        }
        if self.section == Section::SaveWait {
            self.fade.alpha = 128.;
            self.fade.remaining = -1;
            self.section = Section::Top;
            self.step = 100;
            return None;
        }
        match self.step {
            0 => self.initialize(tick),
            100 => self.enter(),
            101 if self.fade.finished() => {
                self.step = if self.section == Section::Ability && self.ability.list {
                    103
                } else {
                    102
                }
            }
            101 => (),
            200 if self.fade.finished() => {
                if self.section == Section::Cutscenes {
                    self.start_close();
                } else {
                    return self.close();
                }
            }
            200 => (),
            201 => {
                if self.closed() {
                    return self.close();
                }
            }
            _ => match self.section {
                Section::Ranking => self.ranking_input(tick),
                Section::Costumes => self.costume_input(tick),
                Section::Ability if self.step < 150 => self.ability_input(tick),
                Section::Ability => self.explain(tick),
                _ => return self.update_media(tick),
            },
        }
        None
    }

    pub(super) fn advance_arrow(&mut self) {
        self.arrow += 0.034906585;
        if self.arrow > PI {
            self.arrow -= PI;
        }
    }

    pub(super) fn tick(&mut self, tick: &mut Tick) -> Option<Exit> {
        let output = self.update(tick);
        if self.section == Section::Ranking {
            self.glow += 0.02617994;
            if self.glow > PI {
                self.glow -= PI;
            }
        }
        if self.section == Section::Costumes {
            if let Some([x, y]) = &mut self.costumes.stamp {
                *x = (*x - 54.).max(0.);
                *y = (*y + 94.5).min(0.);
            }
            self.costumes.blink = self.costumes.blink.saturating_sub(1);
        }
        if !matches!(self.section, Section::Top | Section::Ability) {
            self.advance_arrow();
        }
        if self.visible() {
            self.background.tick(!self.explaining());
        }
        self.fade.tick(false);
        output
    }
}

impl Gallery {
    pub(super) fn guide(&self, save: &Save) -> Option<super::Guide> {
        use super::{Guide, guide::difficulty};
        let choose: &[&str] = &["Up / Down  Choose", "Circle  Open", "Cross  Back"];
        let hero = self.character();
        let (label, controls, locked): (_, &[&str], _) = match (self.section, self.step) {
            (Section::Top, 102) => {
                let page = [
                    "Rankings",
                    "Skills",
                    "Pictures",
                    "Movies",
                    "Cutscenes",
                    "Costumes",
                    "Survival",
                ][self.selected];
                (
                    format!("Gallery   /   {page}"),
                    choose,
                    self.locked(self.selected),
                )
            }
            (Section::Ranking, 102) => (
                format!(
                    "Rankings   /   {hero:?}   /   {}",
                    difficulty(self.level as i16)
                ),
                &[
                    "Up / Down  Scroll",
                    "Left / Right  Ninja",
                    "L1 / R1  Difficulty",
                    "Cross  Back",
                ],
                false,
            ),
            (Section::Ability, 102) => (format!("Skills   /   {hero:?}"), choose, false),
            (Section::Ability, 103) => (
                format!("{hero:?}   /   Skill {}", self.row + 1),
                choose,
                !self.unlocked(save, self.row),
            ),
            (Section::Ability, 174) => (
                format!("{hero:?}   /   Skill {}", self.row + 1),
                &["Cross  Back"],
                false,
            ),
            (Section::Costumes, 102) => return Some(Guide::hero(hero)),
            (Section::Costumes, 103) => {
                let outfit = self.costumes.selected[self.hero];
                (
                    format!("{hero:?}   /   Costume {}", outfit + 1),
                    &["Up / Down  Choose", "Circle  Wear", "Cross  Cancel"],
                    save.game.characters[self.hero].costumes[outfit] == -1,
                )
            }
            (Section::Pictures | Section::Movies | Section::Cutscenes, 102) => {
                let (index, status) = self.thumbnail(save);
                let kind = match self.section {
                    Section::Pictures => "Picture",
                    Section::Movies => "Movie",
                    _ => "Cutscene",
                };
                (
                    format!("{kind} {} of {}", index + 1, self.media.count),
                    &["Left / Right  Browse", "Circle  Open", "Cross  Back"],
                    status == -1,
                )
            }
            _ => return None,
        };
        Some(Guide::new(label, controls).locked(locked))
    }
}
