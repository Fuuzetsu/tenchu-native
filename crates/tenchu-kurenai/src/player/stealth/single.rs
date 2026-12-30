use super::{ActorResponse, Event, HitEvent, Mission, Player, Resources, Stage};
use crate::{
    collision::{Query, Search},
    ground::Ground,
    input::{CIRCLE, R1, SQUARE},
};
use glam::Vec3;
use tenchu_assets::{Result, kurenai::player::Hero};

fn stand_height(stage: &Stage, p: Vec3) -> Option<f32> {
    let height = Ground::new(stage).height(p).y;
    let delta = height - p.y;
    let query = Query {
        mask: 0x20000,
        exclude: 0,
        player: true,
    };
    query
        .search(
            &stage.groups,
            p - Vec3::Y * 50.,
            Vec3::Y * delta.min(200.),
            Search::Line,
        )
        .line
        .map(|hit| hit.position.y)
        .or((delta <= 200.).then_some(height))
}

impl Player {
    pub(super) fn start_technique(&mut self, m: &mut Mission) {
        let c = &mut self.actor;
        c.think(6);
        m.evaluation.stealth_kills = m.evaluation.stealth_kills.wrapping_add(1);
        c.action_flags = 0x200;
        c.flags |= 0x40;
        c.action_flags2 |= 8;
    }

    pub(in crate::player) fn single_stealth(
        &mut self,
        data: &Resources,
        m: &mut Mission,
    ) -> Result<()> {
        let id = self
            .actor
            .damage
            .target
            .ok_or("Missing Kurenai stealth target")?;
        let ayame = data.definition.hero == Hero::Ayame;
        let (motion, technique, airborne) = match self.actor.action {
            0x4b => (156, 0, !ayame),
            0x4d => (154, 1, false),
            0x4f => (158, 2, false),
            0x51 => (160, 3, false),
            0x53 => (162, 5, true),
            0x55 => (164, 4, true),
            _ => unreachable!(),
        };
        let technique = technique + if ayame { 14 } else { 0 };
        self.model.lod = 0;
        match self.actor.step {
            0 => {
                if technique == 17 {
                    self.weapons.flags |= 0x10;
                }
                self.start_technique(m);
                let victim = m
                    .combat
                    .object(Some(id))
                    .ok_or("Missing Kurenai stealth victim")?;
                self.actor.rotation = m
                    .combat
                    .poses
                    .get(&id)
                    .map_or(Vec3::Y * victim.yaw, |p| p.rotation);
                self.model.set_direction(self.actor.rotation);
                self.actor.position = victim.stage_position;
                self.model.set_position(self.actor.position);
                self.change_motion(data, motion, 0)?;
                self.actor.begin_pair(m, id);
                if airborne {
                    self.actor.action_flags |= 4;
                }
                self.model.hold(true);
                self.tech_camera_target(m, Some(id), technique);
                self.actor.disguise_time = 0;
                self.actor.step = 1;
            }
            1 => {
                self.actor.begin_pair(m, id);
                self.actor.step = 2;
            }
            2 => {
                self.stealth_bonus(data, m, id, None, technique);
                if self.motion_end() {
                    self.actor.action_flags &= !0x204;
                    self.actor.step = 3;
                } else if self.input.buttons.pressed & CIRCLE != 0
                    || self.actor.offset_partner.is_some()
                        && m.combat.poses.get(&id).is_some_and(|v| {
                            (self.model.translation.y - v.translation.y).abs() > 90.
                        })
                {
                    self.request_cancel();
                }
            }
            3 => {
                self.actor.end_pair(m, false);
                self.actor.flags &= !0x40;
                self.actor.action_flags &= !4;
                self.neutral_motion(data, 0, 0)?;
            }
            _ => (),
        }
        Ok(())
    }

    pub(super) fn stealth_bonus(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        id: usize,
        second: Option<usize>,
        technique: u8,
    ) {
        let active = self.motion_event < 0;
        let c = &mut self.actor;
        match c.drop_step {
            0 => {
                self.stealth_effect_shown = false;
                if self.motion_event & 0x40 != 0 {
                    c.drop_step = if self.stealth_bonus_disabled { 10 } else { 1 };
                }
            }
            1 | 2 => {
                if c.drop_step == 1 && active {
                    m.stealth_spark(51);
                    self.stealth_effect_shown = true;
                    c.drop_step = 2;
                }
                if self.input.buttons.pressed & SQUARE != 0 {
                    if active {
                        for victim in [Some(id), second].into_iter().flatten() {
                            m.actor_response(victim, ActorResponse::StealthPoint);
                        }
                        m.score.extra_stealth = m.score.extra_stealth.wrapping_add(5);
                        c.drop_step = 10;
                    } else {
                        c.drop_step = 5;
                    }
                }
            }
            5 if active && !self.stealth_effect_shown => {
                m.stealth_spark(51);
                self.stealth_effect_shown = true;
                c.drop_step = 6;
            }
            10 if self.motion_event & 0x40 == 0 => {
                c.drop_step = 11;
                match technique {
                    0..=5 => {
                        let kind = [2, 1, 5, 3, 7, 6][technique as usize];
                        m.xray(data, i16::from(kind));
                        m.hit_events.push(HitEvent::Xray(kind));
                    }
                    14..=19 => {
                        m.negate(c, 30);
                        self.events.push(Event::Neate(30));
                    }
                    7..=9 | 11..=13 | 21..=23 | 25..=27 => {
                        let group = match technique {
                            7..=9 => 6 + (technique - 7) * 2,
                            11..=13 => (technique - 11) * 2,
                            21..=23 => 18 + (technique - 21) * 2,
                            _ => 12 + (technique - 25) * 2,
                        };
                        if let Some(victim) = m.combat.object(Some(id)) {
                            let sequence = group + u8::from(c.step == 2);
                            let enemy = victim.definition;
                            m.ranbu(data, enemy, sequence);
                            m.hit_events.push(HitEvent::Ranbu(enemy, sequence));
                        }
                    }
                    _ => (),
                }
            }
            12 => {
                m.xray(data, 5);
                m.hit_events.push(HitEvent::Xray(5));
                c.drop_step = 11;
            }
            _ => (),
        }
    }

    pub(super) fn request_cancel(&mut self) {
        self.stealth_cancel = Some(self.actor.action);
        self.actor.step = 0;
    }

    pub(in crate::player) fn cancel_stealth(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
    ) -> Result<()> {
        if self.actor.step == 0 {
            self.camera_action = 0;
            self.actor.flags &= !0x40;
            self.model.hold(false);
            self.actor.position = self.actor.stage_position;
            let ground = if self.actor.action_flags & 4 != 0 {
                stand_height(stage, self.actor.position)
            } else {
                Some(self.actor.position.y)
            };
            if let Some(height) = ground {
                self.change_motion(
                    data,
                    if self.input.buttons.held & R1 != 0 {
                        0x6a
                    } else {
                        0
                    },
                    0,
                )?;
                self.actor.position.y = height;
                self.actor.stage_position.y = height;
                self.model.set_position(self.actor.position);
            } else {
                self.change_motion(data, 0x45, 0)?;
            }
            let multiple = matches!(self.actor.action, 0x57 | 0x59);
            let second = if multiple {
                self.secondary_stealth_target
            } else {
                None
            };
            for actor in [self.actor.damage.target, second].into_iter().flatten() {
                m.hit_events
                    .push(HitEvent::CancelStealth { actor, multiple });
            }
            self.actor.end_pair(m, false);
            m.kill_tech_camera(self.actor.id, false);
            self.air.steer_delay = 2;
            self.actor.step = 1;
        }
        match self.actor.step {
            1 => {
                self.air.steer_delay -= 1;
                if self.air.steer_delay < 0 {
                    self.actor.step = 2;
                }
            }
            2 => {
                self.actor.action_flags &= !0x200;
                self.actor.step = 3;
            }
            3 => {
                self.stealth_cancel = None;
                self.actor.change_action(match self.actor.motion {
                    0x6a => 8,
                    0x45 => 0x19,
                    _ => 1,
                });
            }
            _ => (),
        }
        Ok(())
    }

    pub(in crate::player) fn cancel_victim(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        multiple: bool,
    ) -> Result<()> {
        if if multiple {
            self.actor.action_flags & 4 == 0
        } else {
            self.actor.offset_release != 0
        } {
            self.actor.position = self.actor.stage_position;
            self.change_motion(data, 0x43, 0)?;
            if self.actor.action != 0x21 {
                self.actor.change_action(0x21);
                self.actor.action_flags = 0x8000;
            }
            self.actor.update_contact(&mut m.combat, false);
        }
        Ok(())
    }
}
