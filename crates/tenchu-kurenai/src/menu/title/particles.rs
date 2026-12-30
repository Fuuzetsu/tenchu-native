use super::Tick;
use crate::math::{sin_cos, wrap};
use std::f32::consts::PI;
use tenchu_assets::kurenai::ui::{Blend, Quad};

pub(super) struct Particle {
    angle: f32,
    spin: f32,
    x: f32,
    y: f32,
    dx: f32,
    dy: f32,
    size: f32,
    growth: f32,
    alpha: f32,
    fade: f32,
    tile: i32,
    life: i32,
    delay: i32,
}

impl Particle {
    pub(super) fn petal(tick: &mut Tick, index: i32) -> Self {
        Self {
            angle: PI * (2. * tick.fraction()) - PI,
            spin: (PI / 180.) * (6. * tick.fraction() - 3.),
            x: -128. - 32. * tick.fraction(),
            y: 16. + (128. * tick.fraction() - 32.),
            dx: 3. + 4. * (0.4 + 0.7 * tick.fraction()),
            dy: 1. + 4. * tick.fraction(),
            size: 8. + 12. * tick.fraction(),
            growth: 0.02 + 0.28 * tick.fraction(),
            alpha: 128.,
            fade: -128. / (60. + 100. * tick.fraction()),
            tile: tick.integer(1024) & 15,
            life: tick.integer(30) + 30,
            delay: index + tick.integer(10),
        }
    }

    pub(super) fn blood(tick: &mut Tick) -> Self {
        let speed = 3. + 10. * tick.fraction();
        let angle = PI * (2. * tick.fraction()) - PI;
        let spin = (PI / 180.) * (8. * tick.fraction() - 4.);
        let x = 64. * tick.fraction() - 32.;
        let y = 64. * tick.fraction() - 32.;
        let radius = 1. + (x * x + y * y).sqrt();
        Self {
            angle,
            spin,
            x: x + 334.,
            y: y + 187.,
            dx: speed * (x / radius),
            dy: speed * (y / radius),
            size: 4. + 12. * tick.fraction(),
            growth: 0.1 * tick.fraction(),
            alpha: 128.,
            fade: -128. / (40. + 10. * tick.fraction()),
            tile: tick.integer(1024) & 15,
            life: 1,
            delay: 0,
        }
    }

    pub(super) fn tick(&mut self, petal: bool) -> bool {
        if self.delay > 0 {
            self.delay -= 1;
            return true;
        }
        self.x += self.dx;
        self.y += self.dy + if petal { 0.45 } else { 0. };
        self.size += self.growth;
        if self.life < 2 {
            self.alpha += self.fade;
        } else {
            self.life -= 1;
        }
        self.angle = wrap(self.angle + self.spin);
        if petal {
            self.dx *= 1.003;
            self.dy -= 0.025;
        } else {
            self.dx *= 0.96;
            self.dy *= 0.96;
        }
        self.alpha >= 0.
    }

    pub(super) fn draw(&self, out: &mut Vec<Quad>, page: usize, petal: bool) {
        if self.delay != 0 {
            return;
        }
        let u = (self.tile & 3) as f32 * 32.;
        let v = (self.tile >> 2) as f32 * 32.;
        let uv = [u, v, u + 31., v + 31.];
        let radius = self.size * 0.5;
        let a = self.alpha as u8;
        if petal {
            let sine = crate::math::trig::sin(self.angle);
            let c = (128. * sine).abs() as u8;
            out.push(Quad::rect(
                page,
                [
                    self.x - radius,
                    0.5 * (self.y - radius * sine),
                    self.x + radius,
                    0.5 * (self.y + radius * sine),
                ],
                uv,
                [c, c, c, a],
                Blend::Alpha,
            ));
        } else {
            let (s, c) = sin_cos(self.angle);
            let fixed = |x: f32| (x * 16.).trunc() / 16.;
            let (x, y) = (
                fixed(self.x + 1792.) - 1792.,
                fixed(self.y * 0.5 + 1936.) - 1936.,
            );
            let (sx, cx) = (fixed(radius * s), fixed(radius * c));
            let (sy, cy) = (fixed(radius * s * 0.625), fixed(radius * c * 0.625));
            let mut q = Quad::rect(page, [0.; 4], uv, [128, 128, 128, a], Blend::Alpha);
            q.xy = [
                [x + sx, y + cy],
                [x - cx, y + sy],
                [x + cx, y - sy],
                [x - sx, y - cy],
            ];
            out.push(q);
        }
    }
}
