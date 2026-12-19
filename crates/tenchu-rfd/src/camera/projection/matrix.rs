//! The view routines use row reduction, independently of the D3DX
//! cofactor inverse used by rendering. A zero pivot can skip a column.
use super::{Matrix, math};
use std::f32::consts::FRAC_PI_4;

pub(super) fn reduce(input: Matrix) -> Matrix {
    let mut work = [[0.; 8]; 4];
    for (i, row) in work.iter_mut().enumerate() {
        row[..4].copy_from_slice(&input[i]);
        row[4 + i] = 1.;
    }
    let mut pivots = [None; 4];
    let mut col = 0;
    for (r, pivot) in pivots.iter_mut().enumerate() {
        let selected = loop {
            let mut best = r;
            for i in r + 1..4 {
                if work[i][col].abs() > work[best][col].abs() {
                    best = i;
                }
            }
            if work[best][col] != 0. || col >= 2 {
                break best;
            }
            col += 1;
        };
        let maximum = work[selected][col].abs();
        if maximum == 0. || maximum.is_nan() {
            break;
        }
        *pivot = Some(col);
        work.swap(r, selected);
        let factor = 1. / work[r][col];
        for v in &mut work[r] {
            *v *= factor;
        }
        work[r][col] = 1.;
        let row = work[r];
        for below in &mut work[r + 1..] {
            eliminate(below, row, col);
        }
        col += 1;
    }
    for r in (1..4).rev() {
        if let Some(col) = pivots[r] {
            let row = work[r];
            for above in &mut work[..r] {
                eliminate(above, row, col);
            }
        }
    }
    work.map(|row| [row[4], row[5], row[6], row[7]])
}

fn eliminate(values: &mut [f32; 8], pivot: [f32; 8], column: usize) {
    let factor = -values[column];
    for (v, p) in values.iter_mut().zip(pivot) {
        *v += factor * p;
    }
    values[column] = 0.;
}

pub(super) fn angles([right, up, forward, _]: Matrix) -> [f32; 4] {
    let plus = 1. + forward[0];
    let minus = 1. - forward[0];
    let (sin_sum, cos_sum, sin_diff, cos_diff) = if minus == 0. {
        (right[1], up[1], 0., 1.)
    } else if plus == 0. {
        (0., 1., -right[1], up[1])
    } else {
        (
            (up[2] + right[1]) / plus,
            (up[1] - right[2]) / plus,
            (up[2] - right[1]) / minus,
            (up[1] + right[2]) / minus,
        )
    };
    let sum = sin_sum.atan2(cos_sum);
    let diff = sin_diff.atan2(cos_diff);
    let x = math::wrap((sum + diff) / 2.);
    let z = math::wrap((sum - diff) / 2.);
    let divisor = if (FRAC_PI_4..=3. * FRAC_PI_4).contains(&z.abs()) {
        -up[0] / z.sin()
    } else {
        right[0] / z.cos()
    };
    [x, math::wrap(forward[0].atan2(divisor)), z, 1.]
}
