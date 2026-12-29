//! PS2 digital directions operate the inventory independently of the left stick.
use super::{Controls, WALK};
use tenchu_kurenai::input::{self, Pad};
use winit::keyboard::KeyCode;

pub(super) fn label(target: super::bindings::Target) -> Option<&'static str> {
    use super::bindings::Target::*;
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
        Walk => "Walk / L3",
        Sheathe => "R3",
        Bandage | NextStyle => return None,
        _ => return super::xbox::label(target),
    })
}

fn axis(value: f32) -> u8 {
    (127. + value.clamp(-1., 1.) * 128.).round() as u8
}

fn digital(bits: u32) -> u16 {
    use super::bindings::Target;
    [
        (Target::DpadUp, input::UP),
        (Target::DpadDown, input::DOWN),
        (Target::DpadLeft, input::LEFT),
        (Target::DpadRight, input::RIGHT),
    ]
    .into_iter()
    .fold(bits as u16, |value, (target, direction)| {
        if bits & target.description().1 != 0 {
            value | direction
        } else {
            value
        }
    })
}

impl Controls {
    pub(crate) fn kurenai(keyboard_first: bool) -> Self {
        let mut controls = Self::xbox(keyboard_first);
        controls.xbox.as_mut().unwrap().ps2 = true;
        controls
    }

    pub(crate) fn kurenai_pads(&mut self) -> [Option<Pad>; 2] {
        let keys = self
            .keys
            .iter()
            .fold(std::mem::take(&mut self.pending_keys), |v, &key| {
                v | self.bindings.key(key)
            });
        let arrows = [
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
        ]
        .into_iter()
        .filter(|k| self.held(*k))
        .fold(0, |mask, key| mask | self.bindings.key(key)) as u16;
        let movement =
            keys as u16 & (input::UP | input::DOWN | input::LEFT | input::RIGHT) & !arrows;
        let walk = keys as u16 & WALK != 0;
        let touch = (self.touch.sample.buttons & !self.touch.blocked)
            | std::mem::take(&mut self.touch.pending);
        let ports = self.xbox.as_mut().unwrap();
        std::array::from_fn(|i| {
            let port = &mut ports.pads[i];
            if i != 0 && port.active.is_none() {
                return None;
            }
            let mut buttons = digital(port.buttons() | std::mem::take(&mut port.pending));
            let raw = std::array::from_fn(|j| {
                if port.axes_blocked[j / 2] {
                    0.
                } else {
                    port.axes[j]
                }
            });
            let mut left = self.bindings.bound_movement(raw);
            let mut right = glam::Vec2::new(raw[2], raw[3]);
            if i == 0 {
                // Keyboard Walk uses the same bit as the pad's physical L3 click.
                buttons |= (digital(keys) & !(movement | WALK)) | digital(touch);
                if let Some(stick) = self.touch.stick(0) {
                    left = stick;
                }
                if let Some(stick) = self.touch.stick(1) {
                    right = stick;
                }
                let stick = |negative, positive, analog| {
                    if movement & (negative | positive) == 0 {
                        return analog;
                    }
                    let scale = if walk { 0.5 } else { 1. };
                    (f32::from(u8::from(movement & positive != 0))
                        - f32::from(u8::from(movement & negative != 0)))
                        * scale
                };
                left.x = stick(input::LEFT, input::RIGHT, left.x);
                left.y = stick(input::DOWN, input::UP, left.y);
            }
            Some(Pad {
                buttons,
                left: [axis(left.x), axis(-left.y)],
                right: [axis(right.x), axis(-right.y)],
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_kurenai::input::Port;
    #[test]
    fn movement_and_inventory_are_separate() {
        let mut controls = Controls {
            xbox: Some(Default::default()),
            ..Default::default()
        };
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
    fn keyboard_reserved_and_two_controller_packets() {
        let mut c = Controls {
            xbox: Some(Default::default()),
            ..Default::default()
        };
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
