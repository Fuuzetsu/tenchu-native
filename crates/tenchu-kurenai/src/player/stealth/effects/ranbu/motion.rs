use super::Layer;
use crate::math::wrap;
use std::f32::consts::{PI, TAU};

const DEG: f32 = PI / 180.;

fn setup(p: &mut Layer, id: u8) {
    match id {
        1 => {
            p.x = -2.;
            p.y = 14.;
        }
        2 => {
            p.w *= 0.75;
            p.x = -1.;
            p.y = 4.;
            p.pivot = [-4., 3.];
            p.angle = 60. * DEG;
        }
        3 | 6 => p.y = 6.375,
        4 | 7 => {
            let sign = if id == 4 { 1. } else { -1. };
            p.x = -47.64 * sign;
            p.y = 48.95;
            p.pivot[1] = 18.;
            p.dx = 10. * sign;
            p.dy = -2.;
            p.angle = 30. * sign * DEG;
        }
        5 | 8 => p.y = -6.875,
        9 => {
            p.x = -22.;
            p.y = 30.;
        }
        10 | 23 | 26 => {
            p.x = 21.;
            p.pivot[0] = -20.;
            let sign = if id == 26 { -1. } else { 1. };
            p.y = if id == 10 { -30. } else { -41. * sign };
            p.dy = 11.2 * sign;
            p.angle = if id == 10 {
                -10. * DEG
            } else {
                -13.5 * sign * DEG
            };
        }
        11 => {
            p.pivot = [-5., 35.];
            p.x = -18. + p.pivot[0];
            p.y = p.pivot[1];
        }
        12 => {
            p.y = 16.25;
            p.dy = 0.1;
        }
        13 => {
            p.h *= 1.645;
            p.y = -8.75;
            p.dy = 3.;
        }
        14 => {
            p.y = -90.32;
            p.dy = 10.;
            p.angle = 90. * DEG;
        }
        15 => {
            p.y = 10.575;
            p.dy = 3.;
        }
        16 | 19 => p.y = 5.375,
        17 | 20 | 29 => {
            let sign = if id == 20 { -1. } else { 1. };
            p.x = -47.64 * sign;
            p.y = if id == 29 { 30.825 } else { 32.825 };
            p.pivot[1] = 18.;
            p.dx = if id == 29 { 7. } else { 10. * sign };
            p.angle = 15. * sign * DEG;
        }
        18 | 21 => p.y = -7.5,
        22 | 25 => {
            p.x = -14.625;
            p.y = 9.118055;
        }
        24 | 27 => {
            p.pivot = [-4., 5.];
            p.x = -14.833333 + p.pivot[0];
            p.y = -1. + p.pivot[1];
        }
        28 | 31 => {
            p.x = -9.375;
            p.y = if id == 28 { 5.625 } else { -7.5 };
        }
        30 => {
            p.x = 47.64;
            p.y = 11.625;
            p.pivot[1] = 10.;
            p.dx = -6.;
            p.dy = 3.;
            p.angle = -15. * DEG;
        }
        32 => p.y = 0.25,
        33 => {
            p.x = -83.666664;
            p.y = -4.25;
            p.dx = 16.;
        }
        34 => {
            p.x = -39.333332;
            p.y = 56.25;
            p.dx = 6.;
            p.dy = -6.;
            p.angle = -135. * DEG;
        }
        35 => {
            p.x = 13.425;
            p.y = -3.85;
            p.dx = 2.5;
        }
        36 => {
            p.x = -1.5625;
            p.y = 8.75;
        }
        37 => {
            p.x = -1.875;
            p.y = 0.375;
        }
        38 => {
            p.x = 16. + (-45.25 + p.pivot[0]);
            p.y = 19.125;
            p.dx = 3.;
            p.dy = -3.;
            p.angle = -8. * DEG;
        }
        39 => {
            p.x = 800.;
            p.y = 5.75;
            p.dx = 5.;
            p.dy = -3.;
        }
        41..=43 => {
            p.dx = if id == 41 { 45. } else { 40. };
            p.dy = if id == 43 { -40. } else { -5. };
            let left = -256. / p.scale + p.w;
            let top = -112. / p.scale + p.h;
            p.x = match id {
                41 => left,
                42 => left + (p.w + 15.) / p.scale,
                _ => left + (p.w + 23.) / p.scale,
            } - p.dx * 2.;
            p.y = match id {
                41 => top + (p.h + 48.) / p.scale,
                42 => 45. / p.scale + top,
                _ => top + (p.h + 26.) / p.scale,
            } - p.dy * 2.;
        }
        _ => (),
    }
}

pub(super) fn move_part(p: &mut Layer, id: u8) -> Option<u16> {
    match (p.phase, id) {
        (0, _) => setup(p, id),
        (1, 4 | 7) => {
            p.x += p.dx;
            p.y += p.dy;
            p.angle += if id == 4 { -3. * DEG } else { 3. * DEG };
        }
        (1 | 2, 10 | 23 | 26) => {
            p.y += p.dy;
            p.angle += if id == 26 { -3.5 * DEG } else { 3.5 * DEG };
        }
        (1, 14) | (2, 12..=15) => p.y += p.dy,
        (1, 17 | 20) => {
            p.x += p.dx;
            p.angle += if id == 17 { -0.5 * DEG } else { 0.5 * DEG };
        }
        (1 | 2, 30) => {
            p.x += p.dx;
            p.y += p.dy;
            p.angle += 10. * DEG;
        }
        (1, 33) => p.x += p.dx,
        (1 | 2, 34) | (2, 41) | (3, 42) | (4, 39 | 43) => {
            p.x += p.dx;
            p.y += p.dy;
        }
        (1, 38) => {
            p.x += p.dx;
            p.y += p.dy;
            p.angle += 2. * DEG;
        }
        (2, 1) => p.angle = wrap(TAU * 0.001 + p.angle),
        (2, 2) => p.angle = wrap(p.angle - TAU * 0.08),
        (2, 24) | (2 | 3, 36) => p.angle -= 3. * DEG,
        (2, 27) | (2 | 3, 37) => p.angle += 2. * DEG,
        (2, 29) => {
            p.x += p.dx;
            p.angle -= 10. * DEG;
        }
        (2, 32 | 35) => {
            if id == 35 {
                p.x += 2.8;
                p.y -= 0.7;
            }
            p.w *= 1.2;
            p.h *= 1.2;
        }
        (3, 2) => p.angle = wrap(TAU * 0.0025 + p.angle),
        (3, 12 | 14) => p.y -= p.dy * 0.2,
        (3, 13) => p.y -= p.dy * 0.1,
        (3, 15) => p.y -= p.dy * 0.5,
        (3, 39) => p.x = 64.,
        _ => (),
    }
    match (p.phase, id) {
        (0, 40) => Some(0x11),
        (1, 4 | 7 | 10 | 17 | 20 | 23 | 26 | 30) => Some(0x1f),
        (2, 1) => Some(0x10),
        (2, 12) | (3, 39) => Some(9),
        (2, 14 | 33) => Some(0x20),
        _ => None,
    }
}
