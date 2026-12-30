use super::{Event, Results};
use crate::{input::CIRCLE, save::Save};
use tenchu_assets::kurenai::{
    menu::Art,
    save::{HeroRewards, ResultTables},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ability {
    #[default]
    Locked,
    New,
    Owned,
}

#[derive(Debug, Default)]
pub struct Abilities {
    pub remaining: [i16; 5],
    pub counted: [i16; 5],
    pub earned: i32,
    pub points: i32,
    pub next_threshold: i32,
    pub list: [Ability; 13],
    pub current: Option<usize>,
    pub explaining: bool,
    pub explanation_x: f32,
    pub background_scroll: f32,
    pub(super) mist: [f32; 2],
    pub(super) art_id: u8,
    kind: usize,
    timer: i16,
    voice_delay: i16,
    bank: crate::audio::BankRead,
    step: u8,
}

impl Abilities {
    fn credit(&mut self, kind: usize, count: i16, value: i16) {
        let value = i32::from(count) * i32::from(value);
        self.counted[kind] = self.counted[kind].wrapping_add(count);
        self.remaining[kind] = self.remaining[kind].wrapping_sub(count);
        self.earned = self.earned.wrapping_add(value);
        self.points = self.points.wrapping_add(value).min(99999);
    }

    fn unlock(&mut self, data: &HeroRewards, mask: &mut u32) -> usize {
        let mut gained = 0;
        for (index, state) in self.list.iter_mut().enumerate() {
            if *state == Ability::Locked && self.points >= i32::from(data.thresholds[index]) {
                *mask |= 1 << data.ability[index];
                *state = Ability::New;
                self.next_threshold = data.thresholds[index + 1].into();
                self.current.get_or_insert(index);
                gained += 1;
            }
        }
        gained
    }

    pub(super) fn visible(&self) -> bool {
        (1..22).contains(&self.step)
    }

    pub fn showing_points(&self) -> bool {
        !self.explaining
    }

    pub fn awaiting_input(&self) -> bool {
        self.current.is_some_and(|i| {
            self.step == 3 || (self.step == 14 && self.list.get(i + 1) == Some(&Ability::New))
        })
    }

    pub fn counting(&self) -> bool {
        self.step == 2
    }
}

impl Results {
    pub(super) fn tick_abilities(
        &mut self,
        save: &mut Save,
        tables: &ResultTables,
        art: &Art,
        pressed: u16,
    ) {
        let hero = self.hero as usize;
        let data = &tables.heroes[hero];
        let profile = &mut save.game.characters[hero];
        let a = &mut self.abilities;
        let ok = pressed & CIRCLE != 0;
        loop {
            match a.step {
                0 => {
                    self.fade.start(60, 0x20000000, 0);
                    a.remaining = self.score.scrolls;
                    a.points = profile.points;
                    a.next_threshold = data.thresholds[0].into();
                    for (i, &id) in data.ability.iter().enumerate() {
                        if profile.unlocks & (1 << id) != 0 {
                            a.list[i] = Ability::Owned;
                            a.next_threshold = data.thresholds[i + 1].into();
                        }
                    }
                    a.voice_delay = -1;
                    a.step = 1;
                }
                1 if self.fade.finished() => a.step = 2,
                2 => {
                    if ok {
                        for (kind, &value) in tables.scroll_points.iter().enumerate() {
                            a.credit(kind, a.remaining[kind], value);
                        }
                        a.unlock(data, &mut profile.unlocks);
                        self.events.push(Event::Sound(22, 2));
                        a.kind = 5;
                        a.step = 3;
                    } else {
                        if a.timer & 7 == 0 {
                            if a.remaining[a.kind] != 0 {
                                a.credit(a.kind, 1, tables.scroll_points[a.kind]);
                                self.events.push(Event::Sound(21, 3));
                                for _ in 0..a.unlock(data, &mut profile.unlocks) {
                                    self.fade.start(5, 0x20000001, 0);
                                    self.events.push(Event::Sound(20, 4));
                                }
                            } else {
                                a.kind += 1;
                                a.timer = -1;
                                if a.kind >= 5 {
                                    a.step = 3;
                                }
                            }
                        }
                        a.timer = a.timer.wrapping_add(1);
                    }
                    break;
                }
                3 => {
                    if a.current.is_none() {
                        a.step = 20;
                    } else if ok {
                        self.events.push(Event::Sound(22, 2));
                        self.fade.start(30, 0x40000000, 0);
                        a.step = 10;
                    }
                    break;
                }
                10 if self.fade.finished() => {
                    a.art_id = data.ability[a.current.unwrap()] + 2;
                    self.events.push(Event::LoadAbility(a.art_id));
                    a.step = 11;
                    break;
                }
                11 if self.scene.ready(art) => {
                    a.step = 12;
                    break;
                }
                12 => {
                    let id = data.voice[a.current.unwrap()];
                    if a.bank
                        .cutscene(|| self.events.push(Event::AbilityVoice(id)))
                    {
                        self.fade.start(60, 0x20000000, 0);
                        a.step = 13;
                    }
                    break;
                }
                13 => {
                    a.explaining = true;
                    a.explanation_x = 512.;
                    if !self.fade.finished() {
                        break;
                    }
                    a.voice_delay = 1;
                    a.step = 14;
                }
                14 => {
                    let next = a.current.unwrap() + 1;
                    if a.list.get(next) != Some(&Ability::New) {
                        a.step = 20;
                    } else if ok {
                        self.events.push(Event::Sound(22, 2));
                        self.events.push(Event::StopVoice);
                        a.voice_delay = -1;
                        a.current = Some(next);
                        self.fade.start(30, 0x40000000, 0);
                        a.step = 10;
                    }
                    break;
                }
                20 => {
                    self.child = 1;
                    a.step = 21;
                }
                21 if self.child == -1 => {
                    profile.points = a.points;
                    self.events.push(Event::StopVoice);
                    self.child = -2;
                    a.step = 22;
                    return;
                }
                22 => return,
                _ => break,
            }
        }
        if a.voice_delay > 0 {
            a.voice_delay -= 1;
        }
        if a.voice_delay == 0 {
            self.events.push(Event::Sound(4001, 1));
            a.voice_delay = -1;
        }
        a.explanation_x = (a.explanation_x - 0.75).max(0.);
        for (v, speed) in a.mist.iter_mut().zip([0.05, 0.12]) {
            *v -= speed;
            if *v < 0. {
                *v += 256.;
            }
        }
        a.background_scroll += 0.5;
        if a.background_scroll > 512. {
            a.background_scroll -= 512.;
        }
    }
}
