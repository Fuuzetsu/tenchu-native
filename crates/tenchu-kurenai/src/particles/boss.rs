use super::{Animation, Combat, Effects, Mat4, Mission, Vec3, orientation};
use crate::motion::{Model, transform};

fn sand_surface(episode: i16, p: Vec3) -> Option<[u16; 2]> {
    let dust = Some([97, 99]);
    let splash = Some([96, 93]);
    let spray = Some([96, 94]);
    match episode {
        9 | 10 | 26 => {
            if p.z < -550. {
                if !(p.x > 6600. && p.z < -700. && p.z > -1300.)
                    && !(p.x > 5700. && p.x < 6350. && p.z > -750.)
                {
                    return dust;
                }
            } else if p.z > -400. {
                return splash;
            }
        }
        33 => {
            if p.z > -4550. {
                if p.y > -720. {
                    return splash;
                }
                if p.z > -2800. && p.x > 4100. && p.x < 4550. {
                    return spray;
                }
                if p.z > -2800. && (p.x < 4000. || p.x > 4750.)
                    || p.z > -3200. && (p.x < 3500. || p.x > 5200.)
                {
                    return dust;
                }
            } else if p.z < -4700. && p.z > -5300. {
                return dust;
            } else if p.z < -5400. && p.z > -5550. || p.z < -6200. {
                return spray;
            }
        }
        _ => (),
    }
    None
}

pub(super) fn sand_center(position: Vec3, rotation: Mat4) -> Vec3 {
    position + transform(rotation, (Vec3::Z * -150.).extend(0.)).truncate()
}

impl Effects {
    pub(super) fn at_bone(
        &mut self,
        kind: u16,
        owner: usize,
        model: &Model,
        bone: usize,
    ) -> &mut Animation {
        let task = self.create(kind, Some(owner), model.bone_position(bone), Vec3::ZERO);
        task.bone_index = bone as i32;
        task
    }
}

impl Mission {
    pub(crate) fn boss_hit(&mut self, owner: usize, model: &Model, effect: i16, bone: i16) {
        let effects = &mut self.particles;
        match effect {
            0 => {
                let position = model.bone_position(bone as usize);
                effects.at_bone(98, owner, model, 23);
                effects.at_bone(227, owner, model, 23);
                let hit = effects.at_bone(227, owner, model, 23);
                hit.bone_index = 40;
                let center = sand_center(hit.position, model.matrix);
                effects.add_hit(&mut self.combat, center);
                if let Some(layers) = sand_surface(self.episode, position) {
                    for kind in layers {
                        effects.at_bone(kind, owner, model, 23);
                    }
                }
            }
            1 => {
                effects.at_bone(236, owner, model, 18);
            }
            2 => {
                effects.at_bone(238, owner, model, 23);
                effects.at_bone(238, owner, model, 26);
            }
            3 => {
                for (kind, bone) in [(284, 19), (285, 19), (286, 4), (287, 4), (290, 4)] {
                    effects.at_bone(kind, owner, model, bone);
                }
                for _ in 0..4 {
                    for kind in [240, 239] {
                        let layer = effects.at_bone(kind, owner, model, 4);
                        layer.bone_index = 33;
                        let center = layer.position;
                        effects.add_hit(&mut self.combat, center);
                    }
                }
            }
            4 => effects.arrow_explosion(model.bone_position(bone as usize)),
            _ => (),
        }
    }
}

impl Animation {
    pub(super) fn floor_layer(&self) -> bool {
        matches!(self.kind, 90 | 93 | 94 | 99 | 126 | 127 | 281)
    }

    pub(super) fn bone_origin(&mut self, combat: &Combat) {
        if matches!(self.kind, 341..=346) && self.bone_index == 0 {
            return;
        }
        let Some(pose) = self.owner.and_then(|id| combat.poses.get(&id)) else {
            return;
        };
        // The projectile countdown shares the bone slot. Values above 29 select the root.
        let bone = pose
            .bones
            .get(self.bone_index as usize)
            .unwrap_or(&pose.bones[0]);
        self.position = bone.w_axis.truncate();
        if matches!(self.kind, 7 | 8 | 325..=328 | 331 | 341..=346) {
            return;
        }
        self.rotation = match self.kind {
            229..=231 => Mat4 {
                w_axis: glam::Vec4::W,
                ..pose.bones[7]
            },
            236 | 237 | 294 => Mat4 {
                w_axis: glam::Vec4::W,
                ..*bone
            },
            6 | 20 | 23 | 105..=107 | 238 | 284..=287 | 293 => Mat4::IDENTITY,
            _ => orientation(pose.angles, Vec3::ZERO),
        };
    }
}
