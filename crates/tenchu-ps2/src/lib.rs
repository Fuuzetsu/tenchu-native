#[cfg(all(target_arch = "mips", target_vendor = "sony"))]
mod gs;
#[cfg(all(target_arch = "mips", target_vendor = "sony"))]
mod platform;

#[cfg(any(test, all(target_arch = "mips", target_vendor = "sony")))]
mod page;

#[cfg(any(test, all(target_arch = "mips", target_vendor = "sony")))]
fn controls(state: u32) -> u16 {
    use tenchu_core::input::{DOWN, LEFT, RIGHT, UP};

    // libpad reports directions in the low byte, like the Vita. Ignore L3/R3.
    let mut buttons = (state as u16 & 0xfff9).swap_bytes();
    let [_, _, x, y] = state.to_le_bytes();
    for (value, lo, hi) in [(x, LEFT, RIGHT), (y, UP, DOWN)] {
        if value < 64 {
            buttons |= lo;
        } else if value > 191 {
            buttons |= hi;
        }
    }
    buttons
}

#[test]
fn both_shoulders_and_face_buttons_survive_analog_input() {
    use tenchu_core::input::*;
    assert_eq!(controls(0x8080_0006), 0);
    assert_eq!(
        controls(0x00ff_4f01),
        UP | RIGHT | CROSS | SELECT | L1 | R1 | L2 | R2
    );
    assert_eq!(controls(0x8080_20c8), CIRCLE | START | DOWN | LEFT);
}
