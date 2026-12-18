//! Scalar operations in the original row-vector convention.
use super::Matrix;

pub(super) type Quaternion = [f32; 4];

pub(super) fn multiply([x, y, z, w]: Quaternion, [a, b, c, d]: Quaternion) -> Quaternion {
    [
        d * x + a * w + b * z - c * y,
        d * y - a * z + b * w + c * x,
        d * z + a * y - b * x + c * w,
        d * w - a * x - b * y - c * z,
    ]
}

pub(crate) fn matrix([x, y, z, w]: Quaternion) -> Matrix {
    [
        [
            1. - 2. * (y * y + z * z),
            2. * (x * y + w * z),
            2. * (x * z - w * y),
            0.,
        ],
        [
            2. * (x * y - w * z),
            1. - 2. * (x * x + z * z),
            2. * (y * z + w * x),
            0.,
        ],
        [
            2. * (x * z + w * y),
            2. * (y * z - w * x),
            1. - 2. * (x * x + y * y),
            0.,
        ],
        [0., 0., 0., 1.],
    ]
}

pub(crate) fn from_matrix(m: Matrix) -> Quaternion {
    let trace = m[0][0] + m[1][1] + m[2][2];
    if trace > 0. {
        let s = (1. + trace).sqrt();
        let scale = 0.5 / s;
        return [
            (m[1][2] - m[2][1]) * scale,
            (m[2][0] - m[0][2]) * scale,
            (m[0][1] - m[1][0]) * scale,
            s * 0.5,
        ];
    }
    let mut i = usize::from(m[1][1] > m[0][0]);
    if m[2][2] > m[i][i] {
        i = 2;
    }
    let j = (i + 1) % 3;
    let k = (i + 2) % 3;
    let s = (m[i][i] - m[j][j] - m[k][k] + 1.).sqrt();
    let scale = 0.5 / s;
    let mut q = [0.; 4];
    q[i] = 0.5 * s;
    q[3] = (m[j][k] - m[k][j]) * scale;
    q[j] = (m[i][j] + m[j][i]) * scale;
    q[k] = (m[i][k] + m[k][i]) * scale;
    q
}

pub(super) fn slerp(a: Quaternion, b: Quaternion, t: f32) -> Quaternion {
    let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let sign = if dot < 0. { -1. } else { 1. };
    let mut u = 1. - t;
    let mut v = t;
    if 1. - dot * sign > 0.001 {
        let angle = (dot * sign).acos();
        let scale = 1. / angle.sin();
        u = (u * angle).sin() * scale;
        v = (v * angle).sin() * scale;
    }
    v *= sign;
    std::array::from_fn(|i| u * a[i] + v * b[i])
}

#[test]
fn antipodal_keys_turn_along_the_short_arc_and_keep_the_first_sign() {
    let q = [-0.5, 0.5, 0.5, -0.5];
    assert_eq!(slerp(q, q.map(|n| -n), 0.75), q);
    assert_eq!(from_matrix(matrix([0., 0., 1., 0.])), [0., 0., 1., 0.]);
}
