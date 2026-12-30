//! Recovery spark pairs and the five-bone attached auras.
use super::{Animation, Effects, Step, Vec3, scene::Attachment};
use crate::motion::transform;
use glam::{Mat4, Vec4};

const BONES: [usize; 5] = [10, 14, 15, 18, 19];

pub(super) fn pulse(kind: u16) -> bool {
    matches!(kind, 21 | 22 | 32 | 33 | 64 | 65 | 257 | 258 | 261 | 262)
}

pub(super) fn attached(kind: u16) -> bool {
    matches!(kind, 34 | 35 | 259 | 260 | 263 | 264 | 348 | 349)
}

pub(super) fn tracked(kind: u16) -> bool {
    attached(kind) || kind == 85
}

impl Effects {
    pub(super) fn status(&mut self, kind: u16, actor: usize, position: Vec3, angles: Vec3) {
        let (flash, body) = match kind {
            89 => (Some(21), None),
            90 => (Some(32), Some(34)),
            91 => (None, Some(34)),
            92 => (Some(257), Some(259)),
            93 => (None, Some(259)),
            94 => (Some(261), Some(263)),
            95 => (None, Some(263)),
            97 => (Some(64), None),
            102 => (None, Some(348)),
            _ => return,
        };
        for (layer, count) in [(flash, 7), (body, 5)] {
            if let Some(start) = layer {
                for argument in 1..=count {
                    for id in [start, start + 1] {
                        self.create(id, Some(actor), position, angles).argument = argument;
                    }
                }
            }
        }
    }
}

impl Animation {
    pub(super) fn status_position(&self) -> Vec3 {
        let offset = 20. - 40. * f32::from(self.argument & 1);
        let local = Vec3::new(offset, -23. * f32::from(self.argument), offset);
        transform(self.rotation, local.extend(1.)).truncate() + self.position
    }

    pub(super) fn status_ended(&mut self, ctx: &Step, flags: u64) -> bool {
        if !tracked(self.kind) {
            return false;
        }
        let Some(body) = self.owner.and_then(|id| ctx.attachment(id)) else {
            return true;
        };
        let (status, guard, poisoned) = match body {
            Attachment::Actor(unit) => {
                let c = &unit.actor;
                (c.status, c.guard.mode, c.poison_flags & 3 != 0)
            }
            Attachment::Contact(pose) => (pose.status, pose.guard_mode, pose.poisoned),
        };
        if self.kind == 85 {
            self.position = body.bone(11).w_axis.truncate();
            return !poisoned;
        }
        if flags & 0x1000000 != 0 {
            return true;
        }
        self.position = body
            .bone(BONES[usize::from(self.argument - 1)])
            .w_axis
            .truncate();
        // CreateHitEffect_sub leaves boneIndex at zero even though the
        // translation follows eff_p_up_pos[argument].
        self.rotation = Mat4 {
            w_axis: Vec4::W,
            ..body.bone(0)
        };
        match self.kind {
            34 | 35 => status & 6 != 4,
            259 | 260 => status & 6 != 2,
            263 | 264 => status & 6 != 6,
            348 | 349 => guard != 0x2e,
            _ => unreachable!(),
        }
    }
}
