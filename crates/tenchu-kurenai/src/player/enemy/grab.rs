use super::{Actor, Enemy, HitEvent, Mission, Resources, Stage};
use crate::{
    math::{between, wrap},
    mission::grab_blocked,
};
use std::f32::consts::FRAC_PI_3;

impl Actor {
    fn can_be_grabbed(&self) -> bool {
        let t = &self.actor;
        t.life >= 1.
            && t.action_flags & 0x1000085e364 == 0
            && (t.control_type != 0 || t.action_flags & 0x100400 == 0)
            && !t.strike.active()
            && self.offset_prohibition <= 0
            && t.action_flags2 & 0x8800000 == 0
            && t.flags & 0x4000 == 0
    }

    fn grab_role(&mut self, source: usize, target: usize, attacker: bool) {
        let c = &mut self.actor;
        c.think(6);
        c.flags = (c.flags | 0x40) & !0x400;
        c.action_flags = 0x2000;
        c.damage.source = Some(source);
        c.damage.target = Some(target);
        c.offset_release = i8::from(attacker);
        self.model.bone10 = Default::default();
    }
}

impl Enemy {
    pub(super) fn grab(
        &mut self,
        data: &Resources,
        stage: &Stage,
        player: &mut Actor,
        m: &mut Mission,
    ) -> bool {
        let c = &mut self.unit.actor;
        let def = data.character(c);
        if self.state.buttons & 0x20 == 0 || !def.actions[0x42] {
            return false;
        }
        let target = &mut player.actor;
        if !matches!(target.category,1..=3|100..10000)
            || matches!(target.model_resource, 0x14 | 0x22..=0x24 | 0x33)
        {
            return false;
        }
        let special = target.model_resource == 0x11;
        if special || matches!(target.model_resource, 0x28..=0x2b) || !target.ready_to_guard() {
            target.flags |= 0x800000;
        } else {
            target.flags &= !0x800000;
        }
        target.update_contact(&mut m.combat, true);
        if !player.can_be_grabbed() {
            return false;
        }
        let delta = player.actor.stage_position - c.stage_position;
        let reach = (c.radius + def.offset_reach) + player.actor.radius;
        let yaw = self.unit.model.angles.y;
        let mut dest = player.model.bone_position(1);
        if matches!(c.definition, 1 | 11) {
            dest.y += def.bottom;
        }
        if delta.y.abs() > 20.
            || delta.x * delta.x + delta.z * delta.z > reach * reach
            || wrap(player.model.angles.y - yaw).abs() < 2. * FRAC_PI_3
            || between(delta.x, delta.z, yaw).abs() > FRAC_PI_3
            || grab_blocked(stage, c.stage_position, c.radius, dest)
        {
            return false;
        }
        let source = c.id;
        let target = player.actor.id;
        c.previous_life = c.life;
        m.hit_events.push(HitEvent::LifeGauge {
            actor: source,
            reset: false,
        });
        self.unit.grab_role(source, target, true);
        player.grab_role(source, target, false);
        let c = &mut self.unit.actor;
        let t = &mut player.actor;
        if special {
            c.set_action(0x44);
            c.damage.target_motions = Some(t.definition);
            c.damage.owner = Some(source);
            c.action_flags2 |= 0x800020;
            t.change_action(0x45);
            t.action_flags2 &= !0x20;
        } else {
            c.change_action(0x42);
            c.action_flags2 &= !0x20;
            t.set_action(0x43);
            t.action_flags2 |= 0x800020;
            t.damage.target_motions = Some(c.definition);
        }
        t.damage.owner = Some(source);
        if (self.state.buttons & 4 != 0 || c.guard.mode == 5) && def.actions[0x46] {
            c.alternate_grab = true;
            t.alternate_grab = true;
        }
        t.update_contact(&mut m.combat, true);
        true
    }
}
