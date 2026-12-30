//! Single-precision range reduction and angle reconstruction in SLPS-25384.
//! The split constants matter even on the axes, where atan2f returns the
//! high part alone. Callers can then compare the angle to a full half turn.
const PI_HIGH: f32 = f32::from_bits(0x40490fda);
const PI_LOW: f32 = f32::from_bits(0x34222168);
const HALF_PI_HIGH: f32 = f32::from_bits(0x3fc90fda);
const HALF_PI_LOW: f32 = f32::from_bits(0x33a22168);

pub(crate) fn atan2(y: f32, x: f32) -> f32 {
    if x == 1. {
        return atan(y);
    }
    let ax = x.abs();
    let ay = y.abs();
    if ay < f32::MIN_POSITIVE {
        return if x.is_sign_negative() {
            PI_HIGH.copysign(y)
        } else {
            y
        };
    }
    if ax < f32::MIN_POSITIVE {
        return HALF_PI_HIGH.copysign(y);
    }
    let distance = (ay.to_bits() as i32 - ax.to_bits() as i32) >> 23;
    let acute = if distance > 60 {
        HALF_PI_HIGH
    } else if x.is_sign_negative() && distance < -60 {
        0.
    } else {
        atan((y / x).abs())
    };
    if x.is_sign_negative() {
        (PI_HIGH - (acute - PI_LOW)).copysign(y)
    } else {
        acute.copysign(y)
    }
}

pub(crate) fn atan(x: f32) -> f32 {
    let a = x.abs();
    if a.to_bits() < 0x31000000 {
        return x;
    }
    if a.to_bits() >= 0x50800000 {
        return (HALF_PI_HIGH + HALF_PI_LOW).copysign(x);
    }

    // Reduce around 0, 1/2, 1, 3/2 or the reciprocal. Leave the
    // correction in the low term until the final subtraction.
    let (t, high, low) = if a < 0.4375 {
        (a, 0., 0.)
    } else if a < 0.6875 {
        (
            (a + a - 1.) / (a + 2.),
            f32::from_bits(0x3eed6338),
            f32::from_bits(0x31ac3769),
        )
    } else if a < 1.1875 {
        (
            (a - 1.) / (a + 1.),
            f32::from_bits(0x3f490fda),
            f32::from_bits(0x33222167),
        )
    } else if a < 2.4375 {
        (
            (a - 1.5) / (1.5 * a + 1.),
            f32::from_bits(0x3f7b985d),
            f32::from_bits(0x33140fb4),
        )
    } else {
        (-1. / a, HALF_PI_HIGH, HALF_PI_LOW)
    };

    let z = t * t;
    let w = z * z;
    let mut even = f32::from_bits(0x3c8569d7);
    let mut odd = f32::from_bits(0xbd15a221);
    for (e, o) in [
        (0x3d4bda59, 0xbd6ef16a),
        (0x3d886b34, 0xbd9d8795),
        (0x3dba2e6e, 0xbde38e38),
        (0x3e124924, 0xbe4ccccc),
    ] {
        even = f32::from_bits(e) + w * even;
        odd = f32::from_bits(o) + w * odd;
    }
    even = f32::from_bits(0x3eaaaaab) + w * even;
    let correction = t * (z * even + w * odd);
    let angle = if a < 0.4375 {
        t - correction
    } else {
        high - ((correction - low) - t)
    };
    angle.copysign(x)
}

fn asin_correction(z: f32) -> f32 {
    let mut p = f32::from_bits(0x3811_ef08);
    for bits in [
        0x3a4f_7f04,
        0xbd24_1146,
        0x3e4e_0aa8,
        0xbea6_b08f,
        0x3e2a_aaaa,
    ] {
        p = z * p + f32::from_bits(bits);
    }
    let mut q = f32::from_bits(0x3d9d_c62d);
    for bits in [0xbf30_3360, 0x4001_572c, 0xc019_d138] {
        q = z * q + f32::from_bits(bits);
    }
    (z * p) / (z * q + 1.)
}

pub(crate) fn acos(x: f32) -> f32 {
    let a = x.abs();
    if a == 1. {
        // QuaternionSlerp subtracts this result from the full π.
        // With -1 the difference must stay nonzero for the sine divisor.
        return if x < 0. { PI_HIGH } else { 0. };
    }
    if a > 1. {
        return f32::NAN;
    }
    if a < 0.5 {
        if a.to_bits() <= 0x2300_0000 {
            return HALF_PI_HIGH;
        }
        return HALF_PI_HIGH - (x - (HALF_PI_LOW - x * asin_correction(x * x)));
    }

    let z = 0.5 * (1. - a);
    let s = z.sqrt();
    let r = asin_correction(z);
    if x < 0. {
        PI_HIGH - 2. * (s + (r * s - HALF_PI_LOW))
    } else {
        let high = f32::from_bits(s.to_bits() & !0xfff);
        let low = (z - high * high) / (s + high);
        2. * (high + (r * s + low))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cardinal_returns_differ_from_the_reconstructed_turn() {
        let axis = atan2(1., 0.);
        assert!(axis < std::f32::consts::FRAC_PI_2);
        assert_eq!(axis.to_bits(), 0x3fc90fda);
        assert_eq!(atan2(-1., 0.), -axis);
        assert_eq!(atan2(0., -1.).to_bits(), 0x40490fda);
        assert_eq!(atan2(-0., -1.).to_bits(), 0xc0490fda);
        assert_eq!(atan2(-0., 1.).to_bits(), 0x80000000);
        assert_eq!(atan2(1., -1.).to_bits(), 0x4016cbe4);
    }

    #[test]
    fn inverse_cosine_retains_the_split_constants_on_each_side() {
        for (cosine, bits) in [
            (-1., 0x4049_0fda),
            (-0.9944, 0x4042_4921),
            (-0.5, 0x4006_0a92),
            (0., 0x3fc9_0fda),
            (0.001, 0x3fc8_ef16),
            (0.5, 0x3f86_0a92),
            (0.999998, 0x3b03_f07d),
            (1., 0),
        ] {
            assert_eq!(acos(cosine).to_bits(), bits);
        }
    }

    #[test]
    fn stick_and_damage_angles_use_the_same_reduction() {
        for (y, x, bits) in [
            (-127., -125., 0xc01649dc),
            (-127., -124., 0xc0160814),
            (12., 35., 0x3ea91cbc),
            (1.25, 1., 0x3f6563e2),
        ] {
            assert_eq!(atan2(y, x).to_bits(), bits);
        }
        assert_eq!(atan(12.).to_bits(), 0x3fbe6b7b);
    }
}
