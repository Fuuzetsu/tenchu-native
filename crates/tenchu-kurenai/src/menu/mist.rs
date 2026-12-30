use super::{Blend, Quad, fixed, tint};

#[derive(Default)]
pub(super) struct Backdrop {
    scroll: f32,
    mist: [f32; 2],
}

impl Backdrop {
    pub(super) fn tick(&mut self, scroll: bool) {
        if scroll {
            self.scroll -= 0.2;
            if self.scroll < 0. {
                self.scroll += 512.;
            }
        }
        for (value, speed) in self.mist.iter_mut().zip([0.05, 0.12]) {
            *value -= speed;
            if *value < 0. {
                *value += 256.;
            }
        }
    }

    pub(super) fn draw(&self, out: &mut Vec<Quad>, page: usize, v: f32) {
        out.push(Quad::rect(
            page,
            [0., 0., 512., 224.],
            [fixed(self.scroll), v, fixed(511. + self.scroll), 447.],
            [128; 4],
            Blend::Opaque,
        ));
    }

    pub(super) fn mist(&self, out: &mut Vec<Quad>, page: usize) {
        for offset in self.mist {
            for [x, u, a, b] in [[0., 0., 48., 0.], [368., 128., 0., 48.]] {
                let mut q = Quad::rect(
                    page,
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
}
