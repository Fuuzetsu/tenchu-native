use glam::{Mat4, Vec3, Vec4};
use std::f32::consts::PI;
use tenchu_assets::kurenai::motion::{BONES, Frame, Rig};

pub(crate) const WORK: usize = BONES + 2;

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(crate) struct Bone {
    pub parent: Option<usize>,
    pub start: Vec3,
    pub end: Vec3,
    pub from: Vec4,
    pub to: Vec4,
    pub blend: f32,
    pub step: f32,
    pub local: Mat4,
    pub world: Mat4,
    pub valid: bool,
}

impl Bone {
    pub fn new(parent: Option<usize>, translation: Vec3) -> Self {
        Self {
            parent,
            start: translation,
            end: translation,
            from: Vec4::W,
            to: Vec4::W,
            blend: 0.0,
            step: 0.0,
            local: Mat4::from_translation(translation),
            world: Mat4::from_translation(translation),
            valid: false,
        }
    }

    pub fn reset_root(&mut self) {
        self.start = Vec3::ZERO;
        self.end = Vec3::ZERO;
        self.from = Vec4::W;
        self.to = Vec4::W;
        self.local = Mat4::IDENTITY;
        self.valid = false;
    }

    pub fn interpolate(&mut self, index: usize, frame: f32, flags: u32, end: u16) {
        let different = (self.from - self.to)
            .to_array()
            .iter()
            .any(|v| v.to_bits() != 0);
        let rotation = if end == 0 || different || frame <= 1.0 {
            slerp(self.from, self.to, self.blend)
        } else {
            self.to
        };
        self.local = quaternion_matrix(rotation);
        let p = if index >= 2 || flags & 0x10 != 0 || self.blend >= 1.0 {
            self.end
        } else if self.blend <= 0.0 {
            self.start
        } else {
            self.start * (1.0 - self.blend) + self.end * self.blend
        };
        self.local.w_axis = p.extend(1.0);
        if self.blend < 1.0 {
            self.blend += self.step;
        }
        if self.blend >= 1.0 {
            self.from = self.to;
            self.start = self.end;
        }
        self.valid = false;
    }
}

pub(crate) fn initialize(rig: &Rig) -> [Bone; WORK] {
    std::array::from_fn(|i| {
        let j = if i >= BONES { i - 17 } else { i };
        let p = Vec3::from(rig.translations[j]);
        let offset = match i {
            0 => Vec3::ZERO,
            // The preceding matrix contributes W to Z here.
            1 => Vec3::new(
                rig.translations[0][0] + p.x,
                rig.translations[0][1] + p.y,
                1.0 + p.z,
            ),
            _ => p,
        };
        Bone::new(if i == 28 { Some(27) } else { rig.parents[j] }, offset)
    })
}

// The two root translations consume keys while joints 2 and 3 consume none.
pub(super) fn unpack(frame: &Frame, index: usize) -> (Option<Vec3>, Vec4) {
    let position = |key: usize| {
        Vec3::new(
            frame[key][0] as f32,
            frame[key][1] as f32,
            frame[key][2] as f32,
        ) * 0.03125
    };
    let quaternion = |key: usize| Vec4::from_array(frame[key].map(f32::from)) * (1.0 / 4096.0);
    match index {
        0 | 1 => (Some(position(index * 2)), quaternion(index * 2 + 1)),
        2 | 3 => (None, Vec4::W),
        4 | 6 => (Some(position(index)), Vec4::W),
        _ => (None, quaternion(index)),
    }
}

fn slerp(start: Vec4, mut end: Vec4, weight: f32) -> Vec4 {
    if weight <= 0.0 {
        return start;
    }
    if weight >= 1.0 {
        return end;
    }
    let v = start * end;
    let dot = v.x + v.y + v.z + v.w;
    let mut angle = if dot > 1.0 {
        0.0
    } else {
        crate::math::acos(dot)
    };
    if angle == 0.0 {
        return end;
    }
    if angle > PI * 0.5 {
        angle = PI - angle;
        end = -end;
    }
    let reciprocal = 1.0 / crate::math::trig::sin(angle);
    let finish = crate::math::trig::sin(angle * weight);
    let begin = crate::math::trig::sin(angle * (1.0 - weight));
    (start * begin + end * finish) * reciprocal
}

pub(super) fn quaternion_matrix(q: Vec4) -> Mat4 {
    // QUAT2MATRIX accumulates signed products. The packed keys need not be unit length.
    let [x, y, z, w] = q.to_array();
    let a = Vec3::new(w, -z, y);
    let b = Vec3::new(z, w, -x);
    let c = Vec3::new(-y, x, w);
    let d = Vec3::new(-x, -y, -z);
    Mat4::from_cols(
        (a * w + b * (-z) + c * y + d * (-x)).extend(0.0),
        (a * z + b * w + c * (-x) + d * (-y)).extend(0.0),
        (a * (-y) + b * x + c * w + d * (-z)).extend(0.0),
        Vec4::W,
    )
}

pub(crate) fn transform(matrix: Mat4, v: Vec4) -> Vec4 {
    matrix.x_axis * v.x + matrix.y_axis * v.y + matrix.z_axis * v.z + matrix.w_axis * v.w
}

pub(crate) fn product(a: Mat4, b: Mat4) -> Mat4 {
    Mat4::from_cols(
        transform(a, b.x_axis),
        transform(a, b.y_axis),
        transform(a, b.z_axis),
        transform(a, b.w_axis),
    )
}

pub(crate) fn orientation(angles: Vec3, origin: Vec3) -> Mat4 {
    let mut matrix = product(
        crate::math::rotation::y(angles.y),
        crate::math::rotation::x(angles.x),
    );
    matrix.w_axis = origin.extend(1.0);
    matrix
}

pub(crate) fn update(bones: &mut [Bone; WORK], matrix: Mat4, scale: f32, parts: u32) -> [Vec3; 2] {
    let mut root = matrix;
    root.x_axis *= scale;
    root.y_axis *= scale;
    root.z_axis *= scale;
    let mut bounds = [Vec3::splat(100000.0), Vec3::splat(-100000.0)];
    for i in 0..WORK {
        resolve(bones, i, root, parts, &mut bounds);
    }
    if parts & 0x4000 == 0 {
        for i in [27, 28] {
            let source = bones[i - 17];
            bones[i].world = source.world;
            bones[i].local = source.local;
            bones[i].from = source.from;
            bones[i].to = source.to;
        }
    }
    bounds
}

fn resolve(bones: &mut [Bone; WORK], index: usize, root: Mat4, parts: u32, bounds: &mut [Vec3; 2]) {
    if bones[index].valid {
        return;
    }
    let parent = bones[index].parent;
    let base = if let Some(j) = parent {
        resolve(bones, j, root, parts, bounds);
        if parts & 0x4000 != 0 && index == 10 {
            Mat4::IDENTITY
        } else {
            bones[j].world
        }
    } else {
        root
    };
    let bone = &mut bones[index];
    bone.world = product(base, bone.local);
    bone.valid = true;
    if parent.is_some() {
        let p = bone.world.w_axis.truncate();
        bounds[0] = bounds[0].min(p);
        bounds[1] = bounds[1].max(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opposite_quaternion_signs_keep_the_joint_fixed_during_a_blend() {
        let q = Vec4::new(0.5, -0.5, 0.5, 0.5);
        for weight in [0., 0.25, 0.5, 0.75, 1.] {
            let pose = quaternion_matrix(slerp(q, -q, weight));
            assert_eq!(pose, quaternion_matrix(q));
        }
    }
}
