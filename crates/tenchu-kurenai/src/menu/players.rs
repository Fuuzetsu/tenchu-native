use super::{Event, Preview, Tick, preview::Actor};
use crate::{
    game::Fade,
    input::{CIRCLE, CROSS, LEFT, RIGHT},
    motion::Model,
    particles::menu::{LIGHT, Selector},
    player::View,
    projection::Projection,
};
use glam::Vec3;
use tenchu_assets::kurenai::{
    menu::{Art, PlayerGraphics},
    player::Hero,
    ui::{Blend, Quad},
};

pub(super) struct Players {
    pub fade: Fade,
    step: u8,
    read: u8,
    selected: usize,
    proceed: bool,
    angle: f32,
    models: Option<Box<[Actor; 2]>>,
    effects: Option<Box<Selector>>,
    clip: [u16; 2],
    view: View,
    frame: usize,
}

impl Default for Players {
    fn default() -> Self {
        Self {
            fade: Fade::default(),
            step: 0,
            read: 0,
            selected: 0,
            proceed: false,
            angle: 0.,
            models: None,
            effects: None,
            clip: [8, 4],
            frame: 0,
            view: View {
                eye: Vec3::new(0., 370., -890.),
                target: Vec3::new(0., 0., -260.),
                ..Default::default()
            },
        }
    }
}

impl Players {
    fn select(&mut self, g: &PlayerGraphics, index: usize, id: u16, held: bool) {
        self.clip[index] = id;
        let model = &mut self.models.as_mut().unwrap()[index].model;
        if held {
            model.hold(true);
        }
        model.select(g.motions.clip(id).unwrap(), Vec3::ZERO, Vec3::ZERO, 0);
    }

    pub(super) fn hero(&self) -> Hero {
        [Hero::Rin, Hero::Ayame][self.selected]
    }

    pub(super) fn scene(&self) -> Option<(Hero, &Model, Projection)> {
        if !(99..=199).contains(&self.step) {
            return None;
        }
        Some((
            self.hero(),
            &self.models.as_ref()?[self.selected].model,
            Projection::player(self.view, 800.),
        ))
    }

    pub(super) fn preview(&self) -> Option<Preview<'_>> {
        let (_, _, projection) = self.scene()?;
        Some(Preview {
            projection,
            actors: vec![self.models.as_ref()?[self.selected].preview()],
            water: &[],
            behind: 0,
            layers: self.effects.as_ref()?.layers(),
            light: projection.project(LIGHT),
        })
    }

    pub(super) fn tick(&mut self, tick: &mut Tick) -> Option<Option<Hero>> {
        if let Some(effects) = &mut self.effects {
            effects.wind.tick(tick.random, &mut tick.timer);
        }
        let g = tick.art.players.as_ref().unwrap();
        let idx = self.selected;
        let pressed = tick.port.digital.pressed;
        let done = self
            .models
            .as_ref()
            .is_some_and(|pair| pair[idx].model.flags & 4 != 0);
        match self.step {
            0 => {
                // _scenePlayerSelectRead has its own setup callback and
                // reads two tables followed by CRT_PlayerSelect. Only
                // archive 9 joins the model, motion and sequence in one
                // request. The last two entries are model 77 and the end.
                let ayame = if tick.art.cast[1].skin.resource == 9 {
                    5
                } else {
                    8
                };
                let ready = 1 + super::scene_read_fields(3 + 2) + 8 + ayame + 5 + 1;
                self.read = ready - 1;
                self.step = 1;
            }
            1 if self.read != 0 => self.read -= 1,
            8 => self.step = 10,
            12 => {
                self.models = Some(Box::new(std::array::from_fn(|i| {
                    let mut actor = Actor::new(&tick.art.cast[i]);
                    actor.model.lod = 128;
                    actor
                })));
                tick.events.push(Event::Music {
                    id: 1,
                    repeat: true,
                });
                self.step = 13;
            }
            15 => {
                for i in 0..2 {
                    self.select(g, i, self.clip[i], false);
                }
                self.step = 20;
            }
            24 => self.step = 90,
            90 => {
                self.effects = Some(Box::new(Selector::new()));
                self.fade.start(15, 0x20000000, 0);
                self.step = 101;
            }
            99 => {
                if done {
                    self.selected ^= 1;
                    self.select(g, self.selected, [7, 3][self.selected], true);
                    self.step = 100;
                }
            }
            100 => {
                if done {
                    self.step = 101;
                }
            }
            101 => {
                if tick.port.menu_repeat & (LEFT | RIGHT) != 0 {
                    self.effects
                        .as_mut()
                        .unwrap()
                        .switch(self.models.as_ref().unwrap()[idx].model.position);
                    self.select(g, idx, [9, 5][idx], true);
                    tick.events.push(Event::AutoSound(15));
                    self.step = 99;
                } else if pressed & CIRCLE != 0 {
                    tick.sound(22);
                    self.step = 102;
                    self.proceed = true;
                    self.fade.start(2, 0x20000001, 0);
                } else if pressed & CROSS != 0 {
                    tick.sound(23);
                    self.step = 199;
                    self.fade.start(15, 0x40000000, 0);
                } else if done {
                    self.select(g, idx, [8, 4][idx], false);
                }
            }
            102 => {
                self.frame = 0;
                self.view.eye = g.camera[idx][0][0].into();
                self.view.target = g.camera[idx][0][1].into();
                self.select(g, 0, 6, true);
                self.select(g, 1, 2, true);
                self.step = 103;
            }
            103 | 199 => {
                if self.fade.finished() {
                    self.step += 1;
                }
            }
            104 => {
                self.view.eye = g.camera[idx][self.frame][0].into();
                self.view.target = g.camera[idx][self.frame][1].into();
                self.frame += 1;
                if self.frame == g.camera[idx].len() {
                    self.frame = 0;
                    self.step = 198;
                }
            }
            198 => {
                self.frame += 1;
                if self.frame >= 20 {
                    self.fade.start(30, 0x40000000, 0);
                    self.step = 199;
                }
            }
            200 => {
                self.effects = None;
                self.step += 1;
            }
            203 => {
                tick.events.push(Event::StopMusic);
                return Some(self.proceed.then(|| self.hero()));
            }
            _ => self.step += 1,
        }
        if let Some(effects) = &mut self.effects {
            effects.tick(tick, Projection::player(self.view, 800.));
        }
        if (99..=101).contains(&self.step) {
            self.angle += 0.034906585;
            if self.angle > std::f32::consts::PI {
                self.angle -= std::f32::consts::PI;
            }
        }
        None
    }

    pub(super) fn display(&mut self, tick: &mut Tick) {
        if (99..=199).contains(&self.step) {
            let i = self.selected;
            let g = tick.art.players.as_ref().unwrap();
            self.models.as_mut().unwrap()[i].tick(
                g.motions.clip(self.clip[i]).unwrap(),
                Projection::player(self.view, 800.),
                self.fade.alpha >= 127.5,
                self.effects.as_ref().unwrap().wind.speed,
                tick.random,
                &mut tick.timer,
            );
        }
        self.fade.tick(false);
    }

    pub(super) fn draw(&self, out: &mut Vec<Quad>, art: &Art) {
        if !(99..=101).contains(&self.step) {
            return;
        }
        let offset = (crate::math::trig::sin(self.angle) * 5.) as i32;
        for (x, y, w, h, u, v, tw, th, label) in [
            (182 - offset, 182, 24, 32, 192, 120, 24, 30, false),
            (300 + offset, 182, 24, 32, 216, 120, 24, 30, false),
            (128, 15, 256, 96, 0, 0, 256, 96, true),
            (128, 205, 256, 24, 0, 96, 256, 24, true),
            (
                208,
                175,
                96,
                62,
                if self.selected == 1 { 0 } else { 96 },
                120,
                96,
                62,
                true,
            ),
        ] {
            let q = Quad::rect(
                art.page(1),
                [x, y, x + w - 1, y + ((h - 1) >> 1)].map(|n| n as f32),
                [u, v, u + tw - 1, v + th - 1].map(|n| n as f32 + 0.5),
                [128; 4],
                Blend::Alpha,
            );
            out.push(if label { q.glyph() } else { q });
        }
    }
}

impl Players {
    pub(super) fn guide(&self) -> Option<super::Guide> {
        (self.step == 101).then(|| super::Guide::hero(self.hero()))
    }
}
