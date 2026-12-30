use super::{Action, CIRCLE, CROSS, Event, Exit, Gallery, LEFT, RIGHT, Save, Section, Tick, music};

#[derive(Default)]
pub(super) struct Media {
    pub index: usize,
    pub count: usize,
    pub offset: f32,
    pub picture: f32,
    direction: i32,
    delay: u8,
    returning: bool,
    museum: bool,
}

impl Gallery {
    pub(super) fn initialize_media(&mut self, tick: &mut Tick) {
        self.dirty = match self.section {
            Section::Pictures => tick.save.game.check_pictures(tick.tables),
            Section::Movies => tick.save.game.check_movie(),
            _ => false,
        };
        let count = match self.section {
            Section::Pictures => 20,
            Section::Movies => 32,
            Section::Cutscenes => 41,
            _ => unreachable!(),
        };
        self.media = Media {
            count,
            ..Default::default()
        };
        self.step = if self.section == Section::Movies {
            2
        } else {
            1
        };
    }

    pub(super) fn thumbnail(&self, save: &Save) -> (usize, i8) {
        let mut index = self.media.index;
        if self.step == 150 {
            index = (index as i32 + if self.media.direction > 0 { 1 } else { -1 })
                .rem_euclid(self.media.count as i32) as usize;
        }
        let status = match self.section {
            Section::Pictures => save.game.gallery[index],
            Section::Movies => save.game.movies[index],
            Section::Cutscenes => save.game.cutscenes[index],
            _ => unreachable!(),
        };
        (index, status)
    }

    pub(super) fn start_close(&mut self) {
        // PlayhouseRunTask installs the destructor. If the museum was
        // created it sees the shutdown one field later, then retires
        // slots 15 through 1 before the two final release callbacks.
        self.media.delay = if self.media.museum { 3 + 15 + 2 } else { 5 };
        self.step = 201;
    }

    pub(super) fn closed(&mut self) -> bool {
        self.media.delay -= 1;
        self.media.delay == 0
    }

    fn select_media(&mut self, tick: &mut Tick) {
        let repeat = tick.port.menu_repeat;
        let buttons = tick.port.digital.pressed;
        let media = &mut self.media;
        media.direction = 0;
        if repeat & (LEFT | RIGHT) != 0 {
            tick.sound(21);
            let delta = i32::from(repeat & RIGHT != 0) - i32::from(repeat & LEFT != 0);
            media.direction = if repeat & LEFT != 0 { 1 } else { -1 };
            if delta != 0 {
                media.index = (media.index as i32 + delta).rem_euclid(media.count as i32) as usize;
                media.offset = 0.;
                self.step = 150;
                return;
            }
        }
        if buttons & CIRCLE != 0 {
            let page = media.index;
            let (_, status) = self.thumbnail(tick.save);
            let opened = match self.section {
                Section::Pictures => tick.save.game.view_gallery(page),
                Section::Movies => tick.save.game.view_movie(tick.tables, page).is_some(),
                Section::Cutscenes => tick.save.game.view_cutscene(tick.tables, page).is_some(),
                _ => unreachable!(),
            };
            if opened {
                if self.section == Section::Cutscenes {
                    tick.events.push(Event::StopMusic);
                }
                self.dirty |= status == 0;
                tick.sound(22);
                if self.section != Section::Pictures {
                    self.fade.start(30, 0x40000000, 0);
                }
                self.step = 300;
            } else {
                tick.sound(24);
            }
            // A picture consumes OK even when locked. Cutscenes do so only on success.
            if self.section == Section::Pictures || self.section == Section::Cutscenes && opened {
                return;
            }
        }
        if buttons & CROSS != 0 {
            self.leave(tick, 3);
        }
    }

    fn slide(&mut self) {
        let media = &mut self.media;
        let direction = media.direction as f32;
        if self.step == 150 {
            media.offset += 12. * direction;
            if media.offset.abs() > 216. || media.returning {
                media.offset = -216. * direction;
                self.step = 151;
            }
        } else if media.returning {
            media.returning = false;
            media.direction = 0;
            media.offset = 0.;
            self.step = 100;
        } else {
            self.step = 152;
            media.offset += 12. * direction;
            if media.offset * direction > 0. {
                media.offset = 0.;
                self.step = 102;
            }
        }
    }

    fn picture(&mut self, tick: &mut Tick) {
        match self.step {
            300 => {
                self.media.picture = 0.;
                self.step = 301;
            }
            301..=303 => {
                if self.step != 303 {
                    self.step = 302;
                    self.media.picture += 6.5;
                    if self.media.picture > 128. {
                        self.media.picture = 128.;
                        self.step = 303;
                    }
                }
                if tick.port.digital.pressed & (CIRCLE | CROSS) != 0 {
                    tick.sound(3);
                    self.step = 304;
                }
            }
            304 => {
                self.media.picture -= 16.;
                if self.media.picture < 0. {
                    self.media.picture = 0.;
                    self.step = 102;
                }
            }
            _ => (),
        }
    }

    fn movie(&mut self, tick: &mut Tick) -> Option<Exit> {
        match self.step {
            300 if self.fade.finished() => {
                tick.events.push(Event::StopMusic);
                self.step = 301;
                self.media.delay = 20;
            }
            301 if tick.music != crate::audio::Status::Idle => (),
            301 | 302 if self.media.delay > 0 => self.media.delay -= 1,
            301 => {
                self.step = 302;
                // The field returning from MPEG already runs case 302
                // once. Fourteen further decrements precede the read.
                self.media.delay = 14;
                return Some(Exit::Host(Action::Movie(
                    tick.tables.movie_codes[self.media.index],
                )));
            }
            302 => self.step = 303,
            303 => {
                tick.events.push(Event::MaxMusicVolume);
                music(tick);
                self.step = 304;
            }
            304 if tick.music == crate::audio::Status::Playing => self.step = 1,
            _ => (),
        }
        None
    }

    pub(super) fn update_media(&mut self, tick: &mut Tick) -> Option<Exit> {
        match self.step {
            1 if self.section != Section::Pictures => self.step = 2,
            1 | 2 => self.enter(),
            102 => self.select_media(tick),
            150..=152 => self.slide(),
            _ if self.section == Section::Pictures => self.picture(tick),
            _ if self.section == Section::Movies => return self.movie(tick),
            // extraCutScene posts the request after PlayhouseRunTask
            // (priority 60) has sampled the controller on this field.
            300 if self.fade.finished() => self.step = 301,
            301 => {
                self.media.museum = true;
                self.step = 302;
                return Some(Exit::Host(Action::Cutscene(
                    tick.tables.cutscene_codes[self.media.index],
                )));
            }
            302 => {
                music(tick);
                self.media.returning = true;
                self.step = 150;
            }
            _ => (),
        }
        None
    }
}
