//! Scalar sinf and cosf for the bounded angles used by the game. These
//! also build the half-degree lookup table, which has its own rounding.

const DIRECT_LIMIT: u32 = 0x3f49_0fd8;

struct Reduced {
    turns: i32,
    high: f32,
    low: f32,
}

fn reduce(angle: f32) -> Reduced {
    let magnitude = angle.abs();
    let bits = magnitude.to_bits();
    if bits <= DIRECT_LIMIT {
        return Reduced {
            turns: 0,
            high: angle,
            low: 0.,
        };
    }

    let turns;
    let mut rest;
    let mut tail;
    let first = f32::from_bits(0x3fc9_0f80);
    let residual = f32::from_bits(0x3735_4442);
    if bits <= 0x4016_cbe3 {
        turns = 1;
        rest = magnitude - first;
        tail = residual;
        if bits & !15 == 0x3fc9_0fd0 {
            rest -= f32::from_bits(0x3735_43ff);
            tail = f32::from_bits(0x2e85_a308);
        }
    } else {
        turns = (magnitude * f32::from_bits(0x3f22_f984) + 0.5) as i32;
        let n = turns as f32;
        rest = magnitude - n * first;
        tail = n * residual;

        // Near a multiple of π/2, cancellation can remove the leading
        // bits of the remainder. The executable tests the top 24 bits
        // against a short table before refining the subtraction.
        let multiple = (n * std::f32::consts::FRAC_PI_2).to_bits();
        if turns >= 32 || bits >> 8 == multiple >> 8 {
            for (lost, head, end) in [
                (8, 0x3735_43ff, 0x2e85_a308),
                (25, 0x2e85_a300, 0x248d_3131),
            ] {
                let exponent = (rest - tail).abs().to_bits() >> 23;
                if (bits >> 23) <= exponent + lost {
                    break;
                }
                let prev = rest;
                let part = n * f32::from_bits(head);
                rest -= part;
                tail = n * f32::from_bits(end) - ((prev - rest) - part);
            }
        }
    }
    let high = rest - tail;
    let low = (rest - high) - tail;
    if angle.is_sign_negative() {
        Reduced {
            turns: -turns,
            high: -high,
            low: -low,
        }
    } else {
        Reduced { turns, high, low }
    }
}

impl Reduced {
    fn sine(&self) -> f32 {
        let x = self.high;
        if x.abs().to_bits() < 0x3200_0000 {
            return x;
        }
        let z = x * x;
        let cube = z * x;
        let mut p = f32::from_bits(0x2f2e_c9d2);
        for c in [0xb2d7_2f34, 0x3638_ef1a, 0xb950_0d01, 0x3c08_8889] {
            p = z * p + f32::from_bits(c);
        }
        let base = f32::from_bits(0xbe2a_aaaa);
        if self.turns == 0 {
            x + cube * (z * p + base)
        } else {
            x - ((z * (0.5 * self.low - cube * p) - self.low) - cube * base)
        }
    }

    fn cosine(&self) -> f32 {
        let x = self.high;
        let bits = x.abs().to_bits();
        if bits < 0x3200_0000 {
            return 1.;
        }
        let z = x * x;
        let mut p = f32::from_bits(0xad47_d74e);
        for c in [
            0x310f_74f5,
            0xb493_f27b,
            0x37d0_0d00,
            0xbab6_0b60,
            0x3d2a_aaaa,
        ] {
            p = z * p + f32::from_bits(c);
        }
        let delta = z * (z * p) - x * self.low;
        let shift = if bits <= 0x3e99_9999 {
            0.
        } else if bits <= 0x3f48_0000 {
            x.abs() * 0.25
        } else {
            0.28125
        };
        (1. - shift) - ((0.5 * z - shift) - delta)
    }

    fn value(&self, phase: i32) -> f32 {
        match self.turns.wrapping_add(phase) & 3 {
            0 => self.sine(),
            1 => self.cosine(),
            2 => -self.sine(),
            _ => -self.cosine(),
        }
    }
}

pub(crate) fn sin(angle: f32) -> f32 {
    reduce(angle).value(0)
}

pub(crate) fn cos(angle: f32) -> f32 {
    reduce(angle).value(1)
}

pub(crate) fn sin_cos(angle: f32) -> (f32, f32) {
    let reduced = reduce(angle);
    (reduced.value(0), reduced.value(1))
}
