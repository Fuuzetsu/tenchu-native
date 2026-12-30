use super::{Event, Request, Tick};
use crate::{
    game::Fade,
    input::{CIRCLE, CROSS, DOWN, L1, LEFT, R1, RIGHT, SELECT, UP},
    mission::GameMode,
    save::{first_episode, mission_number},
};
use std::f32::consts::PI;
use tenchu_assets::kurenai::{player::Hero, stage_number};

mod draw;

#[derive(Default)]
struct Frame {
    wheel: i16,
    spin: u32,
    face: i16,
    hero: i16,
    mission: i16,
    opening: i16,
}

#[derive(Default)]
pub(super) struct Missions {
    pub fade: Fade,
    load: u8,
    first: bool,
    step: u16,
    last: u8,
    max_layout: i16,
    all_clear: bool,
    alternate: bool,
    layout: bool,
    proceed: bool,
    exit: i16,
    wheel: i16,
    spin: u32,
    face: i16,
    jitter: [i32; 2],
    hero: i16,
    mission: i16,
    previous: usize,
    warning: i16,
    opening: i16,
    total: u32,
    drawn: Frame,
    scroll: f32,
    map: f32,
    mist: [f32; 2],
    glow: f32,
    wave: f32,
    preview: u8,
    preview_time: i16,
    preview_alpha: u8,
}

fn stage(episode: u8) -> usize {
    stage_number(episode).unwrap() as usize
}
fn sound(tick: &mut Tick, id: u16) {
    tick.events.push(Event::Sound(id, 1));
}
impl Missions {
    fn init(&mut self, request: &mut Request, tick: &mut Tick) {
        if request.mode == GameMode::Story {
            request.hero = Hero::for_episode(request.episode).unwrap();
        }
        let progress = &tick.save.game;
        self.last = progress.last_mission(request.mode);
        self.all_clear = progress.missions.iter().all(|m| m.available == 1);
        self.max_layout = progress.max_layout(request.episode);
        self.first = std::mem::take(&mut tick.save.settings.show_initial_mission_select);
        self.preview_time = 148;
        self.previous = request.episode as usize;
        self.map = tick.art.missions.map_x[usize::from(stage(request.episode) >= 4)];
        if !self.first {
            tick.events.push(Event::Music {
                id: 2,
                repeat: true,
            });
        }
    }

    fn difficulty(&mut self, request: &mut Request, tick: &mut Tick) {
        let pressed = tick.port.digital.pressed;
        if self.step <= 99 {
            for (key, direction) in [(L1, -1), (R1, 1)] {
                if pressed & key != 0 {
                    sound(tick, 21);
                    request.difficulty = (request.difficulty + direction).rem_euclid(3);
                }
            }
        }
    }

    fn first(&mut self, tick: &mut Tick) {
        match self.step {
            0 => {
                self.fade.start(15, 0x20000000, 0);
                self.step = 1;
            }
            1 if self.fade.finished() => self.step = 2,
            2 if tick.port.digital.pressed & CIRCLE != 0 => {
                sound(tick, 22);
                self.step = 100;
            }
            100 => {
                self.fade.start(15, 0x40000000, 0);
                self.step = 101;
            }
            101 if self.fade.finished() => self.step = 200,
            200 => {
                tick.events.push(Event::Music {
                    id: 2,
                    repeat: true,
                });
                self.step = 0;
                self.first = false;
            }
            _ => (),
        }
    }

    fn choose_episode(&mut self, r: &mut Request, tick: &mut Tick) {
        let pressed = tick.port.digital.pressed;
        if pressed & CIRCLE != 0 {
            if self.max_layout < r.layout as i16 {
                tick.sound(24);
            } else if r.mode == GameMode::Story {
                tick.sound(22);
                self.step = 3;
                return;
            } else {
                tick.sound(30);
                self.step = 5;
                return;
            }
        }
        if pressed & CROSS != 0 {
            tick.sound(3);
            self.exit = 10;
            self.step = 101;
            return;
        }
        let held = tick.port.digital.held | tick.port.analog.held;
        let repeat = tick.port.menu_repeat;
        let mut episode = r.episode;
        if repeat & UP != 0 && held & (DOWN | RIGHT) == 0 {
            episode = episode.saturating_sub(1);
        } else if repeat & DOWN != 0 && held & (UP | LEFT) == 0 {
            episode = (episode + 1).min(17);
        }
        let mut n = mission_number(episode);
        if repeat & LEFT != 0 && held & RIGHT == 0 {
            if n > 1 {
                n -= 1;
                episode = first_episode(n).unwrap();
            }
        } else if repeat & RIGHT != 0 && held & LEFT == 0 && n < 12 {
            n += 1;
            episode = first_episode(n).unwrap();
        }
        if n <= self.last && r.episode != episode {
            sound(tick, 21);
            self.wheel = 6;
            self.spin = 0;
            self.previous = r.episode as usize;
            self.mission = 16;
            if r.mode == GameMode::Story {
                let hero = Hero::for_episode(episode).unwrap();
                if hero != r.hero {
                    r.hero = hero;
                    self.hero = 16;
                    self.face = 26;
                }
            }
            if stage(episode) != stage(r.episode) {
                self.preview = 0;
                self.preview_time = 148;
                self.preview_alpha = 0;
            }
            r.episode = episode;
            self.max_layout = if self.all_clear {
                2
            } else {
                tick.save.game.missions[episode as usize].available
            };
        }
    }

    fn choose_layout(&mut self, r: &mut Request, tick: &mut Tick) {
        let pressed = tick.port.digital.pressed;
        if pressed & CIRCLE != 0 {
            if self.max_layout < r.layout as i16 {
                tick.sound(24);
            } else {
                tick.sound(22);
                self.step = 100;
                return;
            }
        }
        if pressed & CROSS != 0 {
            tick.sound(3);
            self.layout = false;
            self.step = 1;
            return;
        }
        if !self.alternate {
            if tick.port.menu_repeat & LEFT != 0 && r.layout > 0 {
                r.layout -= 1;
                sound(tick, 21);
            }
            if tick.port.menu_repeat & RIGHT != 0 && r.layout < 2 {
                r.layout += 1;
                sound(tick, 21);
            }
        }
    }

    fn controls(&mut self, r: &mut Request, tick: &mut Tick) -> Option<bool> {
        if *tick.flags & 0x100 != 0 {
            self.last = 12;
            self.all_clear = true;
            *tick.flags &= !0x100;
        }
        let locked = self.max_layout < r.layout as i16;
        if self.step <= 99 && tick.port.digital.pressed & SELECT != 0 {
            if locked {
                sound(tick, 24);
            } else {
                sound(tick, 21);
                self.alternate ^= true;
            }
        }
        if locked {
            self.alternate = false;
        }
        match self.step {
            0 => {
                self.fade.start(15, 0x20000000, 0);
                self.wheel = -1;
                self.step = 1000;
            }
            1000 if self.fade.finished() => {
                self.face = 26;
                self.wheel = 6;
                self.spin = 0;
                r.layout = 0;
                self.step = 2;
                self.choose_episode(r, tick);
            }
            1 | 2 => {
                if self.step == 1 {
                    r.layout = 0;
                    self.step = 2;
                }
                self.choose_episode(r, tick);
            }
            3 | 4 => self.step = if self.wheel == 0 { 100 } else { 4 },
            5 => {
                self.layout = true;
                self.opening = 8;
                self.step = 6;
            }
            6 if self.opening == 0 => self.step = 7,
            7 => self.choose_layout(r, tick),
            100 | 101 => {
                if self.step == 100 {
                    self.exit = 30;
                    self.proceed = true;
                    self.step = 101;
                }
                self.exit -= 1;
                if self.exit == 0 {
                    self.fade.start(15, 0x40000000, 0);
                    self.step = 102;
                }
            }
            102 if self.fade.finished() => {
                tick.events.push(Event::StopMusic);
                return Some(self.proceed);
            }
            _ => (),
        }
        None
    }

    fn animate(&mut self, r: &Request, tick: &mut Tick) {
        self.total = self.total.wrapping_add(1);
        self.scroll -= 0.25;
        if self.scroll < 0. {
            self.scroll += 512.;
        }
        let target = tick.art.missions.map_x[usize::from(stage(r.episode) >= 4)];
        self.map += (target - self.map) * 0.1;
        for (v, speed) in self.mist.iter_mut().zip([0.1875, 0.25]) {
            *v -= speed;
            if *v < 0. {
                *v += 256.;
            }
        }
        self.drawn = Frame {
            wheel: self.wheel,
            spin: self.spin,
            face: self.face,
            hero: self.hero,
            mission: self.mission,
            opening: self.opening,
        };
        if self.wheel != 0 {
            self.wheel -= 1;
        } else {
            self.spin = self.spin.wrapping_add(1);
        }
        if self.face > 0 {
            if self.face == 26 {
                self.jitter = [0; 2];
            }
            if self.face <= 12 && self.face % 2 == 0 {
                self.jitter[0] += tick.integer(6) - 2;
                self.jitter[1] += (tick.integer(6) - 2) >> 1;
            }
            self.face -= 1;
        } else {
            self.jitter = [0; 2];
        }
        self.hero = (self.hero - 1).max(0);
        self.warning = if self.max_layout < r.layout as i16 {
            (self.warning + 1).min(8)
        } else {
            (self.warning - 1).max(0)
        };
        self.opening = (self.opening - 1).max(0);
        self.mission = (self.mission - 1).max(0);
        if self.preview_time > 0 {
            self.preview_alpha = ((self.preview_time - 148).max(0) * 128 / 32) as u8;
            self.preview_time -= 1;
        } else {
            self.preview = (self.preview + 1) & 7;
            self.preview_time = 180;
            self.preview_alpha = 128;
        }
    }

    pub(super) fn tick(&mut self, r: &mut Request, tick: &mut Tick) -> Option<bool> {
        if self.load < 2 {
            if self.load == 1 {
                self.init(r, tick);
            }
            self.load += 1;
            return None;
        }
        self.difficulty(r, tick);
        if self.first {
            self.first(tick);
            if !self.first {
                return None;
            }
        } else {
            if let Some(proceed) = self.controls(r, tick) {
                return Some(proceed);
            }
            self.animate(r, tick);
        }
        self.glow += PI / 120.;
        if self.glow > PI {
            self.glow -= PI;
        }
        self.wave += PI / 90.;
        if self.wave > PI {
            self.wave -= PI;
        }
        self.fade.tick(false);
        None
    }
}

impl Missions {
    pub(super) fn guide(&self, r: &Request) -> Option<super::Guide> {
        use super::{Guide, guide::difficulty};
        if self.first {
            return (self.step == 2)
                .then(|| Guide::new("Mission selection", &["Circle  Continue"]));
        }
        let number = mission_number(r.episode);
        let branch = r.episode.checked_sub(first_episode(number)?)?;
        let mut label = format!("Mission {number}");
        if branch != 0 || mission_number(r.episode + 1) == number {
            label.push(if branch == 0 { 'A' } else { 'B' });
        }
        label.push_str(&format!(
            "   /   {:?}   /   {}",
            r.hero,
            difficulty(r.difficulty)
        ));
        let controls: &[&str] = match self.step {
            1 | 2 => &[
                "Left / Right  Mission",
                "Up / Down  Episode",
                "L1 / R1  Difficulty",
                "Circle  Select",
                "Cross  Back",
            ],
            7 => {
                label.push_str(&format!("   /   Layout {}", r.layout + 1));
                if self.alternate {
                    &["Select  Return to layouts", "Circle  Select", "Cross  Back"]
                } else {
                    &[
                        "Left / Right  Layout",
                        "L1 / R1  Difficulty",
                        "Circle  Select",
                        "Cross  Back",
                    ]
                }
            }
            _ => return None,
        };
        Some(Guide::new(label, controls).mission(r.episode, self.max_layout < i16::from(r.layout)))
    }
}
