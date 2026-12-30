mod direction;
pub(crate) mod rotation;
pub(crate) mod trig;
pub(crate) use direction::{acos, atan, atan2};

use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::LazyLock;

pub fn wrap(mut angle: f32) -> f32 {
    while angle > PI {
        angle -= TAU;
    }
    while angle < -PI {
        angle += TAU;
    }
    angle
}

pub(crate) fn between(x: f32, z: f32, facing: f32) -> f32 {
    let angle = if z < 0.0 {
        atan(x / z)
    } else if z > 0.0 {
        PI + atan(x / z)
    } else if x < -0.0 {
        FRAC_PI_2
    } else {
        -FRAC_PI_2
    };
    wrap(angle - facing)
}

// k2sin_make walks the circle by accumulated additions, including its drift.
static SINE: LazyLock<[f32; 901]> = LazyLock::new(|| {
    let mut table = [0.0; 901];
    let mut angle = 0.0f32;
    for index in 0..=720 {
        table[index] = trig::sin(angle);
        angle += PI / 360.0;
        if angle > PI {
            angle -= TAU;
        }
        if index <= 180 {
            table[index + 720] = table[index];
        }
    }
    table
});

fn sample(mut index: i32) -> f32 {
    if index < 0 {
        index += 720;
    }
    if index >= 720 {
        index -= 720;
    }
    SINE[index as usize]
}

pub fn sin_cos(angle: f32) -> (f32, f32) {
    const SCALE: f32 = (360.0 / std::f64::consts::PI) as f32;
    let index = (SCALE * angle) as i32;
    (sample(index), sample(index + 180))
}

pub(crate) fn sin_cos_degrees(degrees: i32) -> (f32, f32) {
    let index = degrees + degrees;
    (sample(index), sample(index + 180))
}

pub(crate) fn normalized(v: Vec3) -> Vec3 {
    let length = v.length();
    if length == 0.0 {
        Vec3::ZERO
    } else {
        v * (1.0 / length)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_sine_steps_span_the_wrap_and_second_quadrant() {
        for (index, bits) in [
            (14, 0x3df9_96a4),
            (115, 0x3f57_e888),
            (360, 0x373e_8884),
            (361, 0xbc0e_c92c),
            (628, 0xbf38_27b8),
        ] {
            assert_eq!(sample(index).to_bits(), bits);
            assert_eq!(sample(index - 720), sample(index));
        }
    }

    #[test]
    fn retains_both_half_turns_and_truncates_before_lookup() {
        assert_eq!(wrap(-PI), -PI);
        assert_eq!(wrap(PI), PI);
        assert_eq!(sin_cos(-0.49f32.to_radians()), (0.0, 1.0));
        assert_eq!(
            sin_cos(-0.51f32.to_radians()),
            sin_cos(359.51f32.to_radians())
        );
        assert!(sin_cos(-0.51f32.to_radians()).0 < 0.0);
        assert_ne!(sin_cos(PI).0, PI.sin());
    }
}
