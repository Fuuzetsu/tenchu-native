use super::*;

fn number(out: &mut Vec<Quad>, page: usize, text: &str, mut x: f32, y: i32, large: bool) {
    let y = (y >> 1) as f32;
    let (h, dx) = if large { (16., 12.) } else { (12., 13.) };
    for ch in text.bytes() {
        let uv = match (large, ch) {
            (true, b'/') => [320., 112., 335., 143.],
            (true, b'-') => [256., 360., 272., 383.],
            (true, b'0'..=b'9') => {
                let u = 160. + 16. * f32::from(ch - b'0');
                [u, 112., u + 15., 143.]
            }
            (false, b'*') => [450., 144., 465., 167.],
            (false, b'=') => [466., 144., 481., 167.],
            (false, b'0'..=b'9') => {
                let i = ch - b'0';
                let u = 384. + 16. * f32::from(i % 5);
                let v = 80. + 24. * f32::from(i / 5);
                [u, v, u + 15., v + 23.]
            }
            _ => [368., 80.5, 383., 103.],
        };
        out.push(rect(page, [x, y, x + 16., y + h], uv).glyph());
        x += dx;
    }
}

impl Results {
    fn points(&self, out: &mut Vec<Quad>, art: &Art) {
        let a = &self.abilities;
        let g = &art.results;
        let page = art.page(20);
        for s in &g.abilities[..11] {
            out.push(s.quad(art, 20, 0));
        }
        for (i, (&value, &count)) in g.scroll_points.iter().zip(&a.counted).enumerate() {
            let y = i as i32 * 32 + 100;
            number(out, page, "=", 336., y, false);
            number(out, page, "*", 384., y, false);
            number(out, page, &format!("{value:2}"), 352., y, false);
            number(out, page, &format!("{count:2}"), 400., y, false);
        }
        number(out, page, &format!("{:3}", a.earned), 384., 276, false);
        number(out, page, &format!("{:4}", a.points), 298., 357, true);
        number(out, page, "/", 362., 357, true);
        if a.next_threshold == 9999 {
            out.push(g.abilities[11].quad(art, 20, 0));
        } else {
            number(
                out,
                page,
                &format!("{:4}", a.next_threshold),
                378.,
                357,
                true,
            );
        }
        for (i, s) in g.names[self.hero as usize].iter().enumerate() {
            let mut q = s.quad(art, 20, 0);
            match a.list[i] {
                Ability::Locked => q.uv = [[0., 480.], [255., 480.], [0., 503.], [255., 503.]],
                Ability::New => {
                    let y = i as f32 * 11. + 46.5;
                    out.push(rect(page, [52., y, 90., y + 11.], [468., 80., 501., 111.]));
                }
                Ability::Owned => (),
            }
            out.push(q);
        }
    }

    pub(super) fn ability_panel(&self, out: &mut Vec<Quad>, art: &Art) {
        let a = &self.abilities;
        ability_background(out, art, a.explaining, a.background_scroll);
        for dx in a.mist {
            for mut q in art.results.mist {
                q.page = art.extra(0);
                for uv in &mut q.uv {
                    uv[0] = fixed(uv[0] + dx);
                }
                out.push(q);
            }
        }
        let first = out.len();
        if a.explaining {
            explanation(out, art, a.explanation_x);
        } else {
            self.points(out, art);
        }
        if a.awaiting_input() {
            button(out, art, 8, 204.);
        }
        for q in &mut out[first..] {
            q.clamp = true;
        }
    }
}

pub(crate) fn explanation(out: &mut Vec<Quad>, art: &Art, scroll: f32) {
    for (i, s) in art.results.explanation.iter().enumerate() {
        out.push(s.quad(art, if i == 0 { 20 } else { 24 }, 0));
    }
    let x = fixed(scroll.max(0.));
    if x > 0. {
        let left = (x - 16.).max(0.);
        let mut q = rect(art.page(24), [left, 50., x, 154.], [left, 146., x, 351.]);
        q.color[0][3] = 0;
        q.color[2][3] = 0;
        out.push(q);
    }
    out.push(rect(
        art.page(24),
        [x, 50., 512., 154.],
        [x, 146., 511., 351.],
    ));
}

pub(crate) fn ability_background(out: &mut Vec<Quad>, art: &Art, explaining: bool, scroll: f32) {
    let bg = if explaining { 30 } else { 16 };
    let uv = [0., 0.5, 511., 448.];
    out.push(Quad::rect(art.page(bg), FRAME, uv, [128; 4], Blend::Opaque));
    out.push(Quad::rect(
        art.page(8),
        FRAME,
        uv,
        [128; 4],
        Blend::Custom(0x4a),
    ));
    let u = 512. - scroll;
    out.push(Quad::rect(
        art.page(12),
        FRAME,
        [u, 0.5, u + 512., 448.],
        [128, 128, 128, 64],
        Blend::Custom(0x54),
    ));
}
