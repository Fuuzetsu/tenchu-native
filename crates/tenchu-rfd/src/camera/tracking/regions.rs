use super::*;
use std::f32::consts::{FRAC_PI_2, PI};
use tenchu_assets::darkness::camera::Region;

fn boundary(start: Point, end: Point, subject: Point, mid: Point) -> f32 {
    let plane = |p: Point| Vec3::new(p[0], 0., p[2]);
    let a = plane(start);
    let edge = plane(end) - a;
    let normal = |v| normalize(edge.cross(edge.cross(plane(v) - a)));
    let n = normal(subject);
    let amount = n.dot(a - plane(subject));
    if n.dot(normal(mid)) < 0. {
        -amount
    } else {
        amount
    }
}

fn rail(region: &Region, subject: Point) -> [Point; 2] {
    let mid = point((xyz(region.eye) + xyz(region.end_eye)) * 0.5);
    let near = boundary(region.eye, region.target, subject, mid).max(0.);
    let far = boundary(region.end_eye, region.end_target, subject, mid).max(0.);
    let blend = near / (near + far);
    let at = |start: Point, end: Point| {
        let path = xyz(end) - xyz(start);
        (normalize(path) * (path.length() * blend) + xyz(start))
            .extend(0.)
            .to_array()
    };
    [
        at(region.eye, region.end_eye),
        at(region.target, region.end_target),
    ]
}

pub(super) fn tangent(mut x: f32) -> f32 {
    let index = (x / FRAC_PI_2 + if x >= 0. { 0.5 } else { -0.5 }) as i32;
    // The Xbox routine subtracts the integer index itself during reduction.
    x = x - index as f32 + index as f32 * 4.454455e-6;
    let mut tail = 0.;
    for n in (3..=19).rev().step_by(2) {
        tail = (x * x) / (n as f32 - tail);
    }
    let tan = x / (1. - tail);
    if index & 1 == 0 {
        tan
    } else if tan == 0. {
        0.
    } else {
        -1. / tan
    }
}

impl Control {
    pub(super) fn region_view(&mut self, f: &mut Frame<'_, '_>, reset: bool) -> Result<()> {
        self.transition = 0;
        self.anchor = self.subject;
        if self.buttons & WHITE != 0 && !self.locked(f) || matches!(self.mode, 36..=42) {
            self.current = self.heading;
            self.base = f.profile.offsets[f.profile.modes[self.mode as usize].offset];
        }
        if self.special(f)? {
            return Ok(());
        }
        let (regions, miss) = f.cameras.regions(f.t.stage as usize, f.t.zone as usize)?;
        let [x, _, z, _] = self.subject;
        self.changed = 0;
        let r = if let Some((index, r)) = regions
            .iter()
            .enumerate()
            .find(|(_, r)| x >= r.min[0] && x <= r.max[0] && z >= r.min[2] && z <= r.max[2])
        {
            if self.region != index as i8 {
                self.changed = 1;
                self.region = index as i8;
            }
            r
        } else {
            self.region = -1;
            miss
        };
        let [eye, target] = if matches!(r.motion, 0 | 3) {
            let [mut eye, mut target] = if r.motion == 0 {
                [point(xyz(r.eye)), point(xyz(r.target))]
            } else {
                rail(r, self.subject)
            };
            if r.eye[3] != 1. {
                target = along(eye, target, r.eye[3]);
                target[3] = 0.;
                eye[3] = 1.;
            }
            [eye, target]
        } else {
            let mut target = self.subject;
            target[1] += self.base[1] * 0.5;
            f.ram.write(f.t.position, bytes_of(&target))?;
            let mut eye = r.eye;
            if eye[3] != 1. {
                eye = along(target, eye, xyz(eye).distance(xyz(target)).min(eye[3]));
            }
            [eye, target]
        };
        self.region_heading = 0.017453292 * r.max[3];
        let focal = 224. / tangent(math::wrap(r.min[3] / 2. / 180. * PI));
        f.ram.write(self.camera + 80, bytes_of(&focal))?;
        let mut cut = r.motion == 0 || matches!(r.motion, 2 | 3) && self.changed != 0;
        if !cut {
            let previous = heading(self.eye, self.target);
            self.current = heading(eye, target);
            cut = math::wrap(previous - self.current).abs() > 2.0943952 || reset;
        }
        if cut {
            self.eye = eye;
            self.target = target;
        } else {
            self.approach([eye, target], f.rate(r.target[3]), false);
        }
        self.display(f, self.eye)
    }
}
