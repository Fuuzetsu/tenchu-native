use super::{Load, Streaming};
use crate::{Stage, mission::Mission, player::Player};
use std::f32::consts::{FRAC_PI_4, PI};

pub(crate) fn direction(player: &Player) -> u32 {
    // GetFrontModelDirection uses object.rotation, written by motionExecuteGame.
    // The character's stage rotation can still contain the pre-motion heading.
    let yaw = player.model.rotation.y;
    if yaw > -FRAC_PI_4 && yaw < FRAC_PI_4 {
        8
    } else if (FRAC_PI_4..3. * PI / 4.).contains(&yaw) {
        2
    } else if yaw <= -FRAC_PI_4 && yaw > -3. * PI / 4. {
        1
    } else {
        4
    }
}

impl Streaming {
    pub(super) fn event(
        &mut self,
        stage: &Stage,
        m: &mut Mission,
        p: &Player,
        partner: Option<&Player>,
    ) -> i8 {
        let ep = stage.episode;
        let c = &p.actor;
        let pos = c.position;
        let mut event = stage
            .events
            .get(1)
            .map_or(0, |a| a.lookup(pos.into()) as i8);
        let step = m.game.judgment;
        if matches!(ep, 7 | 8) {
            if matches!(step, 5 | 6) {
                self.door_locks &= !1;
            } else {
                self.door_locks |= 1;
            }
        }
        if ep >= 18 {
            return if ep == 32 { event } else { 0 };
        }
        if self.pending.is_some() {
            if m.game.stage_read_status == 1 {
                self.current = self.pending.take();
                m.game.stage_read_status = 4;
                self.queue.clear();
            }
            return 0;
        }
        // Only routes carrying a warp point relocate both heroes. The
        // revolving wall below still checks its own rider.
        let partner_ready = partner.is_none_or(|p| m.game.can_shift(&p.actor));
        if ep == 2 && m.game.stage_events & 3 != 0 {
            if m.game.stage_events & 2 == 0
                && partner_ready
                && self.request(m, p, Load::Route(4), 5)
            {
                m.game.stage_events |= 2;
            }
            return 0;
        }
        if matches!(ep, 7 | 8) && self.gimmicks & 0x40000000 != 0 {
            if self.gimmicks & 0x100 == 0 {
                if self.gimmicks & 0xff == 0 && !self.loaded(&self.plan.stage03_gate[0]) {
                    self.gimmicks |= 0x100;
                    let rider = if self.partner_wall {
                        partner.unwrap_or(p)
                    } else {
                        p
                    };
                    self.request(m, rider, Load::Gate, 0x28);
                }
            } else if m.game.stage_read_status == 1 {
                self.gimmicks &= !0x100;
            }
        }
        let crawling = c.action_flags & 0x40000 != 0;
        if ep <= 2 && event == 92 && pos.x > 4750. {
            event = 93;
        } else if crawling && c.action_flags2 & 0x80000000 != 0 {
            event = match (ep, event) {
                (0..=2, 31) => 93,
                (0..=2, 32) => 92,
                (7 | 8, 31 | 32) => event + 55,
                (15, 31) => 81,
                (15, 32..=36) => event + 51,
                _ => event,
            };
        }
        let (base, flags) = match (ep, event) {
            (2, 90 | 91) if step == 2 => return event,
            (0..=2, 90..=93) => (90, 0x15),
            (3, 90) => return event,
            (3, 91) | (4, 92) => (90, 0x105),
            (3, 92) if step == 2 => (90, 0x105),
            (4, 90 | 91) => (90, 0x15),
            (5 | 6, 80 | 81) => (80, 0x15),
            (7 | 8, 82) if matches!(step, 1 | 2) => return event,
            (7 | 8, 86) if !crawling => return event,
            (7 | 8, 88 | 89) if c.action_flags & 0x20000000 == 0 => return event,
            (7 | 8, 80..=89) => (80, 0x15),
            (7 | 8, _) => {
                if m.game.stage_events & 0x80 != 0 && self.request(m, p, Load::Route(2), 0) {
                    m.game.stage_events &= !0x80;
                }
                return event;
            }
            (11, 80) => (80, 0x105),
            (14, 90) if self.markers_left != 0 => return event,
            (13 | 14, 90) => (90, 0x105),
            (15, 80..=87) => (80, 0x15),
            (16, 93) if step == 1 => return event,
            (16 | 17, 93) => {
                if ep == 17 {
                    event = 94;
                }
                (80, 0x105)
            }
            (16 | 17, 88..=92) => (80, 0x15),
            (15..=17, 80..=93) => return event,
            (15..=17, _) => {
                if m.game.stage_events & 8 != 0 && self.request(m, p, Load::Route(8), 0) {
                    m.game.stage_events &= !8;
                }
                return event;
            }
            _ => return event,
        };
        let index = (event - base) as usize;
        let route = &self.plan.routes[index];
        if partner_ready
            && (ep == 11 || pos.y >= route.minimum_height)
            && (matches!(ep, 0..=2 | 5 | 6) || !self.loaded(&route.blocks[0]))
            && route.directions & direction(p) != 0
        {
            if ep >= 16 && flags == 0x105 {
                self.landscape = 1;
            }
            self.request(m, p, Load::Route(index), flags);
        }
        event
    }
}
