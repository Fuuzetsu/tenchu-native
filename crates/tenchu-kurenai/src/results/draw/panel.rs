use super::*;

mod background;

const NORMAL: [u8; 4] = [128; 4];
const PENALTY: [u8; 4] = [128, 16, 16, 128];

fn clock([minutes, seconds, tenths]: [i16; 3]) -> String {
    format!("{minutes:02}:{seconds:02}.{tenths}")
}

struct Text<'a> {
    out: &'a mut Vec<Quad>,
    art: &'a Art,
}

impl Text<'_> {
    fn number(&mut self, x: i32, y: i32, style: usize, text: &str, color: [u8; 4]) {
        let (base, w, h) = [(0., 16., 28.), (56., 12., 16.), (88., 12., 20.)][style];
        for (i, ch) in text.bytes().enumerate() {
            let idx = usize::from(ch.saturating_sub(b' '));
            let [col, row] = self
                .art
                .results
                .font
                .get(idx)
                .copied()
                .unwrap_or(self.art.results.font[0]);
            let u = w * f32::from(col) + 0.5;
            let v = base + h * f32::from(row) + 0.5;
            let x = x as f32 + i as f32 * 12.;
            let y = y as f32 * 0.5;
            self.out.push(
                Quad::rect(
                    self.art.page(29),
                    [x, y, x + w, y + h * 0.5],
                    [u, v, u + w - 1., v + h - 1.],
                    color,
                    Blend::Alpha,
                )
                .glyph(),
            );
        }
    }

    fn points(&mut self, y: i32, style: usize, value: i16, red: bool) {
        let text = format!("{value:3}");
        let x = if red {
            match text.len() {
                2 => 440,
                4 => 416,
                _ => 428,
            }
        } else {
            428
        };
        self.number(x, y, style, &text, if red { PENALTY } else { NORMAL });
    }

    fn details(&mut self, r: &Results) {
        let s = &r.score;
        let start = self.out.len();
        let offset = i32::from(r.panel.scroll_y);
        let labels = &self.art.results.details;
        for entry in &labels[..2] {
            self.out.push(entry.quad(self.art, 30, offset));
        }
        self.number(
            392,
            152 + offset,
            1,
            &format!("{:2}/{:2}", s.enemies_killed, s.enemies),
            NORMAL,
        );
        self.number(
            392,
            184 + offset,
            1,
            &format!("{:2}/{:2}", s.civilians_killed, s.civilians),
            NORMAL,
        );
        self.number(380, 216 + offset, 1, &clock(s.detected_time), NORMAL);
        let mut y = 300 + offset;
        for (i, (enabled, n)) in [
            (true, s.stealth_bonus),
            (s.continues != 0, s.continue_penalty),
            (s.penalty_seconds != 0, s.detection_penalty),
            (true, s.undetected_bonus),
            (s.no_damage_bonus != 0, s.no_damage_bonus),
            (
                s.no_kill_or_detection_bonus != 0,
                s.no_kill_or_detection_bonus,
            ),
            (s.no_items_bonus != 0, s.no_items_bonus),
            (s.all_stealth_bonus != 0, s.all_stealth_bonus),
            (s.all_combat_bonus != 0, s.all_combat_bonus),
            (s.boss_bonus != 0, s.boss_bonus),
            (s.secret != 0, s.secret),
        ]
        .into_iter()
        .enumerate()
        {
            if !enabled {
                continue;
            }
            self.out.push(labels[i + 2].quad(self.art, 30, y));
            if i == 1 {
                self.number(336, y + 12, 1, &format!("{:2}", s.continues), PENALTY);
            }
            if i == 2 {
                // The 999-second counter only enables the row. Subtract
                // the grace period from the separately capped clock.
                let [mut minutes, mut seconds, _] = s.detected_time.map(i32::from);
                seconds -= 15;
                if seconds < 0 {
                    seconds += 60;
                    minutes -= 1;
                }
                self.number(
                    336,
                    y + 12,
                    1,
                    &format!("{minutes:02}:{seconds:02}"),
                    PENALTY,
                );
            }
            self.points(y + 12, 1, n, matches!(i, 1 | 2) || i == 10 && n < 0);
            y += 32;
        }
        for q in &mut self.out[start..] {
            let top = q.xy[0][1];
            let h = q.xy[2][1] - top;
            let v = q.uv[0][1];
            let dv = q.uv[2][1] - v;
            for (xy, uv) in q.xy.iter_mut().zip(&mut q.uv) {
                xy[1] = xy[1].clamp(54., 136.);
                uv[1] = v + dv * ((xy[1] - top) / h);
            }
        }
    }

    fn draw(&mut self, r: &Results) {
        let s = &r.score;
        let rows = r.panel.rows;
        let main = &self.art.results.main;
        if rows > 0 {
            self.out.push(main[r.hero as usize].quad(self.art, 30, 0));
        }
        if rows > 1 {
            self.out.push(main[2].quad(self.art, 30, 0));
            if r.panel.detail {
                for entry in &main[9..] {
                    self.out.push(entry.quad(self.art, 30, 0));
                }
            }
            self.number(116, 76, 0, &clock(s.time), NORMAL);
        }
        if r.panel.detail {
            self.details(r);
        } else {
            for entry in main[3..].iter().take((rows - 2).clamp(0, 8) as usize) {
                self.out.push(entry.quad(self.art, 30, 0));
            }
            for (i, (count, n)) in [
                (s.stealth_kills, s.stealth_points),
                (s.combat_kills, s.combat_points),
                (s.detections, s.detection_points),
                (s.unjust_kills, s.unjust_points),
                (0, s.bonus),
            ]
            .into_iter()
            .enumerate()
            {
                if rows <= i as i16 + 3 {
                    break;
                }
                let y = 120 + i as i32 * 36;
                if i < 4 {
                    let text = if i == 0 {
                        format!("{count:2}({:2})", s.double_kills)
                    } else {
                        format!("{count:2}")
                    };
                    self.number(336, y, 1, &text, NORMAL);
                }
                self.points(y, 1, n, i >= 2 && n < 0);
            }
        }
        if r.panel.detail || rows >= 10 {
            self.points(316, 2, s.total, s.total < 0);
        }
    }
}

// resultStrDisplay fills the destination alpha with 0x80 and writes
// 0x01 to a sliding six-vertex triangle strip. Only the following score
// sprites use the high bit. Their UVs and positions stay unchanged.
fn score_mask(out: &mut Vec<Quad>, slide: i16) {
    let mask = |a| Quad::rect(SOLID, FRAME, [0.; 4], [0, 0, 0, a], Blend::ResultMask);
    out.push(mask(128));
    let x = 512. - f32::from(slide);
    let columns = [[x + 256., x], [x + 768., x + 512.], [x + 1280.; 2]];
    for [left, right] in columns.array_windows() {
        let mut q = mask(1);
        q.xy = [
            [left[0], 0.],
            [right[0], 0.],
            [left[1], 224.],
            [right[1], 224.],
        ];
        out.push(q);
    }
}

impl Results {
    pub(super) fn score_panel(&self, out: &mut Vec<Quad>, art: &Art) {
        let p = &self.panel;
        self.background(out, art);
        for (top, bottom) in [(-1., 22.), (202., 256.)] {
            out.push(Quad::rect(
                SOLID,
                [0., top, 512., bottom],
                [0.; 4],
                [0, 0, 0, 128],
                Blend::Alpha,
            ));
        }
        // resultNormal submits the portrait later, but DMA priority zero
        // puts it between the black bars and the priority-one score text.
        let clamped = out.len();
        self.foreground(out, art);
        score_mask(out, p.slide_x);
        let start = out.len();
        if p.title_flags & 2 != 0 {
            out.push(rect(
                art.page(28),
                [392., 149., 494., 213.],
                [0., 0., 255., 255.],
            ));
        }
        Text { out, art }.draw(self);
        for sprite in &mut out[start..] {
            sprite.blend = Blend::ResultText;
        }
        if p.title_flags & 1 != 0 {
            let x = fixed(1792. + p.title_x) - 1792.;
            // The Results banner stores Kaiden first and Monzen last.
            let v = f32::from(4 - self.score.rank()) * 48.;
            out.push(rect(
                art.extra(2),
                [x, 174., x + 512., 198.],
                [0., v, 511., v + 47.],
            ));
        }
        let dx = crate::math::trig::sin(p.arrow_angle) * 6.;
        for (flag, x, y, u, w) in [
            (8, 232., 32. - dx * 0.5, 96., 48.),
            (4, 232., 132. + dx * 0.5, 144., 48.),
            (1, -dx, 84., 0., 47.),
            (2, 460. + dx, 84., 48., 47.),
        ] {
            if p.arrows & flag != 0 {
                let x = fixed(1792. + x) - 1792.;
                let y = fixed(1936. + y) - 1936.;
                out.push(rect(
                    art.page(29),
                    [x, y, x + w, y + 28.],
                    [u, 184., u + 47., 239.],
                ));
            }
        }
        if p.awaiting_input() {
            button(out, art, 8, 204.);
        }
        for q in &mut out[clamped..] {
            q.clamp = true;
        }
    }
}
