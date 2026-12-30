use super::{Event, Letter, MonzenEffect, Results};
use crate::{
    input::{CIRCLE, DOWN, LEFT, Port, RIGHT, UP},
    math::wrap,
    score::MissionResult,
};
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::kurenai::save::{CameraFrame, ResultTables};

#[derive(Debug, Default)]
pub struct Panel {
    pub active: bool,
    pub rows: i16,
    pub row_count: i16,
    pub detail: bool,
    pub scroll_y: i16,
    pub slide_x: i16,
    pub arrows: u16,
    pub(super) arrow_angle: f32,
    pub title_x: f32,
    pub title_flags: u8,
    pub camera: Option<CameraFrame>,
    pub letters: Vec<Letter>,
    pub effects: Vec<MonzenEffect>,
    /// Kaiden and normal texture offsets in down, up, right and left order.
    pub mist: [f32; 4],
    pub glow_angle: f32,
    pub clip_width: i16,
    pub banner_x: f32,
    pub shadow: [f32; 2],
    banner_angle: f32,
    camera_frame: usize,
    camera_ended: bool,
    step: u16,
    substep: u8,
    timer: i16,
}

impl Panel {
    pub(super) fn new(score: &MissionResult) -> Self {
        let optional = [
            score.continues,
            score.penalty_seconds,
            score.no_damage_bonus,
            score.no_kill_or_detection_bonus,
            score.no_items_bonus,
            score.all_stealth_bonus,
            score.all_combat_bonus,
            score.boss_bonus,
            score.secret,
        ];
        let count = optional.into_iter().filter(|&n| n != 0).count() as i16;
        Self {
            row_count: (7 + count).max(8),
            title_x: 512.,
            mist: if score.rank() == 4 {
                [0., 128., 32., 96.]
            } else {
                [0., 0., 512., 512.]
            },
            clip_width: 1,
            banner_x: -512.,
            ..Self::default()
        }
    }

    pub(super) fn visible(&self) -> bool {
        self.active && (100..300).contains(&self.step)
    }

    pub fn awaiting_input(&self) -> bool {
        self.active && matches!(self.step, 104 | 111 | 200) && self.title_flags != 0
    }

    fn animate_title(&mut self, events: &mut Vec<Event>) {
        if self.title_flags == 1 {
            self.title_x -= 48.;
            if self.title_x < 0. {
                self.title_x = -12.;
                self.title_flags |= 2;
            }
        } else if self.title_flags == 3 {
            self.title_x *= 0.5;
            if self.title_x.abs() <= 0.0005 {
                self.title_x = 0.;
                self.title_flags |= 4;
                events.push(Event::Sound(20, 2));
            }
        }
    }

    fn interact(&mut self, ok: bool, repeat: u16, events: &mut Vec<Event>) {
        self.arrows = 0;
        if ok {
            self.step += 1;
            events.push(Event::Sound(22, 2));
            return;
        }
        let mut changes = 0;
        let min = -((self.row_count - 4) * 32);
        if self.detail {
            if repeat & LEFT != 0 {
                self.detail = false;
                self.arrows |= 0x10;
                changes += 1;
            }
            if repeat & UP != 0 {
                self.scroll_y += 32;
                self.arrows |= 0x80;
                changes += 1;
            }
            if repeat & DOWN != 0 {
                self.scroll_y -= 32;
                self.arrows |= 0x40;
                changes += 1;
            }
            if !(min..=0).contains(&self.scroll_y) {
                self.scroll_y = self.scroll_y.clamp(min, 0);
                changes -= 1;
            }
        } else if repeat & RIGHT != 0 {
            self.detail = true;
            self.arrows |= 0x20;
            changes += 1;
        }
        if changes != 0 {
            events.push(Event::Sound(21, 2));
        }
        self.arrows |= if self.detail { 1 } else { 2 };
        if self.detail {
            if self.scroll_y < 0 {
                self.arrows |= 8;
            }
            if self.scroll_y > min {
                self.arrows |= 4;
            }
        }
    }

    fn reveal(&mut self, events: &mut Vec<Event>) -> bool {
        self.timer += 1;
        if self.timer & 15 == 0 {
            self.rows += 1;
            events.push(Event::Sound(21, 2));
            if self.rows > 10 {
                self.rows = 10;
                return true;
            }
        }
        false
    }

    fn show_normal(&mut self) {
        match self.step {
            102 => {
                self.clip_width += 16;
                if self.clip_width >= 512 {
                    self.clip_width = 512;
                    self.step = 103;
                }
            }
            103 => {
                self.banner_angle += 0.07853982;
                if self.banner_angle >= FRAC_PI_2 {
                    self.banner_angle = FRAC_PI_2;
                    self.timer = 10;
                    self.step = 104;
                }
                self.banner_x = crate::math::trig::sin(self.banner_angle) * 512. - 512.;
            }
            104 if self.timer >= 0 => {
                self.shadow[0] += 0.9;
                self.shadow[1] += 0.7;
                self.timer -= 1;
            }
            104 => {
                self.title_flags = 1;
                self.step = 111;
            }
            _ => (),
        }
    }
}

impl Results {
    fn prepare_panel(&mut self, data: &ResultTables) {
        let p = &mut self.panel;
        match (self.score.rank(), p.step) {
            (4, 0) => p.step = 10,
            (4, 10) => p.step = 14,
            (4, 14) => {
                p.camera = Some(data.heroes[self.hero as usize].camera[0]);
                p.step = 100;
                self.child = 1;
            }
            (0, 0..=2) => p.step += 1,
            (0, 3) => {
                p.substep += 1;
                p.step = if p.substep < 2 { 1 } else { 10 };
            }
            (0, 10 | 13 | 20) => p.step += 2,
            (0, 12) => p.step = 13,
            (0, 15) => {
                p.camera = Some(data.monzen_camera[0]);
                p.step = 20;
            }
            (0, 22) => {
                p.effects = MonzenEffect::stage();
                p.step = 100;
                self.child = 1;
            }
            (1..=3, 0) => {
                p.step = 100;
                self.child = 1;
            }
            _ => (),
        }
    }

    fn update_panel(&mut self, data: &ResultTables, port: &Port, timer: &mut impl FnMut() -> u16) {
        let rank = self.score.rank();
        let (skip, wait) = match rank {
            0 => (104, 200),
            4 => (103, 104),
            _ => (110, 111),
        };
        let p = &mut self.panel;
        let ok = port.digital.pressed & CIRCLE != 0;
        match (rank, p.step) {
            (0, 100..=102) | (4, 100..=101) | (1..=3, 100..=103) if ok => {
                self.events.push(Event::Sound(22, 2));
                p.step = skip;
            }
            (4, 100) => {
                if p.camera_ended {
                    p.timer = 0;
                    p.step = 101;
                }
            }
            (0, 100) => {
                p.camera = Some(data.monzen_camera[p.camera_frame]);
                p.camera_frame += 1;
                if p.camera_frame == data.monzen_camera.len() {
                    p.timer = 0;
                    p.step = 101;
                }
            }
            (0, 101) | (1..=3, 100) => {
                p.timer += 1;
                if p.timer > 120 {
                    p.timer = 0;
                    p.step += 1;
                }
            }
            (0, 102) | (1..=4, 101) => {
                if p.reveal(&mut self.events) {
                    if rank == 0 || rank == 4 {
                        p.title_flags = 1;
                        p.step = wait;
                    } else {
                        p.step = 102;
                    }
                }
            }
            (1..=3, 102..=104) => p.show_normal(),
            (_, step) if step == skip => {
                self.events.push(Event::Sound(20, 2));
                self.fade.start(30, 0x20000001, 0);
                p.rows = 10;
                p.title_x = 0.;
                p.title_flags = 7;
                p.step = wait;
                if rank == 0 || rank == 4 {
                    if rank == 0 {
                        p.camera = data.monzen_camera.last().copied();
                    }
                    p.interact(ok, port.menu_repeat, &mut self.events);
                } else {
                    p.banner_x = 0.;
                    p.clip_width = 512;
                    p.shadow = [9., 7.];
                }
            }
            (_, step) if step == wait => p.interact(ok, port.menu_repeat, &mut self.events),
            (_, step) if step == wait + 1 => {
                p.slide_x += 32;
                if p.slide_x > 1280 {
                    p.slide_x = 1280;
                    self.child = 2;
                    p.step += 1;
                }
            }
            _ => (),
        }
        if rank == 4 {
            p.mist[0] += self.random.fraction(timer()) * 0.1 + 0.5;
            p.mist[1] -= self.random.fraction(timer()) * 0.1 + 0.5;
            p.mist[2] += self.random.fraction(timer()) * 0.2 + 1.;
            p.mist[3] -= self.random.fraction(timer()) * 0.2 + 1.;
            if p.mist[1] <= 0. {
                p.mist[1] += 512.;
            }
            if p.mist[0] >= 512. {
                p.mist[0] -= 512.;
            }
            if p.mist[3] <= 0. {
                p.mist[3] += 512.;
            }
            if p.mist[2] >= 512. {
                p.mist[2] -= 512.;
            }
            let camera = &data.heroes[self.hero as usize].camera;
            p.camera = Some(camera[p.camera_frame]);
            p.camera_frame += 1;
            if p.camera_frame == camera.len() {
                p.camera_frame -= 1;
                p.camera_ended = true;
            }
            p.glow_angle = wrap(p.glow_angle + 0.02617994);
        } else if rank != 0 {
            p.mist[3] -= 0.5;
            p.mist[2] += 0.5;
            if p.mist[3] < 0. {
                p.mist[3] += 512.;
            }
            if p.mist[2] > 512. {
                p.mist[2] -= 512.;
            }
        }
        p.animate_title(&mut self.events);
        p.arrow_angle += 0.05235988;
        if p.arrow_angle >= std::f32::consts::TAU {
            p.arrow_angle -= std::f32::consts::TAU;
        }
    }

    pub(super) fn tick_panel(
        &mut self,
        data: &ResultTables,
        port: &Port,
        timer: &mut impl FnMut() -> u16,
    ) {
        if self.child == -1 || self.panel.step >= 300 {
            let p = &mut self.panel;
            p.letters.clear();
            p.effects.clear();
            p.step = p.step.max(300);
            if p.step == if self.score.rank() == 4 { 302 } else { 301 } {
                p.active = false;
                self.child = -2;
            } else {
                p.step += 1;
            }
            return;
        }
        if self.panel.step < 100 {
            self.prepare_panel(data);
            if !matches!(self.score.rank(), 0 | 4) {
                self.update_panel(data, port, timer);
            } else if self.score.rank() == 0 {
                return;
            }
        } else {
            self.update_panel(data, port, timer);
        }
        if self.panel.step >= 100 && !self.panel.effects.is_empty() {
            for effect in &mut self.panel.effects {
                effect.tick(
                    data,
                    port.digital.pressed & CIRCLE != 0,
                    &mut self.random,
                    timer,
                );
            }
        }
        for letter in &mut self.panel.letters {
            letter.tick(&mut self.random, timer);
        }
    }
}
