//! One update per PadRead. Button bits are active high in PS2 packet order.
mod cheats;
pub use cheats::{Context, Pads};
use std::f32::consts::TAU;

pub const SELECT: u16 = 0x100;
pub const L3: u16 = 0x200;
pub const R3: u16 = 0x400;
pub const START: u16 = 0x800;
pub const UP: u16 = 0x1000;
pub const RIGHT: u16 = 0x2000;
pub const DOWN: u16 = 0x4000;
pub const LEFT: u16 = 0x8000;
pub const L2: u16 = 1;
pub const R2: u16 = 2;
pub const L1: u16 = 4;
pub const R1: u16 = 8;
pub const TRIANGLE: u16 = 0x10;
pub const CIRCLE: u16 = 0x20;
pub const CROSS: u16 = 0x40;
pub const SQUARE: u16 = 0x80;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pad {
    pub buttons: u16,
    pub right: [u8; 2],
    pub left: [u8; 2],
}

impl Default for Pad {
    fn default() -> Self {
        Self {
            buttons: 0,
            right: [127; 2],
            left: [127; 2],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Buttons {
    pub held: u16,
    pub pressed: u16,
    pub buffered: u16,
}

impl Buttons {
    fn update(&mut self, held: u16, history: &mut [u16; 6], index: usize) {
        self.pressed = held & !self.held;
        self.held = held;
        history[index] = self.pressed;
        self.buffered = history.iter().fold(0, |bits, &mask| bits | mask);
    }

    pub(crate) fn disable(&mut self, mask: u16) {
        self.held &= !mask;
        self.pressed &= !mask;
        self.buffered &= !mask;
    }
}

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Pulse {
    #[default]
    Options,
    PlayerMotion,
    EnemyMotion,
    Hit,
    Grab,
    Landing,
    Grip,
    Trap,
    Alert,
    Cutscene,
}

impl Pulse {
    pub const ALL: [Self; 10] = [
        Self::Options,
        Self::PlayerMotion,
        Self::EnemyMotion,
        Self::Hit,
        Self::Grab,
        Self::Landing,
        Self::Grip,
        Self::Trap,
        Self::Alert,
        Self::Cutscene,
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Vibration {
    pub motors: [u8; 2],
    pub pulse: Pulse,
    pending: Option<(Pulse, [u8; 2])>,
    remaining: i32,
}

impl crate::mission::Mission {
    pub(crate) fn vibrate(&mut self, pulse: Pulse, small: i16, large: i16, frames: i32) {
        self.hit_events.push(crate::mission::HitEvent::Rumble {
            port: 0,
            pulse,
            small,
            large,
            frames,
        });
    }

    /// PadActuateSet latches the last request per controller. The following
    /// pad read installs the motor values without consuming a frame.
    pub fn actuate(&self, mut ports: [&mut Port; 2], enabled: bool) {
        if !enabled {
            return;
        }
        for &event in &self.hit_events {
            if let crate::mission::HitEvent::Rumble {
                port,
                pulse,
                small,
                large,
                frames,
            } = event
                && let Some(controller) = ports.get_mut(usize::from(port))
            {
                controller.vibration.request(pulse, small, large, frames);
            }
        }
    }
}

impl Vibration {
    pub fn request(&mut self, pulse: Pulse, small: i16, large: i16, frames: i32) {
        self.pending = Some((pulse, [u8::from(small != 0), large as u8]));
        self.remaining = frames;
    }

    fn tick(&mut self) {
        if let Some((pulse, motors)) = self.pending.take() {
            self.pulse = pulse;
            self.motors = motors;
        } else if self.remaining > 0 {
            self.remaining -= 1;
            if self.remaining == 0 {
                self.motors = [0; 2];
            }
        }
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Port {
    pub digital: Buttons,
    pub analog: Buttons,
    pub released: u16,
    pub repeat: u16,
    pub menu_repeat: u16,
    pub axes: [u8; 4],
    pub level: u8,
    // Rebuilt on every port read. Only the optional free-movement
    // threshold uses travel before quantization.
    #[serde(skip)]
    travel: u8,
    #[serde(skip)]
    pub walk_modifier: bool,
    pub right_active: bool,
    pub angle: f32,
    pub vibration: Vibration,
    digital_history: [u16; 6],
    analog_history: [u16; 6],
    cursor: usize,
    repeat_counter: u8,
    timers: [u8; 16],
}

impl Default for Port {
    fn default() -> Self {
        Self {
            digital: Buttons::default(),
            analog: Buttons::default(),
            released: 0,
            repeat: 0,
            menu_repeat: 0,
            axes: [4; 4],
            level: 0,
            travel: 0,
            walk_modifier: false,
            right_active: false,
            angle: 0.,
            vibration: Vibration::default(),
            digital_history: [0; 6],
            analog_history: [0; 6],
            cursor: 0,
            repeat_counter: 0,
            timers: [0; 16],
        }
    }
}

impl Port {
    pub fn update(&mut self, pad: Pad) {
        let old = self.digital.held;
        if old != pad.buttons {
            self.repeat_counter = 0;
        }
        self.repeat = if self.repeat_counter == 0 {
            self.repeat_counter = 15;
            pad.buttons
        } else {
            self.repeat_counter -= 1;
            0
        };
        self.released = old & !pad.buttons;
        self.digital
            .update(pad.buttons, &mut self.digital_history, self.cursor);
        let [rx, ry] = pad.right;
        let [lx, ly] = pad.left;
        self.axes = [rx, ry, lx, ly].map(|v| ((u16::from(v) + 16) >> 5) as u8);
        let x = f32::from(lx) - 127.0;
        let y = f32::from(ly) - 127.0;
        let magnitude = x.abs().max(y.abs());
        self.travel = magnitude as u8;
        self.walk_modifier = pad.buttons & L3 != 0;
        self.angle = if magnitude > 40.0 {
            crate::math::atan2(x, y)
        } else {
            TAU
        };
        self.level = u8::from(magnitude > 40.0) + u8::from(magnitude > 75.0);
        self.right_active = self.axes[..2].iter().any(|a| !(2..=6).contains(a));
        let mut buttons = pad.buttons & 0x0fff;
        for (axis, lo, hi) in [(self.axes[2], LEFT, RIGHT), (self.axes[3], UP, DOWN)] {
            if axis < 2 {
                buttons |= lo;
            } else if axis > 6 {
                buttons |= hi;
            }
        }
        self.analog
            .update(buttons, &mut self.analog_history, self.cursor);
        self.advance_history();
        self.vibration.tick();
        self.menu_repeat = self.button_repeat();
    }

    fn advance_history(&mut self) {
        self.cursor = (self.cursor + 1) % self.digital_history.len();
    }

    fn button_repeat(&mut self) -> u16 {
        let held = self.digital.held | self.analog.held;
        let pressed = self.digital.pressed | self.analog.pressed;
        let mut result = 0;
        for (index, timer) in self.timers.iter_mut().enumerate() {
            let bit = 1 << index;
            if held & bit == 0 {
                continue;
            }
            if pressed & bit != 0 {
                *timer = 25;
                result |= bit;
            } else if *timer == 0 {
                *timer = 5;
                result |= bit;
            } else {
                *timer -= 1;
            }
        }
        result
    }

    pub(crate) fn gait(&self, level: u8, threshold: Option<u16>) -> u8 {
        let Some(percent) = threshold.filter(|_| level != 0) else {
            return level;
        };
        let travel = u16::from(self.travel.saturating_sub(40));
        1 + u8::from(!self.walk_modifier && travel * 100 > 88 * percent.clamp(25, 95))
    }

    pub fn disconnect(&mut self) {
        // PadDataClear retains both press rings and the repeat counters.
        self.digital = Buttons::default();
        self.analog = Buttons::default();
        self.released = 0;
        self.menu_repeat = 0;
        self.level = 0;
        self.travel = 0;
        self.walk_modifier = false;
        self.angle = 0.0;
        self.right_active = false;
        self.axes = [4; 4];
        self.vibration = Vibration::default();
    }
}

const ACTIONS: [u16; 8] = [SQUARE, CIRCLE, TRIANGLE, CROSS, R1, R2, L1, L2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mapping([u8; 8]);

impl Default for Mapping {
    fn default() -> Self {
        Self([0, 1, 2, 3, 4, 5, 6, 7])
    }
}

impl Mapping {
    pub fn new(indices: [u8; 8]) -> Option<Self> {
        // OptionConfig always swaps two assignments. Missing actions make
        // the inverse Action2Pad lookup invalid even if every ID is in range.
        let mut used = [false; 8];
        for i in indices {
            let slot = used.get_mut(usize::from(i))?;
            if *slot {
                return None;
            }
            *slot = true;
        }
        Some(Self(indices))
    }

    pub(crate) fn buttons_by_action(self) -> [usize; 8] {
        let mut buttons = [0; 8];
        for (button, action) in self.0.into_iter().enumerate() {
            buttons[usize::from(action)] = button;
        }
        buttons
    }

    pub(crate) fn assign(mapping: &mut [u8; 8], button: usize, action: u8) -> bool {
        if button >= mapping.len() || usize::from(action) >= mapping.len() {
            return false;
        }
        let mut valid = Self::new(*mapping).unwrap_or_default();
        let other = valid.buttons_by_action()[usize::from(action)];
        valid.0.swap(button, other);
        *mapping = valid.0;
        true
    }

    pub(crate) fn practice(&mut self, actions: crate::practice::Actions) {
        use tenchu_core::input::CircleAction;
        // Physical button and logical action indices follow the card's
        // Square, Circle, Triangle, Cross, R1, R2, L1, L2 order.
        match actions.circle {
            CircleAction::Moveset => (),
            CircleAction::Crouch => {
                Self::assign(&mut self.0, 1, 4);
                if actions.r1_guard {
                    Self::assign(&mut self.0, 4, 1);
                }
            }
            CircleAction::Guard => {
                Self::assign(&mut self.0, 1, 1);
            }
        }
    }

    pub(crate) fn apply(self, buttons: u16) -> u16 {
        let mut result = buttons & 0xff00;
        for (mask, index) in ACTIONS.into_iter().zip(self.0) {
            if buttons & mask != 0 {
                result |= ACTIONS[index as usize];
            }
        }
        result
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Controls {
    pub mapping: Mapping,
    pub toggle_lock: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Restrictions {
    pub disabled: bool,
    pub direct_camera: bool,
    pub limit_actions: bool,
    pub disable_attack: bool,
}

#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct PlayerInput {
    pub buttons: Buttons,
    pub axes: [u8; 4],
    pub level: u8,
    pub lock_on: bool,
}

impl PlayerInput {
    pub fn update(&mut self, port: &Port, controls: Controls, limits: Restrictions) {
        if limits.disabled {
            self.buttons = Buttons::default();
            self.axes = [4; 4];
            self.level = 0;
        } else {
            self.axes = port.axes;
            self.level = port.level;
            self.buttons = Buttons {
                held: controls.mapping.apply(port.analog.held),
                pressed: controls.mapping.apply(port.analog.pressed),
                buffered: controls.mapping.apply(port.analog.buffered),
            };
            if controls.toggle_lock {
                self.lock_on ^= self.buttons.pressed & R2 != 0;
                if self.lock_on {
                    self.buttons.held |= R2;
                } else {
                    self.buttons.disable(R2);
                }
            }
            if limits.limit_actions {
                self.buttons.disable(0x1e);
            }
            if limits.disable_attack {
                self.buttons.disable(SQUARE);
            }
        }
        if limits.direct_camera {
            self.buttons.held &= 0x0fff;
            self.axes = [4; 4];
            self.level = 0;
        }
    }
}

#[cfg(test)]
mod tests;

mod commands;
pub use commands::CommandHistory;
