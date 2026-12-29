//! PS2 digital directions operate the inventory independently of the left stick.
use super::{Controls, WALK};
use tenchu_kurenai::input::{self, Pad};
use winit::keyboard::KeyCode;

fn axis(value: f32) -> u8 {
    (127. + value.clamp(-1., 1.) * 128.).round() as u8
}

impl Controls {
    pub(crate) fn kurenai_pad(&mut self) -> Pad {
        let [left, right] = self.sticks();
        let motion = self
            .bindings
            .bound_movement([left.x, left.y, right.x, right.y]);
        let keys = self
            .keys
            .iter()
            .fold(self.pending_keys, |v, &key| v | self.bindings.key(key));
        let controller = (self.pad.direct & !self.pad.direct_blocked) | self.pad.direct_pending;
        let mut digital = self.relative_buttons();
        let directions = input::UP | input::DOWN | input::LEFT | input::RIGHT;
        let arrows = [
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
        ]
        .into_iter()
        .filter(|k| self.held(*k))
        .fold(0, |mask, key| mask | self.bindings.key(key)) as u16;
        let movement = keys as u16 & directions & !arrows;
        digital &= !movement;
        // WALK uses the same bit as PS2 L3. A real thumb click stays L3.
        let walk = keys as u16 & WALK != 0;
        if walk && controller as u16 & input::L3 == 0 {
            digital &= !input::L3;
        }
        let stick = |negative, positive, analog| {
            let value = if movement & (negative | positive) != 0 {
                let scale = if walk { 0.5 } else { 1. };
                (f32::from(u8::from(movement & positive != 0))
                    - f32::from(u8::from(movement & negative != 0)))
                    * scale
            } else {
                analog
            };
            axis(value)
        };
        Pad {
            buttons: digital,
            left: [
                stick(input::LEFT, input::RIGHT, motion.x),
                stick(input::UP, input::DOWN, -motion.y),
            ],
            right: [axis(right.x), axis(-right.y)],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_kurenai::input::Port;
    #[test]
    fn movement_and_inventory_are_separate() {
        let mut controls = Controls::default();
        let mut port = Port::default();
        controls.key(KeyCode::KeyW, true);
        controls.key(KeyCode::ArrowRight, true);
        port.update(controls.kurenai_pad());
        assert_eq!(port.digital.held, input::RIGHT);
        assert_eq!(port.analog.held, input::UP);
        assert_eq!(port.level, 2);
        controls.key(KeyCode::AltLeft, true);
        port.update(controls.kurenai_pad());
        assert_eq!(port.level, 1);
        assert_eq!(port.digital.held, input::RIGHT);
        controls.clear();
        port.update(controls.kurenai_pad());
        assert_eq!(port.released, input::RIGHT);
        assert_eq!(port.level, 0);
    }
}
