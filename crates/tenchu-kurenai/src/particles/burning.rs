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

fn surface(episode: u8, p: Vec3) -> f32 {
    let Vec3 { x, y, z } = p;
    match episode {
        3 | 4 if x > 10000. => -943.,
        3 | 4 if x < 6000. => -600.,
        3 | 4 => -840.,
        5 | 6 => -1003.,
        7 | 8 if x > 8000. && z > -8000. && z < -7000. => -955.,
        7 | 8 if z > -6000. => -1140.,
        7 | 8 => -980.,
        9 | 10 => -1030.,
        11 | 12 => -155.,
        13 | 14 | 28 | 37 if x > 1000. && x < 1550. && z > -4000. && z < -500. => -2080.,
        13 | 14 | 28 | 37 => y,
        15 => -1420.,
        16 | 17 | 30 | 31 | 39 if z > -2000. => -620.,
        16 | 17 | 30 | 31 | 39 if z < -6600. => -1310.,
        16 | 17 | 30 | 31 | 39 => -1010.,
        32 => -1280.,
        _ if x > 0. && x < 3000. && z > -9500. && z < -5000. => -1480.,
        _ if x > 4000. && x < 6500. && z > -5000. && z < -3000. => -1720.,
        _ if x > 6500. && x < 8000. && z > -8000. && z < -6000. => -1520.,
        _ if x > 8500. && x < 10500. => -965.,
        _ if x > 11000. && x < 14000. && z > -4000. && z < 0. => -1580.,
        _ => y,
    }
}

impl Burning {
    pub(super) fn tick(&mut self, ctx: &mut Step) {
        if self.remaining == 0 {
            self.bones.clear();
            return;
        }
        let Some(pose) = ctx.combat.poses.get(&self.owner) else {
            self.bones.clear();
            return;
        };
        let root = pose.bones[1].w_axis.truncate();
        let init = self.bones.is_empty();
        self.active = !init;
        if self.remaining.is_multiple_of(5) {
            self.bones.resize_with(11, Bone::default);
            for (bone, i) in self
                .bones
                .iter_mut()
                .zip([20, 12, 14, 15, 16, 18, 19, 22, 23, 25, 26])
            {
                bone.position = pose.bones[i].w_axis.truncate() - Vec3::Y * 5.;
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
        if self.remaining >= 12 && surface(ctx.stage.episode, root) < root.y {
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
