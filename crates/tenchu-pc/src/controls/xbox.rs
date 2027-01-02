use super::{backend::Event, bindings::Target, *};
use tenchu_rfd::Pad as Xbox;

fn buttons(bits: u32) -> u16 {
    use input::*;
    [
        (UP, Xbox::UP),
        (DOWN, Xbox::DOWN),
        (LEFT, Xbox::LEFT),
        (RIGHT, Xbox::RIGHT),
        (START, Xbox::START),
        (SELECT, Xbox::BACK),
        (CROSS, Xbox::A),
        (CIRCLE, Xbox::B),
        (SQUARE, Xbox::X),
        (TRIANGLE, Xbox::Y),
        (L1, Xbox::WHITE),
        (R1, Xbox::BLACK),
        (L2, Xbox::LEFT_TRIGGER),
        (R2, Xbox::RIGHT_TRIGGER),
        (super::WALK, Xbox::LEFT_THUMB),
        (super::SHEATHE, Xbox::RIGHT_THUMB),
    ]
    .into_iter()
    .map(|(from, to)| (u32::from(from), to))
    .chain([
        (Target::DpadUp.description().1, Xbox::UP),
        (Target::DpadDown.description().1, Xbox::DOWN),
        (Target::DpadLeft.description().1, Xbox::LEFT),
        (Target::DpadRight.description().1, Xbox::RIGHT),
    ])
    .fold(
        0,
        |pad, (from, to)| {
            if bits & from != 0 { pad | to } else { pad }
        },
    )
}

#[derive(Default)]
pub(super) struct Ports {
    pub(super) pads: [Pad; 4],
    pub(super) ps2: bool,
    pub(super) ps2_disconnected: bool,
    keyboard_first: bool,
    previous_holds: std::collections::HashMap<usize, backend::Reading>,
}

impl Ports {
    fn outputs(&self, motors: [[u16; 2]; 4], gains: [f32; 4]) -> [(Option<usize>, [u16; 2]); 4] {
        std::array::from_fn(|i| {
            let [left, right] = motors[i];
            let levels = [right, left].map(|v| (f32::from(v) * gains[i]) as u16);
            (self.pads[i].active, levels)
        })
    }

    pub(super) fn reset(&mut self) {
        self.pads = Default::default();
        self.previous_holds.clear();
        self.ps2_disconnected = false;
    }

    fn reserve_keyboard(&mut self, reserve: bool) {
        if self.keyboard_first == reserve {
            return;
        }
        self.keyboard_first = reserve;
        self.ps2_disconnected = false;
        if reserve {
            self.pads.rotate_right(1);
            self.pads[0] = Pad::default();
        } else {
            self.pads.rotate_left(1);
        }
        self.suppress();
    }

    pub(super) fn suppress(&mut self) {
        for pad in &mut self.pads {
            pad.suppress();
            if self.ps2 {
                pad.release_axes(true);
            }
        }
    }

    pub(super) fn event(
        &mut self,
        event: &Event,
        bindings: &Bindings,
        selected: Option<usize>,
        focused: bool,
    ) {
        let id = event.id;
        let slot = self.pads.iter().position(|p| p.active == Some(id));
        if matches!(event.change, Change::Disconnected) {
            if let Some(i) = slot {
                self.pads[i].disconnect(id);
                if self.ps2 && i == 0 {
                    self.ps2_disconnected = true;
                }
            }
            return;
        }
        let reading = event.reading;
        let index = match slot {
            Some(i) => i,
            None if focused
                && (matches!(event.change,Change::Button(b,true) if b!=Button::Unknown)
                    || reading.axes.iter().any(|v| v.abs() >= 0.55)) =>
            {
                let start = usize::from(self.keyboard_first)
                    + usize::from(selected.is_some_and(|primary| primary != id));
                let Some(i) = self
                    .pads
                    .iter()
                    .enumerate()
                    .skip(start)
                    .find(|(_, p)| p.active.is_none())
                    .map(|(i, _)| i)
                else {
                    return;
                };
                i
            }
            None => return,
        };
        self.sample(index, id, reading, bindings, focused);
    }

    // The binding editor suppresses the old logical masks. Derive the new
    // masks from the same held physical inputs before resuming either port.
    pub(super) fn rebind(&mut self, bindings: &Bindings, devices: &[backend::Device]) {
        for device in devices {
            if let Some(index) = self.pads.iter().position(|p| p.active == Some(device.id)) {
                self.sample(index, device.id, device.reading, bindings, false);
            }
        }
    }

    pub(super) fn select(
        &mut self,
        primary: Option<usize>,
        devices: &[backend::Device],
        bindings: &Bindings,
    ) {
        for device in devices {
            let reading = device.reading;
            if primary == Some(device.id) {
                self.sample(
                    usize::from(self.keyboard_first),
                    device.id,
                    reading,
                    bindings,
                    false,
                );
            } else {
                self.defer_holds(device.id, reading);
            }
        }
    }

    fn defer_holds(&mut self, id: usize, reading: backend::Reading) {
        if reading.buttons != 0 || axes_active(&reading.axes, true) {
            self.previous_holds.insert(id, reading);
        }
    }

    // An automatic slot has no Pad yet. Track releases by device, even
    // before a fresh press chooses the slot, and leave other inputs live.
    pub(super) fn mask_previous_holds(&mut self, event: &mut Event, focused: bool) {
        if self.ps2 && !focused && !self.pads.iter().any(|p| p.active == Some(event.id)) {
            self.defer_holds(event.id, event.reading);
        }
        let Some(held) = self.previous_holds.get_mut(&event.id) else {
            return;
        };
        held.buttons &= event.reading.buttons;
        event.reading.buttons &= !held.buttons;
        if matches!(event.change, Change::Button(b, true) if held.pressed(b)) {
            event.change = Change::Other;
        }
        for (previous, current) in held
            .axes
            .chunks_exact_mut(2)
            .zip(event.reading.axes.chunks_exact_mut(2))
        {
            if axes_active(previous, true) && axes_active(current, true) {
                current.fill(0.);
            } else {
                previous.fill(0.);
            }
        }
        if matches!(event.change, Change::Disconnected)
            || (held.buttons == 0 && held.axes == [0.; 4])
        {
            self.previous_holds.remove(&event.id);
        }
    }

    fn sample(
        &mut self,
        index: usize,
        id: usize,
        reading: backend::Reading,
        bindings: &Bindings,
        focused: bool,
    ) {
        if index == 0 {
            self.ps2_disconnected = false;
        }
        let pad = &mut self.pads[index];
        pad.active = Some(id);
        pad.axes = reading.axes;
        pad.stick = std::array::from_fn(|i| direction(pad.axes[i], pad.stick[i]));
        let directions = u32::from(input::UP | input::DOWN | input::LEFT | input::RIGHT);
        let held = bindings.controller(|b| reading.pressed(b), pad.stick) & !directions
            | if self.ps2 {
                super::kurenai::direction_buttons(bindings, |b| reading.pressed(b))
            } else {
                bindings.controller(|b| reading.pressed(b), [0; 4]) & directions
            };
        let right_thumb = reading.pressed(Button::RightThumb)
            && bindings.0[&Target::Sheathe].controller == [None; 2]
            && !bindings.0.values().any(|row| {
                row.controller
                    .contains(&Some(PadInput::Button(Button::RightThumb)))
            });
        if self.ps2 {
            let bits = held | if right_thumb { u32::from(SHEATHE) } else { 0 };
            pad.sample(id, bits, focused);
        } else {
            let mut bits = buttons(held);
            if right_thumb {
                bits |= Xbox::RIGHT_THUMB;
            }
            pad.sample(id, u32::from(bits) | (held & bindings::BANDAGE), focused);
        }
        pad.release_axes(self.ps2);
    }
}

fn axes(x: f32, y: f32) -> [i16; 2] {
    [x, y].map(|v| (v * 32768.).round() as i16)
}

impl Controls {
    pub fn xbox(keyboard_first: bool) -> Self {
        Self::console(Runtime::Darkness, keyboard_first)
    }

    pub(super) fn console(runtime: Runtime, keyboard_first: bool) -> Self {
        let mut controls = Self::new(runtime);
        controls.xbox = Some(Ports {
            ps2: matches!(runtime, Runtime::Kurenai | Runtime::Taizen),
            keyboard_first,
            ..Ports::default()
        });
        controls
    }

    pub fn xbox_feedback(&mut self, motors: [[u16; 2]; 4], gains: [f32; 4]) {
        let outputs = self.xbox.as_ref().unwrap().outputs(motors, gains);
        for (port, (id, levels)) in outputs.into_iter().enumerate() {
            self.drive_motors(port, id, levels);
        }
    }

    pub fn keyboard_first(&self) -> bool {
        self.xbox.as_ref().unwrap().keyboard_first
    }

    pub fn reserve_keyboard(&mut self, reserve: bool) {
        self.stop_rumble();
        self.xbox.as_mut().unwrap().reserve_keyboard(reserve);
    }

    pub(super) fn xbox_editor(&mut self, ui: &mut egui::Ui) {
        let mut reserve = self.keyboard_first();
        if ui
            .checkbox(&mut reserve, "Reserve port 1 for the keyboard")
            .changed()
        {
            self.reserve_keyboard(reserve);
        }
        ui.weak("Press a button on each gamepad to connect it. Reserve port 1 to play local multiplayer with a keyboard and one gamepad.");
        let ports = self.xbox.as_ref().unwrap();
        ui.horizontal_wrapped(|ui| {
            for (i, pad) in ports.pads.iter().enumerate() {
                let player = i + 1;
                if let Some(id) = pad.active {
                    ui.label(format!("{player} · Gamepad #{id}"));
                } else if i == 0 {
                    ui.label("1 · Keyboard");
                }
            }
        });
        if ports.ps2 {
            ui.weak("Movement keys control the left stick. Arrow keys and D-pad bindings select items. Keyboard Walk reduces stick travel. Hold R1 and press L3 for an unlocked concealment skill. Choose confirm and back under F1 → General → Menu buttons.");
            return;
        }
        ui.weak("Movement keys control the left stick. [ and ] select items; the numeric keypad also controls the D-pad. These D-pad bindings are separate from movement. Enter and Escape also send A and B. Rebinding B here also moves menu cancel. For gameplay only, use F1 → Movement → RB / R1 block and grab, or change the Xbox layout in the game’s Options.");
    }

    pub fn xbox_bandages(&self) -> [bool; 4] {
        let keys = self.bandage();
        std::array::from_fn(|port| {
            let pad = &self.xbox.as_ref().unwrap().pads[port];
            (port == 0 && keys) || (pad.buttons() | pad.pending) & bindings::BANDAGE != 0
        })
    }

    pub fn xbox_pads(&mut self) -> [Option<Xbox>; 4] {
        let keys = self
            .keys
            .iter()
            .fold(mem::take(&mut self.pending_keys), |bits, key| {
                bits | self.bindings.key(*key)
            });
        let directions = u32::from(input::UP | input::DOWN | input::LEFT | input::RIGHT);
        let mut keyboard = buttons(keys & !directions);
        if self.held(KeyCode::Enter) {
            keyboard |= Xbox::A;
        }
        if self.held(KeyCode::Escape) {
            keyboard |= Xbox::B;
        }
        let direction = |a, b| {
            f32::from(u8::from(keys & u32::from(a) != 0))
                - f32::from(u8::from(keys & u32::from(b) != 0))
        };
        let movement = axes(
            direction(input::RIGHT, input::LEFT),
            direction(input::UP, input::DOWN),
        );
        let touch = buttons(
            (self.touch.sample.buttons & !self.touch.blocked) | mem::take(&mut self.touch.pending),
        );
        let ports = self.xbox.as_mut().unwrap();
        std::array::from_fn(|i| {
            let port = &mut ports.pads[i];
            if i != 0 && port.active.is_none() {
                return None;
            }
            let mut pad = Xbox {
                buttons: (port.buttons() | mem::take(&mut port.pending)) as u16,
                ..Xbox::default()
            };
            let raw = std::array::from_fn(|axis| {
                if port.axes_blocked[axis / 2] {
                    0.
                } else {
                    port.axes[axis]
                }
            });
            let left = self.bindings.bound_movement(raw);
            pad.left = axes(left.x, left.y);
            pad.right = axes(raw[2], raw[3]);
            if i == 0 {
                pad.buttons |= keyboard | touch;
                if let Some(stick) = self.touch.stick(0) {
                    pad.left = axes(stick.x, stick.y);
                } else if movement != [0; 2] {
                    pad.left = movement;
                }
                if let Some(stick) = self.touch.stick(1) {
                    pad.right = axes(stick.x, stick.y);
                }
            }
            Some(pad)
        })
    }
}

pub(super) fn label(target: Target) -> Option<&'static str> {
    use Target::*;
    Some(match target {
        Up => "Move up / stick forward",
        Down => "Move down / stick backward",
        Left => "Move left",
        Right => "Move right",
        DpadUp | DpadDown | DpadLeft | DpadRight => target.description().0,
        Cross => "A",
        Circle => "B · Menu cancel",
        Square => "X",
        Triangle => "Y",
        L1 => "Xbox White · default LB / L1",
        R1 => "Xbox Black · default RB / R1",
        L2 => "Left trigger",
        R2 => "Right trigger",
        Start => "Start",
        Select => "Back",
        Walk => "Left thumb",
        Sheathe => "Right thumb",
        Bandage => "Use bandage (optional)",
        NextStyle | KurenaiL3 | LookUp | LookDown | LookLeft | LookRight => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::backend::Reading;
    use super::*;
    #[test]
    fn keyboard_movement_and_item_selection_are_independent() {
        let mut controls = Controls {
            xbox: Some(Ports::default()),
            ..Default::default()
        };
        for key in [KeyCode::KeyA, KeyCode::ArrowLeft] {
            controls.key(key, true);
            let pad = controls.xbox_pads()[0].unwrap();
            assert_eq!(pad.left, [-32768, 0]);
            assert_eq!(pad.buttons, 0);
            controls.key(KeyCode::BracketRight, true);
            let pad = controls.xbox_pads()[0].unwrap();
            assert_eq!(pad.left, [-32768, 0]);
            assert_eq!(pad.buttons, Xbox::RIGHT);
            controls.key(key, false);
            assert_eq!(controls.xbox_pads()[0].unwrap().left, [0; 2]);
            controls.key(KeyCode::BracketRight, false);
        }
        controls
            .bindings
            .bind_key(Target::DpadLeft, 0, KeyCode::KeyV)
            .unwrap();
        controls.key(KeyCode::KeyV, true);
        controls.key(KeyCode::KeyV, false);
        assert_eq!(controls.xbox_pads()[0].unwrap().buttons, Xbox::LEFT);
        assert_eq!(controls.xbox_pads()[0], Some(Xbox::default()));
    }

    #[test]
    fn existing_bindings_gain_item_keys_without_overwriting_custom_keys() {
        let mut old = Bindings::default();
        old.0.retain(|target, _| !target.xbox_only());
        old.bind_key(Target::Circle, 0, KeyCode::Home).unwrap();
        old.bind_key(Target::Square, 0, KeyCode::BracketLeft)
            .unwrap();
        let loaded = Bindings::decode(&serde_json::to_vec(&old).unwrap()).unwrap();
        assert_eq!(loaded.key(KeyCode::BracketLeft), u32::from(input::SQUARE));
        assert_eq!(loaded.key(KeyCode::Home), u32::from(input::CIRCLE));
        assert_eq!(loaded.key(KeyCode::End), Target::LookDown.description().1);
        assert_eq!(
            loaded.key(KeyCode::Numpad4),
            Target::DpadLeft.description().1
        );
        assert_eq!(
            loaded.key(KeyCode::BracketRight),
            Target::DpadRight.description().1
        );
    }

    #[test]
    fn xbox_touch_preserves_taps_and_leaves_the_second_pad_alone() {
        let mut ports = Ports::default();
        ports.pads[1].active = Some(2);
        ports.pads[1].raw = u32::from(Xbox::X);
        let mut controls = Controls {
            xbox: Some(ports),
            ..Default::default()
        };
        let mut sample = crate::touch::Sample {
            buttons: u32::from(input::CROSS | input::LEFT | input::L2 | SHEATHE),
            sticks: [glam::Vec2::new(0., 0.75), glam::Vec2::new(-0.25, 0.)],
        };
        controls.touch(sample);
        sample.buttons = 0;
        controls.touch(sample);
        let pads = controls.xbox_pads();
        let first = pads[0].unwrap();
        assert_eq!(
            first.buttons,
            Xbox::A | Xbox::LEFT | Xbox::LEFT_TRIGGER | Xbox::RIGHT_THUMB
        );
        assert_eq!(first.left, [0, 24576]);
        assert_eq!(first.right, [-8192, 0]);
        assert_eq!(pads[1].unwrap().buttons, Xbox::X);
        assert_eq!(controls.xbox_pads()[0].unwrap().buttons, 0);
        sample.buttons = u32::from(input::SQUARE);
        controls.touch(sample);
        controls.clear();
        controls.touch(sample);
        assert_eq!(controls.xbox_pads()[0], Some(Xbox::default()));
        controls.touch(Default::default());
        controls.touch(sample);
        assert_eq!(controls.xbox_pads()[0].unwrap().buttons, Xbox::X);
    }

    #[test]
    fn stick_remapping_keeps_analogue_precision_and_right_click_is_exclusive() {
        let mut c = Controls {
            xbox: Some(Ports::default()),
            ..Default::default()
        };
        c.bindings.bind_controller(
            Target::Right,
            1,
            PadInput::Stick {
                axis: StickAxis::LeftY,
                positive: true,
            },
        );
        c.bindings
            .bind_controller(Target::Square, 1, PadInput::Button(Button::RightThumb));
        let mut reading = Reading::default();
        reading.set_button(Button::RightThumb, true);
        reading.axes[1] = 0.234375;
        c.xbox.as_mut().unwrap().event(
            &Event {
                id: 2,
                reading,
                raw_reading: None,
                description: String::new(),
                change: Change::Button(Button::RightThumb, true),
            },
            &c.bindings,
            None,
            true,
        );
        let pad = c.xbox_pads()[0].unwrap();
        assert_eq!(pad.left, [7680, 0]);
        assert_eq!(pad.buttons, Xbox::X);
    }

    #[test]
    fn bandage_shortcuts_keep_their_player_and_do_not_press_an_xbox_button() {
        let mut c = Controls {
            xbox: Some(Ports::default()),
            ..Controls::default()
        };
        c.key(KeyCode::KeyB, true);
        c.key(KeyCode::KeyB, false);
        assert_eq!(c.xbox_bandages(), [true, false, false, false]);
        assert_eq!(c.xbox_pads()[0].unwrap().buttons, 0);
        assert_eq!(c.xbox_bandages(), [false; 4]);
        c.bindings
            .bind_controller(Target::Bandage, 0, PadInput::Button(Button::RightThumb));
        c.xbox.as_mut().unwrap().pads[0].active = Some(1);
        for (id, down) in [(2, true), (2, false)] {
            let mut reading = Reading::default();
            reading.set_button(Button::RightThumb, down);
            c.xbox.as_mut().unwrap().event(
                &Event {
                    id,
                    reading,
                    raw_reading: None,
                    description: String::new(),
                    change: Change::Button(Button::RightThumb, down),
                },
                &c.bindings,
                None,
                true,
            );
        }
        assert_eq!(c.xbox_bandages(), [false, true, false, false]);
        assert_eq!(c.xbox_pads()[1].unwrap().buttons, 0);
        assert_eq!(c.xbox_bandages(), [false; 4]);
    }

    #[test]
    fn independent_ports_edges_focus_and_disconnect() {
        let mut c = Controls {
            xbox: Some(Ports::default()),
            ..Controls::default()
        };
        let send = |c: &mut Controls, id, down: Option<bool>| {
            let mut reading = Reading::default();
            reading.set_button(Button::South, down == Some(true));
            reading.axes = [0., 1., -0.25, 0.5];
            c.xbox.as_mut().unwrap().event(
                &Event {
                    id,
                    reading,
                    raw_reading: None,
                    description: String::new(),
                    change: down.map_or(Change::Disconnected, |pressed| {
                        Change::Button(Button::South, pressed)
                    }),
                },
                &c.bindings,
                None,
                true,
            );
        };
        send(&mut c, 7, Some(true));
        send(&mut c, 2, Some(true));
        send(&mut c, 2, Some(false));
        c.key(KeyCode::KeyD, true);
        let pads = c.xbox_pads();
        assert_eq!(pads[0].unwrap().left, [32767, 0]);
        assert_eq!(
            pads[1].unwrap(),
            Xbox {
                buttons: Xbox::A,
                left: [0, 32767],
                right: [-8192, 16384]
            }
        );
        assert_eq!(c.xbox_pads()[1].unwrap().buttons, 0);
        c.clear();
        assert_eq!(
            c.xbox_pads(),
            [Some(Xbox::default()), Some(Xbox::default()), None, None]
        );
        let ports = c.xbox.as_mut().unwrap();
        let levels = [[2400, 1100], [65535, 5], [0; 2], [0; 2]];
        assert_eq!(
            ports.outputs(levels, [2., 2., 0., 0.])[..2],
            [(Some(7), [2200, 4800]), (Some(2), [10, 65535])]
        );
        assert_eq!(
            ports.outputs(levels, [0., 1.5, 1., 1.])[..2],
            [(Some(7), [0, 0]), (Some(2), [7, 65535])]
        );
        send(&mut c, 2, None);
        assert_eq!(c.xbox_pads()[1], None);
        let ports = c.xbox.as_mut().unwrap();
        ports.reserve_keyboard(true);
        assert_eq!(
            ports.outputs(levels, [0.5; 4])[..2],
            [(None, [550, 1200]), (Some(7), [2, 32767])]
        );
        c.key(KeyCode::KeyW, true);
        send(&mut c, 7, Some(false));
        send(&mut c, 7, Some(true));
        let pads = c.xbox_pads();
        assert_eq!(pads[0].unwrap().left, [0, 32767]);
        assert_eq!(pads[1].unwrap().buttons, Xbox::A);
        c.xbox.as_mut().unwrap().reserve_keyboard(false);
        assert_eq!(c.xbox_pads()[1], None);
    }
}
