use crate::{effects::Point, math::wrap};
use tenchu_assets::darkness::sky::Preset;

pub(super) fn argb([r, g, b, a]: [u8; 4]) -> u32 {
    u32::from_le_bytes([b, g, r, a])
}

fn grid_color(preset: &Preset, x: i32, y: i32) -> [u8; 4] {
    std::array::from_fn(|i| {
        let inner = i32::from(preset.inner[i]);
        let outer = i32::from(preset.outer[i]);
        let step = (outer - inner) / 4;
        let sample = |pos: i32| match pos {
            0..4 => outer - step * pos,
            8 => outer,
            _ => inner + step * (pos - 4),
        };
        (if step > 0 {
            sample(y).max(sample(x))
        } else {
            sample(y).min(sample(x))
        }) as u8
    })
}

fn shade(colors: [[u8; 4]; 4], x: i32, y: i32, divisions: i32) -> u32 {
    // Each interpolation truncates its step before multiplying it by the
    // coordinate. The very last sample always uses the far endpoint.
    let mix = |a: u8, b: u8, t: i32| {
        if t == divisions {
            b
        } else {
            let step = (i32::from(b) - i32::from(a)) / divisions;
            (i32::from(a) + step * t) as u8
        }
    };
    argb(std::array::from_fn(|i| {
        let top = mix(colors[0][i], colors[1][i], x);
        let bottom = mix(colors[2][i], colors[3][i], x);
        mix(top, bottom, y)
    }))
}

fn grid_point(x: i32, z: i32) -> [f32; 3] {
    let angle = |i: i32| wrap((180. - 180. / 8. * i as f32) * 0.017453292);
    let a = angle(x);
    let b = angle(z);
    [
        a.cos() * 400.,
        400. * 0.22 * a.sin() * -b.sin(),
        b.cos() * 400.,
    ]
}

const CORNERS: [(i32, i32); 4] = [(0, 0), (1, 0), (0, 1), (1, 1)];

fn cell(points: &mut Vec<Point>, preset: &Preset, col: i32, row: i32) {
    let [[x0, y0, z0], [x1, y1, _], [_, y2, z2], [_, y3, _]] =
        CORNERS.map(|(x, y)| grid_point(col + x, row + y));
    let colors = CORNERS.map(|(x, y)| grid_color(preset, col + x, row + y));
    let n = match col.min(7 - col).min(row).min(7 - row) {
        0 => 1,
        1 => 2,
        _ => 4,
    };
    let [width, height] = preset.repeat.map(|count| count * 256 / 8);
    let (du, dv) = (width / n, height / n);
    let (u, v) = (width * col % 256, height * row % 256);
    let dx = (x1 - x0) / n as f32;
    let dz = (z2 - z0) / n as f32;
    let near = (y1 - y0) / n as f32;
    let far = (y3 - y2) / n as f32;
    let rise = y2 - y0;
    let mut z = [z0, z0 + dz];
    for j in 0..n {
        if j + 1 == n {
            z[1] = z2;
        }
        let mut x = [x0, x0 + dx];
        for i in 0..n {
            if i + 1 == n {
                x[1] = x1;
            }
            for (a, b) in [(0, 0), (1, 0), (1, 1), (0, 1)] {
                let s = i + a;
                let t = j + b;
                let column = s as f32;
                let slope = (column * far + rise - column * near) / n as f32;
                let mut y = column * near + y0 + j as f32 * slope;
                if b == 1 {
                    y += slope;
                }
                points.push(Point {
                    position: [x[a as usize], -y, z[b as usize]],
                    color: shade(colors, s, t, n),
                    uv: [(u + s * du) as f32 / 256., (v + t * dv) as f32 / 256.],
                });
            }
            x[0] += dx;
            x[1] += dx;
        }
        z[0] += dz;
        z[1] += dz;
    }
}

fn rings(preset: &Preset) -> Vec<Point> {
    let mut vertices = Vec::with_capacity(700);
    let positions: [[f32; 3]; 180] = std::array::from_fn(|i| {
        let pitch = ((i / 20) as f32 * (85. / 9.) + 5.) * 0.017453292;
        let yaw = (i % 20) as f32 * 18. * 0.017453292;
        let radius = pitch.cos() * 400.;
        [yaw.cos() * radius, pitch.sin() * 400., yaw.sin() * radius]
    });
    let [width, height] = preset.repeat.map(|count| count * 256);
    let (du, dv) = (width / 20, height / 9);
    let color = |row| {
        argb(std::array::from_fn(|i| {
            let outer = i32::from(preset.outer[i]);
            let step = (i32::from(preset.inner[i]) - outer) / 8;
            (outer + step * row) as u8
        }))
    };
    let uv = |x: i32, y: i32| [x as f32 / width as f32 * 4., y as f32 / height as f32];
    for row in 0..8 {
        let v = (8 - row) * dv;
        for col in 0..20 {
            let u = du * col;
            for (a, b) in [(0, 1), (1, 1), (1, 0), (0, 0)] {
                vertices.push(Point {
                    position: positions[((row + b) * 20 + (col + a) % 20) as usize],
                    color: color(row + b),
                    uv: uv(u + a * du, v + (1 - b) * dv),
                });
            }
        }
    }
    for col in 0..20 {
        let u = du * col as i32;
        for (position, uv) in [
            ([0., 400., 0.], uv(256, 0)),
            (positions[160 + col], uv(u, dv)),
            (positions[160 + (col + 1) % 20], uv(u + du, dv)),
        ] {
            vertices.push(Point {
                position,
                color: argb(preset.inner),
                uv,
            });
        }
    }
    vertices
}

pub(super) fn build(preset: &Preset) -> Vec<Point> {
    if preset.flags & 0x40 != 0 {
        return rings(preset);
    }
    let mut points = Vec::with_capacity(364 * 4);
    for row in 0..8 {
        for col in 0..8 {
            cell(&mut points, preset, col, row);
        }
    }
    points
}
