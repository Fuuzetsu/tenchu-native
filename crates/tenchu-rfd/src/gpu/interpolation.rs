//! Only the matrices behind a draw survive to the next display sample.
//! Geometry, material selection and visibility come from the current tick.
use super::{Command, Draw, Game, View};
use glam::{Mat4, Vec4};
use std::collections::HashMap;
use tenchu_assets::ReadAt;

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
struct Rig {
    mesh: usize,
    base: u8,
    count: u8,
}

impl Rig {
    fn read(d: &Draw) -> Option<(Self, Mat4)> {
        if d.layer == crate::EffectLayer::OriginalBody {
            return None;
        }
        let (p, _) = d.skin.as_ref()?;
        let [base, count] = p.joints;
        Some((
            Self {
                mesh: p.model,
                base,
                count,
            },
            Mat4::from_cols_array_2d(&p.world),
        ))
    }
}

struct Pose {
    world: Mat4,
    joints: Vec<Mat4>,
}

struct Weapon {
    id: (usize, usize, u16),
    world: Mat4,
}

/// The two samples belong to successive unpaused simulation ticks.
#[derive(Default)]
pub struct Poses {
    rigs: HashMap<Rig, Pose>,
    owners: HashMap<usize, i32>,
    weapons: Vec<Weapon>,
    views: [Option<View>; 2],
}

pub struct DisplayPose {
    rigs: HashMap<Rig, Pose>,
    weapons: Vec<(Mat4, Mat4)>,
    views: [Option<Mat4>; 2],
}

fn nearby(a: Mat4, b: Mat4, radius: f32) -> bool {
    a.is_finite() && b.is_finite() && a.w_axis.distance_squared(b.w_axis) < radius * radius
}

impl Poses {
    pub fn capture(game: &Game<impl ReadAt>) -> Self {
        let mut rigs = HashMap::new();
        for cmd in &game.frame().commands {
            let Command::Draw(d) = cmd else { continue };
            let Some((key, world)) = Rig::read(d) else {
                continue;
            };
            if key.count == 0 || key.base < 4 {
                continue;
            }
            rigs.entry(key).or_insert_with(|| {
                let joints = (0..usize::from(key.count))
                    .map(|i| {
                        let base = usize::from(key.base) + 3 * i;
                        let rows = &d.device.constants[base..base + 3];
                        Mat4::from_cols_array_2d(&[rows[0], rows[1], rows[2], Vec4::W.to_array()])
                            .transpose()
                    })
                    .collect();
                Pose { world, joints }
            });
        }
        let owners = game.characters().map(|c| (c.model, c.serial)).collect();
        let weapons = game
            .weapons()
            .iter()
            .map(|weapon| Weapon {
                id: (weapon.actor, weapon.attachment, weapon.kind),
                world: Mat4::from_cols_array_2d(&crate::model::flip_y(
                    weapon.transform.to_cols_array_2d(),
                )),
            })
            .collect();
        let first = game.frame().primary_view();
        let split = first.is_some_and(|v| v.viewport[2] == 320);
        let views = if split {
            [first, game.frame().world_view(320)]
        } else if game.player_view().is_some() {
            [first, None]
        } else {
            [None; 2]
        };
        Self {
            rigs,
            owners,
            weapons,
            views,
        }
    }

    pub fn sample(
        &self,
        previous: &Self,
        alpha: f32,
        blend: impl Fn(Mat4, Mat4, f32) -> Mat4,
    ) -> DisplayPose {
        let mix = |a: Mat4, b: Mat4| {
            if a == b || alpha == 1. {
                b
            } else if alpha == 0. {
                a
            } else {
                blend(a, b, alpha)
            }
        };
        let mut rigs = HashMap::new();
        for (&key, now) in &self.rigs {
            let Some(old) = previous.rigs.get(&key) else {
                continue;
            };
            if self.owners.get(&key.mesh) != previous.owners.get(&key.mesh)
                || !nearby(old.world, now.world, 200.)
            {
                continue;
            }
            let joints = old
                .joints
                .iter()
                .zip(&now.joints)
                .map(|(&a, &b)| mix(a, b))
                .collect();
            rigs.insert(
                key,
                Pose {
                    world: mix(old.world, now.world),
                    joints,
                },
            );
        }
        let weapons = self
            .weapons
            .iter()
            .filter_map(|now| {
                let old = previous.weapons.iter().find(|old| old.id == now.id)?;
                nearby(old.world, now.world, 200.).then(|| (now.world, mix(old.world, now.world)))
            })
            .collect();
        let views = std::array::from_fn(|i| {
            let a = previous.views[i]?;
            let b = self.views[i]?;
            if a.viewport != b.viewport || a.view == b.view && a.projection == b.projection {
                return None;
            }
            let (from, to) = (a.view.inverse(), b.view.inverse());
            if !nearby(from, to, 200.) || from.z_axis.dot(to.z_axis) < 0.7 {
                return None;
            }
            if alpha == 0. {
                return Some(a.matrix());
            }
            let mut projection = b.projection;
            projection.x_axis.x += (a.projection.x_axis.x - projection.x_axis.x) * (1. - alpha);
            projection.y_axis.y += (a.projection.y_axis.y - projection.y_axis.y) * (1. - alpha);
            let matrix = projection * mix(from, to).inverse();
            matrix.is_finite().then_some(matrix)
        });
        DisplayPose {
            rigs,
            weapons,
            views,
        }
    }
}

impl DisplayPose {
    /// Attachment transform in the game's Y-down coordinates.
    pub fn weapon(&self, transform: Mat4) -> Mat4 {
        let world = Mat4::from_cols_array_2d(&crate::model::flip_y(transform.to_cols_array_2d()));
        self.weapons
            .iter()
            .find_map(|&(now, display)| {
                (now == world).then(|| {
                    Mat4::from_cols_array_2d(&crate::model::flip_y(display.to_cols_array_2d()))
                })
            })
            .unwrap_or(transform)
    }
    pub fn camera(&self, player: usize) -> Option<Mat4> {
        self.views.get(player).copied().flatten()
    }

    pub(crate) fn apply(&self, draw: &Draw, constants: &mut [[f32; 4]; 256]) -> Option<Mat4> {
        if let Some((key, _)) = Rig::read(draw) {
            let pose = self.rigs.get(&key)?;
            for (i, m) in pose.joints.iter().enumerate() {
                let start = usize::from(key.base) + 3 * i;
                constants[start..start + 3].copy_from_slice(&m.transpose().to_cols_array_2d()[..3]);
            }
            return Some(pose.world);
        }
        if matches!(draw.device.shader, 0x1006..=0x1008) {
            let world = Mat4::from_cols_array_2d(&draw.device.transforms[6]);
            return self
                .weapons
                .iter()
                .find_map(|&(now, display)| (now == world).then_some(display));
        }
        None
    }
}
