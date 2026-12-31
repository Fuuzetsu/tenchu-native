use super::{Art, Gallery, Quad, Save, Section};
use crate::{
    menu::{Blend, Sprite, alpha, fixed, moved, pulse, region, sprite, tint},
    results::{ability_background, explanation},
    save::MissionProgress,
};
use tenchu_assets::kurenai::menu::GalleryGraphics;

fn part(page: usize, s: Sprite) -> Quad {
    sprite(page, s, s.pos, [128; 4])
}

fn arrows(out: &mut Vec<Quad>, page: usize, s: &[Sprite], wave: f32, a: u8) {
    for (i, d) in [-5., 5.].into_iter().enumerate() {
        out.push(moved(alpha(part(page, s[i]), a), fixed(d * wave), 0.));
    }
}

impl Gallery {
    fn menu(&self, out: &mut Vec<Quad>, art: &Art, g: &GalleryGraphics) {
        let page = art.extra(2);
        for i in [0, 15, 16, 17] {
            out.push(part(page, g.menu[i]));
        }
        for i in 0..7 {
            let selected = self.selected == i;
            let q = part(page, g.menu[2 * i + 1 + usize::from(!selected)]).glyph();
            out.push(if self.locked(i) {
                region(
                    q,
                    if selected {
                        [0.5, 380., 169., 411.]
                    } else {
                        [170.5, 380., 339.5, 411.]
                    },
                )
            } else {
                q
            });
        }
        let comment = if self.locked(self.selected) {
            7
        } else {
            self.selected
        };
        out.push(part(art.extra(3), g.comments[comment]).glyph());
    }

    fn draw_ability(&self, out: &mut Vec<Quad>, art: &Art, save: &Save, g: &GalleryGraphics) {
        let page = art.extra(5);
        let parts = &g.ability;
        if self.explaining() {
            out.push(part(page, parts[31]));
            return;
        }
        for (i, &s) in parts[..5].iter().enumerate() {
            let a = if i <= 2 || i == self.hero + 3 {
                128
            } else if self.ability.list {
                32
            } else {
                64
            };
            out.push(alpha(part(page, s), a));
        }
        let base = 5 + 13 * self.hero;
        for i in 0..13 {
            let q = part(page, parts[base + i]).glyph();
            let q = if self.unlocked(save, i) {
                q
            } else {
                region(q, [240., 372., 495., 396.])
            };
            out.push(alpha(
                q,
                if self.ability.list && self.row == i {
                    128
                } else {
                    64
                },
            ));
        }
    }

    fn draw_costumes(&self, out: &mut Vec<Quad>, art: &Art, save: &Save, g: &GalleryGraphics) {
        let parts = &g.costume;
        let page = art.extra(6);
        let selection = self.costumes.selected;
        let locked = |i: usize| save.game.characters[i].costumes[selection[i]] == -1;
        let opacity = |i: usize| if i == self.hero { 128 } else { 64 };
        let rin = if locked(0) { 9 } else { 7 + selection[0] };
        let ayame = [10, 13, 11, 15][selection[1]] + usize::from(locked(1));
        for (i, texture) in [rin, ayame].into_iter().enumerate() {
            out.push(alpha(part(art.extra(texture), parts[17 + i]), opacity(i)));
        }
        out.extend(parts[..3].iter().map(|&s| part(page, s)));
        let wave = crate::math::trig::sin(self.arrow);
        let (dx, a) = if self.step == 102 {
            (wave, 128)
        } else {
            (0., 64)
        };
        arrows(out, page, &parts[5..], dx, a);
        if self.step == 103 {
            let first = 7 + 2 * self.hero;
            for (i, d) in [-2.5, 2.5].into_iter().enumerate() {
                out.push(moved(part(page, parts[first + i]), 0., fixed(d * wave)));
            }
        }
        for (i, &costume) in selection.iter().enumerate() {
            if self.hero != i || self.costumes.blink & 3 == 0 {
                let q = part(page, parts[11 + i * 2 + costume]);
                out.push(if locked(i) {
                    alpha(region(q, [144., 164., 287., 195.]), 64)
                } else {
                    alpha(q, opacity(i))
                });
            }
        }
        out.push(part(page, parts[3 + self.hero]));
        let [x, y] = self
            .costumes
            .stamp
            .map_or([-128.; 2], |[x, y]| [[70., 326.][self.hero] + x, 314. + y]);
        out.push(moved(part(page, parts[20]), fixed(x), fixed(y * 0.5)));
    }

    fn draw_media(
        &self,
        out: &mut Vec<Quad>,
        art: &Art,
        save: &Save,
        g: &GalleryGraphics,
        english: Option<&mut Vec<crate::menu::Label>>,
    ) {
        let page = art.extra(17);
        let s = &g.gallery;
        let kind = match self.section {
            Section::Pictures => 0,
            Section::Cutscenes => 1,
            Section::Movies => 2,
            _ => unreachable!(),
        };
        let localized = english.is_some();
        if !localized {
            out.push(part(page, s[kind]));
        }
        out.push(part(page, s[4]));
        arrows(out, page, &s[5..], crate::math::trig::sin(self.arrow), 128);
        let (index, status) = self.thumbnail(save);
        if self.step != 151 {
            let thumb = if status == -1 {
                art.extra(18)
            } else {
                g.thumbnails[index]
            };
            let q = moved(part(thumb, s[8]), self.media.offset, 0.);
            if let Some(q) = clip_thumbnail(q) {
                out.push(q);
            }
            out.push(part(thumb, s[9]));
        }
        if status == 0 {
            out.push(part(page, s[7]));
        }
        let text = format!("{:2}/{:2}", self.media.index + 1, self.media.count);
        for (i, c) in text.bytes().enumerate() {
            let digit = match c {
                b'0'..=b'9' => c - b'0',
                b'/' => 10,
                _ => continue,
            };
            let x = 372. + 8. * i as f32;
            let u = 304.5 + 8. * f32::from(digit);
            out.push(
                Quad::rect(
                    page,
                    [x, 77., x + 8., 86.],
                    [u, 204.5, u + 7., 221.5],
                    [128; 4],
                    Blend::Alpha,
                )
                .glyph(),
            );
        }
        if let Some(labels) = english {
            use crate::menu::Label;
            if self.step < 302 {
                labels.push(Label::new(
                    ["Pictures", "Cutscenes", "Movies"][kind],
                    256.,
                    28.,
                    396.,
                    12.,
                ));
                if let Some(guide) = self.guide(save) {
                    labels.push(Label::new(guide.selection, 256., 177., 440., 8.));
                    labels.push(Label::controls(guide.controls));
                }
            }
        } else {
            out.push(part(page, s[3]));
        }
        if self.section == Section::Pictures && self.step >= 302 {
            out.push(Quad::rect(
                g.pictures[self.media.index],
                [0., 0., 512., 224.],
                [0., 0.5, 511., 447.],
                tint(self.media.picture),
                Blend::Alpha,
            ));
        }
    }

    fn draw_ranking(&self, out: &mut Vec<Quad>, page: usize, save: &Save, g: &GalleryGraphics) {
        let s = &g.ranking;
        let wave = crate::math::trig::sin(self.arrow);
        out.extend(s[..8].iter().map(|&s| part(page, s)));
        arrows(out, page, &s[8..], wave, 128);
        if self.row != 0 {
            out.push(moved(part(page, s[10]), 0., fixed(-2.5 * wave)));
        }
        if self.row != 9 && save.game.missions[self.row + 9].available == 1 {
            out.push(moved(part(page, s[11]), 0., fixed(2.5 * wave)));
        }
        out.push(part(page, s[self.hero + 16]));
        arrows(out, page, &s[14..], wave, 128);
        arrows(out, page, &s[50..], wave, pulse(2. * self.glow));
        out.push(part(page, s[13]));
        let mut glow = alpha(part(page, s[12]), pulse(self.glow));
        glow.blend = Blend::Add;
        out.push(glow);
        out.push(part(page, s[18 + self.level]));
        for (i, mission) in save.game.missions[self.row..self.row + 9]
            .iter()
            .enumerate()
        {
            if mission.available != 1 {
                continue;
            }
            let y = 119 + i as i16 * 32;
            out.push(sprite(page, s[21 + self.row + i], [22, y], [128; 4]).glyph());
            for (variant, rank) in mission.rank[self.hero].iter().enumerate() {
                let texture = match rank[self.level] {
                    rank @ 0..=4 => [44, 39][self.hero] + rank as usize,
                    _ => 49,
                };
                out.push(
                    sprite(page, s[texture], [118 + 92 * variant as i16, y], [128; 4]).glyph(),
                );
            }
            let (points, time, color) = if let Some((score, time)) =
                best(mission, self.hero, self.level)
            {
                let color = if score < 0 {
                    [128, 16, 16, 128]
                } else {
                    [128; 4]
                };
                let time = format!("{:02}:{:02}.{}", time / 3600, time / 60 % 60, time % 60 / 6);
                (format!("{score:4}"), time, color)
            } else {
                ("----".into(), "--:--.-".into(), [128; 4])
            };
            for (text, x, color) in [(points, 398., color), (time, 442., [128; 4])] {
                let y = f32::from(y + 1) * 0.5;
                for (j, ch) in text.bytes().enumerate() {
                    let digit = match ch {
                        b'0'..=b'9' => usize::from(ch - b'0'),
                        b':' => 10,
                        b'-' => 11,
                        b'.' => 12,
                        _ => continue,
                    };
                    let x = x + 8. * j as f32;
                    let [u, v] = g.digits[digit].map(|n| f32::from(n) + 0.5);
                    out.push(
                        Quad::rect(
                            page,
                            [x, y, x + 8., y + 12.],
                            [u, v, u + 7., v + 23.],
                            color,
                            Blend::Alpha,
                        )
                        .glyph(),
                    );
                }
            }
        }
    }

    pub(in crate::menu) fn draw(
        &self,
        out: &mut Vec<Quad>,
        save: &Save,
        art: &Art,
        english: Option<&mut Vec<crate::menu::Label>>,
    ) {
        if !self.visible() {
            return;
        }
        let Some(g) = art.gallery.as_deref() else {
            return;
        };
        if self.explaining() {
            if self.step >= 172 {
                ability_background(out, art, true, self.ability.background);
                explanation(out, art, self.ability.scroll);
            }
        } else {
            let v = if matches!(
                self.section,
                Section::Pictures | Section::Movies | Section::Cutscenes
            ) {
                0.5
            } else {
                0.
            };
            self.background.draw(out, art.extra(1), v);
        }
        self.background.mist(out, art.extra(0));
        if self.section == Section::Top
            && let Some(labels) = english
        {
            use crate::menu::Label;
            labels.push(Label::new("Gallery", 256., 26., 320., 13.));
            for (i, &name) in super::SECTIONS.iter().enumerate() {
                let text = if self.locked(i) {
                    format!("{name}  (Locked)")
                } else {
                    name.to_owned()
                };
                labels.push(Label::row(text, 58. + i as f32 * 20., i == self.selected));
            }
            labels.push(Label::controls(&[
                "Up / Down  Choose",
                "Circle  Open",
                "Cross  Back",
            ]));
            return;
        }
        match self.section {
            Section::Top => self.menu(out, art, g),
            Section::Ranking => self.draw_ranking(out, art.extra(4), save, g),
            Section::Ability => self.draw_ability(out, art, save, g),
            Section::Costumes => self.draw_costumes(out, art, save, g),
            _ => self.draw_media(out, art, save, g, english),
        }
    }
}

// The 216-by-79 thumbnail slides across the fixed [148..363, 78..156] scissor.
fn clip_thumbnail(mut q: Quad) -> Option<Quad> {
    let left = q.xy[0][0];
    let right = q.xy[1][0];
    if right <= 148. || left >= 364. {
        return None;
    }
    let u = q.uv[0][0];
    let scale = (q.uv[1][0] - u) / (right - left);
    for (xy, uv) in q.xy.iter_mut().zip(&mut q.uv) {
        xy[0] = xy[0].clamp(148., 364.);
        uv[0] = u + (xy[0] - left) * scale;
    }
    Some(q)
}

fn best(mission: &MissionProgress, hero: usize, difficulty: usize) -> Option<(i32, i32)> {
    let mut best_score = -999;
    let mut best_time = 359994;
    let mut found = false;
    for variant in 0..3 {
        let score = mission.score[hero][variant][difficulty];
        let time = mission.time[hero][variant][difficulty];
        if score > best_score {
            best_score = score;
            best_time = time;
            found = true;
        } else if score == best_score {
            best_time = time.min(best_time);
            found = true;
        }
    }
    found.then_some((best_score, best_time))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranking_uses_the_score_sentinel_even_for_a_ranked_mission() {
        let mut m = Save::default().game.missions[0];
        m.rank[0][0][1] = 4;
        assert_eq!(best(&m, 0, 1), None);
        m.score[0][0][1] = -999;
        m.time[0][0][1] = 400000;
        assert_eq!(best(&m, 0, 1), Some((-999, 359994)));
        m.score[0][1][1] = 230;
        m.score[0][2][1] = 230;
        m.time[0][1][1] = 54;
        m.time[0][2][1] = 48;
        assert_eq!(best(&m, 0, 1), Some((230, 48)));
    }
}
