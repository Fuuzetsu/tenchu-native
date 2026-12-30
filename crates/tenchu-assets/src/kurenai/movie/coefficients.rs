//! MPEG-2 4:2:0 block reconstruction (H.262 clauses 7.2 through 7.5).
use super::bits::Bits;
use crate::{
    Result,
    movie::{SCAN, tables::AC},
};
use std::sync::LazyLock;

const ALTERNATE: [usize; 64] = [
    0, 8, 16, 24, 1, 9, 2, 10, 17, 25, 32, 40, 48, 56, 57, 49, 41, 33, 26, 18, 3, 11, 4, 12, 19,
    27, 34, 42, 50, 58, 35, 43, 51, 59, 20, 28, 5, 13, 6, 14, 21, 29, 36, 44, 52, 60, 37, 45, 53,
    61, 22, 30, 7, 15, 23, 31, 38, 46, 54, 62, 39, 47, 55, 63,
];
const INTRA: [i32; 64] = [
    8, 16, 19, 22, 26, 27, 29, 34, 16, 16, 22, 24, 27, 29, 34, 37, 19, 22, 26, 27, 29, 34, 34, 38,
    22, 22, 26, 27, 29, 34, 37, 40, 22, 26, 27, 29, 32, 35, 40, 48, 26, 27, 29, 32, 35, 40, 48, 58,
    26, 27, 29, 34, 38, 46, 56, 69, 27, 29, 35, 38, 46, 56, 69, 83,
];
const NON_LINEAR: [i32; 32] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 12, 14, 16, 18, 20, 22, 24, 28, 32, 36, 40, 44, 48, 52, 56, 64,
    72, 80, 88, 96, 104, 112,
];

pub(super) struct Matrices {
    intra: [i32; 64],
    predicted: [i32; 64],
}

impl Default for Matrices {
    fn default() -> Self {
        Self {
            intra: INTRA,
            predicted: [16; 64],
        }
    }
}

impl Matrices {
    pub fn read(&mut self, bits: &mut Bits<'_>) -> Result<()> {
        *self = Self::default();
        for matrix in [&mut self.intra, &mut self.predicted] {
            if bits.flag()? {
                for index in SCAN {
                    matrix[index] = bits.get(8)? as i32;
                }
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct Entry {
    symbol: u16,
    length: u8,
}

const END: u16 = 0;
const ESCAPE: u16 = 0xffff;

// Table B.15 assigns different short codes from the MDEC/B.14 table.
// Codes with seven or more leading zeroes use the same long groups.
const ONE: &[(u16, u32, u32, &[u16])] = &[
    (0b10, 2, 0, &[1]),
    (0b010, 3, 0, &[0x401]),
    (0b110, 3, 0, &[2]),
    (0b0111, 4, 0, &[3]),
    (0b00101, 5, 0, &[0x801]),
    (0b0011, 4, 1, &[0x402, 0xc01]),
    (0b1110, 4, 1, &[4, 5]),
    (0b0001, 4, 2, &[7, 6, 0x1001, 0x1401]),
    (0b00001, 5, 2, &[0x1c01, 0x2001, 0x1801, 0x802]),
    (0b11110, 5, 2, &[0x2401, 0x403, 0x2801, 8]),
    (0b1111100, 7, 0, &[9]),
    (
        0b00100,
        5,
        3,
        &[0x405, 0x2c01, 11, 10, 0x3401, 0x3001, 0xc02, 0x404],
    ),
    (0b1111101, 7, 1, &[12, 13]),
    (0b111111, 6, 2, &[0x803, 0x1002, 14, 15]),
    (0b00000010, 8, 1, &[0x1402, 0x3801]),
    (0b000000111, 9, 0, &[0x3c01]),
    (0b000000110, 9, 1, &[0x804, 0x4001]),
];

static CODES: LazyLock<[[Entry; 1024]; 2]> = LazyLock::new(|| {
    let mut codes = [[Entry {
        symbol: 0,
        length: 0,
    }; 1024]; 2];
    for (format, groups) in [AC, ONE].into_iter().enumerate() {
        let mut set = |prefix: usize, length: u32, symbol| {
            let run = 1 << (10 - length);
            codes[format][prefix * run..(prefix + 1) * run].fill(Entry {
                symbol,
                length: length as u8,
            });
        };
        if format == 0 {
            set(2, 2, END);
        } else {
            set(6, 4, END);
        }
        set(1, 6, ESCAPE);
        for &(prefix, bits, suffix, symbols) in groups {
            if bits + suffix > 10 {
                continue;
            }
            for (index, &code) in symbols.iter().enumerate() {
                set((usize::from(prefix) << suffix) + index, bits + suffix, code);
            }
        }
    }
    codes
});

fn dc(bits: &mut Bits<'_>, chroma: bool) -> Result<i32> {
    let (size, length) = if chroma {
        let prefix = bits.peek(2);
        if prefix < 3 {
            (prefix, 2)
        } else {
            let ones = (bits.peek(10) << (usize::BITS - 10)).leading_ones() as usize;
            (ones + 1, (ones + 1).min(10))
        }
    } else {
        match bits.peek(3) {
            0 | 1 => (1, 2),
            2 | 3 => (2, 2),
            4 => (0, 3),
            5 => (3, 3),
            6 => (4, 3),
            _ => {
                let ones = (bits.peek(9) << (usize::BITS - 9)).leading_ones() as usize;
                (ones + 2, (ones + 1).min(9))
            }
        }
    };
    bits.skip(length)?;
    if size == 0 {
        return Ok(0);
    }
    let raw = bits.get(size)? as i32;
    Ok(if raw < 1 << (size - 1) {
        raw + 1 - (1 << size)
    } else {
        raw
    })
}

fn coefficient(bits: &mut Bits<'_>, one: bool) -> Result<Option<(usize, i32)>> {
    let prefix = bits.peek(16);
    let Entry { symbol, length } = if prefix >= 512 {
        CODES[usize::from(one)][prefix >> 6]
    } else {
        let zeroes = (prefix as u16).leading_zeros() as usize;
        if zeroes > 11 {
            return Err("Invalid MPEG-2 AC prefix".into());
        }
        let length = zeroes + 5;
        let suffix = (prefix >> (16 - length)) & 15;
        Entry {
            symbol: AC[zeroes + 2].3[suffix],
            length: length as u8,
        }
    };
    if length == 0 {
        return Err("Invalid MPEG-2 AC code".into());
    }
    bits.skip(usize::from(length))?;
    match symbol {
        END => Ok(None),
        ESCAPE => {
            let run = bits.get(6)?;
            let signed = ((bits.get(12)? as i32) << 20) >> 20;
            Ok(Some((run, signed)))
        }
        _ => {
            let amplitude = i32::from(symbol & 1023);
            Ok(Some((
                usize::from(symbol >> 10),
                if bits.flag()? { -amplitude } else { amplitude },
            )))
        }
    }
}

#[derive(Default)]
pub(super) struct Coding {
    pub precision: u8,
    pub alternate: bool,
    pub nonlinear: bool,
    pub intra_vlc: bool,
}

impl Coding {
    pub fn reset_dc(&self) -> [i32; 3] {
        [128 << self.precision; 3]
    }

    pub fn scale(&self, bits: &mut Bits<'_>) -> Result<i32> {
        let code = bits.get(5)?;
        Ok(if self.nonlinear {
            NON_LINEAR[code]
        } else {
            2 * code as i32
        })
    }

    pub fn block(
        &self,
        bits: &mut Bits<'_>,
        matrices: &Matrices,
        scale: i32,
        intra: bool,
        channel: usize,
        dc_values: &mut [i32; 3],
    ) -> Result<[i32; 64]> {
        let scan = if self.alternate { &ALTERNATE } else { &SCAN };
        let matrix = if intra {
            &matrices.intra
        } else {
            &matrices.predicted
        };
        let mut index = 0;
        let mut values = [0; 64];
        let mut parity = 0;
        if intra {
            let level = &mut dc_values[channel];
            *level += dc(bits, channel != 0)?;
            values[0] = (*level << (3 - self.precision)).clamp(-2048, 2047);
            parity = values[0];
            index = 1;
        }
        loop {
            let (run, level) = if index == 0 && bits.peek(1) == 1 {
                (0, if bits.get(2)? == 2 { 1 } else { -1 })
            } else if let Some(code) = coefficient(bits, intra && self.intra_vlc)? {
                code
            } else {
                break;
            };
            index += run;
            let &slot = scan.get(index).ok_or("MPEG-2 AC run exceeds block")?;
            let q = 2 * level + if intra { 0 } else { level.signum() };
            let value = ((q * scale * matrix[slot]) / 32).clamp(-2048, 2047);
            values[slot] = value;
            parity ^= value;
            index += 1;
        }
        values[63] ^= (parity & 1) ^ 1;
        Ok(idct(&values))
    }
}

// Each kernel computes four even terms and four odd terms from the eight
// cosine bases. Paired outputs share the even part and negate the odd part.
fn axis(x: [f32; 8]) -> [f32; 8] {
    const C: [f32; 8] = [
        0.35355338, 0.49039263, 0.46193975, 0.4157348, 0.35355338, 0.27778512, 0.19134171,
        0.09754516,
    ];
    let a = C[0] * (x[0] + x[4]);
    let b = C[0] * (x[0] - x[4]);
    let c = x[2] * C[2] + x[6] * C[6];
    let d = x[2] * C[6] - x[6] * C[2];
    let e = x[1] * C[1] + x[3] * C[3] + x[5] * C[5] + x[7] * C[7];
    let f = x[1] * C[3] - x[3] * C[7] - x[5] * C[1] - x[7] * C[5];
    let g = x[1] * C[5] - x[3] * C[1] + x[5] * C[7] + x[7] * C[3];
    let h = x[1] * C[7] - x[3] * C[5] + x[5] * C[3] - x[7] * C[1];
    [
        a + c + e,
        b + d + f,
        b - d + g,
        a - c + h,
        a - c - h,
        b - d - g,
        b + d - f,
        a + c - e,
    ]
}

fn idct(values: &[i32; 64]) -> [i32; 64] {
    let mut rows = [[0.; 8]; 8];
    for (row, input) in rows.iter_mut().zip(values.chunks_exact(8)) {
        if input.iter().any(|&v| v != 0) {
            *row = axis(std::array::from_fn(|i| input[i] as f32));
        }
    }
    let mut output = [0; 64];
    for x in 0..8 {
        let col = axis(std::array::from_fn(|i| rows[i][x]));
        for (y, value) in col.into_iter().enumerate() {
            output[x + y * 8] = value.round() as i32;
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idct_matches_the_definition_for_mixed_frequencies() {
        let coeff = std::array::from_fn(|i| 60 - (57 * i % 128) as i32);
        let decoded = idct(&coeff);
        let basis = |x: usize, k: usize| {
            let angle = std::f64::consts::PI * ((2 * x + 1) * k) as f64 / 16.;
            angle.cos()
                * if k == 0 {
                    std::f64::consts::FRAC_1_SQRT_2
                } else {
                    1.
                }
        };
        for (i, &value) in decoded.iter().enumerate() {
            let exact = coeff
                .iter()
                .enumerate()
                .map(|(k, &v)| f64::from(v) * basis(i % 8, k % 8) * basis(i / 8, k / 8))
                .sum::<f64>()
                / 4.;
            assert!((exact - f64::from(value)).abs() <= 0.501);
        }
    }
}
