use super::*;

const SHEET: [f32; 4] = [0., 0., 512., 256.];
const UV: [f32; 4] = [0., 0., 511., 511.];

impl Results {
    fn kaiden(&self, out: &mut Vec<Quad>, art: &Art) {
        let p = &self.panel;
        out.push(Quad::rect(art.page(8), SHEET, UV, NORMAL, Blend::Opaque));
        let glow = (crate::math::trig::sin(p.glow_angle) * 16.).abs() as u8;
        let [down, up, right, left] = p.mist;
        for (alpha, uv) in [
            (128 - glow, [448., up, 128., up + 256.]),
            (112 + glow, [right, 0., right + 320., 255.]),
            (112 + glow, [0., down, 320., down + 256.]),
            (128 - glow, [left, 383., left + 320., 128.]),
        ] {
            out.push(Quad::rect(
                art.page(22),
                SHEET,
                uv.map(fixed),
                [32, 128, 128, alpha],
                Blend::Alpha,
            ));
        }
        for l in &p.letters {
            let g = l.glyph as f32;
            let (page, w, h, uv) = if l.vertical {
                (21, 25.6, 128., [g, 0., g + 31., 255.])
            } else {
                (20, 204.8, 16., [0., g, 255., g + 31.])
            };
            let (w, h) = (w * l.scale, h * l.scale);
            let x = |dx| fixed(l.x + dx + 1792.) - 1792.;
            let y = |dy| fixed(l.y + dy + 1936.) - 1936.;
            out.push(Quad::rect(
                art.page(page),
                [x(-w), y(-h), x(w), y(h)],
                uv,
                [128, 128, 128, l.alpha as u8],
                Blend::Add,
            ));
        }
    }

    pub(super) fn background(&self, out: &mut Vec<Quad>, art: &Art) {
        match self.score.rank() {
            0 => (),
            4 => self.kaiden(out, art),
            _ => {
                out.push(Quad::rect(art.page(16), SHEET, UV, NORMAL, Blend::Opaque));
                for (page, u) in [(20, self.panel.mist[3]), (24, self.panel.mist[2])] {
                    out.push(rect(art.page(page), SHEET, [u, 0., u + 511., 511.]));
                }
                out.push(rect(art.extra(7), SHEET, UV));
            }
        }
    }

    pub(super) fn foreground(&self, out: &mut Vec<Quad>, art: &Art) {
        if matches!(self.score.rank(), 0 | 4) {
            return;
        }
        let p = &self.panel;
        let [sx, sy] = p.shadow;
        for (page, x, y) in [(12, p.banner_x + sx, sy), (8, p.banner_x, 0.)] {
            let x = fixed(1792. + x) - 1792.;
            let y = fixed(1936. + y) - 1936.;
            out.push(rect(
                art.page(page),
                [x, y, x + 512., y + 256.],
                [0., 1., 511., 511.],
            ));
        }
        let w = f32::from(p.clip_width);
        out.push(rect(
            art.extra(8),
            [0., -32., w, 224.],
            [0., 0.5, w * 511. / 512., 511.],
        ));
    }
}
