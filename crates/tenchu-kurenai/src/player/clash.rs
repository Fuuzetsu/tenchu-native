use super::{Player, Resources, Result, Stage, Vec3, sin_cos, wrap};
use crate::{
    input::SQUARE,
    math::between,
    mission::{ActorResponse, HitEvent, Mission, grab_blocked},
};
use std::f32::consts::{FRAC_PI_3, FRAC_PI_6, PI};
use tenchu_assets::kurenai::sequence::Event;

const CLASH: u64 = 0x10000000000;
const ELIGIBLE: u32 = 0x100000;

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Clash {
    pub presses: i16,
    pub outcome: i16,
    pub sound_frames: i16,
    pub return_blend: i16,
}

fn win_chance(difference: i32) -> i32 {
    50 + difference.signum() * (difference.abs() / 3).min(4) * 10
}

impl Player {
    pub(super) fn try_clash(
        &mut self,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> bool {
        let c = &mut self.actor;
        if c.control_type != 0
            || c.life < 1.
            || !c.strike.active()
            || c.strike.flags & ELIGIBLE == 0
        {
            return false;
        }
        for i in 0..m.combat.targets.len() {
            if m.combat.pair_claimed(i) {
                continue;
            }
            let t = &mut m.combat.targets[i];
            if t.life < 1.
                || !t.strike.active()
                || t.strike.flags & ELIGIBLE == 0
                || t.action_flags & 0x404 != 0
            {
                continue;
            }
            let d = t.position - c.position;
            let reach = (80. + c.radius) + t.radius;
            let angle = wrap(t.yaw - c.rotation.y);
            if !(d.y.abs() <= 3.
                && d.x * d.x + d.z * d.z <= reach * reach
                && angle.abs() >= 2. * FRAC_PI_3
                && (-FRAC_PI_6..=FRAC_PI_6).contains(&between(d.x, d.z, c.rotation.y)))
            {
                continue;
            }
            let id = t.id;
            if m.random.integer(100, timer()) > 50 {
                t.strike.flags &= !ELIGIBLE;
                let flags = t.strike.flags;
                m.actor_response(id, ActorResponse::AttackFlags(flags));
                continue;
            }
            let Some(pose) = m.combat.poses.get(&id) else {
                continue;
            };
            if grab_blocked(
                stage,
                c.stage_position,
                c.radius,
                pose.bones[1].w_axis.truncate(),
            ) {
                continue;
            }
            c.change_action(0x4a);
            c.damage.source = Some(c.id);
            c.damage.target = Some(id);
            t.action = 0x4a;
            t.step = 0;
            t.flags |= 0x40;
            t.action_flags2 |= 0x200;
            m.actor_response(id, ActorResponse::Clash(c.id));
            return true;
        }
        false
    }

    fn clash_effect(&self, m: &mut Mission, kind: u16) {
        m.hit_events.push(HitEvent::Effect {
            actor: self.actor.id,
            kind,
            position: self.model.bone_position(15),
            angles: self.model.angles,
        });
    }

    fn clash_ending(&mut self, data: &Resources, won: bool, player: bool) -> Result<()> {
        self.change_motion(data, if won { 38 } else { 39 }, 0)?;
        self.actor.clash.return_blend = if won { 5 } else { 16 };
        if player {
            self.actor.action_flags &= !CLASH;
            self.actor.step = if won { 4 } else { 6 };
        } else {
            self.actor.flags &= !0x40;
            self.actor.step = if won { 3 } else { 5 };
        }
        Ok(())
    }

    pub(super) fn player_clash(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.actor.step >= 4 {
            return self.clash_recovery(data, m);
        }
        let id = self
            .actor
            .damage
            .target
            .ok_or("Missing Kurenai clash opponent")?;
        // enemy_reset can free the skin before the retry warp. Only step
        // zero reads its pose. The running clash still reads the last
        // action flags and press count through the damage target.
        let target = *if self.actor.step == 0 {
            m.combat.partner(id)
        } else {
            m.combat.damage_owner(Some(id))
        }
        .ok_or("Missing Kurenai clash opponent state")?;
        if self.actor.step == 0 {
            self.actor.think(6);
            self.actor.action_flags2 |= 8;
            if target.step != 0 {
                self.camera_action = 0;
                let yaw = m.combat.object_yaw(&target);
                self.set_yaw(wrap(yaw + PI));
                self.change_motion(data, 37, 0)?;
                self.actor.begin_pair(m, id);
                self.model.hold(false);
                self.actor.action_flags = CLASH;
                self.actor.flags |= 0x40;
                m.start_clash_flash(&self.actor, 4, 10);
                self.clash_effect(m, 61);
                self.weapons
                    .event(Event::Weapon(true), &self.actor, &mut self.model);
                self.actor.clash.sound_frames = 30;
                self.actor.step = 1;
            }
            return Ok(());
        }
        if self.actor.step == 1 {
            self.actor.action_flags2 &= !0x200;
            self.actor.clash.presses = 0;
            if target.action_flags & CLASH == 0 {
                return self.clash_ending(data, false, true);
            }
            self.actor.clash_frames = 120;
            self.clash_effect(m, 66);
            self.actor.step = 2;
        }
        if self.actor.step == 2 {
            let sound = self.actor.clash.sound_frames;
            self.actor.clash.sound_frames -= 1;
            if sound < 0 {
                m.hit_events.push(self.actor.sound_event(40));
                self.actor.clash.sound_frames = (m.random.integer(8, timer()) + 70) as i16;
            }
            if target.action_flags & CLASH == 0 {
                return self.clash_ending(data, false, true);
            }
            let remaining = self.actor.clash_frames;
            self.actor.clash_frames -= 1;
            if remaining > 0 {
                if self.input.buttons.pressed & SQUARE != 0 {
                    self.actor.clash.presses += 1;
                }
                return Ok(());
            }
            self.actor.step = 3;
        }
        if self.actor.step == 3 {
            let difference = i32::from(self.actor.clash.presses) - i32::from(target.clash_presses);
            let won = m.random.integer(100, timer()) < win_chance(difference);
            self.clash_ending(data, won, true)?;
            m.actor_response(id, ActorResponse::ClashOutcome(if won { 3 } else { 2 }));
            self.actor.end_pair(m, false);
        }
        Ok(())
    }

    fn clash_recovery(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        self.camera_action = 0;
        if self.actor.step == 4 && self.model.index >= 16 {
            m.hit_events.push(self.actor.sound_event(38));
            self.actor.step = 5;
        }
        if self.actor.step <= 5
            && self.model.index >= 25
            && self.input.buttons.buffered & SQUARE != 0
        {
            self.actor.flags &= !0x40;
            self.actor.change_action(0x33);
        } else if self.motion_end() {
            self.actor.flags &= !0x40;
            let blend = self.actor.clash.return_blend;
            self.neutral_motion(data, blend, blend)?;
        }
        Ok(())
    }

    pub(super) fn enemy_clash(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let opponent = self.actor.damage.source;
        let source = || {
            m.combat
                .partner(opponent.ok_or("Missing Kurenai clash source")?)
                .ok_or("Missing Kurenai clash source state")
        };
        if self.actor.step == 0 {
            let source = source()?;
            self.actor.think(13);
            self.camera_action = 0;
            self.actor.action_flags = CLASH;
            self.actor.action_flags2 |= 0x18;
            self.actor.flags |= 0x40;
            let d = self.actor.stage_position - source.stage_position;
            self.action_facing = wrap(d.x.atan2(d.z));
            self.set_yaw(self.action_facing);
            let (s, c) = sin_cos(self.action_facing);
            self.actor.position = source.stage_position + Vec3::new(s * 110., 0., c * 110.);
            self.model.set_position(self.actor.position);
            self.change_motion(data, 37, 0)?;
            self.weapons
                .event(Event::Weapon(true), &self.actor, &mut self.model);
            self.model.hold(false);
            self.actor.step = 1;
            return Ok(());
        }
        if self.actor.step == 1 {
            self.actor.action_flags2 &= !0x200;
            self.actor.clash.outcome = 0;
            self.actor.clash.presses = 0;
            self.actor.step = 2;
        }
        if self.actor.step == 2 {
            match self.actor.clash.outcome {
                0 => self.actor.clash.presses = (m.random.integer(2, timer()) + 2) as i16,
                1 => {
                    self.actor.step = 1;
                    return Ok(());
                }
                n @ (2 | 3) => return self.clash_ending(data, n == 2, false),
                _ => (),
            }
            if source()?.action_flags & CLASH == 0 {
                self.clash_ending(data, false, false)?;
            }
            return Ok(());
        }
        if self.actor.step == 3 && self.model.index >= 16 {
            m.hit_events.push(self.actor.sound_event(38));
            self.actor.step = 4;
        }
        if self.actor.step <= 4 && self.model.index >= 28 {
            if m.random.integer(3, timer()) != 0 {
                self.model.flags |= 0x100;
                self.actor.change_action(0x33);
                return Ok(());
            }
            self.actor.step = 5;
        }
        if self.motion_end() {
            self.model.flags |= 0x100;
            let blend = self.actor.clash.return_blend;
            self.neutral_motion(data, blend, blend)?;
        }
        Ok(())
    }
}
