use super::{GameMode, Request, RoundSelector, Save, index, unlocked};
use crate::menu::{Art, Blend, Quad, alpha, fixed, moved, pulse, sprite, tint};

fn part(art: &Art, i: usize) -> Quad {
    let s = art.selector[i];
    sprite(art.page(21), s, s.pos, [128; 4])
}

fn region(mut q: Quad, [l, t, r, b]: [f32; 4]) -> Quad {
    q.uv = [[l, t], [r, t], [l, b], [r, b]];
    q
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
        out.push(Quad::rect(
            page,
            [x, y, x + 8., y + 12.],
            [u, v, u + 7., v + 23.],
            [128; 4],
            Blend::Alpha,
        ));
    }
}

impl RoundSelector {
    fn backdrop(&self, out: &mut Vec<Quad>, art: &Art) {
        out.push(Quad::rect(
            art.page(4),
            [0., 0., 512., 224.],
            [fixed(self.scroll), 0., fixed(511. + self.scroll), 447.],
            [128; 4],
            Blend::Opaque,
        ));
        for offset in self.mist {
            for [x, u, a, b] in [[0., 0., 48., 0.], [368., 128., 0., 48.]] {
                let mut q = Quad::rect(
                    art.page(0),
                    [x, 0., x + 144., 224.],
                    [fixed(u + offset), 0.5, fixed(u + 25. + offset), 303.5],
                    [128; 4],
                    Blend::Alpha,
                );
                q.color = [tint(a), tint(b), tint(a), tint(b)];
                out.push(q);
            }
        }
    }

    fn portraits(&self, out: &mut Vec<Quad>, save: &Save, art: &Art, practice: bool) {
        let y = self.angle.map(|a| 100. + 11.547 * a.cos());
        let rear = usize::from(y[0] > y[1]);
        for i in [rear, 1 - rear] {
            let x = 64. + [-64., 64.][i] * self.angle[i].sin();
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
            out.push(moved(q, fixed(d * self.arrow.sin()), 0.));
        }
    }

    fn stamps(&self, out: &mut Vec<Quad>, art: &Art, id: usize) {
        for (i, stamp) in self.stamps.iter().enumerate() {
            let [x, y] = stamp.map_or([-128.; 2], |[dx, dy]| [[77., 290.][i] + dx, 314. + dy]);
            out.push(moved(part(art, id), fixed(x), fixed(y * 0.5)));
        }
    }

    fn practice(&self, out: &mut Vec<Quad>, r: &Request, save: &Save, art: &Art, index: usize) {
        let level = r.difficulty as usize;
        let hero = r.hero as usize;
        out.extend((0..6).map(|i| part(art, i)));
        self.arrows(out, art, 56, 128);
        self.arrows(out, art, 62, pulse(2. * self.difficulty));
        out.push(part(art, 10));
        let mut glow = alpha(part(art, 55), pulse(self.difficulty));
        glow.blend = Blend::Add;
        out.push(glow);
        out.push(part(art, 7 + level));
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

    fn survival(&self, out: &mut Vec<Quad>, r: &Request, save: &Save, art: &Art, index: usize) {
        out.extend((0..9).map(|i| part(art, i)));
        if self.step < 100 {
            out.push(part(art, 35));
            out.push(part(art, if self.step < 2 { 36 } else { 37 }));
        }
        if self.blink[0] & 3 == 0 {
            out.push(part(art, 10 + r.hero as usize));
        }
        if self.step < 100 {
            self.arrows(out, art, if self.step < 2 { 19 } else { 21 }, 128);
        }
        for i in 0..7 {
            out.push(alpha(part(art, 12 + i), if index == i { 128 } else { 64 }));
        }
        let stage = &save.game.survival[usize::from(r.episode - 33)];
        if self.blink[1] & 3 == 0 {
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

    pub(in crate::menu) fn draw(&self, out: &mut Vec<Quad>, r: &Request, save: &Save, art: &Art) {
        let Some(index) = index(r) else { return };
        let practice = r.mode == GameMode::BossPractice;
        self.backdrop(out, art);
        let (id, base) = if practice { (54, 10) } else { (34, 14) };
        let rgb = if unlocked(r, save) { 128 } else { 0 };
        let color = [rgb, rgb, rgb, if self.step < 2 { 64 } else { 128 }];
        let s = art.selector[id];
        let opponent = sprite(art.page(base + index), s, s.pos, color);
        if practice {
            self.portraits(out, save, art, true);
            out.push(opponent);
            self.practice(out, r, save, art, index);
        } else {
            out.push(opponent);
            self.portraits(out, save, art, false);
            self.survival(out, r, save, art, index);
        }
    }
}
