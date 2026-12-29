use super::{Player, Resources};
mod effects;
mod event;
mod multiple;
mod search;
mod single;
mod victim;
pub use event::KillEvent;
pub use search::{SecondTarget, StealthTarget};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Stealth {
    pub enabled: bool,
    pub timer: u16,
    pub opacity: f32,
    pub event: Option<KillEvent>,
    presentation: effects::Presentation,
}

impl Default for Stealth {
    fn default() -> Self {
        Self {
            enabled: true,
            timer: 0,
            opacity: 0.,
            event: None,
            presentation: Default::default(),
        }
    }
}

use crate::{
    Stage,
    mission::{ActorResponse, HitEvent, Mission},
};
use tenchu_assets::kurenai::sequence::Event;

impl Player {
    pub(super) fn stealth_shapes(&mut self) {
        for channel in [2, 3] {
            self.events.push(Event::Shape {
                channel,
                target: 0,
                blend: 1f32.to_bits() as i32,
            });
        }
    }

    pub(super) fn stealth_or_down(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> bool {
        self.actor.control_type == 0
            && (self.start_stealth(data, stage, m, timer) || self.down_attack(&m.combat))
    }

    pub fn start_stealth(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> bool {
        let Some(first) = self.stealth_target(data, stage, m) else {
            return false;
        };
        let second = self.second_stealth_target(stage, m, first);
        let (action, score_type) = if let Some(next) = second {
            self.move_mode = next.player_motion as u8;
            self.secondary_stealth_target = Some(next.id);
            if first.technique == 5 {
                (0x59, 11)
            } else {
                (0x57, 10)
            }
        } else {
            self.actor.offset_release = 13;
            match first.technique {
                1 => (0x4b, 0),
                2 => (0x4f, 2),
                3 => (0x51, 1),
                4 => (0x4d, 3),
                5 => (0x53, 4),
                6 => (0x55, 5),
                _ => unreachable!(),
            }
        };
        self.stealth_cancel = None;
        self.stealth_shapes();
        let c = &mut self.actor;
        c.damage.target = Some(first.id);
        c.damage.source = Some(c.id);
        c.action_flags |= 0x200;
        c.action_flags2 = (c.action_flags2 & !0x200100) | 0x18;
        c.change_action(action);
        c.drop_step = 0;
        self.stealth_bonus_disabled = m.stealth.timer < 6;
        let victims = [
            Some((first.id, second.map(|s| s.first_motion as u8))),
            second.map(|s| (s.id, Some(s.second_motion as u8))),
        ];
        let scored = victims.iter().flatten().all(|&(id, _)| {
            m.combat
                .target(Some(id))
                .is_some_and(|t| t.action_flags2 & 0x100000000 == 0)
        });
        if scored {
            m.score.stealth_kill(score_type);
        }
        let extra = if self.stealth_bonus_disabled {
            m.score.extra_stealth =
                m.score
                    .extra_stealth
                    .wrapping_add(if second.is_some() { 15 } else { 10 });
            if second.is_some() { 2 } else { 1 }
        } else {
            0
        };
        // For a double kill the second victim gets the first kaiden roll.
        let second_points = second.map(|_| m.kaiden(100, timer()) + extra);
        let first_points = m.kaiden(100, timer()) + extra;
        for (id, motion) in victims.into_iter().flatten() {
            let points = if id == first.id {
                first_points
            } else {
                second_points.unwrap()
            };
            m.actor_response(
                id,
                ActorResponse::Assassinate {
                    source: c.id,
                    definition: c.definition,
                    action: action + 1,
                    motion,
                    points,
                    scored,
                },
            );
            if let Some(t) = m.combat.object_mut(Some(id)) {
                t.life = 0.;
                t.body = crate::combat::Hit::None;
                t.action = action + 1;
                t.action_flags |= 0x4000;
                t.action_flags2 = (t.action_flags2 | 8) & !0x200100;
                if scored {
                    t.action_flags2 |= 0x100000000;
                }
                t.flags &= !0x80000400;
            }
        }
        if self.stealth_bonus_disabled {
            m.hit_events.push(HitEvent::SimpleEffect(52));
        }
        m.game.shift_locks = m.game.shift_locks.wrapping_add(1);
        m.game.timer_stopped = true;
        m.stealth.event = Some(KillEvent::new(first.id, action, score_type as i16));
        true
    }
}
