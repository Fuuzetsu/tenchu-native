use super::{Layer, Xray};
use crate::player::stealth::effects::layer::fixed;
use tenchu_assets::kurenai::ui::{Blend, Quad, RELOADED, SOLID};

const PAGE: usize = RELOADED + 7;

fn bounds(p: &Layer) -> [f32; 4] {
    [
        256. + fixed(p.x - p.w),
        112. + fixed((p.y - p.h) * 0.625),
        256. + fixed(p.x + p.w),
        112. + fixed((p.y + p.h) * 0.625),
    ]
}

fn turn(q: &mut Quad) {
    let [a, b, c, d] = q.uv;
    q.uv = [b, d, a, c];
}

impl Xray {
    pub(in super::super) fn draw(&self, out: &mut Vec<Quad>) {
        let base = self.background();
        let moving = self.approach();
        let second = self.recoil();
        let order = match self.kind {
            0 | 1 | 4 => [moving, second, Some(base)],
            5 => [Some(base), second, moving],
            _ => [Some(base), moving, second],
        };
        out.extend(order.into_iter().flatten());
        if self.kind == 5 {
            let [l, t, r, b] = bounds(&self.mask);
            out.push(Quad::rect(
                PAGE,
                [l - 8., t, r + 8., b],
                [128.5, 138.5, 191.5, 191.5],
                [128; 4],
                Blend::Alpha,
            ));
            for (t, b) in [(0., 16.), (208., 224.)] {
                out.push(Quad::rect(
                    SOLID,
                    [0., t, 512., b],
                    [0.; 4],
                    [0, 0, 0, 128],
                    Blend::Opaque,
                ));
            }
        }
    }

    fn background(&self) -> Quad {
        let [mut u, mut v] = self.origin;
        let [w, h] = self.size;
        match self.kind {
            0 => {
                let tile = 3 - (self.frames & 3);
                if tile & 1 != 0 {
                    u += w;
                }
                if tile >> 1 != 0 {
                    v += h;
                }
            }
            2 | 7 if self.frames < 15 => u += w,
            _ => (),
        }
        let mut q = Quad::rect(
            PAGE,
            bounds(&self.base),
            [u, v, u + w - 1., v + h - 1.],
            [128; 4],
            Blend::Alpha,
        );
        match self.kind {
            3 => q.color = [[64, 0, 0, 128]; 4],
            5 => turn(&mut q),
            6 => {
                q.uv.swap(0, 2);
                q.uv.swap(1, 3);
            }
            _ => (),
        }
        q
    }

    fn approach(&self) -> Option<Quad> {
        let uv = match self.kind {
            0 => [0.5, 100.5, 63.5, 195.5],
            1 => [191.5, 0.5, 172.5, 99.5],
            4 => [192.5, 64.5, 255.5, 99.5],
            5 => [192.5, 192.5, 255.5, 255.5],
            6 => {
                let u = if self.frames >= 15 { 0.5 } else { 128.5 };
                [u, 137.5, u + 63., 100.5]
            }
            7 if self.frames < 15 => [0.5, 0.5, 63.5, 65.5],
            _ => return None,
        };
        let mut q = self.moving.quad(PAGE, uv, 1.);
        if self.kind == 5 {
            turn(&mut q);
        }
        Some(q)
    }

    fn recoil(&self) -> Option<Quad> {
        let uv = match self.kind {
            0 => {
                let u = 128.5 + 16. * f32::from(3 - (self.frames & 3));
                [u, 192.5, u + 15., 255.5]
            }
            5 => [172.5, 0.5, 191.5, 99.5],
            _ => return None,
        };
        Some(self.second.quad(PAGE, uv, 1.))
    }
}
