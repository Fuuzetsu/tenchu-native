use std::f32::consts::{PI, TAU};

pub(crate) fn wrap(mut angle: f32) -> f32 {
    if angle.is_finite() {
        while angle > PI {
            angle -= TAU;
        }
        while angle < -PI {
            angle += TAU;
        }
    }
    angle
}

pub(crate) type Matrix = [[f32; 4]; 4];

pub(crate) fn transform(m: &Matrix, [x, y, z, w]: [f32; 4]) -> [f32; 4] {
    std::array::from_fn(|i| x * m[0][i] + y * m[1][i] + z * m[2][i] + w * m[3][i])
}

// Match the scalar D3DX adapter's cofactor order, including intermediate rounding.
pub(crate) fn inverse(m: &Matrix) -> Option<Matrix> {
    let mut adj = [[0.; 4]; 4];
    for i in 0..4 {
        let a = (i + 1) % 4;
        let b = (i + 2) % 4;
        let c = (i + 3) % 4;
        for (j, row) in adj.iter_mut().enumerate() {
            let x = (j + 1) % 4;
            let y = (j + 2) % 4;
            let z = (j + 3) % 4;
            let term = m[a][x] * (m[b][y] * m[c][z] - m[b][z] * m[c][y])
                - m[a][y] * (m[b][x] * m[c][z] - m[b][z] * m[c][x])
                + m[a][z] * (m[b][x] * m[c][y] - m[b][y] * m[c][x]);
            row[i] = if (i + j) & 1 != 0 { -term } else { term };
        }
    }
    let mut determinant = 0.;
    for (a, b) in m[0].iter().zip(&adj) {
        determinant += a * b[0];
    }
    if determinant == 0. {
        return None;
    }
    let factor = 1. / determinant;
    for v in adj.iter_mut().flatten() {
        *v *= factor;
    }
    Some(adj)
}

pub(crate) const IDENTITY: Matrix = [
    [1., 0., 0., 0.],
    [0., 1., 0., 0.],
    [0., 0., 1., 0.],
    [0., 0., 0., 1.],
];

pub(crate) fn rotation_y(angle: f32) -> Matrix {
    let (s, c) = (angle.sin(), angle.cos());
    [[c, 0., -s, 0.], IDENTITY[1], [s, 0., c, 0.], IDENTITY[3]]
}

pub(crate) fn multiply(a: Matrix, b: Matrix) -> Matrix {
    a.map(|row| transform(&b, row))
}

pub(crate) fn rotation_x(angle: f32) -> Matrix {
    let (s, c) = (angle.sin(), angle.cos());
    [IDENTITY[0], [0., c, s, 0.], [0., -s, c, 0.], IDENTITY[3]]
}

pub(crate) fn rotation_z(angle: f32) -> Matrix {
    let (s, c) = (angle.sin(), angle.cos());
    [[c, s, 0., 0.], [-s, c, 0., 0.], IDENTITY[2], IDENTITY[3]]
}

pub(crate) fn pitch_yaw(pitch: f32, yaw: f32) -> Matrix {
    multiply(multiply(IDENTITY, rotation_x(pitch)), rotation_y(yaw))
}

pub(crate) fn rotation(angles: glam::Vec3) -> Matrix {
    multiply(
        multiply(rotation_z(angles.z), rotation_x(angles.x)),
        rotation_y(angles.y),
    )
}
