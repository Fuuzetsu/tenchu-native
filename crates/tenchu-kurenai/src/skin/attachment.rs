use super::{Matrices, Model, SecondaryMotion, secondary};
use crate::{
    math::normalized,
    motion::{
        bones::{self, Bone, WORK},
        inverse, product, transform,
    },
    random::Random,
};
use glam::{Mat4, Quat, Vec3, Vec4};
use tenchu_assets::kurenai::{
    motion::{BONES, Rig},
    skin::{Attachment, Character, Parameters},
};

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Attachments {
    chains: [Option<Box<Chain>>; 4],
    reset: [u8; 4],
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Chain {
    bones: [Bone; WORK],
    controls: Vec<Control>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Control {
    parent: usize,
    grandparent: usize,
    length: f32,
    rest: Vec3,
    position: Vec3,
    velocity: Vec3,
}

fn root(model: &Model, base: &Rig, data: &Attachment) -> Mat4 {
    let mut parent = model.bone(data.parent);
    parent.x_axis *= model.scale;
    parent.y_axis *= model.scale;
    parent.z_axis *= model.scale;
    let mut basis = Mat4::from_cols_array(&base.bind[data.parent]);
    basis.w_axis = Vec4::W;
    product(parent, basis)
}

fn depth(bones: &[Bone; WORK], index: usize) -> usize {
    if index == 20 {
        1
    } else {
        bones[index].parent.map_or(0, |i| 1 + depth(bones, i))
    }
}

fn rotation(axis: Vec3, angle: f32, translation: Vec4) -> Mat4 {
    let (sin, cos) = crate::math::trig::sin_cos(-angle);
    let side = axis * sin;
    let mut x = axis * axis.x * (1. - cos);
    let mut y = axis * axis.y * (1. - cos);
    let mut z = axis * axis.z * (1. - cos);
    x += Vec3::new(cos, -side.z, side.y);
    y += Vec3::new(side.z, cos, -side.x);
    z += Vec3::new(-side.y, side.x, cos);
    Mat4::from_cols(x.extend(0.), y.extend(0.), z.extend(0.), translation)
}

impl Control {
    fn step(
        &mut self,
        bones: &mut [Bone; WORK],
        center: Vec3,
        p: Parameters,
        wind: Vec3,
        reset: bool,
    ) {
        let parent = bones[self.parent];
        let base = bones[self.grandparent].world;
        let local = Mat4::from_cols(Vec4::X, Vec4::Y, Vec4::Z, parent.local.w_axis);
        let basis = product(base, local);
        let origin = basis.w_axis.truncate();
        let rest = transform(basis, self.rest.extend(0.)).truncate();
        let target = origin + rest * self.length;
        let old = self.position;
        if reset || p.stiffness >= 1. {
            self.position = target;
        } else {
            self.position += self.velocity;
            self.position.y += p.gravity;
            self.position += wind;
            if p.stiffness > 0. {
                self.position = self.position * (1. - p.stiffness) + target * p.stiffness;
            }
        }
        if p.exclusion_radius_squared.to_bits() != 0 {
            let offset = self.position - center;
            if offset.length_squared() < p.exclusion_radius_squared {
                self.position = center + normalized(offset) * p.exclusion_radius_squared.sqrt();
            }
        }
        let delta = self.position - origin;
        let length = delta.length();
        self.position = if length == 0. {
            origin
        } else {
            delta * (self.length / length) + origin
        };
        self.velocity = if reset {
            Vec3::ZERO
        } else {
            (self.position - old) * p.inertia
        };
        let direction = normalized(delta);
        let cosine = rest.dot(direction);
        if cosine < 0.99999 {
            let axis = normalized(rest.cross(direction));
            let axis = transform(inverse(basis), axis.extend(0.)).truncate();
            let local = rotation(axis, crate::math::acos(cosine), parent.local.w_axis);
            bones[self.parent].local = local;
            bones[self.parent].world = product(base, local);
        }
    }
}

impl Chain {
    fn new(rig: &Rig, root: Mat4) -> Self {
        let mut bones = bones::initialize(rig);
        bones::update(&mut bones, root, 1., 0);
        let mut controls = Vec::new();
        // Depth one is initialized too, but only deeper controls are
        // integrated. The depth limit excludes unused trailing links.
        for level in 2..8 {
            for i in 0..BONES {
                if depth(&bones, i) != level {
                    continue;
                }
                let Some(parent) = bones[i].parent else {
                    continue;
                };
                let Some(grandparent) = bones[parent].parent else {
                    continue;
                };
                let shift = bones[i].local.w_axis.truncate();
                controls.push(Control {
                    parent,
                    grandparent,
                    length: shift.length(),
                    rest: normalized(shift),
                    position: bones[i].world.w_axis.truncate(),
                    velocity: Vec3::ZERO,
                });
            }
        }
        Self { bones, controls }
    }

    fn step(&mut self, root: Mat4, physics: Option<(Parameters, Vec3, bool)>) {
        // calcBoneOption reads cached matrices from the previous packet.
        // Only the rotated parents are refreshed inside the control loop.
        if let Some((p, wind, reset)) = physics {
            let center = self.bones[20].world.w_axis.truncate();
            for control in &mut self.controls {
                control.step(&mut self.bones, center, p, wind, reset);
            }
        }
        for b in &mut self.bones {
            b.valid = false;
        }
        bones::update(&mut self.bones, root, 1., 0);
    }

    fn matrices(&self, rig: &Rig, motion: Option<(SecondaryMotion, Parameters)>) -> Matrices {
        let swings = motion.map(|(motion, p)| self.swings(motion, p));
        std::array::from_fn(|i| {
            let j = if i >= BONES { i - 17 } else { i };
            let mut world = self.bones[j].world;
            if let Some(rotations) = &swings {
                // Descendants inherit the rotation about every active
                // parent, including links with two-bone skin weights.
                let mut cursor = Some(j);
                while let Some(k) = cursor {
                    if let Some(turn) = rotations[k] {
                        world = turn * world;
                    }
                    cursor = self.bones[k].parent;
                }
            }
            product(world, Mat4::from_cols_array(&rig.bind[j]))
        })
    }

    fn swings(&self, motion: SecondaryMotion, p: Parameters) -> [Option<Mat4>; WORK] {
        let mut turns = [None; WORK];
        let center = self.bones[20].world.w_axis.truncate();
        for control in &self.controls {
            let parent = self.bones[control.parent].world;
            let anchor = parent.w_axis.truncate();
            let basis = self.bones[control.grandparent].world;
            let local = control.rest * control.length;
            let segment = parent.transform_vector3(local);
            let rest = basis.transform_vector3(local);
            let mut next = motion.link(segment, control.velocity, rest, p.stiffness);
            if next == segment {
                continue;
            }
            // Intersect the link sphere and the source's head exclusion
            // sphere. Their common circle lies on a plane along this axis.
            let axis = center - anchor;
            if p.exclusion_radius_squared > 0.
                && let Some(normal) = axis.try_normalize()
            {
                let distance = (axis.length_squared() + segment.length_squared()
                    - p.exclusion_radius_squared)
                    / (2. * axis.length());
                next = secondary::limit(segment, next, normal, distance);
            }
            if let (Some(from), Some(to)) = (segment.try_normalize(), next.try_normalize()) {
                let q = Quat::from_rotation_arc(from, to);
                if q != Quat::IDENTITY {
                    turns[control.parent] =
                        Some(Mat4::from_rotation_translation(q, anchor - q * anchor));
                }
            }
        }
        turns
    }
}

impl Attachments {
    pub(crate) fn interpolate_pose(
        &mut self,
        previous: &Self,
        alpha: f32,
        blend: fn(Mat4, Mat4, f32) -> Mat4,
    ) {
        for (to, from) in self.chains.iter_mut().zip(&previous.chains) {
            if let (Some(chain), Some(old)) = (to, from) {
                for (control, prev) in chain.controls.iter_mut().zip(&old.controls) {
                    control.velocity = prev.velocity.lerp(control.velocity, alpha);
                }
                for (bone, prev) in chain.bones.iter_mut().zip(&old.bones) {
                    bone.world = blend(prev.world, bone.world, alpha);
                }
            }
        }
    }

    pub(crate) fn reposition(character: &Character, model: &mut Model) {
        let Some(level) = character.level(0) else {
            return;
        };
        // Preserve which chains were already running. Their next active
        // task still consumes the usual wind draws.
        for (i, data) in character.attachments.iter().enumerate() {
            if let Some(data) = data
                && model.attachments.chains[i].is_some()
            {
                let parent = root(model, &level.rig, data);
                model.attachments.chains[i] = Some(Box::new(Chain::new(&data.level.rig, parent)));
            }
        }
    }

    pub(crate) fn initialize(&mut self) {
        self.reset.fill(2);
    }

    pub(super) fn matrices(
        &self,
        model: &Model,
        rig: &Rig,
        index: usize,
        data: &Attachment,
        motion: Option<SecondaryMotion>,
    ) -> Matrices {
        let attachment = &data.level.rig;
        if let Some(chain) = &self.chains[index] {
            chain.matrices(attachment, motion.map(|m| (m, data.parameters)))
        } else {
            Chain::new(attachment, root(model, rig, data)).matrices(attachment, None)
        }
    }
}

pub(super) fn update(
    character: &Character,
    model: &mut Model,
    active: bool,
    wind: Vec3,
    random: &mut Random,
    timer: &mut impl FnMut() -> u16,
) {
    let Some(base) = character.level(0) else {
        return;
    };
    if model.parts & 0x1000 == 0 {
        return;
    }
    for (i, data) in character.attachments.iter().enumerate() {
        let Some(data) = data else {
            continue;
        };
        let root = root(model, &base.rig, data);
        let state = &mut model.attachments;
        if let Some(chain) = &mut state.chains[i] {
            let physics = active.then(|| {
                let p = data.parameters;
                let wind = wind * (p.wind * (0.9 + 0.2 * random.fraction(timer())));
                let reset = state.reset[i] != 0;
                state.reset[i] = state.reset[i].saturating_sub(1);
                (p, wind, reset)
            });
            chain.step(root, physics);
        } else {
            state.chains[i] = Some(Box::new(Chain::new(&data.level.rig, root)));
        }
    }
}
