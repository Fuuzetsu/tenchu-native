use super::{Bounds, Hit, Scene, Vec3, Vector, plane_side, xyz};

pub(super) struct Push<'a> {
    pub groups: u32,
    pub contacts: i16,
    pub last: Option<Hit<'a>>,
}

impl Scene {
    pub(super) fn push(
        &self,
        point: Vector,
        radius: f32,
        body_radius: f32,
        mask: u32,
        exclude: u32,
    ) -> Push<'_> {
        let mut center = xyz(point);
        let mut bounds = Bounds {
            min: center - Vec3::splat(radius) - Vec3::splat(body_radius),
            max: center + Vec3::splat(radius) + Vec3::splat(body_radius),
        };
        let mut push = Push {
            groups: 0,
            contacts: 0,
            last: None,
        };
        for group in &self.groups {
            if group.disabled || !group.bounds.overlaps(bounds) {
                continue;
            }
            let mut count = 0i16;
            for (index, t) in group.triangles.iter().enumerate() {
                if t.a[3] == 0.0 {
                    break;
                }
                if t.flags() & mask == 0 || t.flags() & exclude != 0 {
                    continue;
                }
                let (a, b, c) = (xyz(t.a), xyz(t.b), xyz(t.c));
                if !(a.max(b).max(c).cmpgt(bounds.min).all()
                    && a.min(b).min(c).cmplt(bounds.max).all())
                {
                    continue;
                }
                let n = xyz(t.normal);
                let start = center - n;
                if plane_side(start, a, n) == 16 {
                    continue;
                }
                let projection = n.dot(start) + -n.dot(a);
                let denominator = n.dot(n);
                let distance = if denominator == 0.0 {
                    -1.0
                } else {
                    -(projection / denominator)
                };
                if radius > distance && t.contains(n * distance + start, -800.0) {
                    let delta = n * -(radius - distance);
                    center += delta;
                    bounds.min += delta;
                    bounds.max += delta;
                    count = count.wrapping_add(1);
                    push.last = Some(Hit {
                        point: center.extend(1.0).to_array(),
                        distance,
                        triangle: t,
                        index,
                        offset: group.offset + (index as u32 + 1) * 80,
                    });
                }
            }
            if count != 0 {
                push.groups += 1;
                push.contacts = count;
            }
        }
        push
    }
}
