//! Stage ground queries. Y increases downwards and grid rows run toward -Z.
use crate::math::normalized;
use glam::Vec3;
use tenchu_assets::kurenai::{GroundBank, Stage};

pub struct Ground<'a> {
    episode: u8,
    banks: &'a [GroundBank],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Height {
    pub y: f32,
    /// The source leaves the caller's attribute untouched on steep cells and misses.
    pub attribute: Option<i8>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quad {
    pub vertices: [Vec3; 4],
    pub attribute: i8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Altitude {
    pub height: Height,
    pub steep_normal: Option<Vec3>,
}

fn triangle_height(position: Vec3, [a, b, c]: [Vec3; 3]) -> f32 {
    let ac = a - c;
    let bc = b - c;
    let determinant = ac.z * bc.x - ac.x * bc.z;
    if determinant == 0.0 {
        position.y
    } else {
        -(((position.x - c.x) * (ac.y * bc.z - ac.z * bc.y)
            + (position.z - c.z) * (ac.x * bc.y - ac.y * bc.x))
            / determinant
            - c.y)
    }
}

struct Cell<'a> {
    bank: &'a GroundBank,
    local: Vec3,
    x: i32,
    z: i32,
}

fn bank_index(episode: u8, position: Vec3, rain: bool) -> usize {
    let Vec3 { x, z, .. } = position;
    match episode {
        3 | 4 if x <= 11000.0 && z >= -6300.0 => 1,
        7 | 8 if x >= 10700.0 => 3,
        7 | 8 if x <= 4450.0 && z <= -5000.0 => 1,
        7 | 8 if z > -5150.0 => 2,
        13 | 14 if rain => 1,
        15..=17 if x >= 19000.0 => 1,
        16 | 17 if x >= 9000.0 => 2,
        _ => 0,
    }
}

impl<'a> Ground<'a> {
    pub fn new(stage: &'a Stage) -> Self {
        Self {
            episode: stage.episode,
            banks: &stage.ground,
        }
    }

    fn locate(&self, mut local: Vec3, rain: bool) -> Cell<'a> {
        let bank = &self.banks[bank_index(self.episode, local, rain)];
        local.x -= bank.origin[0];
        local.z -= bank.origin[1];
        // Conversion precedes the range check, including the negative fringe.
        let x = (local.x / bank.spacing) as i32;
        let z = (-(local.z / bank.spacing)) as i32;
        Cell { bank, local, x, z }
    }

    pub fn height(&self, position: Vec3) -> Height {
        self.sample(position, false)
    }

    pub fn rain_height(&self, position: Vec3) -> Height {
        self.sample(position, true)
    }

    fn sample(&self, position: Vec3, rain: bool) -> Height {
        let cell = self.locate(position, rain);
        let Some(([a, b, c], attribute)) = cell.triangle(false) else {
            return Height {
                y: 1.0,
                attribute: None,
            };
        };
        let high = a.y.max(b.y).max(c.y);
        let low = a.y.min(b.y).min(c.y);
        if high - low >= 100.0 {
            return Height {
                y: high,
                attribute: None,
            };
        }
        Height {
            y: triangle_height(cell.local, [a, b, c]),
            attribute: Some(attribute),
        }
    }

    pub(crate) fn grid_size(&self) -> f32 {
        // Each ground bank load overwrites the same global.
        self.banks.last().unwrap().spacing
    }

    pub fn player_altitude(&self, position: Vec3) -> Altitude {
        let Some(quad) = self.quad(position) else {
            return Altitude {
                height: Height {
                    y: 1.0,
                    attribute: None,
                },
                steep_normal: None,
            };
        };
        let (minimum, maximum) = quad.extents();
        let [a, b, c, _] = quad.vertices;
        let (face, steep_normal) = match quad.steep_face(position.y, self.grid_size()) {
            Some((face, normal)) => (face, Some(normal)),
            None => ([a, b, c], None),
        };
        Altitude {
            height: Height {
                y: triangle_height(position, face).clamp(minimum, maximum),
                attribute: Some(quad.attribute),
            },
            steep_normal,
        }
    }

    pub fn player_eyes(&self, origin: Vec3, direction: Vec3, distance: f32) -> (bool, Vec3) {
        let size = self.grid_size();
        let step = direction * size;
        let mut p = origin;
        for _ in 0..=(distance / size) as i32 {
            if self.height(p).y <= p.y {
                return (true, p);
            }
            p += step;
        }
        (false, p)
    }

    pub fn triangle(&self, position: Vec3) -> Option<[Vec3; 3]> {
        self.locate(position, false).triangle(true).map(|v| v.0)
    }

    pub fn quad(&self, position: Vec3) -> Option<Quad> {
        self.locate(position, false).quad()
    }
}

impl Cell<'_> {
    fn triangle(&self, world: bool) -> Option<([Vec3; 3], i8)> {
        let x = self.x as usize;
        let z = self.z as usize;
        let size = self.bank.spacing;
        let (a, _) = self.bank.vertex(x, z)?;
        let (b, _) = self.bank.vertex(x + 1, z)?;
        let (c, attribute) = self.bank.vertex(x, z + 1)?;
        let mut left = x as f32 * size;
        let mut top = -(z as f32 * size);
        if world {
            left += self.bank.origin[0];
            top += self.bank.origin[1];
        }
        Some((
            [
                Vec3::new(left, a, top),
                Vec3::new(left + size, b, top),
                Vec3::new(left, c, top - size),
            ],
            attribute,
        ))
    }

    fn quad(&self) -> Option<Quad> {
        let ([a, b, c], _) = self.triangle(true)?;
        // Four-vertex queries return the attribute of D, height queries that of C.
        let (d, attribute) = self.bank.vertex(self.x as usize + 1, self.z as usize + 1)?;
        Some(Quad {
            vertices: [a, b, c, Vec3::new(b.x, d, c.z)],
            attribute,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trace {
    Miss,
    Hit { position: Vec3, normal: Vec3 },
    Exit { position: Vec3, normal: Vec3 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Diagonal {
    Fixed,
    Adaptive,
}

impl Quad {
    pub(crate) fn extents(&self) -> (f32, f32) {
        let [a, b, c, d] = self.vertices.map(|v| v.y);
        (a.min(b).min(c).min(d), a.max(b).max(c).max(d))
    }

    pub(crate) fn steep_face(&self, y: f32, size: f32) -> Option<([Vec3; 3], Vec3)> {
        let [a, b, c, d] = self.vertices;
        let (minimum, maximum) = self.extents();
        let threshold = 1.72 * size;
        if y < minimum || minimum - maximum >= -threshold.max(60.0) {
            return None;
        }
        let mut face = [a, b, c];
        let isolated = |v: Vec3, l: Vec3, r: Vec3| {
            (l.y - v.y).abs() > threshold && (r.y - v.y).abs() > threshold
        };
        if isolated(b, a, d) {
            face = [b, a, d];
        } else if isolated(c, a, d) {
            face = [c, a, d];
        } else if isolated(d, b, c) {
            face = [d, b, c];
        }
        let [p, q, r] = face;
        let normal = (p - q).cross(r - q);
        Some((
            face,
            normalized(if normal.y > 0.0 { -normal } else { normal }),
        ))
    }

    fn overlaps(&self, low: f32, high: f32) -> bool {
        let (minimum, maximum) = self.extents();
        high >= minimum && low <= maximum
    }

    fn intersect(&self, from: Vec3, direction: Vec3, diagonal: Diagonal) -> Option<(Vec3, Vec3)> {
        let [a, b, c, d] = self.vertices;
        let alternate =
            diagonal == Diagonal::Adaptive && !(a.y < b.y && a.y < c.y || d.y < b.y && d.y < c.y);
        let (first, pivot, shared, last, side) = if alternate {
            (b, d, a, c, Vec3::new(1.0, 0.0, 1.0))
        } else {
            (a, b, c, d, Vec3::new(-1.0, 0.0, 1.0))
        };
        let edge = shared - pivot;
        for (point, axis, inward) in [
            (first, (first - pivot).cross(edge), side),
            (pivot, edge.cross(last - pivot), -side),
        ] {
            let normal = normalized(axis);
            let dot = direction.dot(normal);
            if dot > 0.0 {
                continue;
            }
            let distance = -(-normal.dot(point) + normal.dot(from));
            let p = from + direction * (distance / dot);
            if a.x - 20.0 < p.x
                && p.x < 20.0 + b.x
                && c.z - 20.0 < p.z
                && p.z < 20.0 + a.z
                && (p - pivot).dot(inward) >= 0.0
            {
                return Some((p, normal));
            }
        }
        None
    }
}

impl Ground<'_> {
    pub fn trace(&self, from: Vec3, to: Vec3, diagonal: Diagonal) -> Trace {
        let delta = to - from;
        let mut remaining = delta.length() + 20.0;
        let direction = normalized(delta);
        let step = direction * 20.0;
        let mut current = from;
        let low = from.min(to);
        let high = from.max(to);
        while remaining > 0.0 {
            let Some(quad) = self.quad(current) else {
                return Trace::Exit {
                    position: current,
                    normal: -direction,
                };
            };
            if quad.overlaps(current.y - step.y.abs(), current.y + step.y.abs())
                && let Some((position, normal)) = quad.intersect(from, direction, diagonal)
                && position.cmpge(low).all()
                && position.cmple(high).all()
            {
                return Trace::Hit { position, normal };
            }
            current += step;
            remaining -= 20.0;
        }
        Trace::Miss
    }

    pub fn ball_move(&self, position: Vec3, radius: f32, motion: Option<Vec3>) -> Option<Vec3> {
        let mut center = motion.map_or(position, |delta| position + delta);
        let mut low = center - Vec3::splat(radius);
        let mut high = center + Vec3::splat(radius);
        let steps = (((2.0 * radius) / 20.0) as i32).max(1);
        let mut previous = (-1, -1);
        let mut previous_column = -1;
        let mut corrected = false;
        for x in 0..=steps {
            let mut column = -1;
            for z in 0..=steps {
                let sample = Vec3::new(low.x + 20.0 * x as f32, low.y, low.z + 20.0 * z as f32);
                let cell = self.locate(sample, false);
                column = cell.x;
                let Some(quad) = cell.quad() else {
                    continue;
                };
                if previous_column == cell.x {
                    break;
                }
                if previous == (cell.x, cell.z) {
                    continue;
                }
                previous = (cell.x, cell.z);
                if !quad.overlaps(low.y, high.y) {
                    continue;
                }
                let [a, b, c, _] = quad.vertices;
                let normal = normalized((a - b).cross(c - b));
                if -10.0 < normal.dot(center - a) {
                    let distance = -normal.dot(a) + normal.dot(center);
                    let separation = distance / normal.length_squared();
                    if separation < radius {
                        let offset = normal * (radius - separation);
                        center += offset;
                        low += offset;
                        high += offset;
                        corrected = true;
                    }
                }
            }
            // The last sample's column survives a failed cell lookup too.
            previous_column = column;
        }
        corrected.then_some(center)
    }
}

#[cfg(test)]
mod tests;
