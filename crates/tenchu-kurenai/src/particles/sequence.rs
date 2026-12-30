//! Character sequence bursts and the sixteen g_DashEffectType entries.
use super::{Animation, Effects};
use crate::{character::Character, motion::Model};
use glam::Vec3;

const TINTS: [[u8; 3]; 4] = [[38, 26, 23], [18, 21, 33], [10, 10, 10], [40, 32, 40]];

fn tint(resource: u16, costume: u8, bone: usize) -> u8 {
    match (resource, costume, bone) {
        (0..=4, 2, 13 | 17) | (0..=4, 0 | 2, 20) | (5..=9, 3, 20) => 0,
        (0..=4, 1, 20) => 1,
        (_, _, 14 | 19 | 23 | 26) | (5..=9, 1 | 2 | 4, 20) => 2,
        (5..=9, 0, 20) => 3,
        _ => u8::MAX,
    }
}

impl Effects {
    pub(crate) fn sequence_bone(
        &mut self,
        owner: usize,
        model: &Model,
        kind: u8,
        bone: usize,
        frames: i16,
    ) {
        match kind {
            68 => {
                for layer in [215, 216] {
                    self.at_bone(layer, owner, model, bone).frames = i32::from(frames);
                }
            }
            63 => {
                for layer in [54, 55] {
                    self.create(layer, Some(owner), model.bone_position(bone), Vec3::ZERO);
                }
            }
            // Commands 35 and 36 dispatch 69 and 70, both empty.
            _ => (),
        }
    }

    pub(crate) fn bone_burst(&mut self, owner: usize, model: &Model, bone: i16, yaw: f32) {
        if !self.no_blood {
            let position = model.bone_position(bone as usize);
            let angles = Vec3::new(0., yaw, 0.);
            for kind in 341..=346 {
                self.create(kind, Some(owner), position, angles).bone_index = i32::from(bone);
            }
        }
    }

    pub(crate) fn hit_100(&mut self, owner: usize, model: &Model) {
        self.at_bone(4, owner, model, 10);
    }

    pub(crate) fn dash(&mut self, c: &Character, model: &Model, index: i32, costume: u8) {
        if c.control_type != 0 {
            return;
        }
        let (kind, bones): (u16, &[usize]) = match index {
            0..=3 => (321 + index as u16, &[20, 13, 17]),
            4 => (335, &[20, 13, 17]),
            5 => (325, &[23, 22, 26, 25]),
            6 => (326, &[23, 22]),
            7 => (327, &[23, 22, 26, 25]),
            8 => (328, &[23, 26]),
            9 => (336, &[20, 13, 17]),
            10 => (329, &[19, 18]),
            11 => (330, &[15, 14]),
            12 => (331, &[23, 22]),
            13 => (332, &[20, 13, 17]),
            14 => (333, &[20, 13, 17]),
            15 => (334, &[26, 25]),
            _ => return,
        };
        for &bone in bones {
            let task = self.at_bone(kind, c.id, model, bone);
            task.argument = tint(c.model_resource, costume, bone);
        }
    }
}

impl Animation {
    pub(super) fn dash_tint(&self) -> Option<[u8; 3]> {
        if matches!(self.kind, 321..=336) {
            return TINTS.get(usize::from(self.argument)).copied();
        }
        None
    }
}
