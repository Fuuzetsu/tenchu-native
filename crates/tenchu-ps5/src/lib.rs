#[cfg(all(target_arch = "x86_64", target_vendor = "sony"))]
mod platform;

#[cfg(any(test, all(target_arch = "x86_64", target_vendor = "sony")))]
fn controls(buttons: u16, axes: [i16; 2]) -> u16 {
    use tenchu_core::input::*;

    // RetroPad B, Y, Select, Start, directions, A, X and shoulders.
    let mut held = 0;
    for (id, mask) in [
        CROSS, SQUARE, SELECT, START, UP, DOWN, LEFT, RIGHT, CIRCLE, TRIANGLE, L1, R1, L2, R2,
    ]
    .into_iter()
    .enumerate()
    {
        if buttons & (1 << id) != 0 {
            held |= mask;
        }
    }
    for (axis, lo, hi) in [(axes[0], LEFT, RIGHT), (axes[1], UP, DOWN)] {
        if axis <= -16384 {
            held |= lo;
        } else if axis >= 16384 {
            held |= hi;
        }
    }
    held
}

#[test]
fn dualsense_retains_combinations_and_ignores_stick_clicks() {
    use tenchu_core::input::*;
    assert_eq!(controls(0xc000, [-16383, 16383]), 0);
    assert_eq!(
        controls(0x1401, [i16::MAX, -16384]),
        CROSS | RIGHT | UP | L1 | L2
    );
    assert_eq!(
        controls(0x2b06, [i16::MIN, 16384]),
        LEFT | DOWN | CIRCLE | SQUARE | TRIANGLE | SELECT | R1 | R2
    );
}
