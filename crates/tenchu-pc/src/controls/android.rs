use super::backend::{BUTTONS, Change, Device, Event, Reading};
use gilrs::Button;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    collections::{BTreeMap, VecDeque},
    sync::{Arc, Mutex},
};

const GAMEPAD: u32 = 0x401;
const JOYSTICK: u32 = 0x1000010;
const DPAD: u32 = 0x201;
// Android MotionEvent axes: X/Y, Z/RZ, RX/RY, HAT_X/Y, L/RTRIGGER, BRAKE/GAS.
const AXES: [u32; 12] = [0, 1, 11, 14, 12, 13, 15, 16, 17, 18, 23, 22];

fn from_source(source: u32, kind: u32) -> bool {
    source & kind == kind
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Range {
    axis: u32,
    min: f32,
    max: f32,
    flat: f32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Info {
    name: String,
    vendor_id: u16,
    product_id: u16,
    sources: u32,
    ranges: Vec<Range>,
}

impl Info {
    fn controller(&self) -> bool {
        from_source(self.sources, GAMEPAD) || from_source(self.sources, JOYSTICK)
    }

    fn range(&self, index: usize) -> Option<&Range> {
        self.ranges
            .iter()
            .find(|r| r.axis == AXES[index])
            .filter(|r| r.min.is_finite() && r.max.is_finite() && r.max > r.min)
    }

    fn right_stick(&self) -> [usize; 2] {
        // Prefer Z/RZ, but an isolated Z can be an unsigned control.
        // Use a complete RX/RY pair before falling back to a partial pair.
        for pair in [[2, 3], [4, 5]] {
            if pair.into_iter().all(|i| self.range(i).is_some()) {
                return pair;
            }
        }
        if self.ranges.is_empty() || self.range(2).is_some() {
            [2, 3]
        } else {
            [4, 5]
        }
    }

    fn axis(&self, index: usize, value: f32, trigger: bool) -> f32 {
        if !value.is_finite() {
            return 0.0;
        }
        let Some(range) = self.range(index) else {
            return if self.ranges.is_empty() {
                value.clamp(if trigger { 0.0 } else { -1.0 }, 1.0)
            } else {
                0.0
            };
        };
        let center = if trigger {
            range.min
        } else {
            (range.min + range.max) * 0.5
        };
        let value = value - center;
        if value.abs() <= range.flat.max(0.0) {
            0.0
        } else {
            let span = if trigger || value > 0.0 {
                range.max - center
            } else {
                center - range.min
            };
            (value / span).clamp(if trigger { 0.0 } else { -1.0 }, 1.0)
        }
    }
}

struct Controller {
    info: Info,
    keys: Reading,
    motion: Reading,
    reading: Reading,
    wait_for_neutral: bool,
}

impl Controller {
    fn sample(&mut self) -> Reading {
        let mut reading = self.motion;
        reading.buttons |= self.keys.buttons;
        for (i, button) in [Button::LeftTrigger2, Button::RightTrigger2]
            .into_iter()
            .enumerate()
        {
            reading.triggers[i] = reading.triggers[i].max(f32::from(self.keys.pressed(button)));
        }
        self.reading = reading;
        reading
    }
}

#[derive(Default)]
struct State {
    devices: BTreeMap<usize, Controller>,
    events: VecDeque<Event>,
    focused: bool,
    ps2: bool,
}

impl State {
    fn device(&mut self, id: i32, data: &str) -> Result<(), serde_json::Error> {
        let Ok(id) = usize::try_from(id) else {
            return Ok(());
        };
        if data.is_empty() {
            self.remove(id);
            return Ok(());
        }
        let info: Info = serde_json::from_str(data)?;
        if !info.controller() {
            self.remove(id);
            return Ok(());
        }
        self.add(id, info);
        Ok(())
    }

    fn add(&mut self, id: usize, info: Info) {
        if let Some(controller) = self.devices.get_mut(&id) {
            controller.info = info;
        } else {
            self.devices.insert(
                id,
                Controller {
                    info,
                    keys: Reading::default(),
                    motion: Reading::default(),
                    reading: Reading::default(),
                    wait_for_neutral: false,
                },
            );
        }
        self.event(id, Change::Connected);
    }

    fn remove(&mut self, id: usize) {
        if self.devices.remove(&id).is_some() {
            self.event(id, Change::Disconnected);
        }
    }

    fn controller(&mut self, id: i32, source: u32, motion: bool) -> Option<usize> {
        let id = usize::try_from(id).ok()?;
        let controller = from_source(source, GAMEPAD) || from_source(source, JOYSTICK);
        if motion && !from_source(source, JOYSTICK)
            || !controller && !(from_source(source, DPAD) && self.devices.contains_key(&id))
        {
            return None;
        }
        if !self.devices.contains_key(&id) {
            // An input event may arrive before InputManager's added callback.
            self.add(
                id,
                Info {
                    name: format!("Android controller {id}"),
                    vendor_id: 0,
                    product_id: 0,
                    sources: source,
                    ranges: Vec::new(),
                },
            );
        }
        Some(id)
    }

    fn key(&mut self, id: i32, source: u32, code: u32, action: u32) -> bool {
        let button = match code {
            19 => Button::DPadUp,
            20 => Button::DPadDown,
            21 => Button::DPadLeft,
            22 => Button::DPadRight,
            23 | 96 => Button::South,
            97 => Button::East,
            98 => Button::C,
            99 => Button::West,
            100 => Button::North,
            101 => Button::Z,
            102 => Button::LeftTrigger,
            103 => Button::RightTrigger,
            104 => Button::LeftTrigger2,
            105 => Button::RightTrigger2,
            106 => Button::LeftThumb,
            107 => Button::RightThumb,
            108 => Button::Start,
            109 => Button::Select,
            110 => Button::Mode,
            _ => return false,
        };
        let Some(id) = self.controller(id, source, false) else {
            return false;
        };
        if action <= 1 {
            self.devices
                .get_mut(&id)
                .unwrap()
                .keys
                .set_button(button, action == 0);
            self.publish(id);
        }
        true
    }

    fn motion(&mut self, id: i32, source: u32, values: Option<[f32; 12]>) -> bool {
        let Some(id) = self.controller(id, source, true) else {
            return false;
        };
        let controller = self.devices.get_mut(&id).unwrap();
        if let Some(values) = values {
            let axis = |i, trigger| controller.info.axis(i, values[i], trigger);
            let right = controller.info.right_stick();
            controller.motion.axes = [
                axis(0, false),
                -axis(1, false),
                axis(right[0], false),
                -axis(right[1], false),
            ];
            controller.motion.triggers = [
                axis(8, true).max(axis(10, true)),
                axis(9, true).max(axis(11, true)),
            ];
            for (button, value) in [
                (Button::DPadLeft, -axis(6, false)),
                (Button::DPadRight, axis(6, false)),
                (Button::DPadUp, -axis(7, false)),
                (Button::DPadDown, axis(7, false)),
                (Button::LeftTrigger2, controller.motion.triggers[0]),
                (Button::RightTrigger2, controller.motion.triggers[1]),
            ] {
                controller.motion.set_button(
                    button,
                    super::direction(value, i8::from(controller.motion.pressed(button))) == 1,
                );
            }
        } else {
            controller.motion = Reading::default();
        }
        self.publish(id);
        true
    }

    fn publish(&mut self, id: usize) {
        let controller = self.devices.get_mut(&id).unwrap();
        let before = controller.reading;
        let after = controller.sample();
        if !self.focused {
            controller.wait_for_neutral = true;
        } else if after.buttons == 0 && !super::axes_active(&after.axes, self.ps2) {
            controller.wait_for_neutral = false;
        }
        if !self.focused || controller.wait_for_neutral {
            self.event(id, Change::Suppressed);
            return;
        }
        for button in BUTTONS {
            if before.pressed(button) != after.pressed(button) {
                self.event(id, Change::Button(button, after.pressed(button)));
            }
        }
        for i in 0..4 {
            if before.axes[i] != after.axes[i] {
                self.event(id, Change::Axis(i));
            }
        }
        if before.triggers != after.triggers {
            self.event(id, Change::Other);
        }
    }

    fn focus(&mut self, focused: bool) {
        if focused == self.focused {
            return;
        }
        self.focused = focused;
        // Preserve held readings so existing Controls suppression requires a
        // release/recenter, including presses received while a dialog was open.
        for id in self.devices.keys().copied().collect::<Vec<_>>() {
            let controller = self.devices.get_mut(&id).unwrap();
            controller.wait_for_neutral = controller.reading.buttons != 0
                || super::axes_active(&controller.reading.axes, self.ps2);
            self.event(id, Change::Suppressed);
        }
    }

    fn event(&mut self, id: usize, change: Change) {
        self.events.push_back(Event {
            id,
            change,
            reading: self
                .devices
                .get(&id)
                .map_or_else(Reading::default, |c| c.reading),
            raw_reading: None,
            description: format!("Android {change:?}"),
        });
    }
}

#[derive(Default)]
pub(super) struct Backend {
    state: Arc<Mutex<State>>,
}

impl Backend {
    #[cfg(target_os = "android")]
    pub fn new(ps2: bool) -> Self {
        let state = shared().clone();
        state.lock().unwrap().ps2 = ps2;
        Self { state }
    }

    pub fn next_event(&mut self) -> Option<Event> {
        self.state.lock().unwrap().events.pop_front()
    }

    pub fn devices(&self) -> Vec<Device> {
        self.state
            .lock()
            .unwrap()
            .devices
            .iter()
            .map(|(&id, c)| Device {
                id,
                name: c.info.name.clone(),
                reading: c.reading,
                details: json!({
                    "vendor_id": c.info.vendor_id, "product_id": c.info.product_id,
                    "sources": c.info.sources, "motion_ranges": c.info.ranges,
                    "mapping_source": "Android InputDevice / KeyEvent / MotionEvent",
                    "vibration_supported": false,
                }),
            })
            .collect()
    }
}

#[cfg(target_os = "android")]
fn shared() -> &'static Arc<Mutex<State>> {
    static STATE: std::sync::OnceLock<Arc<Mutex<State>>> = std::sync::OnceLock::new();
    STATE.get_or_init(Default::default)
}

#[cfg(target_os = "android")]
pub fn input(event: &winit::platform::android::activity::input::InputEvent<'_>) -> bool {
    use winit::platform::android::activity::input::{Axis, InputEvent, MotionAction};
    let mut state = shared().lock().unwrap();
    match event {
        InputEvent::KeyEvent(key) => state.key(
            key.device_id(),
            key.source().into(),
            key.key_code().into(),
            key.action().into(),
        ),
        InputEvent::MotionEvent(motion) if motion.source().is_joystick_class() => {
            let id = motion.device_id();
            let source = motion.source().into();
            match motion.action() {
                MotionAction::Move => {
                    if let Some(pointer) = motion.pointers().next() {
                        for sample in pointer.history() {
                            state.motion(
                                id,
                                source,
                                Some(AXES.map(|axis| sample.axis_value(Axis::from(axis)))),
                            );
                        }
                        state.motion(
                            id,
                            source,
                            Some(AXES.map(|axis| pointer.axis_value(Axis::from(axis)))),
                        );
                    }
                }
                MotionAction::Cancel => {
                    state.motion(id, source, None);
                }
                _ => {}
            }
            true
        }
        _ => false,
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_tenchu_nativeport_ControllerInput_device<'local>(
    mut env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    id: jni::sys::jint,
    data: jni::objects::JString<'local>,
) {
    env.with_env(|_| -> jni::errors::Result<()> {
        if let Err(error) = shared().lock().unwrap().device(id, &data.to_string()) {
            eprintln!("Android controller description: {error}");
        }
        Ok(())
    })
    .resolve::<jni::errors::ThrowRuntimeExAndDefault>();
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_tenchu_nativeport_ControllerInput_focus(
    _env: jni::EnvUnowned<'_>,
    _class: jni::objects::JClass<'_>,
    focused: jni::sys::jboolean,
) {
    shared().lock().unwrap().focus(focused);
}

#[cfg(test)]
mod tests;
