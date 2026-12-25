pub mod audio;
pub mod campaign;
pub mod menu;
pub mod render;
pub mod storage;

pub const WIDTH: usize = 360;
pub const HEIGHT: usize = 270;

use tenchu_core::input::*;

pub fn controls(buttons: u32, [lx, ly, rx, _]: [u8; 4]) -> u16 {
    // SceCtrl's direction and face bytes are opposite to the PS1 word.
    let mut pad = (buttons as u16 & 0xf0f9).swap_bytes();
    if buttons & 0x100 != 0 {
        pad |= L1;
    }
    if buttons & 0x200 != 0 {
        pad |= R1;
    }
    for (value, lo, hi) in [(lx, LEFT, RIGHT), (ly, UP, DOWN), (rx, L2, R2)] {
        if value < 64 {
            pad |= lo;
        }
        if value > 191 {
            pad |= hi;
        }
    }
    pad
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vita_buttons_and_analog_directions_can_be_held_together() {
        assert_eq!(controls(0, [128; 4]), 0);
        assert_eq!(
            controls(0x4110, [200, 127, 0, 128]),
            CROSS | UP | RIGHT | L1 | L2
        );
        assert_eq!(
            controls(0x8201, [0, 200, 255, 128]),
            SQUARE | SELECT | LEFT | DOWN | R1 | R2
        );
    }
}
