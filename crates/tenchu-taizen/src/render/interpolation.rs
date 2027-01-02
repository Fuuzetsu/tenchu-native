//! Display poses belong to one PSP viewport. Capture the submitted models
//! after each game tick, independently of how often the window draws.
use super::{Game, data, field};
use crate::practice::View;
use glam::Mat4;
use std::collections::HashMap;

const JOINTS: usize = 29;
const COMMAND_BYTES: usize = 13 * 4;

pub(super) fn bone_base(game: &Game, model: i32) -> usize {
    // submitFrame has already switched the writer to the other buffer.
    (model + field::ActorModel_boneCommands) as usize
        + (1 - game.i32(data::drawBuffer)) as usize * JOINTS * COMMAND_BYTES
}

struct Body {
    skeleton: i32,
    joints: [Mat4; JOINTS],
}

struct Item {
    geometry: i32,
    parent: i32,
    command: usize,
    transform: Mat4,
}

struct Pose {
    frame: u32,
    map: i32,
    camera: i32,
    view: View,
    bodies: HashMap<i32, Body>,
    items: HashMap<i32, Item>,
}

impl Pose {
    fn capture(game: &Game) -> Self {
        let mut pose = Self {
            frame: game.frame(),
            map: game.i32(data::mapData),
            camera: game.i32(data::mapView),
            view: game.view(),
            bodies: HashMap::new(),
            items: HashMap::new(),
        };
        for &(start, end, model, item) in game.display.models.borrow().iter() {
            if start >= end {
                continue;
            }
            if item {
                // drawItemGeometry emits one GE world matrix before its strips.
                pose.items.insert(
                    model,
                    Item {
                        geometry: game.i32(model + field::ItemModel_geometry),
                        parent: game.i32(model + field::ItemModel_parent),
                        command: start + COMMAND_BYTES,
                        transform: game.matrix(data::itemAxes)
                            * game.matrix(model + field::ItemModel_transform),
                    },
                );
            } else {
                let joints = game.i32(model + field::ActorModel_joints);
                let (_, skeleton) = game.model_geometry(model);
                if joints != 0 && skeleton != 0 {
                    pose.bodies.insert(
                        model,
                        Body {
                            skeleton,
                            joints: std::array::from_fn(|i| {
                                game.matrix(joints + i as i32 * 272 + field::ModelJoint_transform)
                            }),
                        },
                    );
                }
            }
        }
        pose
    }
}

#[derive(Default)]
pub struct History {
    previous: Option<Pose>,
    current: Option<Pose>,
}

#[derive(Clone, Default)]
pub struct Sample {
    // End address of a 12-word matrix in the submitted display lists.
    pub(super) matrices: HashMap<usize, [f32; 16]>,
    pub(super) imported: Option<Box<[Mat4; JOINTS]>>,
}

fn continuous(a: Mat4, b: Mat4) -> bool {
    a.is_finite() && b.is_finite() && a.w_axis.distance_squared(b.w_axis) < 400. * 400.
}

impl History {
    pub fn advance(&mut self, game: &Game, enabled: bool) {
        if !enabled || game.menu_controls() {
            *self = Self::default();
            return;
        }
        if self
            .current
            .as_ref()
            .is_some_and(|p| p.frame == game.frame())
        {
            return;
        }
        let next = Pose::capture(game);
        self.previous = self
            .current
            .take()
            .filter(|p| p.frame.wrapping_add(1) == next.frame && p.map == next.map);
        self.current = Some(next);
    }

    pub fn ready(&self, game: &Game) -> bool {
        self.previous.is_some()
            && self
                .current
                .as_ref()
                .is_some_and(|p| p.frame == game.frame())
    }

    pub fn view(&self, alpha: f32) -> Option<View> {
        let old = self.previous.as_ref()?;
        let new = self.current.as_ref()?;
        let (a, b) = (old.view, new.view);
        // Keep shot changes and camera resets instantaneous.
        if alpha >= 1.
            || old.camera != new.camera
            || a.eye.distance_squared(b.eye) > 400. * 400.
            || (a.focus - a.eye)
                .normalize_or_zero()
                .dot((b.focus - b.eye).normalize_or_zero())
                < 0.5
            || a.eye == b.eye && a.focus == b.focus && a.fov == b.fov
        {
            return None;
        }
        let view = View {
            eye: a.eye.lerp(b.eye, alpha),
            focus: a.focus.lerp(b.focus, alpha),
            fov: a.fov + (b.fov - a.fov) * alpha,
            ..b
        };
        view.matrix().is_finite().then_some(view)
    }

    pub fn sample(
        &self,
        game: &Game,
        alpha: f32,
        blend: fn(Mat4, Mat4, f32) -> Mat4,
    ) -> Option<Sample> {
        if !(0.0..1.0).contains(&alpha) || !self.ready(game) {
            return None;
        }
        let old = self.previous.as_ref()?;
        let new = self.current.as_ref()?;
        let mut sample = Sample::default();
        let mix = |a, b| {
            if alpha == 0. || a == b {
                a
            } else {
                blend(a, b, alpha)
            }
        };
        for (&model, body) in &new.bodies {
            let Some(before) = old.bodies.get(&model) else {
                continue;
            };
            if before.skeleton != body.skeleton || !continuous(before.joints[0], body.joints[0]) {
                continue;
            }
            let joint = |i: usize| {
                let (a, b) = (before.joints[i], body.joints[i]);
                if continuous(a, b) { mix(a, b) } else { b }
            };
            if game.imported.is_some()
                && model == game.i32(data::primaryPlayer) + field::Actor_model
            {
                sample.imported = Some(Box::new(std::array::from_fn(joint)));
                continue;
            }
            // Blend joint poses before the inverse bind, as in drawSceneModel.
            // The last two bones reuse the chest and head bind matrices.
            let base = bone_base(game, model);
            for i in 0..JOINTS {
                let index = match i {
                    27 => 10,
                    28 => 11,
                    n => n,
                };
                let bind =
                    game.matrix(body.skeleton + field::JointMatrices_joints + index as i32 * 64);
                sample.insert(base + i * COMMAND_BYTES + 48, joint(i) * bind);
            }
        }
        for (model, item) in &new.items {
            if let Some(a) = old.items.get(model)
                && a.geometry == item.geometry
                && a.parent == item.parent
                && continuous(a.transform, item.transform)
            {
                sample.insert(item.command, mix(a.transform, item.transform));
            }
        }
        Some(sample)
    }
}

impl Sample {
    fn insert(&mut self, command: usize, matrix: Mat4) {
        // GE matrix payloads have 24 bits of float precision.
        let mut values = matrix
            .to_cols_array()
            .map(|v| f32::from_bits(v.to_bits() & !255));
        for (i, value) in [0., 0., 0., 1.].into_iter().enumerate() {
            values[4 * i + 3] = value;
        }
        self.matrices.insert(command, values);
    }
}
