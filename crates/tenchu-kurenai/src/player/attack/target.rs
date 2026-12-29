use super::{Combat, Player};
use crate::{combat::Opponent, math::between};
use std::f32::consts::{FRAC_PI_3, PI};

impl Player {
    pub(super) fn attack_search(&mut self, combat: &Combat) {
        self.attack.target = None;
        let c = &self.actor;
        if c.control_type != 0 {
            if let Some(t) = combat.object(c.target) {
                self.attack.target = Some(t.id);
                let d = t.position - c.position;
                self.attack.angle = between(d.x, d.z, c.rotation.y);
            }
            return;
        }
        let radius = 240.0 + c.radius;
        let mut nearest = 0.0;
        for target in &combat.targets {
            if !matches!(target.category,1000..10000|1..4) {
                continue;
            }
            if target.definition == 0x33 {
                return;
            }
            let v = target.stage_position - c.position;
            if v.y.abs() >= 300.0 || target.action_flags & 0x18020 != 0 {
                continue;
            }
            let distance = v.x * v.x + v.z * v.z;
            let reach = radius + target.radius;
            if distance <= reach * reach && (self.attack.target.is_none() || nearest > distance) {
                let angle = between(v.x, v.z, c.rotation.y);
                if (-FRAC_PI_3..=FRAC_PI_3).contains(&angle) {
                    self.attack.target = Some(target.id);
                    self.attack.angle = angle;
                    nearest = distance;
                }
            }
        }
    }

    pub(super) fn retarget(&mut self, combat: &Combat) {
        let c = &self.actor;
        if c.control_type != 0 {
            if (matches!(c.motion, 0x65..=0x68) || c.strike.hit_object.is_some())
                && let Some(t) = combat.object(c.target)
            {
                let d = t.position - c.position;
                let angle = between(d.x, d.z, c.rotation.y);
                if t.life >= 1. && angle.abs() <= 0.75 * PI {
                    self.attack.target = Some(t.id);
                    self.attack.angle = angle;
                }
            }
            return;
        }
        if self.actor.action_flags & 0x10 == 0 {
            return;
        }
        let Some(hit) = combat
            .target(self.actor.strike.hit_object)
            .filter(|t| (1000..10000).contains(&t.category) && t.definition != 0x33)
        else {
            return;
        };
        let check = |t: &Opponent| {
            let delta = t.position - self.actor.position;
            let angle = between(delta.x, delta.z, self.actor.rotation.y);
            (t.life >= 1.0 && angle.abs() <= 0.75 * PI).then_some((t.id, angle))
        };
        if let Some((id, angle)) = combat
            .target(self.attack.target)
            .and_then(check)
            .or_else(|| check(hit))
        {
            self.attack.target = Some(id);
            self.attack.angle = angle;
        } else {
            self.attack.target = None;
        }
    }

    pub(super) fn aim_attack(&mut self) {
        if self.attack.target.is_none() {
            return;
        }
        let step = if self.attack.angle < 0.0 {
            -0.20943952
        } else {
            0.20943952
        };
        self.attack.angle -= step;
        if (step > 0.0 && self.attack.angle > 0.0) || (step < 0.0 && self.attack.angle < 0.0) {
            self.turn(step);
        }
    }

    pub(in crate::player) fn hit_cancel(&mut self, combat: &Combat) -> bool {
        if self.attack.cancel_step == 0 {
            self.attack.cancel_target = None;
            self.attack.cancel_step = 1;
        }
        if self.attack.cancel_step == 1 {
            if let Some(t) = combat
                .object(self.actor.strike.hit_object)
                .filter(|t| t.human())
            {
                self.attack.cancel_target = Some(t.id);
                self.attack.cancel_step = 2;
            }
        } else if self.attack.cancel_step == 2
            && combat
                .object(self.attack.cancel_target)
                .is_some_and(|t| t.action_flags & 0x400 != 0)
        {
            self.attack.cancel_step = 3;
        }
        self.attack.cancel_step == 3
    }
}

impl Player {
    pub(in crate::player) fn down_attack(&mut self, combat: &Combat, port: u8) -> bool {
        if port != 0 || matches!(self.weapons.primary.kind, 19 | 25) {
            return false;
        }
        let c = &self.actor;
        let radius = 35.0 + c.radius;
        for target in &combat.targets {
            if !(1000..10000).contains(&target.category)
                || target.action_flags & 0x10000 == 0
                || target.life < 1.0
                || target.flags & 0x4000 != 0
            {
                continue;
            }
            let v = target.position - c.position;
            if !(-90.0..=50.0).contains(&v.y) {
                continue;
            }
            let reach = radius + target.radius;
            if v.x * v.x + v.z * v.z <= reach * reach {
                if between(v.x, v.z, self.model.angles.y).abs() > FRAC_PI_3 {
                    return false;
                }
                self.actor.change_action(0x37);
                return true;
            }
        }
        false
    }
}
