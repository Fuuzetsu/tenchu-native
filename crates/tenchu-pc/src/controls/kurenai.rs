//! PS2 digital directions operate the inventory independently of the left stick.
use super::{Bindings, Controls, PadInput, WALK, bindings::Target};
use gilrs::Button;
use tenchu_kurenai::input::{self, Pad};
use winit::keyboard::KeyCode;

pub(super) fn label(target: Target, keyboard: bool) -> Option<&'static str> {
    use Target::*;
    Some(match target {
        Cross => "Cross",
        Circle => "Circle",
        Square => "Square",
        Triangle => "Triangle",
        L1 => "L1",
        R1 => "R1",
        L2 => "L2",
        R2 => "R2",
        Select => "Select",
        Walk if keyboard => "Walk",
        Walk => "L3",
        KurenaiL3 if keyboard => "L3",
        KurenaiL3 => return None,
        Sheathe => "R3",
        LookUp | LookDown | LookLeft | LookRight => target.description().0,
        NextStyle => return None,
        _ => return super::xbox::label(target),
    })
}

fn axis(value: f32) -> u8 {
    (127. + value.clamp(-1., 1.) * 128.).round() as u8
}

const DIRECTIONS: [(Target, Target); 4] = [
    (Target::Up, Target::DpadUp),
    (Target::Down, Target::DpadDown),
    (Target::Left, Target::DpadLeft),
    (Target::Right, Target::DpadRight),
];
const MOVEMENT: u32 = (input::UP | input::DOWN | input::LEFT | input::RIGHT) as u32;

// The shared layout binds W and Up to the same action. Separate them before
// held keys and taps are merged, when the physical source is still known.
pub(super) fn key(code: KeyCode, bits: u32) -> u32 {
    if matches!(
        code,
        KeyCode::ArrowLeft | KeyCode::ArrowRight | KeyCode::ArrowUp | KeyCode::ArrowDown
    ) && let Some((_, dpad)) = DIRECTIONS
        .iter()
        .find(|(movement, _)| bits == movement.description().1)
    {
        return dpad.description().1;
    }
    bits
}

pub(super) fn direction_buttons(bindings: &Bindings, pressed: impl Fn(Button) -> bool) -> u32 {
    let mut bits = 0;
    for (movement, dpad) in DIRECTIONS {
        for binding in bindings.0[&movement].controller.into_iter().flatten() {
            if let PadInput::Button(button) = binding
                && pressed(button)
            {
                let target = match button {
                    Button::DPadUp | Button::DPadDown | Button::DPadLeft | Button::DPadRight => {
                        dpad
                    }
                    _ => movement,
                };
                bits |= target.description().1;
            }
        }
    }
    bits
}

fn digital(bits: u32) -> u16 {
    let mut value = bits as u16;
    for (direction, dpad) in DIRECTIONS {
        if bits & dpad.description().1 != 0 {
            value |= direction.description().1 as u16;
        }
    }
    value
}

impl Controls {
    pub(crate) fn taizen() -> Self {
        Self::console(crate::settings::runtime::Runtime::Taizen, false)
    }

    pub(crate) fn kurenai(keyboard_first: bool) -> Self {
        Self::console(crate::settings::runtime::Runtime::Kurenai, keyboard_first)
    }

    fn guide_key(&self, target: Target) -> Option<String> {
        let keys = self.bindings.0[&target].keys;
        if keys.contains(&Some(KeyCode::ShiftLeft)) && keys.contains(&Some(KeyCode::ShiftRight)) {
            return Some("Shift".into());
        }
        let bits = target.description().1;
        let code = keys
            .into_iter()
            .flatten()
            .find(|&code| key(code, bits) == bits)?;
        Some(match code {
            KeyCode::AltLeft => "Left Alt".to_owned(),
            KeyCode::AltRight => "Right Alt".to_owned(),
            _ => format!("{code:?}").trim_start_matches("Key").to_owned(),
        })
    }

    pub(crate) fn kurenai_guide_key(&self, button: &str) -> Option<String> {
        use Target::*;
        if self
            .xbox
            .as_ref()
            .is_some_and(|ports| ports.pads[0].active.is_some())
        {
            return None;
        }
        let stick = |targets: [Target; 4]| {
            let [up, left, down, right] = targets.map(|t| self.guide_key(t));
            Some(format!("{} / {} / {} / {}", up?, left?, down?, right?))
        };
        let pair = |a, b| Some(format!("{} / {}", self.guide_key(a)?, self.guide_key(b)?));
        match button {
            "Left stick" => stick([Up, Left, Down, Right]),
            "Right stick" => stick([LookUp, LookLeft, LookDown, LookRight]),
            "Camera left / right" => pair(LookLeft, LookRight),
            "Camera up / down" => pair(LookUp, LookDown),
            "L1 / R1" => pair(L1, R1),
            "Start or Cross" | "Start or Circle" | "Start or Triangle" => Some(format!(
                "{} or {}",
                self.guide_key(Start)?,
                self.kurenai_guide_key(button.strip_prefix("Start or ")?)?
            )),
            _ => self.guide_key(
                Target::ALL
                    .into_iter()
                    .find(|&t| label(t, true) == Some(button))?,
            ),
        }
    }

    pub(crate) fn kurenai_guide_label(&self, prompt: &str) -> String {
        if prompt == "Press Start" {
            return self
                .kurenai_guide_key("Start")
                .map_or_else(|| prompt.to_owned(), |key| format!("Press {key} (Start)"));
        }
        // The action may itself be called Select. Only annotate the button.
        let Some((button, action)) = prompt.split_once("  ") else {
            return prompt.to_owned();
        };
        match self.kurenai_guide_key(button) {
            Some(key) => format!("{key} ({button})  {action}"),
            None => prompt.to_owned(),
        }
    }

    pub(crate) fn kurenai_keyboard_walk(&self) -> bool {
        self.pending_keys as u16 & WALK != 0
            || self
                .keys
                .iter()
                .any(|&key| self.bindings.key(key) as u16 & WALK != 0)
    }

    pub(crate) fn kurenai_disconnected(&self) -> bool {
        self.xbox.as_ref().unwrap().ps2_disconnected
    }

    pub(crate) fn tap_button(&mut self, button: u16) {
        self.pending_keys |= u32::from(button);
    }

    pub(crate) fn kurenai_pads(&mut self) -> [Option<Pad>; 2] {
        let keys = self
            .keys
            .iter()
            .fold(std::mem::take(&mut self.pending_keys), |v, &key| {
                v | self.packet_key(key)
            });
        let walk = keys as u16 & WALK != 0;
        let touch = (self.touch.sample.buttons & !self.touch.blocked)
            | std::mem::take(&mut self.touch.pending);
        let ports = self.xbox.as_mut().unwrap();
        std::array::from_fn(|i| {
            let port = &mut ports.pads[i];
            if i != 0 && port.active.is_none() {
                return None;
            }
            let held = port.buttons() | std::mem::take(&mut port.pending);
            let bound = if i == 0 { held | keys } else { held };
            let mut buttons = digital(held & !MOVEMENT);
            let raw = std::array::from_fn(|j| {
                if port.axes_blocked[j / 2] {
                    0.
                } else {
                    port.axes[j]
                }
            });
            let mut left = self.bindings.bound_movement(raw);
            let mut right = self.bindings.bound_stick(raw, Target::RIGHT_STICK);
            if i == 0 {
                // Walk scales keyboard movement. The pad and touch controls
                // already put the physical stick click in the L3 bit.
                buttons |= digital(keys & !MOVEMENT & !u32::from(WALK)) | digital(touch);
                if keys & Target::KurenaiL3.description().1 != 0 {
                    buttons |= input::L3;
                }
                if let Some(stick) = self.touch.stick(0) {
                    left = stick;
                }
                if let Some(stick) = self.touch.stick(1) {
                    right = stick;
                }
            }
            let movement = (bound & MOVEMENT) as u16;
            let stick = |negative, positive, analog| {
                if movement & (negative | positive) == 0 {
                    return analog;
                }
                let scale = if i == 0 && walk { 0.5 } else { 1. };
                (f32::from(u8::from(movement & positive != 0))
                    - f32::from(u8::from(movement & negative != 0)))
                    * scale
            };
            left.x = stick(input::LEFT, input::RIGHT, left.x);
            left.y = stick(input::DOWN, input::UP, left.y);
            let [left_key, right_key, down, up] =
                Target::RIGHT_STICK.map(|key| bound & key.description().1 != 0);
            if left_key || right_key {
                right.x = f32::from(right_key) - f32::from(left_key);
            }
            if up || down {
                right.y = f32::from(up) - f32::from(down);
            }
            let sample = Pad {
                buttons,
                left: [axis(left.x), axis(-left.y)],
                right: [axis(right.x), axis(-right.y)],
            };
            // Player one can take over a disconnected controller using
            // keyboard or touch. An idle virtual pad must not resume play.
            if i == 0 && ports.ps2_disconnected {
                if sample == Pad::default() {
                    return None;
                }
                ports.ps2_disconnected = false;
            }
            Some(sample)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_kurenai::input::Port;

    fn controls() -> Controls {
        let mut c = Controls {
            xbox: Some(Default::default()),
            ..Default::default()
        };
        c.xbox.as_mut().unwrap().ps2 = true;
        c
    }

    #[test]
    fn kurenai_prompts_follow_keyboard_bindings_and_the_first_pad() {
        let mut c = controls();
        let start = "Press Start";
        let select = "Circle  Select";
        assert_eq!(c.kurenai_guide_label(start), "Press P (Start)");
        assert_eq!(c.kurenai_guide_label(select), "Shift (Circle)  Select");
        c.bindings
            .bind_key(Target::Start, 0, KeyCode::KeyT)
            .unwrap();
        c.bindings
            .bind_key(Target::Circle, 0, KeyCode::KeyY)
            .unwrap();
        assert_eq!(c.kurenai_guide_label(start), "Press T (Start)");
        assert_eq!(
            c.kurenai_guide_label("Start  Finish setup"),
            "T (Start)  Finish setup"
        );
        assert_eq!(c.kurenai_guide_label(select), "Y (Circle)  Select");
        assert_eq!(
            c.kurenai_guide_label("Select  Return to layouts"),
            "M (Select)  Return to layouts"
        );
        c.bindings.0.get_mut(&Target::Start).unwrap().keys = [None; 2];
        assert_eq!(c.kurenai_guide_label(start), start);
        c.xbox.as_mut().unwrap().pads[1].active = Some(5);
        assert_eq!(c.kurenai_guide_label("Cross  Back"), "Space (Cross)  Back");
        c.xbox.as_mut().unwrap().pads[0].active = Some(3);
        assert_eq!(c.kurenai_guide_label(select), select);
    }

    #[test]
    fn kurenai_lesson_keys_exclude_inventory_arrows_and_follow_both_sticks() {
        use KeyCode::*;
        let mut c = controls();
        let keys = |c: &Controls, name| c.kurenai_guide_key(name);
        assert_eq!(keys(&c, "Left stick").as_deref(), Some("W / A / S / D"));
        assert_eq!(keys(&c, "Walk").as_deref(), Some("Left Alt"));
        c.bindings.bind_key(Target::LookRight, 0, KeyU).unwrap();
        assert_eq!(
            keys(&c, "Right stick").as_deref(),
            Some("Home / Delete / End / U")
        );
        c.bindings.bind_key(Target::R1, 0, KeyW).unwrap();
        assert_eq!(keys(&c, "R1").as_deref(), Some("W"));
        assert_eq!(keys(&c, "Left stick"), None);
        c.xbox.as_mut().unwrap().pads[0].active = Some(1);
        assert_eq!(keys(&c, "R1"), None);
        assert_eq!(keys(&c, "Right stick"), None);
    }

    #[test]
    fn kurenai_disconnect_only_follows_the_primary_ps2_port() {
        use super::super::backend::{Change, Event, Reading};
        let mut c = controls();
        let sample = |c: &mut Controls, id, connected| {
            let mut reading = Reading::default();
            reading.set_button(Button::Start, connected);
            c.xbox.as_mut().unwrap().event(
                &Event {
                    id,
                    reading,
                    raw_reading: None,
                    description: String::new(),
                    change: if connected {
                        Change::Button(Button::Start, true)
                    } else {
                        Change::Disconnected
                    },
                },
                &c.bindings,
                None,
                true,
            );
        };
        c.reserve_keyboard(true);
        sample(&mut c, 7, true);
        let idle = Some(Pad::default());
        let start = Some(Pad {
            buttons: input::START,
            ..Default::default()
        });
        assert_eq!(c.kurenai_pads(), [idle, start]);
        sample(&mut c, 7, false);
        assert_eq!(c.kurenai_pads(), [idle, None]);

        c.reserve_keyboard(false);
        sample(&mut c, 7, true);
        sample(&mut c, 3, true);
        assert_eq!(c.kurenai_pads(), [start, start]);
        sample(&mut c, 7, false);
        for _ in 0..3 {
            assert_eq!(c.kurenai_pads(), [None, start]);
        }
        sample(&mut c, 9, true);
        assert_eq!(c.kurenai_pads(), [start, start]);
        sample(&mut c, 9, false);
        assert_eq!(c.kurenai_pads(), [None, start]);
        c.key(KeyCode::KeyP, true);
        c.key(KeyCode::KeyP, false);
        assert_eq!(c.kurenai_pads(), [start, start]);
        assert_eq!(c.kurenai_pads(), [idle, start]);
    }

    #[test]
    fn keyboard_right_stick_is_independent_and_remappable() {
        let mut c = controls();
        c.key(KeyCode::KeyW, true);
        c.key(KeyCode::ArrowRight, true);
        c.key(KeyCode::Home, true);
        c.key(KeyCode::Delete, true);
        let pad = c.kurenai_pads()[0].unwrap();
        assert_eq!(
            (pad.buttons, pad.left, pad.right),
            (input::RIGHT, [127, 0], [0, 0])
        );
        c.key(KeyCode::PageDown, true);
        assert_eq!(c.kurenai_pads()[0].unwrap().right, [127, 0]);
        c.clear();
        c.bindings
            .bind_key(Target::LookDown, 0, KeyCode::KeyI)
            .unwrap();
        c.key(KeyCode::KeyI, true);
        c.key(KeyCode::KeyI, false);
        let mut port = Port::default();
        port.update(c.kurenai_pads()[0].unwrap());
        assert_eq!(port.axes, [4, 8, 4, 4]);
        assert!(port.right_active);
        assert_eq!(c.kurenai_pads()[0], Some(Pad::default()));
    }

    #[test]
    fn controller_right_stick_keeps_precision_and_alternate_buttons() {
        use super::super::{
            backend::{Change, Event, Reading},
            bindings::PadInput,
        };
        use gilrs::Button;
        let mut c = controls();
        let ports = c.xbox.as_mut().unwrap();
        c.bindings
            .bind_controller(Target::LookUp, 1, PadInput::Button(Button::South));
        let mut reading = Reading::default();
        reading.set_button(Button::South, true);
        reading.axes = [0.5, 0., -0.75, -0.5];
        ports.event(
            &Event {
                id: 1,
                reading,
                raw_reading: None,
                description: String::new(),
                change: Change::Button(Button::South, true),
            },
            &c.bindings,
            None,
            true,
        );
        let pad = c.kurenai_pads()[0].unwrap();
        assert_eq!((pad.buttons, pad.left, pad.right), (0, [191, 127], [31, 0]));
    }

    #[test]
    fn released_arrow_and_same_direction_movement_reach_different_ps2_inputs() {
        let mut c = controls();
        c.key(KeyCode::ArrowLeft, true);
        c.key(KeyCode::ArrowLeft, false);
        let packet = c.kurenai_pads()[0].unwrap();
        assert_eq!((packet.buttons, packet.left), (input::LEFT, [127; 2]));
        assert_eq!(c.kurenai_pads()[0], Some(Pad::default()));

        c.key(KeyCode::KeyW, true);
        c.key(KeyCode::ArrowUp, true);
        let packet = c.kurenai_pads()[0].unwrap();
        assert_eq!((packet.buttons, packet.left), (input::UP, [127, 0]));
        c.key(KeyCode::ArrowUp, false);
        c.key(KeyCode::Numpad8, true);
        assert_eq!(c.kurenai_pads()[0], Some(packet));

        c.clear();
        c.bindings
            .bind_key(Target::Triangle, 0, KeyCode::ArrowLeft)
            .unwrap();
        c.key(KeyCode::ArrowLeft, true);
        c.key(KeyCode::ArrowLeft, false);
        assert_eq!(c.kurenai_pads()[0].unwrap().buttons, input::TRIANGLE);
    }

    #[test]
    fn second_pad_can_use_a_movement_button_while_cycling_items() {
        use super::super::backend::{Change, Event, Reading};
        let mut c = controls();
        c.reserve_keyboard(true);
        c.bindings
            .bind_controller(Target::Right, 1, PadInput::Button(Button::North));
        let mut reading = Reading::default();
        reading.set_button(Button::North, true);
        reading.set_button(Button::DPadRight, true);
        let ports = c.xbox.as_mut().unwrap();
        ports.event(
            &Event {
                id: 1,
                reading,
                raw_reading: None,
                description: String::new(),
                change: Change::Button(Button::North, true),
            },
            &c.bindings,
            None,
            true,
        );
        c.key(KeyCode::AltLeft, true);
        let [a, b] = c.kurenai_pads();
        assert_eq!(a, Some(Pad::default()));
        let b = b.unwrap();
        assert_eq!((b.buttons, b.left), (input::RIGHT, [255, 127]));
    }

    #[test]
    fn kurenai_walk_and_l3_have_independent_keyboard_bindings() {
        use KeyCode::*;
        let mut c = controls();
        c.key(KeyK, true);
        c.key(KeyW, true);
        c.key(KeyG, true);
        c.key(KeyG, false);
        let click = c.kurenai_pads()[0].unwrap();
        assert_eq!(
            (click.buttons, click.left),
            (input::R1 | input::L3, [127, 0])
        );
        c.key(AltLeft, true);
        let walking = c.kurenai_pads()[0].unwrap();
        assert_eq!((walking.buttons, walking.left), (input::R1, [127, 63]));

        let mut old = Bindings::default();
        old.0.remove(&Target::KurenaiL3);
        old.bind_key(Target::Square, 0, KeyG).unwrap();
        c.bindings = Bindings::decode(&serde_json::to_vec(&old).unwrap()).unwrap();
        assert_eq!(c.bindings.0[&Target::KurenaiL3].keys, [None; 2]);
        c.bindings.bind_key(Target::KurenaiL3, 0, KeyU).unwrap();
        c.bindings = Bindings::decode(&serde_json::to_vec(&c.bindings).unwrap()).unwrap();
        c.clear();
        c.key(KeyG, true);
        assert_eq!(c.kurenai_pads()[0].unwrap().buttons, input::SQUARE);
        c.key(KeyG, false);
        c.key(KeyU, true);
        for _ in 0..2 {
            assert_eq!(c.kurenai_pads()[0].unwrap().buttons, input::L3);
        }
        c.clear();
        assert_eq!(c.kurenai_pads()[0], Some(Pad::default()));
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_keyboard_concealment() -> tenchu_assets::Result<()> {
        use tenchu_assets::kurenai::player::Hero;
        use tenchu_kurenai::{
            Assets,
            mission::Mission,
            player::{Control, Player, Resources, unlocked_abilities},
        };

        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
        let stage = assets.stage(0)?;
        for (hero, skill, action) in [(Hero::Rin, 12, 0x38), (Hero::Ayame, 11, 0x39)] {
            let mut c = controls();
            let data = Resources::load(&assets, hero)?;
            let mut player = Player::new(&data, stage.start)?;
            player.actor.abilities = unlocked_abilities(hero, 1 << skill);
            let mut port = Port::default();
            let mut mission = Mission::new(0, 1);
            c.key(KeyCode::KeyK, true);
            for tick in 0..=10 {
                if tick == 9 {
                    c.key(KeyCode::KeyG, true);
                    c.key(KeyCode::KeyG, false);
                }
                port.update(c.kurenai_pads()[0].unwrap());
                player.tick(
                    &data,
                    &stage,
                    &port,
                    Control::default(),
                    &mut mission,
                    &mut || 0,
                )?;
            }
            assert_eq!(player.actor.action, action);
        }
        Ok(())
    }

    #[test]
    fn movement_and_inventory_are_separate() {
        let mut controls = controls();
        let mut port = Port::default();
        controls.key(KeyCode::KeyW, true);
        controls.key(KeyCode::ArrowRight, true);
        port.update(controls.kurenai_pads()[0].unwrap());
        assert_eq!(port.digital.held, input::RIGHT);
        assert_eq!(port.analog.held, input::UP);
        assert_eq!(port.level, 2);
        controls.key(KeyCode::AltLeft, true);
        port.update(controls.kurenai_pads()[0].unwrap());
        assert_eq!(port.level, 1);
        assert_eq!(port.digital.held, input::RIGHT);
        controls.clear();
        port.update(controls.kurenai_pads()[0].unwrap());
        assert_eq!(port.released, input::RIGHT);
        assert_eq!(port.level, 0);
    }

    #[test]
    fn kurenai_sticks_rearm_at_a_neutral_packet_on_return_from_settings() {
        use super::super::backend::{Change, Event, Reading};
        let mut c = controls();
        let sample = |c: &mut Controls, axes| {
            c.xbox.as_mut().unwrap().event(
                &Event {
                    id: 4,
                    reading: Reading {
                        axes,
                        ..Default::default()
                    },
                    raw_reading: None,
                    description: String::new(),
                    change: Change::Axis(0),
                },
                &c.bindings,
                None,
                true,
            );
            c.kurenai_pads()[0].unwrap()
        };
        let tilted = [1., 0., 0., 1.];
        let centered = [-15.5 / 128., 0., 0., -15.5 / 128.];
        let packet = sample(&mut c, tilted);
        assert_eq!((packet.left, packet.right), ([255, 127], [127, 0]));
        c.clear();
        assert_eq!(sample(&mut c, [0.5, 0., 0., 0.5]), Pad::default());

        // A small rest bias still quantizes to level 4 on both sticks.
        let mut port = Port::default();
        let rest = sample(&mut c, centered);
        assert_eq!((rest.left, rest.right), ([112, 127], [127, 143]));
        port.update(rest);
        assert_eq!((port.level, port.axes, port.analog.held), (0, [4; 4], 0));
        assert_eq!(sample(&mut c, tilted), packet);
        sample(&mut c, centered);
        c.clear();
        assert_eq!(sample(&mut c, tilted), packet);
    }

    #[test]
    fn keyboard_reserved_and_two_controller_packets() {
        let mut c = controls();
        let p = &mut c.xbox.as_mut().unwrap().pads[0];
        p.axes = [-1., 0., 0., 1.];
        p.sample(1, u32::from(input::SQUARE | input::L3), true);
        c.reserve_keyboard(true);
        c.key(KeyCode::KeyW, true);
        let p = &mut c.xbox.as_mut().unwrap().pads[1];
        p.axes_blocked = [false; 2];
        p.sample(1, 0, true);
        p.sample(1, u32::from(input::SQUARE | input::L3), true);
        let [Some(a), Some(b)] = c.kurenai_pads() else {
            panic!()
        };
        assert_eq!((a.buttons, a.left), (0, [127, 0]));
        assert_eq!(
            (b.buttons, b.left, b.right),
            (input::SQUARE | input::L3, [0, 127], [127, 0])
        );
        c.reserve_keyboard(false);
        c.key(KeyCode::KeyW, false);
        let p = &mut c.xbox.as_mut().unwrap().pads;
        p[0].sample(1, u32::from(input::CIRCLE), true);
        p[1].sample(2, u32::from(input::R1), true);
        assert_eq!(
            c.kurenai_pads().map(|pad| pad.unwrap().buttons),
            [input::CIRCLE, input::R1]
        );
    }
}
