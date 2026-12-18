use super::{backend::Event, *};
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
    .fold(0, |pad, (from, to)| {
        if bits & u32::from(from) != 0 {
            pad | to
        } else {
            pad
        }
    })
}

#[derive(Default)]
pub(super) struct Ports([Pad; 4]);

impl Ports {
    pub(super) fn suppress(&mut self) {
        for pad in &mut self.0 {
            pad.suppress();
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
        let slot = self.0.iter().position(|p| p.active == Some(id));
        if matches!(event.change, Change::Disconnected) {
            if let Some(i) = slot {
                self.0[i].disconnect(id);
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
                let start = usize::from(selected.is_some_and(|primary| primary != id));
                let Some(i) = self
                    .0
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
        let pad = &mut self.0[index];
        pad.active = Some(id);
        pad.axes = reading.axes;
        for (blocked, axes) in pad.axes_blocked.iter_mut().zip(pad.axes.chunks_exact(2)) {
            *blocked &= axes.iter().any(|v| v.abs() > 0.05);
        }
        let mut bits = buttons(bindings.controller(|b| reading.pressed(b), [0; 4]));
        if reading.pressed(Button::RightThumb) {
            bits |= Xbox::RIGHT_THUMB;
        }
        pad.sample(id, u32::from(bits), focused);
    }
}

fn axes(x: f32, y: f32) -> [i16; 2] {
    [x, y].map(|v| (v * 32768.).round() as i16)
}

impl Controls {
    pub fn xbox() -> Self {
        let mut controls = Self::new();
        controls.xbox = Some(Ports::default());
        controls
    }

    pub fn xbox_pads(&mut self) -> [Option<Xbox>; 4] {
        let keys = self
            .keys
            .iter()
            .fold(mem::take(&mut self.pending_keys), |bits, key| {
                bits | self.bindings.key(*key)
            });
        let mut keyboard = buttons(keys);
        if self.held(KeyCode::Enter) {
            keyboard |= Xbox::A;
        }
        if self.held(KeyCode::Escape) {
            keyboard |= Xbox::B;
        }
        let direction =
            |a, b| f32::from(u8::from(keyboard & a != 0)) - f32::from(u8::from(keyboard & b != 0));
        let movement = axes(
            direction(Xbox::RIGHT, Xbox::LEFT),
            direction(Xbox::UP, Xbox::DOWN),
        );
        let ports = self.xbox.as_mut().unwrap();
        std::array::from_fn(|i| {
            let port = &mut ports.0[i];
            if i != 0 && port.active.is_none() {
                return None;
            }
            let mut pad = Xbox {
                buttons: (port.buttons() | mem::take(&mut port.pending)) as u16,
                ..Xbox::default()
            };
            if !port.axes_blocked[0] {
                pad.left = axes(port.axes[0], port.axes[1]);
            }
            if !port.axes_blocked[1] {
                pad.right = axes(port.axes[2], port.axes[3]);
            }
            if i == 0 {
                pad.buttons |= keyboard;
                if movement != [0; 2] {
                    pad.left = movement;
                }
            }
            Some(pad)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::backend::Reading;
    use super::*;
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
        send(&mut c, 2, None);
        assert_eq!(c.xbox_pads()[1], None);
    }
}
