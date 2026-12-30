//! Retail HitCheck dispatch. Several pairings are order dependent.
use super::Hit;
use crate::math::normalized;
use glam::Vec3;

fn vertical(start: Vec3, end: Vec3, point: Vec3) -> Vec3 {
    let direction = end - start;
    direction.cross(direction.cross(point - start))
}

fn line_length(start: Vec3, end: Vec3, point: Vec3) -> f32 {
    normalized(vertical(start, end, point)).dot(start - point)
}

fn cross_point(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> Vec3 {
    let distance = line_length(a, b, c);
    c + normalized(d - c) * distance
}

fn y_range(base: f32, height: f32) -> (f32, f32) {
    let top = base + height;
    (base.min(top), base.max(top))
}

fn distance_xz(a: Vec3, b: Vec3) -> f32 {
    let v = a - b;
    v.x * v.x + v.z * v.z
}

fn within(delta: Vec3, extent: Vec3) -> bool {
    !delta.abs().cmpgt(extent).any()
}

fn overlaps(low: Vec3, high: Vec3, other_low: Vec3, other_high: Vec3) -> bool {
    low.cmple(other_high).all() && !high.cmplt(other_low).any()
}

fn box_vector(center: Vec3, extent: Vec3, start: Vec3, end: Vec3, radius: f32) -> bool {
    if !overlaps(
        center - extent,
        center + extent,
        start.min(end) - radius,
        start.max(end) + radius,
    ) {
        return false;
    }
    let perpendicular = vertical(start, end, center);
    let distance = line_length(start, end, center);
    within(perpendicular * distance - center, extent + radius)
}

impl Hit {
    pub fn intersects(self, other: Self) -> bool {
        use Hit::*;
        match (self, other) {
            (None, _) | (_, None) => false,
            (
                Sphere {
                    center: a,
                    radius: r,
                },
                Sphere {
                    center: b,
                    radius: s,
                },
            ) => {
                let radius = r + s;
                a.distance_squared(b) < radius * radius
            }
            (
                Sphere { center, radius: r },
                Cylinder {
                    center: origin,
                    offset,
                    radius: s,
                    height,
                },
            ) => {
                let base = origin + offset;
                let (low, high) = y_range(base.y, height);
                let radius = r + s;
                low <= center.y + r
                    && high >= center.y - r
                    && distance_xz(center, base) <= radius * radius
            }
            (Sphere { center: a, radius }, Box { center: b, extent }) => {
                within(b - a, extent + radius)
            }
            (
                Sphere { center, radius: r },
                Vector {
                    start,
                    end,
                    radius: s,
                },
            ) => {
                let radius = r + s;
                let squared = radius * radius;
                // The two endpoint inequalities are deliberately reversed.
                squared <= center.distance_squared(start)
                    || squared <= center.distance_squared(end)
                    || line_length(start, end, center) <= radius
            }
            (
                Cylinder {
                    center: a,
                    offset: u,
                    radius: r,
                    height: h,
                },
                Cylinder {
                    center: b,
                    offset: v,
                    radius: s,
                    height: k,
                },
            ) => {
                let first = a + u;
                let second = b + v;
                let (low, high) = y_range(first.y, h);
                let (other_low, other_high) = y_range(second.y, k);
                let radius = r + s;
                high >= other_low
                    && other_high >= low
                    && distance_xz(first, second) <= radius * radius
            }
            (
                Cylinder {
                    center: origin,
                    offset,
                    radius,
                    height,
                },
                Box { center, extent },
            ) => {
                let base = origin + offset;
                let (low, high) = y_range(base.y, height);
                let delta = (base - center).abs();
                low <= center.y + extent.y
                    && high >= center.y - extent.y
                    && delta.x <= extent.x + radius
                    && delta.z <= extent.z + radius
            }
            (
                Cylinder {
                    center,
                    offset,
                    radius: r,
                    height,
                },
                Vector {
                    start,
                    end,
                    radius: s,
                },
            ) => {
                let base = center + offset;
                let (low, high) = y_range(base.y, height);
                if !overlaps(
                    (base - r).with_y(low),
                    (base + r).with_y(high),
                    start.min(end) - s,
                    start.max(end) + s,
                ) {
                    return false;
                }
                let radius = r + s;
                let squared = radius * radius;
                // The final projection uses the unoffset cylinder position.
                squared <= distance_xz(base, start)
                    || squared <= distance_xz(base, end)
                    || line_length(start.with_y(0.0), end.with_y(0.0), center.with_y(0.0)) <= radius
            }
            (
                Box {
                    center: a,
                    extent: u,
                },
                Box {
                    center: b,
                    extent: v,
                },
            ) => within(b - a, v + u),
            (Box { center, extent }, Vector { start, end, radius }) => {
                box_vector(center, extent, start, end, radius)
            }
            // HitCheck passes the box twice. Its position.w is 1 and
            // the extent aliases the vector endpoint.
            (Vector { .. }, Box { center, extent }) => {
                box_vector(center, extent, center, extent, 1.0)
            }
            (
                Vector {
                    start: a,
                    end: b,
                    radius: r,
                },
                Vector {
                    start: c,
                    end: d,
                    radius: s,
                },
            ) => {
                let radius = r + s;
                if !overlaps(a.min(b) - radius, a.max(b) + radius, c.min(d), c.max(d)) {
                    return false;
                }
                let p = cross_point(a, b, c, d);
                overlaps(a.min(b) - r, a.max(b) + r, p, p)
                    && overlaps(c.min(d) - s, c.max(d) + s, p, p)
            }
            _ => other.intersects(self),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Hit::*;

    #[test]
    fn sphere_grazes_differ_from_cylinder_grazes() {
        let sphere = Sphere {
            center: Vec3::ZERO,
            radius: 1.0,
        };
        let other = Sphere {
            center: Vec3::X * 2.0,
            radius: 1.0,
        };
        let base = Cylinder {
            center: Vec3::new(2.0, 4.0, 0.0),
            height: -3.0,
            offset: Vec3::ZERO,
            radius: 1.0,
        };
        assert!(!sphere.intersects(other));
        assert!(sphere.intersects(base) && base.intersects(sphere));
        let above = Cylinder {
            center: Vec3::ZERO,
            height: 1.0,
            offset: Vec3::ZERO,
            radius: 1.0,
        };
        assert!(base.intersects(above));
    }

    #[test]
    fn reversed_endpoint_tests_and_unoffset_projection() {
        let vector = Vector {
            start: -Vec3::X,
            end: Vec3::X,
            radius: 1.0,
        };
        let far = Sphere {
            center: Vec3::Z * 1000.0,
            radius: 2.0,
        };
        assert!(far.intersects(vector));
        let cylinder = |z: f32| Cylinder {
            center: Vec3::Z * z,
            offset: Vec3::Z * (-z),
            height: -5.0,
            radius: 2.0,
        };
        assert!(vector.intersects(cylinder(3.0)));
        assert!(!vector.intersects(cylinder(3.01)));
    }

    #[test]
    fn reversed_box_pair_ignores_the_segment() {
        let b = Box {
            center: Vec3::ZERO,
            extent: Vec3::ONE,
        };
        let v = Vector {
            start: Vec3::splat(51.0),
            end: Vec3::splat(50.0),
            radius: 0.1,
        };
        assert!(v.intersects(b));
        assert!(!b.intersects(v));
    }

    #[test]
    fn vector_pair_projects_along_the_second_segment() {
        let a = Vector {
            start: -Vec3::X,
            end: Vec3::X,
            radius: 0.0,
        };
        let b = Vector {
            start: Vec3::new(0.0, 0.0, -1.0),
            end: Vec3::new(0.0, 0.0, 2.0),
            radius: 0.0,
        };
        assert!(a.intersects(b));
        let diagonal = Vector {
            start: Vec3::new(-1.0, 0.0, -1.0),
            end: Vec3::new(1.0, 0.0, 1.0),
            radius: 0.0,
        };
        assert!(!a.intersects(diagonal));
        assert_eq!(line_length(Vec3::ZERO, Vec3::ZERO, Vec3::Y), 0.0);
    }
}
