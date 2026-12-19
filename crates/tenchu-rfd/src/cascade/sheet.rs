use super::{Source, View};
use crate::{effects::Material, random::Random};
use glam::Vec3;

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Sheet {
    source: Source,
    rows: Vec<[Vec3; 3]>,
    scroll: f32,
    pub buffer: u32,
}

pub(super) fn drift(velocity: &mut Vec3) {
    velocity.y += 0.1;
    velocity.x *= 0.95;
    velocity.z *= 0.95;
}

impl Source {
    pub(super) fn landing(self) -> Vec3 {
        let mut remaining = self.height;
        let mut v = self.flow;
        let mut delta = Vec3::new(0., self.height - 1., 0.);
        for _ in 0..100 {
            delta.x += v.x;
            delta.z += v.z;
            v.x *= 0.95;
            v.z *= 0.95;
            if v.x.abs() < 0.01 && v.z.abs() < 0.01 {
                break;
            }
            remaining -= v.y;
            v.y += 0.1;
            if remaining <= 0. {
                break;
            }
        }
        self.origin + delta
    }

    pub(super) fn rows(self) -> usize {
        let mut speed = self.flow.y;
        let mut remaining = self.height;
        let mut i = 2;
        while i < 100 {
            speed += 0.1;
            remaining -= speed;
            if remaining <= 0. {
                break;
            }
            i += 1;
        }
        i / 5 + 2
    }
}

impl Sheet {
    pub(super) fn new(source: Source) -> Self {
        Self {
            source,
            rows: Vec::new(),
            scroll: 0.,
            buffer: 0,
        }
    }

    pub(super) fn reserve(&self) -> u32 {
        self.source.rows() as u32 * 3 * 16
    }

    pub(super) fn tick(&mut self, rng: &mut Random) {
        if !self.rows.is_empty() {
            self.scroll -= rng.unit() * 0.5 + 1.2;
            // The wrap threshold really is 128, not zero.
            if self.scroll <= 128. {
                self.scroll += 128.;
            }
            return;
        }
        let Source {
            origin, mut flow, ..
        } = self.source;
        let mut z = flow.z * 0.2;
        let mut x = flow.x * 0.2;
        let mut row = [
            origin + Vec3::new(-z, 0., x),
            origin + Vec3::new(z, 0., -x),
            origin + Vec3::new(x, 0., z),
        ];
        self.rows.push(row);
        let last = self.source.rows() * 5 - 1;
        for sample in 1..=last {
            drift(&mut flow);
            z *= 0.95;
            x *= 0.95;
            for point in &mut row {
                *point += flow;
            }
            row[0].x -= z;
            row[0].z += x;
            row[1].x += z;
            row[1].z -= x;
            row[2].x -= x;
            row[2].z -= z;
            if sample == last {
                *self.rows.last_mut().unwrap() = row;
            } else if sample % 5 == 0 {
                self.rows.push(row);
            }
        }
        self.scroll = rng.unit() * 128.;
    }

    pub(super) fn draw(&self, view: &mut View) {
        for (index, rows) in self.rows.windows(2).enumerate() {
            let t = self.scroll / 128. + (index % 5) as f32 * 0.1;
            let mut start = t * 0.5;
            let mut end = (t + 0.1) * 0.5;
            while start > 0.5 {
                start -= 0.5;
            }
            while end > 0.5 {
                end -= 0.5;
            }
            for (left, right) in [(0, 1), (2, 0), (2, 1)] {
                let points = [rows[0][left], rows[0][right], rows[1][left], rows[1][right]]
                    .map(|p| Vec3::new(p.x, -p.y, p.z));
                let Some(depth) = view.quad_depth(points) else {
                    continue;
                };
                let color = if left == 0 {
                    [0x50666678; 4]
                } else {
                    [0x00666678, 0x78666678, 0x00666678, 0x78666678]
                };
                let mut submit = |points, a, b| {
                    view.world_quad(
                        depth,
                        Material::Add(4),
                        points,
                        [[0., a], [0.25, a], [0., b], [0.25, b]],
                        color,
                    );
                };
                if start > end {
                    let width = (0.5 - start) + end;
                    let factor = (width - end) / width;
                    let [a, b, c, d] = points;
                    let l = (c - a) * factor + a;
                    let r = (d - b) * factor + b;
                    submit([a, b, l, r], start, 0.495);
                    submit([l, r, c, d], 0.005, end);
                } else {
                    submit(points, start, end);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_sample_extends_below_the_pool_and_scroll_wraps_above_one_repeat() {
        let source = Source::placements(4, false)[0];
        let mut sheet = Sheet::new(source);
        let mut rng = Random(0);
        sheet.tick(&mut rng);
        assert_eq!(sheet.rows.len(), 15);
        assert_eq!(sheet.rows[13][0].y, -5370.5);
        assert_eq!(sheet.rows[14][0].y, -5127.5);
        sheet.scroll = 64.;
        sheet.tick(&mut rng);
        assert!((190.0..191.).contains(&sheet.scroll));
    }
}
