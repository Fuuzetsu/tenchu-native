use super::{Cancel, Mission, Player, boss::step_motion};
use crate::{
    input::{CROSS, SQUARE},
    mission::HitEvent,
};
use std::f32::consts::FRAC_PI_3;

impl Player {
    fn bowgun_warning(&mut self, m: &Mission) {
        let Some(id) = m.master.communication_sender else {
            return;
        };
        let c = &mut self.actor;
        c.communication_move = 0;
        let held = match m.master.communication {
            3 | 6 => {
                c.communication_move = 1;
                let Some(target) = m
                    .bowgun_warning_position()
                    .or_else(|| m.combat.players[0].as_ref().map(|p| p.stage_position))
                else {
                    return;
                };
                let d = c.stage_position - target;
                if d.x * d.x + d.z * d.z >= 62500. {
                    return;
                }
                0x4000
            }
            1 | 2 | 4 | 5 => {
                let Some(sender) = m.combat.partner(id) else {
                    return;
                };
                let Some(turn) = c.bowgun_turn(sender.stage_position, sender.yaw) else {
                    return;
                };
                if (0. ..2. * FRAC_PI_3).contains(&turn) {
                    0x2000
                } else if (-2. * FRAC_PI_3..0.).contains(&turn) {
                    0x8000
                } else {
                    0x4000
                }
            }
            _ => return,
        };
        self.input.buttons.held = held;
        self.input.buttons.pressed = SQUARE;
    }

    pub(super) fn bs04_branch(&mut self, m: &mut Mission, timer: &mut impl FnMut() -> u16) {
        let combo = &self.attack.combo;
        let i = combo.current;
        let solo = combo.second;
        if !solo && matches!(i,0..=2|6..=8) {
            self.bowgun_warning(m);
        }
        let buttons = self.input.buttons;
        let attack = buttons.pressed & SQUARE != 0;
        let step = buttons.pressed & CROSS != 0;
        let back = buttons.held & 0x4000 != 0;
        let left = buttons.held & 0x8000 != 0;
        let right = buttons.held & 0x2000 != 0;
        let side = step_motion(buttons.held);
        let straight = self.actor.motion == 0x66;
        let cancel = if solo {
            match i {
                1 if step => Cancel::Directional(7, if left { 0x67 } else { 0x68 }),
                2 if step => Cancel::Directional(15, side),
                10 if step => Cancel::Directional(11, side),
                _ if !attack => return,
                1 | 5 | 13 if back => Cancel::Action(0x35),
                0 | 1 | 5 | 7 | 8 | 12 | 13 => Cancel::Chain(i + 1),
                2 => Cancel::Chain(if back { 3 } else { 5 }),
                6 => Cancel::Chain(3),
                9 => {
                    if back {
                        Cancel::Action(0x37)
                    } else {
                        Cancel::Chain(10)
                    }
                }
                10 => Cancel::Chain(4),
                11 if straight => Cancel::Action(if back { 0x37 } else { 0x38 }),
                11 => Cancel::Chain(12),
                14 => Cancel::Chain(if back { 3 } else { 4 }),
                15 => {
                    if straight {
                        Cancel::Action(0x37)
                    } else {
                        Cancel::Chain(8)
                    }
                }
                _ => return,
            }
        } else {
            match i {
                5 if attack && !straight => Cancel::Chain(6),
                10 if attack => Cancel::Chain(6),
                11 if attack => Cancel::Action(0x34),
                0..=2 | 6..=8 if attack => {
                    if back {
                        Cancel::Action(0x3e)
                    } else if left {
                        Cancel::Action(0x3f)
                    } else if right {
                        Cancel::Action(0x40)
                    } else if i == 2 || i == 8 {
                        Cancel::Chain(4)
                    } else {
                        if i == 0 || i == 6 {
                            m.hit_events.push(HitEvent::Communication {
                                sender: self.actor.id,
                                target: None,
                                kind: 11,
                                frames: 40,
                            });
                        } else if m.random.integer(100, timer()) < if i == 1 { 70 } else { 100 } {
                            m.hit_events.push(HitEvent::Communication {
                                sender: self.actor.id,
                                target: None,
                                kind: 12,
                                frames: 10,
                            });
                        }
                        Cancel::Chain(i + 1)
                    }
                }
                1 if step => Cancel::Directional(5, side),
                2 if step => Cancel::Directional(if side == 0x66 { 11 } else { 10 }, side),
                8 if step => Cancel::Directional(9, side),
                _ => return,
            }
        };
        let combo = &mut self.attack.combo;
        combo.cancel = cancel;
        combo.variant = match cancel {
            Cancel::Chain(_) if solo && matches!(i, 11 | 15) => 13,
            Cancel::Chain(next) | Cancel::Directional(next, _) => next,
            Cancel::Action(_) if solo => 0,
            _ => return,
        };
        self.actor.flags |= 0x20000;
    }
}
