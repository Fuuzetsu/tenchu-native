use super::{GameMode, Missions, PI, Request, stage};
use crate::menu::{alpha, fixed, moved, pulse};
use crate::{
    math::sin_cos,
    save::{Save, first_episode},
};
use tenchu_assets::kurenai::{
    menu::{Art, Definition},
    ui::{Blend, Quad},
};

fn extra(s: Definition, art: &Art, index: usize) -> Quad {
    s.uploaded(art.extra(index), s.x, s.y)
}

impl Missions {
    fn difficulty_quads(&self, out: &mut Vec<Quad>, r: &Request, art: &Art) {
        let g = &art.missions;
        for (i, s) in g.difficulty.iter().enumerate() {
            let mut q = s.quad(art);
            if i < 4 {
                let dx = if i < 2 { -5. } else { 5. } * crate::math::trig::sin(self.wave);
                q = moved(q, fixed(dx), 0.);
                if i & 1 != 0 {
                    q = alpha(q, pulse(2. * self.glow));
                }
            }
            if i == 5 {
                q.blend = Blend::Add;
                q = alpha(q, pulse(self.glow));
            }
            out.push(q);
        }
        out.push(g.level[r.difficulty as usize].quad(art));
    }

    fn wheel_quad(&self, art: &Art, r: &Request, index: usize) -> Quad {
        let g = &art.missions;
        let hero = r.hero as usize;
        let [x, y] = g.point[r.episode as usize].quad(art).xy[0];
        let [x0, y0, x1, y1] = g.wheel_offset[hero].map(|n| n as f32 / 16.);
        let (ox, oy, angle) = match index {
            0 => (x1, y1, -PI / 12.),
            1 => (x0, y0, 0.),
            _ => (x0, y0, -PI / 3.),
        };
        let (s, c) = sin_cos(angle);
        let n = if index == 1 {
            0.
        } else {
            f32::from(self.drawn.wheel)
        };
        let dx = x + fixed(self.map) + ox + fixed(n * (40. * c));
        let dy = y + oy + (((n * (40. * s) * 16.) as i32) >> 1) as f32 / 16.;
        let def = g.wheel[hero * 3 + [0, 2, 1][index]];
        let mut q = moved(def.at(art, 0, 0), dx, dy);
        if index != 0 && hero == 0 {
            let u = ((self.drawn.spin >> 1) % 6) as f32 * 68.;
            let width = q.xy[1][0] - q.xy[0][0];
            for (i, p) in q.uv.iter_mut().enumerate() {
                p[0] = if i & 1 == 0 { u } else { u + width };
            }
        }
        match index {
            0 => alpha(q, (96 - self.drawn.wheel * 96 / 6) as u8),
            1 => alpha(q, ((16 - ((self.total >> 1) & 15)) * 8) as u8),
            _ => q,
        }
    }

    fn map_quads(&self, out: &mut Vec<Quad>, r: &Request, art: &Art) {
        let g = &art.missions;
        let x = fixed(self.map);
        out.push(extra(g.backdrop[0], art, 8));
        for (i, v) in [self.scroll, 512. - self.scroll].into_iter().enumerate() {
            let mut q = g.backdrop[i + 1].quad(art);
            for (j, uv) in q.uv.iter_mut().enumerate() {
                uv[0] = if j & 1 == 0 { v } else { v + 511. };
            }
            out.push(q);
        }
        out.push(moved(
            g.backdrop[3].quad(art),
            fixed(self.map + 1792.) - 1792.,
            0.,
        ));
        let last = self.last as usize;
        let stages = [0, 1, 1, 2, 3, 3, 4, 5, 6, 6, 7, 8, 9][last];
        let arrows = [0, 0, 0, 1, 2, 2, 3, 3, 4, 4, 5, 6, 6][last];
        let points = first_episode(self.last + 1).unwrap_or(18) as usize;
        for s in g.stage[..stages].iter().chain(&g.point[..points]) {
            out.push(moved(s.quad(art), x, 0.));
        }
        let mut q = moved(g.point[r.episode as usize].quad(art), x, 0.);
        for v in &mut q.uv {
            v[0] -= 32.;
        }
        out.push(alpha(
            q,
            if self.layout {
                128
            } else {
                ((16 - (self.total & 15)) * 8) as u8
            },
        ));
        for s in &g.arrow[..arrows] {
            out.push(moved(s.quad(art), x, 0.));
        }
        if self.drawn.wheel >= 0 {
            out.push(self.wheel_quad(art, r, 0));
        }
        for (i, &q) in g.mist.iter().enumerate() {
            let mut q = moved(q, self.map.trunc(), 0.);
            q.page = art.page(30);
            for v in &mut q.uv {
                v[0] += self.mist[i / 6].trunc();
            }
            out.push(q);
        }
        if self.drawn.wheel == 0 {
            out.push(self.wheel_quad(art, r, 1));
        }
        if self.drawn.wheel >= 0 {
            out.push(self.wheel_quad(art, r, 2));
        }
    }

    fn face_quads(&self, out: &mut Vec<Quad>, r: &Request, art: &Art) {
        if self.drawn.wheel < 0 {
            return;
        }
        let hero = r.hero as usize;
        let [mut a, mut b, mut c] = [0, 1, 2].map(|i| art.missions.face[hero * 3 + i].quad(art));
        let frame = self.drawn.face;
        if frame > 12 {
            let n = f32::from(frame - 13);
            a = alpha(moved(a, -10. * n, 0.), (128. - 128. * n / 6.) as u8);
            let scale = 1. + 1.5 * n / 14.;
            let (y, w, h) = if hero == 0 {
                (131, 30., 44.)
            } else {
                (122, 22., 55.)
            };
            let hw = (w * scale).trunc();
            let hh = (h * scale) as i32;
            for (i, xy) in c.xy.iter_mut().enumerate() {
                xy[0] = if i & 1 == 0 { 50. - hw } else { 50. + hw };
                xy[1] = ((if i < 2 { y - hh } else { y + hh }) >> 1) as f32;
            }
            c = alpha(c, (128. - 128. * n / 14.) as u8);
        } else if frame > 0 {
            c = moved(c, self.jitter[0] as f32, self.jitter[1] as f32);
        }
        if frame > 7 {
            b = alpha(b, (128. - 128. * f32::from(frame - 8) / 4.) as u8);
        }
        out.extend([a, b, c]);
    }

    fn labels(&self, out: &mut Vec<Quad>, r: &Request, save: &Save, art: &Art) {
        let g = &art.missions;
        let hero = r.hero as usize;
        if r.mode == GameMode::Story && !self.alternate {
            out.push(alpha(
                g.player[hero].quad(art).glyph(),
                (128 - self.drawn.hero * 8) as u8,
            ));
        }
        self.face_quads(out, r, art);
        if self.warning > 0 {
            let mut q = g.warning.quad(art).glyph();
            let center = (q.xy[0][1] + q.xy[2][1]) * 0.5;
            let h = fixed((q.xy[2][1] - center) * f32::from(self.warning) / 8.);
            for (i, v) in q.xy.iter_mut().enumerate() {
                v[1] = if i < 2 { center - h } else { center + h };
            }
            out.push(q);
        }
        let a = (self.drawn.mission * 8) as u8;
        let ep = r.episode as usize;
        for (id, opacity) in [(ep, 128 - a), (self.previous, a)] {
            out.push(alpha(g.mission[id].quad(art).glyph(), opacity));
            if self.alternate {
                out.push(alpha(g.mission[id + 18].quad(art).glyph(), opacity));
            }
        }
        if self.alternate {
            return;
        }
        if self.layout {
            let mut q = g.layout[0].at(art, g.layout[1 + r.layout as usize].x + 32, g.layout[0].y);
            let w = q.xy[1][0] - q.xy[0][0];
            let weight = f32::from(8 - self.drawn.opening) / 8.;
            for i in [1, 3] {
                q.xy[i][0] = q.xy[0][0] + w * weight;
                q.uv[i][0] = q.uv[0][0] + (w - 1.) * weight;
            }
            out.push(q);
        }
        let count = if r.mode == GameMode::Story { 1 } else { 3 };
        for layout in &g.layout[1..=count] {
            out.push(layout.quad(art).glyph());
        }
        for i in 0..count {
            if i as i16 > self.max_layout {
                break;
            }
            // Keep invalid ranks on imported cards within this hero's sprite row.
            let medal = match save.game.missions[ep].rank[hero][i][r.difficulty as usize] {
                rank @ 0..=4 => rank as usize + 1,
                _ => 0,
            };
            let s = g.rank[hero * 6 + medal];
            out.push(alpha(s.at(art, g.layout[i + 1].x - 8, s.y), 128 - a));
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
        // MissionSelectInit and the First → Main handoff submit no sprites.
        if self.step == 0 {
            return;
        }
        let g = &art.missions;
        if let Some(labels) = english {
            use crate::menu::{
                Label,
                guide::{difficulty, mission_label},
            };
            if self.first {
                labels.push(Label::new("Choose difficulty", 256., 37., 408., 13.));
                let help = match r.difficulty {
                    0 => "Weaker enemies. Retry immediately if you fail a mission.",
                    2 => "A tougher challenge for experienced players.",
                    _ => "Standard enemies and missions. Recommended for a first run.",
                };
                labels.push(Label::new(help, 256., 141., 439., 8.5));
                labels.push(Label::row(
                    format!("L1    <    {}    >    R1", difficulty(r.difficulty)),
                    96.,
                    true,
                ));
                labels.push(Label::controls(&["Circle  Continue"]));
                return;
            }
            self.map_quads(out, r, art);
            out.push(g.panels[0].quad(art));
            self.face_quads(out, r, art);
            labels.push(Label::new("Mission Select", 256., 23., 245., 12.));
            labels.push(Label::new(
                format!("L1   {}   R1", difficulty(r.difficulty)),
                431.,
                22.,
                124.,
                7.,
            ));
            let name = mission_label(r.episode).unwrap_or_default();
            let mut title = Label::row(format!("{name}   /   {:?}", r.hero), 153., true);
            title.center[0] = 330.;
            title.width = 292.;
            labels.push(title);
            let locked = self.max_layout < i16::from(r.layout);
            if !self.alternate {
                let progress = &save.game.missions[usize::from(r.episode)];
                let count = if r.mode == GameMode::Story { 1 } else { 3 };
                for i in 0..count {
                    let rank = progress.rank[r.hero as usize][i][r.difficulty as usize];
                    let text = if i as i16 > self.max_layout {
                        "Locked".into()
                    } else if (0..=4).contains(&rank) {
                        format!("Layout {}   {}/5", i + 1, rank + 1)
                    } else {
                        format!("Layout {}", i + 1)
                    };
                    let mut row = Label::row(text, 170., i == usize::from(r.layout));
                    row.center[0] = if count == 1 {
                        331.
                    } else {
                        236. + i as f32 * 96.
                    };
                    row.width = 88.;
                    row.height = 7.;
                    labels.push(row);
                }
            }
            if let Some(guide) = self.guide(r) {
                if let Some(goal) = guide
                    .objective
                    .or_else(|| locked.then(|| "Locked".to_string()))
                {
                    labels.push(Label::new(goal, 331., 186., 298., 7.5));
                }
                labels.push(Label::controls(guide.controls));
            }
        } else {
            if self.first {
                out.push(extra(g.first, art, 9));
                self.difficulty_quads(out, r, art);
                return;
            }
            self.map_quads(out, r, art);
            for s in g.panels {
                out.push(s.quad(art));
            }
            self.labels(out, r, save, art);
            self.difficulty_quads(out, r, art);
        }
        let index = self.preview as usize;
        let stage = stage(r.episode);
        out.push(extra(g.preview[index], art, stage));
        out.push(alpha(
            extra(g.preview[(index + 7) & 7], art, stage),
            self.preview_alpha,
        ));
    }
}
