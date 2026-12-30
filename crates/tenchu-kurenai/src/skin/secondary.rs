//! Optional follow-through sampled from this pose's solved attachment
//! controls. There is no second simulation or per-view history.
use glam::Vec3;

#[derive(Clone, Copy, Default)]
pub struct SecondaryMotion {
    pub hair: bool,
    pub cloth: bool,
    pub equipment: bool,
    /// 0..2, with 1 corresponding to one field of inertial travel.
    pub strength: f32,
    /// 0..1, with 0.5 retaining the authored spring response.
    pub response: f32,
    /// Fraction of a link length, in world axes.
    pub breeze: Vec3,
}

impl SecondaryMotion {
    pub(super) fn attachment(self, resource: u16, parent: usize) -> Option<Self> {
        // Resolved SLPS-25384 archives. The head also carries Rin's
        // hood ties and a small pendant, separate from the hair rigs.
        let enabled = match (resource, parent) {
            (2 | 17, 11) => self.equipment,
            (1, 9) | (8 | 22, 8) | (11 | 12, 20) => self.cloth,
            (0 | 1 | 3..=9 | 11 | 15 | 16 | 19 | 21 | 22 | 39 | 41 | 54..=56 | 63 | 64, 11) => {
                self.hair
            }
            _ => false,
        };
        (enabled && self.strength > 0.).then_some(self)
    }

    pub(super) fn link(self, segment: Vec3, velocity: Vec3, rest: Vec3, stiffness: f32) -> Vec3 {
        let length = segment.length();
        if length < 0.001 {
            return segment;
        }
        // Use the stored inertial displacement. Changing stiffness
        // adjusts the pull towards rest relative to the native pose.
        let pull = (2. * self.response * stiffness).clamp(0., 1.);
        let step =
            (velocity + self.breeze * length) * (1. - pull) + (rest - segment) * (pull - stiffness);
        let offset = (step * self.strength).clamp_length_max(length * 0.25);
        if offset == Vec3::ZERO {
            return segment;
        }
        (segment + offset).normalize() * length
    }
}

/// Clip a constrained endpoint to a plane while preserving the link
/// length. If the source pose already crosses it, allow motion back out.
pub(super) fn limit(original: Vec3, next: Vec3, normal: Vec3, distance: f32) -> Vec3 {
    let bound = distance.max(original.dot(normal));
    if next.dot(normal) <= bound {
        return next;
    }
    let tangent = next - normal * next.dot(normal);
    let Some(side) = tangent.try_normalize() else {
        return original;
    };
    let radius = (original.length_squared() - bound * bound).max(0.).sqrt();
    normal * bound + side * radius
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constrained_endpoint_keeps_length_and_does_not_push_through_the_limit() {
        let link = Vec3::X * 5.;
        let next = Vec3::new(4., 3., 0.);
        let clipped = limit(link, next, Vec3::Y, 1.);
        assert_eq!(clipped.y, 1.);
        assert!((clipped.length() - 5.).abs() < 1e-6);
        assert_eq!(limit(link, next, Vec3::Y, -1.), link);
        assert_eq!(limit(link, -next, Vec3::Y, -1.), -next);
    }

    #[test]
    fn follow_through_stops_at_rest_and_bounds_a_discontinuous_pose() {
        let motion = SecondaryMotion {
            strength: 2.,
            response: 0.5,
            ..Default::default()
        };
        let link = Vec3::Y * 10.;
        assert_eq!(motion.link(link, Vec3::ZERO, link, 0.2), link);
        let next = motion.link(link, Vec3::X * 10000., link, 0.2);
        assert!((next.length() - 10.).abs() < 1e-6);
        assert!((2. ..2.5).contains(&next.x));
    }
}
