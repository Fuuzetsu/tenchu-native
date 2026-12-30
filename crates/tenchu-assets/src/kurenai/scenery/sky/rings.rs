use super::{Point, Settings, Sky, normal, vertex};
use std::f32::consts::{FRAC_PI_2, PI};

// fsin and fcos use a continued fraction. The low canopy instead calls
// sinf and cosf, even for the common half-turn endpoints.
fn sine(angle: f32) -> f32 {
    let x = 0.5 * angle;
    let quadrant = (x / FRAC_PI_2 + if x >= 0. { 0.5 } else { -0.5 }) as i32;
    let q = quadrant as f32;
    let x = 4.454455e-6 * q + (x - 1.570_800_8 * q);
    let square = x * x;
    let mut tail = 0.;
    for denominator in (3u16..=19).step_by(2).rev() {
        tail = square / (denominator as f32 - tail);
    }
    let tangent = x / (1. - tail);
    let result = (tangent + tangent) / (1. + tangent * tangent);
    if quadrant & 1 == 0 { result } else { -result }
}

fn cosine(angle: f32) -> f32 {
    sine(FRAC_PI_2 - angle.abs())
}

impl Sky {
    pub(super) fn rings(&mut self, settings: &Settings) {
        let rings: [[Point; 20]; 9] = std::array::from_fn(|ring| {
            let angle = PI / 180. * (5. + (85. / 9.) * ring as f32);
            let radius = 400. * cosine(angle);
            let y = -(400. * sine(angle));
            std::array::from_fn(|segment| {
                let angle = PI / 180. * (18. * segment as f32);
                [radius * cosine(angle), y, radius * sine(angle)]
            })
        });
        let du = settings.repeat[0] * 256 / 20;
        let dv = settings.repeat[1] * 256 / 9;
        let mut lower = settings.edge;
        for ring in 0..8 {
            let upper =
                std::array::from_fn(|i| lower[i] + (settings.center[i] - settings.edge[i]) / 8);
            let v = (8 - ring as i32) * dv % 256;
            for segment in 0..20 {
                let u = segment as i32 * du % 256;
                let next = (segment + 1) % 20;
                let quad = [
                    vertex(rings[ring + 1][segment], u, v, upper),
                    vertex(rings[ring + 1][next], u + du, v, upper),
                    vertex(rings[ring][segment], u, v + dv, lower),
                    vertex(rings[ring][next], u + du, v + dv, lower),
                ];
                let facing = normal(
                    rings[ring][segment],
                    rings[ring + 1][segment],
                    rings[ring][next],
                );
                self.add(&quad, facing, None);
            }
            lower = upper;
        }
        let pole = [0., -400., 0.];
        for segment in 0..20 {
            let u = segment as i32 * du % 256;
            let a = rings[8][segment];
            let b = rings[8][(segment + 1) % 20];
            let triangle = [
                vertex(pole, 8, 0, settings.center),
                vertex(a, u, dv % 256, settings.center),
                vertex(b, u + du, dv % 256, settings.center),
            ];
            self.add(&triangle, normal(b, a, pole), None);
        }
    }
}
