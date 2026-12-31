use super::{GameMode, Request, RoundSelector, Save, index, unlocked};
use crate::menu::{Art, Blend, Quad, alpha, fixed, moved, pulse, region, sprite, tint};

fn part(art: &Art, i: usize) -> Quad {
    let s = art.selector[i];
    sprite(art.page(21), s, s.pos, [128; 4])
}

fn numbers(out: &mut Vec<Quad>, page: usize, x: f32, y: f32, text: &str, practice: bool) {
    for (i, ch) in text.bytes().enumerate() {
        let n = match (ch, practice) {
            (b'0'..=b'9', _) => ch - b'0' + u8::from(!practice),
            (b':', true) => 10,
            (b'.', true) => 11,
            (b'-', false) => 0,
            _ => continue,
        };
        let u = f32::from(n) * 8. + 128.5;
        let v = if practice { 276.5 } else { 204.5 };
        let x = x + 8. * i as f32;
        out.push(
            Quad::rect(
                page,
                [x, y, x + 8., y + 12.],
                [u, v, u + 7., v + 23.],
                [128; 4],
                Blend::Alpha,
            )
            .glyph(),
        );
    }
}

impl RoundSelector {
    fn portraits(&self, out: &mut Vec<Quad>, save: &Save, art: &Art, practice: bool) {
        let y = self
            .angle
            .map(|a| 100. + 11.547 * crate::math::trig::cos(a));
        let rear = usize::from(y[0] > y[1]);
        for i in [rear, 1 - rear] {
            let x = 64. + [-64., 64.][i] * crate::math::trig::sin(self.angle[i]);
            let a = (6.4 * (y[i] - 90.)).min(128.);
            let base = if practice { 1 } else { 2 };
            let costume = save.game.characters[i].selected_costume.clamp(0, [1, 3][i]) as usize;
            let page = art.extra(base + i * 2 + costume);
            for (j, opacity) in [(1, 128. - a), (0, a)] {
                let id = if practice { 50 } else { 30 };
                let s = art.selector[id + i * 2 + j];
                let q = sprite(page, s, s.pos, tint(opacity));
                out.push(moved(q, fixed(x), fixed(y[i] * 0.5)));
            }
        }
    }

    fn arrows(&self, out: &mut Vec<Quad>, art: &Art, base: usize, a: u8) {
        for (i, d) in [-5., 5.].into_iter().enumerate() {
            let q = alpha(part(art, base + i), a);
            out.push(moved(q, fixed(d * crate::math::trig::sin(self.arrow)), 0.));
        }
    }

    fn stamps(&self, out: &mut Vec<Quad>, art: &Art, id: usize) {
        for (i, stamp) in self.stamps.iter().enumerate() {
            let [x, y] = stamp.map_or([-128.; 2], |[dx, dy]| [[77., 290.][i] + dx, 314. + dy]);
            out.push(moved(part(art, id), fixed(x), fixed(y * 0.5)));
        }
    }

    fn practice(
        &self,
        out: &mut Vec<Quad>,
        r: &Request,
        save: &Save,
        art: &Art,
        index: usize,
        english: bool,
    ) {
        let level = r.difficulty as usize;
        let hero = r.hero as usize;
        out.extend(((if english { 5 } else { 0 })..6).map(|i| part(art, i)));
        self.arrows(out, art, 56, 128);
        self.arrows(out, art, 62, pulse(2. * self.difficulty));
        out.push(part(art, 10));
        let mut glow = alpha(part(art, 55), pulse(self.difficulty));
        glow.blend = Blend::Add;
        out.push(glow);
        if !english {
            out.push(part(art, 7 + level));
        }
        for (i, boss) in save.game.bosses.iter().enumerate() {
            let q = part(art, 15 + i);
            out.push(if boss.status == -1 {
                region(q, [308., 244., 335., 275.])
            } else {
                q
            });
        }
        out.push(part(art, 26 + index));
        if self.step < 100 {
            self.arrows(out, art, if self.step < 2 { 11 } else { 13 }, 128);
        }
        self.stamps(out, art, 65);
        let boss = &save.game.bosses[index];
        if boss.status != -1 {
            for (i, time) in boss.times[hero][level].into_iter().enumerate() {
                let formatted =
                    format!("{:02}:{:02}.{}", time / 3600, time / 60 % 60, time % 60 / 6);
                numbers(
                    out,
                    art.page(21),
                    245.,
                    96. + 16. * i as f32,
                    &formatted,
                    true,
                );
            }
        }
        if english {
            return;
        }
        for id in [58, 59, if self.step == 2 { 61 } else { 60 }] {
            out.push(part(art, id));
        }
        if self.blink[0] & 3 == 0 {
            out.push(part(art, 37 + hero));
        }
        if self.blink[1] & 3 == 0 {
            let q = part(art, 39 + index);
            out.push(if boss.status == -1 {
                region(q, [320., 204., 479., 243.])
            } else {
                q
            });
        }
    }

    fn survival(
        &self,
        out: &mut Vec<Quad>,
        r: &Request,
        save: &Save,
        art: &Art,
        index: usize,
        english: bool,
    ) {
        out.extend(((if english { 8 } else { 0 })..9).map(|i| part(art, i)));
        if self.step < 100 && !english {
            out.push(part(art, 35));
            out.push(part(art, if self.step < 2 { 36 } else { 37 }));
        }
        if !english && self.blink[0] & 3 == 0 {
            out.push(part(art, 10 + r.hero as usize));
        }
        if self.step < 100 {
            self.arrows(out, art, if self.step < 2 { 19 } else { 21 }, 128);
        }
        for i in 0..7 {
            out.push(alpha(part(art, 12 + i), if index == i { 128 } else { 64 }));
        }
        let stage = &save.game.survival[usize::from(r.episode - 33)];
        if !english && self.blink[1] & 3 == 0 {
            let q = part(art, 23 + index);
            out.push(if stage.status == -1 {
                region(q, [256., 384., 415., 423.])
            } else {
                q
            });
        }
        self.stamps(out, art, 39);
        for (i, score) in stage.scores[r.hero as usize].into_iter().enumerate() {
            let y = 78. + 16. * i as f32;
            if stage.status != -1 {
                numbers(out, art.page(21), 235., y, &format!("{score:6}"), false);
            } else {
                numbers(out, art.page(21), 243., y, "----", false);
            }
        }
    }

    pub(in crate::menu) fn draw(
        &self,
        out: &mut Vec<Quad>,
        r: &Request,
        save: &Save,
        art: &Art,
        english: Option<&mut Vec<crate::menu::Label>>,
    ) {
        if self.step == 0 {
            return;
        }
        let Some(index) = index(r) else { return };
        let practice = r.mode == GameMode::BossPractice;
        self.backdrop.draw(out, art.page(4), 0.);
        self.backdrop.mist(out, art.page(0));
        let (id, base) = if practice { (54, 10) } else { (34, 14) };
        let rgb = if unlocked(r, save) { 128 } else { 0 };
        let color = [rgb, rgb, rgb, if self.step < 2 { 64 } else { 128 }];
        let s = art.selector[id];
        let opponent = sprite(art.page(base + index), s, s.pos, color);
        if practice {
            self.portraits(out, save, art, true);
            out.push(opponent);
            self.practice(out, r, save, art, index, english.is_some());
        } else {
            out.push(opponent);
            self.portraits(out, save, art, false);
            self.survival(out, r, save, art, index, english.is_some());
        }
        if let Some(labels) = english {
            use crate::menu::{Label, guide::difficulty};
            let mode = if practice {
                "Boss Practice"
            } else {
                "Survival"
            };
            labels.push(Label::new(mode, 256., 14., 280., 11.));
            if practice {
                labels.push(Label::new(difficulty(r.difficulty), 256., 47., 68., 7.));
            }
            labels.push(Label::new(
                if practice {
                    "Best times"
                } else {
                    "High scores"
                },
                256.,
                if practice { 81. } else { 65. },
                108.,
                7.,
            ));
            for i in 0..3 {
                labels.push(Label::new(
                    format!("{}.", i + 1),
                    222.,
                    (if practice { 102. } else { 84. }) + 16. * i as f32,
                    19.,
                    6.,
                ));
            }
            let opponent = if !unlocked(r, save) {
                "Locked".to_owned()
            } else if practice {
                format!("Boss {}", index + 1)
            } else if r.episode == 33 {
                "Boss Survival".to_owned()
            } else {
                format!("Stage {}", index + 1)
            };
            for (i, name) in [format!("{:?}", r.hero), opponent].into_iter().enumerate() {
                let mut row = Label::row(name, 180., self.step == 1 + i as u8);
                row.center[0] = 128. + 256. * i as f32;
                row.width = 152.;
                labels.push(row);
            }
            if let Some(guide) = self.guide(r, save) {
                labels.push(Label::controls(guide.controls));
            }
        }
    }
}
