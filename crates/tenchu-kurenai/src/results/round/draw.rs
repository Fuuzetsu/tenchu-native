use super::*;
use tenchu_assets::kurenai::{
    menu::Art,
    ui::{Blend, Quad},
};

struct Digits<'a> {
    page: usize,
    glyphs: &'a [[f32; 4]],
    width: f32,
    color: [u8; 4],
}

impl Digits<'_> {
    fn draw(&self, out: &mut Vec<Quad>, x: f32, y: f32, index: usize) {
        let w = self.width;
        out.push(
            Quad::rect(
                self.page,
                [x, y, x + w, y + w],
                self.glyphs[index],
                self.color,
                Blend::Alpha,
            )
            .glyph(),
        );
    }

    fn number(&self, out: &mut Vec<Quad>, mut x: f32, y: f32, mut value: u32, digits: usize) {
        let mut i = 0;
        while i < digits || value != 0 {
            self.draw(out, x, y, (value % 10) as usize);
            value /= 10;
            x -= self.width;
            i += 1;
        }
    }

    fn time(&self, out: &mut Vec<Quad>, x: f32, y: f32, tenths: u32) {
        self.number(out, x, y, tenths / 600, 2);
        self.draw(out, x + self.width, y, 10);
        self.number(out, x + 3. * self.width, y, (tenths % 600) / 10, 2);
    }
}

fn screen(request: Request) -> Screen {
    if request.mode == GameMode::BossPractice {
        Screen::PracticeResult
    } else {
        Screen::SurvivalResult
    }
}

impl Round {
    pub fn screen(&self) -> Screen {
        screen(self.request)
    }

    pub fn hud(&self, art: &Art, tenths: u32) -> Vec<Quad> {
        let mut out = Vec::new();
        if art.screen != self.screen() {
            return out;
        }
        let g = art.round.as_ref().unwrap();
        let mut font = Digits {
            page: art.extra(0),
            glyphs: &g.small,
            width: 12.,
            color: [128; 4],
        };
        if self.request.mode == GameMode::BossPractice {
            font.time(&mut out, 424., 10., tenths);
        } else {
            font.number(&mut out, 76., 32., self.score as u32, 6);
            if tenths <= 300 {
                font.color = [64, 0, 0, 128];
            }
            font.time(&mut out, 28., 44., tenths);
        }
        out
    }
}

impl RoundResult {
    pub fn screen(&self) -> Screen {
        screen(self.request)
    }

    pub fn draw(&self, art: &Art) -> Vec<Quad> {
        let mut out = Vec::new();
        if art.screen != self.screen() {
            return out;
        }
        let g = art.round.as_ref().unwrap();
        let font = Digits {
            page: art.extra(0),
            glyphs: &g.digits,
            width: 16.,
            color: [128; 4],
        };
        let practice = self.request.mode == GameMode::BossPractice;
        let record = if practice { 1 } else { 6 };
        for i in 0..record {
            if self.delays[i] != -1 {
                continue;
            }
            out.push(g.result[i]);
            match i {
                0 if practice => font.time(&mut out, 332., 88., self.tenths),
                0 => font.number(&mut out, 380., 43., self.score as u32, 6),
                1 => font.number(&mut out, 380., 61., self.items as u32, 1),
                2 if self.unused => {
                    for (i, d) in [5, 10, 1, 11].into_iter().enumerate() {
                        font.draw(&mut out, 380. - 16. * i as f32, 79., d);
                    }
                }
                2 => font.draw(&mut out, 380., 79., 0),
                5 => font.number(&mut out, 380., 104., self.total as u32, 6),
                _ => (),
            }
        }
        if self.rank == Some(0) {
            let mut q = g.result[record];
            for p in &mut q.xy {
                p[0] += f32::from(self.offset);
            }
            out.push(q);
        }
        if self.offset == 0 {
            out.extend_from_slice(&g.result[record + 1..=record + 2]);
        }
        out
    }
}
