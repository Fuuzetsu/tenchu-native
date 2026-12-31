use super::{Event, Tick, fixed, sprite, tint};
use crate::{
    game::Fade,
    input::{CIRCLE, DOWN, START, UP},
    player::View,
    projection::Projection,
    save::Save,
};
use glam::Vec3;
use tenchu_assets::kurenai::{
    menu::Art,
    ui::{Blend, Quad, SOLID},
};

mod particles;
use particles::Particle;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Story,
    AllMissions,
    Tutorial,
    Practice,
    Gallery,
    Options,
    Movie,
}

impl Choice {
    fn label(self) -> &'static str {
        match self {
            Self::Story => "Story",
            Self::AllMissions => "All Missions",
            Self::Tutorial => "Training",
            Self::Practice => "Boss Practice",
            Self::Gallery => "Gallery",
            Self::Options => "Options",
            Self::Movie => "Movies",
        }
    }
}

const CHOICES: [Choice; 6] = [
    Choice::Story,
    Choice::AllMissions,
    Choice::Tutorial,
    Choice::Practice,
    Choice::Gallery,
    Choice::Options,
];

#[derive(Default)]
pub struct Title {
    pub fade: Fade,
    cursor: usize,
    resume: bool,
    menu: bool,
    draw_menu: bool,
    choice: Option<Choice>,
    elapsed: u32,
    step: u8,
    delay: i16,
    offset: i16,
    draw_offset: i16,
    curtain: [f32; 2],
    stamp_scale: f32,
    stamp_alpha: f32,
    flash: f32,
    wash: f32,
    splash: f32,
    glyph: [[f32; 4]; 3],
    copyright: f32,
    start_alpha: f32,
    start_pulse: f32,
    scroll: f32,
    mist: f32,
    strips: [f32; 14],
    petals: Vec<Particle>,
    blood: Vec<Particle>,
    load: u8,
}

fn reveal(alpha: &mut [f32; 4], speed: f32, threshold: f32, reversed: bool) -> bool {
    let (first, last) = if reversed { (1, 2) } else { (2, 1) };
    alpha[first] += speed;
    if alpha[first] > threshold {
        alpha[0] += speed;
        alpha[3] += speed;
        if alpha[3] > threshold {
            alpha[last] += speed;
            if alpha[last] > 127. {
                return true;
            }
        }
    }
    false
}

fn row_alpha(y: i16, lower: bool) -> u8 {
    let y = f32::from(y - 330);
    let alpha = if y < 0. {
        128. + (128. / 38.) * y
    } else if y > 38. {
        if lower {
            (128. - (128. / 38.) * f64::from(y - 38.)) as f32
        } else {
            128. - (128. / 38.) * (y - 38.)
        }
    } else {
        128.
    };
    alpha as u8
}

impl Title {
    pub fn new(resume: bool) -> Self {
        Self {
            resume,
            curtain: [128.; 2],
            copyright: -1.,
            delay: 68,
            ..Self::default()
        }
    }

    fn animate(&mut self, tick: &mut Tick) {
        let first = self.step == 0;
        if first {
            self.menu = self.resume;
            self.fade.start(60, 0x20000001, 0);
            self.step = 1;
        }
        match self.step {
            1 => {
                if self.delay > 0 {
                    self.delay -= 1;
                } else if self.curtain[1] > 0. {
                    self.curtain[1] = (self.curtain[1] - 13.).max(0.);
                } else {
                    self.curtain[0] -= 7.2;
                    if self.curtain[0] < 0. {
                        self.curtain[0] = 0.;
                        self.step = 2;
                        self.petals = (0..120).map(|i| Particle::petal(tick, i)).collect();
                        self.delay = 64;
                    }
                }
                if first && self.resume {
                    self.step = 10;
                }
            }
            2 if self.delay > 0 => {
                self.delay -= 1;
                if self.delay == 0 {
                    tick.sound(19);
                }
            }
            2 => {
                if reveal(&mut self.glyph[0], 8., 60., false) {
                    self.step = 3;
                    self.delay = 16;
                }
            }
            3 => {
                if self.delay > 0 {
                    self.delay -= 1;
                } else if self.stamp_scale == 0. {
                    self.stamp_scale = 15.;
                    self.stamp_alpha = 64.;
                } else {
                    self.stamp_scale = (self.stamp_scale * 0.8).max(1.);
                    self.stamp_alpha = (self.stamp_alpha + 6.).min(128.);
                }
                if (1. ..2.).contains(&self.stamp_scale)
                    && reveal(&mut self.glyph[1], 32., 64., false)
                {
                    self.step = 4;
                    tick.sound(20);
                    self.flash = 64.;
                    self.splash = 128.;
                    self.wash = 64.;
                    self.copyright = 0.;
                    self.blood = (0..400).map(|_| Particle::blood(tick)).collect();
                }
            }
            4 | 5 => {
                if self.step == 4 {
                    self.wash += 16.;
                    if self.wash > 128. {
                        self.wash = 128.;
                        self.step = 5;
                    }
                }
                if reveal(&mut self.glyph[2], 8., 64., true) {
                    self.step += 1;
                }
            }
            6 => {
                self.start_alpha += 1.;
                if self.start_alpha > 128. {
                    self.start_alpha = 128.;
                    self.start_pulse = -1.;
                    self.step = 11;
                }
            }
            10 => {
                self.glyph = [[128.; 4]; 3];
                self.splash = 1.;
                self.stamp_scale = 1.;
                self.stamp_alpha = 128.;
                self.wash = 128.;
                self.flash = 0.;
                self.copyright = 128.;
                self.start_alpha = 128.;
                self.step = 11;
            }
            _ => (),
        }
        if self.splash > 1. {
            self.splash = (self.splash - 1.5).max(1.);
        }
        if self.copyright >= 0. {
            self.copyright = (self.copyright + 4.26).min(128.);
        }
        if self.start_pulse != 0. {
            self.start_alpha += self.start_pulse;
            if self.start_alpha > 128. {
                self.start_alpha = 128.;
                self.start_pulse = -1.;
            }
            if self.start_alpha < 64. {
                self.start_alpha = 64.;
                self.start_pulse = 1.;
            }
        }
        self.flash *= 0.98;
        for v in self.glyph.iter_mut().flatten() {
            *v = v.min(128.);
        }
        self.scroll += 0.25;
        if self.scroll > 512. {
            self.scroll -= 512.;
        }
        for (strip, speed) in self.strips.iter_mut().zip(tick.art.scroll) {
            *strip -= speed;
            if *strip < 0. {
                *strip += 512.;
            } else if *strip > 512. {
                *strip -= 512.;
            }
        }
        self.mist -= 0.5;
        if self.mist < 0. {
            self.mist += 512.;
        }
        self.petals.retain_mut(|p| p.tick(true));
        self.blood.retain_mut(|p| p.tick(false));
    }

    pub fn tick(&mut self, tick: &mut Tick) -> Option<Choice> {
        // _sceneTitleRead requests the font before the eight title sheets.
        const READY: u8 = 1 + super::scene_read_fields(8);
        if self.load <= READY {
            if self.load == 0 {
                self.fade.mode = 0x20000000;
                self.fade.remaining = -1;
                self.fade.alpha = 128.;
            } else if self.load == READY {
                tick.events.push(Event::Music {
                    id: 0,
                    repeat: false,
                });
            }
            self.load += 1;
            return None;
        }
        // titleMain load step 99 gates the background and input together.
        if self.step == 0 && tick.music != crate::audio::Status::Playing {
            return None;
        }
        // titleMain records the timer at the first playing poll, then
        // titleBG submits the prompt before handling this field's Start.
        if self.step != 0 {
            self.elapsed = self.elapsed.wrapping_add(1);
        }
        self.animate(tick);
        self.draw_menu = self.menu;
        let input = tick.port.menu_repeat;
        if let Some(choice) = self.choice {
            if self.fade.finished() {
                tick.events.push(Event::StopMusic);
                return Some(choice);
            }
        } else if self.menu {
            let direction = if input & DOWN != 0 {
                1
            } else if input & UP != 0 {
                -1
            } else {
                0
            };
            if direction != 0 {
                self.offset = direction * 38;
                self.elapsed = 0;
                self.cursor =
                    (self.cursor as i16 + direction).rem_euclid(CHOICES.len() as i16) as usize;
            }
            if tick.port.digital.pressed & CIRCLE != 0 {
                self.elapsed = 0;
                if tick.save.game.title_enabled(self.cursor) {
                    self.choice = Some(CHOICES[self.cursor]);
                    tick.sound(22);
                    self.fade.start(30, 0x40000000, 0);
                } else {
                    tick.sound(24);
                }
            }
            if direction != 0 {
                tick.sound(21);
            }
            if self.elapsed > 10800 {
                self.fade.start(60, 0x40000000, 0);
                self.choice = Some(Choice::Movie);
            }
        } else if input & START != 0 {
            tick.sound(19);
            if !matches!(self.step, 11 | 6) {
                self.fade.start(10, 0x20000001, 0);
                self.step = 10;
            } else {
                self.menu = true;
            }
        } else if self.elapsed > 5040 {
            self.fade.start(60, 0x40000000, 0);
            self.choice = Some(Choice::Movie);
        }
        self.draw_offset = self.offset;
        self.offset -= self.offset.clamp(-8, 8);
        self.fade.tick(false);
        None
    }

    fn backdrop(&self, out: &mut Vec<Quad>, art: &Art) {
        let alpha = Blend::Alpha;
        out.push(Quad::rect(
            art.page(4),
            [0., 0., 512., 256.],
            [0., self.scroll, 511., self.scroll + 511.],
            [128; 4],
            Blend::Opaque,
        ));
        out.push(Quad::rect(
            art.page(28),
            [0., 0., 512., 83.],
            [496.5, 0.5, 511., 165.],
            [128; 4],
            alpha,
        ));
        out.push(Quad::rect(
            art.page(28),
            [0., 141., 512., 224.],
            [496.5, 165., 511., 0.5],
            [128; 4],
            alpha,
        ));
        let projection = Projection::player(
            View {
                eye: Vec3::new(0., -80., -190.),
                target: Vec3::new(0., -150., -40.),
                ..View::default()
            },
            290.,
        );
        let project = |x, y| projection.project(Vec3::new(x, y, 0.)).unwrap();
        for (i, &v) in self.strips.iter().enumerate() {
            let x = -252. + 36. * i as f32;
            let mut strip = Quad::rect(
                art.page(8),
                [0.; 4],
                [x, v, x + 36., v + 512.],
                [128; 4],
                alpha,
            );
            let points = [
                project(x, -512.),
                project(x + 36., -512.),
                project(x, 0.),
                project(x + 36., 0.),
            ];
            strip.xy = points.map(|p| [fixed(p.x) - 1792., fixed(p.y) - 1936.]);
            // RotTransPersNfq1 supplies Q for the STQ packet. Keep the
            // original truncated screen positions and perspective UVs.
            strip.reciprocal_w = Some(points.map(|p| p.w));
            out.push(strip);
        }
    }

    pub fn draw(&self, out: &mut Vec<Quad>, save: &Save, art: &Art) {
        if self.step == 0 {
            return;
        }
        self.backdrop(out, art);
        let alpha = Blend::Alpha;
        let logo = out.len();
        let glyphs = art.extra(2);
        let words = art.page(28);
        for (g, opacity) in art.glyphs.into_iter().zip(self.glyph) {
            let mut quad = sprite(glyphs, g, g.pos, [128; 4]);
            quad.uv[0][0] -= 0.5;
            quad.uv[2][0] -= 0.5;
            quad.uv[0][1] -= 0.5;
            quad.uv[1][1] -= 0.5;
            quad.color = [2, 3, 0, 1].map(|i| tint(opacity[i]));
            out.push(quad);
        }
        if self.stamp_scale > 0. {
            let (dx, dy) = (46. * self.stamp_scale, 50. * self.stamp_scale);
            let x = |d| fixed(1792. + (334. + d)) - 1792.;
            let y = |d| fixed(1936. + 0.5 * (187. + d)) - 1936.;
            out.push(Quad::rect(
                words,
                [x(-dx), y(-dy), x(dx), y(dy)],
                [272., 0., 363., 99.],
                tint(self.stamp_alpha),
                alpha,
            ));
        }
        if self.splash > 0. {
            for (g, opacity) in art.glyphs[3..]
                .iter()
                .zip([128. - self.splash, self.splash])
            {
                let mut q = sprite(glyphs, *g, g.pos, tint(opacity));
                q.uv[0][0] -= 0.5;
                q.uv[2][0] -= 0.5;
                q.uv[0][1] -= 0.5;
                q.uv[1][1] -= 0.5;
                out.push(q);
            }
            out.push(Quad::rect(
                words,
                [69., 29., 341., 119.],
                [0., 0., 271., 179.],
                tint(128. - self.splash),
                alpha,
            ));
        }
        if self.flash > 0. {
            for (page, blend) in [(art.extra(1), alpha), (art.page(16), Blend::Add)] {
                out.push(Quad::rect(
                    page,
                    [0., 0., 511., 224.],
                    [0., 0., 511., 447.],
                    tint(self.flash),
                    blend,
                ));
            }
        }
        for q in &mut out[logo..] {
            q.clamp = true;
        }
        if self.step < 2 {
            for (y, b, values) in [
                (0., 112., self.curtain),
                (112., 224., [self.curtain[1], self.curtain[0]]),
            ] {
                let mut q = Quad::rect(
                    SOLID,
                    [0., y, 512., b],
                    [0.; 4],
                    [0; 4],
                    Blend::Custom(0x4a),
                );
                for (i, c) in q.color.iter_mut().enumerate() {
                    c[3] = values[i / 2] as u8;
                }
                out.push(q);
            }
            let v = self.mist;
            out.push(Quad::rect(
                art.extra(0),
                [0., 0., 512., 256.],
                [v, v, v + 511., v + 511.],
                [128; 4],
                Blend::Custom(0x54),
            ));
        }
        // DMA list zero ends with the particles. The title labels and
        // start prompt are on list one and draw on top of them.
        for p in &self.blood {
            p.draw(out, art.page(32), false);
        }
        for p in &self.petals {
            p.draw(out, art.page(32), true);
        }
        let labels = out.len();
        if self.draw_menu {
            for row in 0..5 {
                let id = (self.cursor + row + 4) % 6;
                let tex = id * 2 + usize::from(row != 2);
                let y = (row * 38 + 254) as i16 + self.draw_offset;
                let mut draw = |i: usize| {
                    let mut q = sprite(words, art.title[i], [128, y], [128; 4]).glyph();
                    for (j, c) in q.color.iter_mut().enumerate() {
                        c[3] = row_alpha(if j < 2 { y } else { y + art.title[i].size[1] }, j >= 2);
                    }
                    out.push(q);
                };
                draw(tex);
                if row == 2 && !save.game.title_enabled(id) {
                    draw(12);
                }
            }
        } else {
            if self.copyright > 0. {
                out.push(
                    Quad::rect(
                        words,
                        [68., 157.5, 444., 209.5],
                        [0., 180., 375., 283.],
                        tint(self.copyright),
                        alpha,
                    )
                    .glyph(),
                );
            }
            if self.start_alpha > 0. {
                out.push(
                    Quad::rect(
                        glyphs,
                        [132., 131., 380., 155.],
                        [0., 448., 247., 495.],
                        tint(self.start_alpha),
                        alpha,
                    )
                    .glyph(),
                );
            }
        }
        for q in &mut out[labels..] {
            q.clamp = true;
        }
    }
}

impl Title {
    pub(super) fn english(
        &self,
        save: &Save,
        quads: &mut Vec<Quad>,
        labels: &mut Vec<super::Label>,
    ) {
        use super::Label;
        if self.draw_menu {
            quads.retain(|q| !q.glyph);
            for row in 0..5 {
                let id = (self.cursor + row + 4) % 6;
                let y = (row * 38 + 254) as i16 + self.draw_offset;
                let mut label = Label::row(CHOICES[id].label(), f32::from(y) / 2. + 9., row == 2);
                label.color[3] = row_alpha(y + 18, false);
                if !save.game.title_enabled(id) {
                    label.text.push_str("  (Locked)");
                    label.color[..3].fill(80);
                }
                labels.push(label);
            }
        } else if self.start_alpha > 0. && self.step != 0 {
            quads.pop();
            let mut label = Label::new("Press Start", 256., 143., 242., 11.);
            label.color[3] = tint(self.start_alpha)[3];
            labels.push(label);
        }
    }

    pub(super) fn guide(&self, save: &Save) -> Option<super::Guide> {
        use super::Guide;
        if self.choice.is_some() || self.step == 0 {
            return None;
        }
        if !self.menu {
            return matches!(self.step, 6 | 11)
                .then(|| Guide::new("Tenchu Kurenai", &["Press Start"]));
        }
        let label = CHOICES[self.cursor].label();
        let locked = !save.game.title_enabled(self.cursor);
        let controls: &[&str] = if locked {
            &["Up / Down  Choose"]
        } else {
            &["Up / Down  Choose", "Circle  Open"]
        };
        Some(Guide::new(label, controls).locked(locked))
    }
}
