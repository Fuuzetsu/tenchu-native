use super::{Cancel, Player};
use crate::input::{CROSS, SQUARE};

pub(super) fn step_motion(held: u16) -> i32 {
    if held & 0x8000 != 0 {
        0x67
    } else if held & 0x2000 != 0 {
        0x68
    } else {
        0x66
    }
}

impl Player {
    pub(super) fn boss_branch(&mut self) {
        let buttons = self.input.buttons;
        let attack = buttons.pressed & SQUARE != 0;
        let step = buttons.pressed & CROSS != 0;
        let back = buttons.held & 0x4000 != 0;
        let motion = step_motion(buttons.held);
        let combo = &mut self.attack.combo;
        let cancel = match (self.actor.definition, combo.current) {
            (_, 0) if attack => Cancel::Chain(1),
            (2, 1 | 7 | 8 | 9) if attack && back => Cancel::Chain(4),
            (2, 1 | 7 | 8 | 9) if attack => Cancel::Chain(combo.current + 1),
            (2, 1) if step => Cancel::Directional(3, motion),
            (2, 2 | 10) if attack => Cancel::Chain(6),
            (2, 2) if step => Cancel::Directional(7, motion),
            (2, 3) if attack && self.actor.motion == 0x66 => Cancel::Action(0x34),
            (2, 3) if attack => Cancel::Chain(6),
            (2, 8) if step => Cancel::Directional(
                11,
                if buttons.held & 0x2000 != 0 {
                    0x68
                } else {
                    0x67
                },
            ),
            (2, 9 | 11) if step => Cancel::Chain(12),
            (2, 12) if attack && back => Cancel::Action(0x34),
            (2, 12) if attack => Cancel::Chain(5),
            (5, 1) if attack => Cancel::Chain(2),
            (5, 1) if step => Cancel::Directional(5, 0x66),
            (5, 2 | 12) if attack && back => Cancel::Chain(7),
            (5, 2) if attack => Cancel::Chain(6),
            (5, 4) if step => Cancel::Directional(9, motion),
            (5, 4) if attack => Cancel::Chain(3),
            (5, 5) if attack => Cancel::Action(if back { 0x34 } else { 0x35 }),
            (5, 6) if attack => Cancel::Chain(if back { 3 } else { 4 }),
            (5, 2 | 6) if step => Cancel::Directional(10, motion),
            (5, 10 | 11) if attack => Cancel::Chain(combo.current + 1),
            (5, 12) if attack => Cancel::Chain(14),
            (5, 12) if step => Cancel::Directional(13, motion),
            (5, 14) if attack && back => Cancel::Action(0x35),
            (5, 14) if attack => Cancel::Chain(3),
            _ => return,
        };
        combo.cancel = cancel;
        match cancel {
            Cancel::Chain(i) | Cancel::Directional(i, _) => combo.variant = i,
            Cancel::Action(_) if self.actor.definition == 5 => combo.variant = 0,
            _ => return,
        }
        self.actor.flags |= 0x20000;
    }
}
