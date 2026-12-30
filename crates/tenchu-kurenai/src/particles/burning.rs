//! Per-model burning work. Repeated hits refresh the existing lifetime.
use super::{Effects, Step, Task};
use glam::Vec3;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Burning {
    pub owner: usize,
    pub remaining: u8,
    pub shade: f32,
    pub(super) active: bool,
    pub(super) bones: Vec<Bone>,
}

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Bone {
    position: Vec3,
    previous: Vec3,
    pub(super) flames: [Flame; 6],
}

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Flame {
    pub(super) position: Vec3,
    velocity: Vec3,
    pub(super) size: f32,
    pub(super) alpha: u8,
}

impl Effects {
    pub(crate) fn ignite(&mut self, owner: usize) {
        let mut count = 0;
        for task in &mut self.tasks {
            if let Task::Burning(b) = task
                && b.remaining >= 2
            {
                if b.owner == owner {
                    b.remaining = 120;
                    return;
                }
                count += 1;
            }
        }
        if count < 10 {
            self.tasks.push(Task::Burning(Burning {
                owner,
                remaining: 120,
                shade: 32.,
                active: false,
                bones: Vec::new(),
            }));
        }
    }
    pub fn burning_shade(&self, owner: usize) -> f32 {
        self.tasks
            .iter()
            .find_map(|task| match task {
                Task::Burning(b) if b.owner == owner => Some(b.shade / 128.),
                _ => None,
            })
            .unwrap_or(1.)
    }
}

impl Burning {
    pub(super) fn tick(&mut self, ctx: &mut Step) {
        if self.remaining == 0 {
            self.bones.clear();
            return;
        }
        if ctx.suspended(Some(self.owner)) {
            return;
        }
        let Some(body) = ctx.attachment(self.owner) else {
            self.bones.clear();
            return;
        };
        let root = body.bone(1).w_axis.truncate();
        let init = self.bones.is_empty();
        self.active = !init;
        if self.remaining.is_multiple_of(5) {
            self.bones.resize_with(11, Bone::default);
            for (bone, i) in self
                .bones
                .iter_mut()
                .zip([20, 12, 14, 15, 16, 18, 19, 22, 23, 25, 26])
            {
                bone.position = body.bone(i).w_axis.truncate() - Vec3::Y * 5.;
                if init {
                    bone.previous = bone.position;
                }
            }
        }
        for bone in &mut self.bones {
            for flame in &mut bone.flames {
                if init {
                    flame.reset(bone.position, ctx);
                    flame.alpha = ctx.integer(236) as u8;
                    continue;
                }
                if self.remaining > 12 && flame.alpha < 8 {
                    flame.reset(bone.position, ctx);
                    flame.alpha = ctx.integer(16) as u8 + 100;
                }
                flame.velocity.y += 0.05;
                flame.velocity.x += (-0.5 + ctx.fraction()) * 1.5;
                flame.velocity.z += (-0.5 + ctx.fraction()) * 1.5;
                flame.position += flame.velocity;
                // The first qualifying flame consumes the bone delta.
                if flame.alpha > 48 && flame.alpha < 239 {
                    flame.position += (bone.position - bone.previous) * 0.25;
                    bone.previous = bone.position;
                }
                flame.alpha = flame.alpha.saturating_sub(8);
            }
        }
        self.remaining -= 1;
        if self.remaining >= 12 && super::foot::water_surface(ctx.stage.episode, root) < root.y {
            self.remaining = 12;
        }
        if self.remaining < 12 {
            self.shade = 32. + 8. * f32::from(12 - self.remaining);
        }
        ctx.light(self.bones[0].position, [0.617, 0.078, 0.], 200.);
    }
}

impl Flame {
    fn reset(&mut self, position: Vec3, ctx: &mut Step) {
        self.position = position;
        self.position.x += (-0.5 + ctx.fraction()) * 20.;
        self.position.z += (-0.5 + ctx.fraction()) * 20.;
        self.velocity = Vec3::new(0., -ctx.fraction() - 3., 0.);
        self.size = 18. + 10. * ctx.fraction();
    }
}
