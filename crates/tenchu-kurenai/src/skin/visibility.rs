//! ClipChk compares truncated integer coordinates. An object is rejected
//! only if all eight corners share at least one failed half-space.
use crate::{motion::transform, projection::Projection};
use glam::{Mat4, Vec3};
use tenchu_assets::kurenai::skin::{Geometry, Skin};

/// Legacy request sites. Mounted models use their parent's light and a
/// fixed squared distance of 10000 during _modelDataDisplayOld.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RigidGroup {
    Stage,
    Scene,
    Item,
    Mounted,
}

impl RigidGroup {
    /// Return (group, resource) in modelListAdd order. The divide path
    /// bypasses _modelLODsetOld, but still uses the same request clip test.
    pub fn request(
        self,
        skin: &Skin,
        matrix: Mat4,
        view: &Projection,
        margin: f32,
        paused: bool,
    ) -> Option<(u8, u16)> {
        let Geometry::Object { flags, bounds, .. } = &skin.geometry else {
            return None;
        };
        let mut group = match self {
            Self::Stage => 2,
            Self::Scene => 0x802,
            Self::Item | Self::Mounted => 0x1002,
        };
        if flags & 1 == 0 {
            group |= 0x4000;
            if !paused
                && self != Self::Mounted
                && view.eye.distance_squared(matrix.w_axis.truncate()) as i32 >= 25_000_000
            {
                return None;
            }
        }
        if group & 0x800 == 0 && !rigid_in_view(view, *bounds, matrix, margin) {
            return None;
        }
        Some(((group >> 12) as u8, skin.resource))
    }
}

pub(crate) fn rigid_in_view(
    view: &Projection,
    bounds: [[f32; 3]; 2],
    matrix: Mat4,
    margin: f32,
) -> bool {
    // The EE transforms two corners first. ClipChk expands them
    // into a box in world space even when the model is rotated.
    let world = bounds.map(|p| transform(matrix, Vec3::from(p).extend(1.)).truncate());
    intersects_view(view, world, margin)
}

#[derive(Clone, Copy)]
struct Limits {
    min: [i32; 3],
    max: [i32; 3],
}

const SCREEN: Limits = Limits {
    min: [1792, 1918, 0],
    max: [2304, 2178, 0xfffff0],
};
const EXTENDED: Limits = Limits {
    min: [0, 0, 0],
    max: [4096, 4096, 0xfffff0],
};

impl Limits {
    fn outcode(&self, point: [i32; 3], front: bool) -> u8 {
        let mut result = 0;
        for (i, value) in point.into_iter().enumerate() {
            let below = self.min[i] > value;
            // vu_clip.s jumps into the lower comparison a second time
            // when integer W is nonpositive, instead of testing the upper.
            let above = if front { value > self.max[i] } else { below };
            result |= (u8::from(below) | u8::from(above) << 1) << (2 * i);
        }
        result
    }
}

pub(crate) fn clip_flags(view: &Projection, bounds: [Vec3; 2]) -> u32 {
    check(view, bounds, SCREEN)
}

/// A wider presentation only changes the two horizontal screen planes.
pub fn intersects_view(view: &Projection, bounds: [Vec3; 2], margin: f32) -> bool {
    let mut screen = SCREEN;
    let extra = margin.ceil() as i32;
    screen.min[0] -= extra;
    screen.max[0] += extra;
    check(view, bounds, screen) != 0
}

fn check(view: &Projection, bounds: [Vec3; 2], screen: Limits) -> u32 {
    let mut common = [0xff; 2];
    let mut outside = [0; 2];
    for i in 0..8 {
        let p = Vec3::new(bounds[i & 1].x, bounds[(i >> 1) & 1].y, bounds[i >> 2].z);
        let clip = transform(view.matrix, p.extend(1.));
        let q = 1. / clip.w;
        let point = [
            (clip.x * q) as i32,
            (clip.y * q) as i32,
            (clip.z * q) as i32,
        ];
        for (j, limits) in [screen, EXTENDED].iter().enumerate() {
            let flags = limits.outcode(point, clip.w as i32 > 0);
            common[j] &= flags;
            outside[j] |= flags;
        }
    }
    if common[0] != 0 {
        0
    } else if outside[0] != 0 && common[1] == 0 && outside[1] != 0 {
        0x4100
    } else {
        0x100
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_edges_and_nonpositive_depth() {
        let upper = [2304, 2178, 0xfffff0];
        assert_eq!(SCREEN.outcode(upper, true), 0);
        assert_eq!(SCREEN.outcode([2305, 2179, 0xfffff1], true), 0x2a);
        assert_eq!(SCREEN.outcode([2305, 2179, 0xfffff1], false), 0);
        assert_eq!(SCREEN.outcode([1791, 1917, -1], false), 0x3f);
    }

    #[test]
    fn spanning_all_planes_is_distinct_from_a_common_plane() {
        use crate::player::View;
        let view = Projection::player(
            View {
                target: Vec3::Z,
                ..View::default()
            },
            450.,
        );
        let bounds = |low, high| [Vec3::new(low, -10., 100.), Vec3::new(high, 10., 110.)];
        assert_eq!(clip_flags(&view, bounds(-600., 600.)), 0x4100);
        assert_eq!(clip_flags(&view, bounds(-70., 70.)), 0x100);
        assert_eq!(clip_flags(&view, bounds(70., 90.)), 0);
        assert_eq!(clip_flags(&view, bounds(-10., 10.)), 0x100);
        assert_eq!(clip_flags(&view, [Vec3::NEG_Z * 20.; 2]), 0);
    }
}
