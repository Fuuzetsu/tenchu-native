//! The Xbox build still quantizes both sticks through the original eight-bit
//! pad packet. Players and the all-ports title pad have independent histories.
use crate::Pad;
use bytemuck::{Pod, Zeroable};
use std::f32::consts::TAU;

mod bridge;
mod codes;
pub(crate) mod console;

/// Xbox vibration sources, in the order used by the input adapter.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    Eq,
    PartialEq,
    Ord,
    PartialOrd,
    serde::Serialize,
    serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Pulse {
    #[default]
    Options,
    Attack,
    Hit,
    Grab,
    Slam,
    BossStep,
    HardLanding,
    Ceiling,
    Trapdoor,
    Alert,
}

impl Pulse {
    pub const ALL: [Self; 10] = [
        Self::Options,
        Self::Attack,
        Self::Hit,
        Self::Grab,
        Self::Slam,
        Self::BossStep,
        Self::HardLanding,
        Self::Ceiling,
        Self::Trapdoor,
        Self::Alert,
    ];
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Input {
    pub pulses: [Pulse; 4],
    pub pads: [Option<Pad>; 4],
    players: [Reader; crate::arena::SLOTS],
    pub(crate) arena: Vec<Pad>,
    shared: Reader,
    codes: codes::Codes,
    console: console::Console,
}

#[derive(Clone, Copy, Default, Pod, Zeroable)]
#[repr(C)]
#[derive(serde::Serialize, serde::Deserialize)]
struct Frame {
    held: u32,
    pressed: u32,
    released: u32,
    recent: u32,
    repeat: u32,
    directions: u32,
    direction_pressed: u32,
    direction_recent: u32,
    menu: u32,
    axes: [u8; 4],
    heading: f32,
    speed: i16,
    right_moved: i16,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Reader {
    frame: Frame,
    travel: u16,
    startup: u8,
    history: [u32; 6],
    stick_history: [u32; 6],
    cursor: usize,
    repeat: u8,
    timers: [u8; 16],
    vibration: Vibration,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Vibration {
    pulse: Pulse,
    start: Option<u8>,
    remaining: i32,
}

impl Vibration {
    // Both Xbox motors use the low byte of the large motor command.
    fn update(&mut self) -> Option<u8> {
        if let Some(power) = self.start.take() {
            return Some(power);
        }
        if self.remaining > 0 {
            self.remaining -= 1;
            if self.remaining == 0 {
                return Some(0);
            }
        }
        None
    }
}

// Keep the user’s other Xbox bindings available. Swapping destinations
// also moves the displaced action to the old binding of the requested one.
pub(crate) fn movement_layout(mut layout: [u8; 8], tweaks: &crate::Tweaks) -> [u8; 8] {
    use tenchu_core::input::CircleAction;
    const GUARD: usize = 1;
    const CROUCH: usize = 4;
    const BLACK: usize = 7;
    let mut assign = |button: usize, action: usize| {
        if let Some(old) = layout
            .iter()
            .position(|&target| usize::from(target) == action)
        {
            layout.swap(button, old);
        }
    };
    match tweaks.circle_action {
        CircleAction::Crouch => {
            assign(GUARD, CROUCH);
            if tweaks.guard_controls {
                assign(BLACK, GUARD);
            }
        }
        CircleAction::Guard => assign(GUARD, GUARD),
        CircleAction::Moveset if tweaks.guard_controls => assign(BLACK, GUARD),
        CircleAction::Moveset => {}
    }
    layout
}

pub(crate) fn remap(buttons: u32, layout: [u8; 8]) -> tenchu_assets::Result<u32> {
    let keys = [
        Pad::X,
        Pad::B,
        Pad::Y,
        Pad::A,
        Pad::LEFT_TRIGGER,
        Pad::RIGHT_TRIGGER,
        Pad::WHITE,
        Pad::BLACK,
    ];
    let mut result = buttons & !0xff00;
    for (key, target) in keys.into_iter().zip(layout) {
        if buttons & u32::from(key) != 0 {
            result |= u32::from(
                *keys
                    .get(usize::from(target))
                    .ok_or("Invalid RFD button assignment")?,
            );
        }
    }
    Ok(result)
}

fn combined(pads: &[Option<Pad>; 4]) -> Pad {
    let mut result = Pad::default();
    for pad in pads.iter().flatten() {
        result.buttons |= pad.buttons;
        for (sum, axis) in result
            .left
            .iter_mut()
            .chain(&mut result.right)
            .zip(pad.left.into_iter().chain(pad.right))
        {
            if axis.unsigned_abs() > 7864 {
                *sum = sum.wrapping_add(axis);
            }
        }
    }
    result
}

fn axes(pad: Pad) -> [u8; 4] {
    let x = |n: i16| ((i32::from(n) + 32768) * 255 / 65535) as u8;
    let y = |n: i16| ((32767 - i32::from(n)) * 255 / 65535) as u8;
    [
        x(pad.right[0]),
        y(pad.right[1]),
        x(pad.left[0]),
        y(pad.left[1]),
    ]
}

impl Input {
    // Only the free stride consumes this choice. Retain the packet speed
    // for grabs, attack direction, wall checks and the input history.
    pub(crate) fn gait(&self, player: u8, threshold: Option<u16>) -> Option<i16> {
        let limit = threshold?.clamp(25, 95);
        let pad = self.players.get(usize::from(player))?;
        if pad.frame.speed == 0 {
            return None;
        }
        let modifier = pad.frame.held & u32::from(Pad::LEFT_THUMB) != 0;
        // The larger quantized axis runs from 41 to 128 while moving.
        Some(if modifier || 100 * pad.travel < 88 * limit {
            1
        } else {
            2
        })
    }
}

impl Reader {
    fn poll(&mut self, pad: Option<Pad>) -> (bool, Option<u8>) {
        let Some(pad) = pad else {
            if self.startup != 0 {
                // Reset leaves the repeat counters and six-sample rings intact.
                self.frame = Frame {
                    axes: [4; 4],
                    repeat: self.frame.repeat,
                    ..Default::default()
                };
                self.startup = 0;
                self.vibration = Vibration::default();
            }
            self.frame.axes[..2].fill(4);
            return (false, None);
        };
        // Probe, configure and wait each take one poll with the Xbox stubs.
        if self.startup < 3 {
            self.startup += 1;
            self.frame.axes[..2].fill(4);
            return (false, None);
        }
        self.read(pad);
        (true, self.vibration.update())
    }

    fn read(&mut self, pad: Pad) {
        let f = &mut self.frame;
        let held = u32::from(pad.buttons);
        if f.held != held {
            self.repeat = 0;
        }
        f.repeat = if self.repeat == 0 {
            self.repeat = 15;
            held
        } else {
            self.repeat -= 1;
            0
        };
        f.pressed = !f.held & held;
        f.released = f.held & !held;
        f.held = held;
        self.history[self.cursor] = f.pressed;
        f.recent = self.history.iter().fold(0, |a, b| a | b);

        let raw = axes(pad);
        f.axes = raw.map(|n| ((u16::from(n) + 16) >> 5) as u8);
        let x = f32::from(raw[2]) - 127.;
        let y = f32::from(raw[3]) - 127.;
        let magnitude = x.abs().max(y.abs());
        self.travel = (magnitude as u16).saturating_sub(40);
        f.heading = if magnitude > 40. { x.atan2(y) } else { TAU };
        f.speed = i16::from(magnitude > 40.) + i16::from(magnitude > 75.);
        f.right_moved = i16::from(f.axes[..2].iter().any(|a| !(2..=6).contains(a)));

        let mut directions = pad.buttons & 0xfff0;
        directions |= match f.axes[2] {
            0..=1 => Pad::LEFT,
            7.. => Pad::RIGHT,
            _ => 0,
        };
        directions |= match f.axes[3] {
            0..=1 => Pad::UP,
            7.. => Pad::DOWN,
            _ => 0,
        };
        f.direction_pressed = !f.directions & u32::from(directions);
        f.directions = directions.into();
        self.stick_history[self.cursor] = f.direction_pressed;
        f.direction_recent = self.stick_history.iter().fold(0, |a, b| a | b);
        self.cursor = (self.cursor + 1) % self.history.len();

        // The menu repeats each key independently, including the case
        // where the D-pad and stick issue the same direction in succession.
        f.menu = 0;
        for (i, timer) in self.timers.iter_mut().enumerate() {
            let bit = 1 << i;
            if (held | f.directions) & bit == 0 {
                continue;
            }
            if (f.pressed | f.direction_pressed) & bit != 0 {
                *timer = 25;
                f.menu |= bit;
            } else if *timer == 0 {
                *timer = 5;
                f.menu |= bit;
            } else {
                *timer -= 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn movement_options_preserve_custom_bindings_and_every_displaced_button() {
        use tenchu_core::input::CircleAction;
        let layout = [1, 2, 0, 7, 3, 6, 5, 4];
        let mut options = crate::Tweaks::default();
        assert_eq!(movement_layout(layout, &options), layout);
        options.guard_controls = true;
        assert_eq!(movement_layout(layout, &options), [4, 2, 0, 7, 3, 6, 5, 1]);
        let standard = movement_layout([0, 1, 2, 3, 4, 5, 6, 7], &options);
        for (key, action) in [
            (Pad::BLACK, Pad::B),
            (Pad::B, Pad::BLACK),
            (Pad::LEFT_TRIGGER, Pad::LEFT_TRIGGER),
            (Pad::BACK, Pad::BACK),
        ] {
            assert_eq!(remap(key.into(), standard).unwrap(), u32::from(action));
        }
        options.guard_controls = false;
        options.circle_action = CircleAction::Crouch;
        assert_eq!(movement_layout(layout, &options), [1, 4, 0, 7, 3, 6, 5, 2]);
        options.guard_controls = true;
        assert_eq!(movement_layout(layout, &options), [2, 4, 0, 7, 3, 6, 5, 1]);
        options.circle_action = CircleAction::Guard;
        assert_eq!(movement_layout(layout, &options), [2, 1, 0, 7, 3, 6, 5, 4]);
    }

    #[test]
    fn packet_axes_dead_zone_and_shared_narrowing() {
        let mut pad = Pad {
            left: [i16::MAX, i16::MIN],
            right: [i16::MIN, i16::MAX],
            ..Pad::default()
        };
        assert_eq!(axes(pad), [0, 0, 255, 255]);
        let mut reader = Reader::default();
        for (offset, speed) in [(40, 0), (41, 1), (75, 1), (76, 2)] {
            let value = (127 + offset) * 257;
            pad.left = [(value - 32768) as i16, (32767 - value) as i16];
            reader.read(pad);
            assert_eq!(reader.frame.speed, speed);
            if speed == 0 {
                assert_eq!(reader.frame.heading, TAU);
            } else {
                assert_eq!(reader.frame.heading, std::f32::consts::FRAC_PI_4);
            }
        }
        pad.left = [7864, 30000];
        pad.right = [-7865, i16::MIN];
        let shared = combined(&[Some(pad), None, None, Some(pad)]);
        assert_eq!(shared.left, [0, -5536]);
        assert_eq!(shared.right, [-15730, 0]);
    }

    #[test]
    fn custom_stride_uses_the_active_range_but_leaves_controller_packets_intact() {
        let mut input = Input::default();
        input.players[0].read(Pad {
            left: [0, 21000],
            ..Default::default()
        });
        input.players[1].read(Pad {
            left: [i16::MAX, 0],
            ..Default::default()
        });
        assert_eq!(input.gait(0, None), None);
        assert_eq!(input.gait(0, Some(65)), Some(1));
        assert_eq!(input.gait(0, Some(25)), Some(2));
        assert_eq!(input.gait(1, Some(65)), Some(2));
        assert_eq!(input.players[0].frame.speed, 2);
        input.players[1].read(Pad {
            left: [i16::MAX, 0],
            buttons: Pad::LEFT_THUMB,
            ..Default::default()
        });
        assert_eq!(input.gait(1, Some(25)), Some(1));
        assert_eq!(input.players[1].frame.speed, 2);
        assert_eq!(input.players[1].frame.pressed, u32::from(Pad::LEFT_THUMB));
        input.players[1].read(Pad {
            buttons: Pad::LEFT_THUMB,
            ..Default::default()
        });
        assert_eq!(input.gait(1, Some(65)), None);
        assert_eq!(input.gait(2, Some(65)), None);
    }

    #[test]
    fn probe_repeat_disconnect_and_motor_duration() {
        let mut reader = Reader::default();
        let pad = Some(Pad {
            buttons: Pad::A,
            ..Default::default()
        });
        reader.vibration = Vibration {
            pulse: Pulse::Attack,
            start: Some(190),
            remaining: 2,
        };
        for _ in 0..3 {
            assert_eq!(reader.poll(pad), (false, None));
            assert_eq!(reader.frame.held, 0);
        }
        let mut repeats = Vec::new();
        let mut menu = Vec::new();
        let mut motor = Vec::new();
        for i in 0..36 {
            if let (_, Some(power)) = reader.poll(pad) {
                motor.push((i, power));
            }
            if reader.frame.repeat != 0 {
                repeats.push(i);
            }
            if reader.frame.menu != 0 {
                menu.push(i);
            }
            assert_eq!(reader.frame.recent != 0, i < 6);
        }
        assert_eq!(repeats, [0, 16, 32]);
        assert_eq!(menu, [0, 26, 32]);
        assert_eq!(motor, [(0, 190), (2, 0)]);
        reader.poll(None);
        assert_eq!(reader.frame.held, 0);
        for _ in 0..3 {
            assert!(!reader.poll(pad).0);
        }
        reader.poll(pad);
        assert_eq!(reader.frame.pressed, u32::from(Pad::A));
    }
}
