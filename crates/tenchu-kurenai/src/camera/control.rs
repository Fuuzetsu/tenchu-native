use crate::input::{Buttons, L1, R2};

pub(super) fn mode(mut action: u16, buttons: Buttons, frames: &mut i16, flags: &mut u32) -> u16 {
    *flags &= !1;
    if buttons.held & L1 != 0 {
        match action {
            0..=2 if *frames < 8 => *frames += 1,
            0..=2 => {
                action = 0x17;
                *flags |= 1;
            }
            3 | 8..=14 => {
                action = if action == 3 { 0x18 } else { action + 18 };
                *frames = 8;
                *flags |= 1;
            }
            5 => {
                action = 0x19;
                *flags |= 1;
            }
            0x10 | 0x12 | 0x14 => {
                action = 0x21 + (action - 0x10) / 2;
                *flags |= if action == 0x23 { 0x23 } else { 1 };
            }
            4 | 6 | 7 | 0x11 | 0x13 | 0x15..=0x22 | 0x24 => *flags |= 1,
            _ => (),
        }
        if buttons.pressed & L1 != 0 {
            action |= 0x4000;
        }
        action |= 0x8000;
    } else {
        *frames = 0;
        if buttons.held & R2 != 0 {
            if matches!(action, 0..=4 | 6 | 0x11 | 0x13) {
                action |= 0x8000;
            }
        } else {
            if matches!(action, 0x17..=0x24) {
                *flags |= 1;
            }
            if matches!(action, 0x12 | 0x17..=0x26) {
                action |= 0x8000;
            }
        }
    }
    if *flags & 2 != 0 {
        action |= 0x2000;
        *flags &= !2;
    }
    action
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::L2;

    #[test]
    fn lock_changes_the_aim_mode_after_look_releases() {
        let mut frames = 0;
        let mut flags = 0;
        let mut b = Buttons {
            held: L1 | R2,
            pressed: L1,
            ..Default::default()
        };
        assert_eq!(mode(0x24, b, &mut frames, &mut flags), 0xc024);
        assert_eq!(flags, 1);
        b.pressed = 0;
        b.held = R2;
        assert_eq!(mode(0x24, b, &mut frames, &mut flags), 0x24);
        assert_eq!(flags, 0);
        b.held = L2;
        assert_eq!(mode(0x24, b, &mut frames, &mut flags), 0x8024);
        assert_eq!(flags, 1);
    }

    #[test]
    fn direct_hold_resets_and_wall_look_skips_delay() {
        let mut n = 0;
        let mut flags = 0;
        let mut b = Buttons {
            held: L1,
            pressed: L1,
            ..Default::default()
        };
        assert_eq!(mode(1, b, &mut n, &mut flags), 0xc001);
        b.pressed = 0;
        for _ in 1..8 {
            assert_eq!(mode(1, b, &mut n, &mut flags), 0x8001);
            assert_eq!(flags, 0);
        }
        assert_eq!(mode(1, b, &mut n, &mut flags), 0x8017);
        assert_eq!(flags, 1);
        assert_eq!(mode(1, Buttons::default(), &mut n, &mut flags), 1);
        assert_eq!((n, flags), (0, 0));
        assert_eq!(mode(14, b, &mut n, &mut flags), 0x8020);
        assert_eq!(mode(0, b, &mut n, &mut flags), 0x8017);
        assert_eq!(mode(0x14, b, &mut n, &mut flags), 0xa023);
        assert_eq!(flags, 0x21);
    }
}
