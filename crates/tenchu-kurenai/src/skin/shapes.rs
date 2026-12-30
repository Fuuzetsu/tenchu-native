//! EE eye, mouth and hand shape controls.
use tenchu_assets::kurenai::skin::{Character, ShapeCommand};

const ACTIVE: u16 = 1;
const FINISHED: u16 = 2;
const OPTION4: u16 = 4;
const TIMED: u16 = 8;
const RETURN: u16 = 16;
const STARTED: u16 = 32;

#[derive(Debug, Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Shape {
    pub source: i16,
    pub target: i16,
    pub blend: f32,
    pub step: f32,
    pub animation: i16,
    pub flags: u16,
    pub time_left: i32,
    command: usize,
    frames: i32,
}

impl Shape {
    fn transition(&mut self, source: i16, target: i16, frames: f32) {
        self.source = if source == -1 { self.target } else { source };
        self.target = target;
        if frames == 0. {
            self.blend = 1.;
            self.step = 0.;
        } else {
            self.blend = 0.;
            self.step = 1. / frames;
        }
    }

    pub fn set(&mut self, target: i16, frames: f32) {
        self.flags &= !ACTIVE;
        self.transition(-1, target, frames);
    }

    pub fn animate(&mut self, animation: i16, option: bool) {
        self.animation = animation;
        self.command = 0;
        self.flags = (self.flags & !(OPTION4 | FINISHED)) | ACTIVE;
        if option {
            self.flags |= OPTION4;
        }
        self.frames = 0;
    }

    pub fn speak(&mut self, kind: i16) {
        self.flags &= !(RETURN | STARTED);
        self.animate(kind, true);
    }

    pub fn silence(&mut self) {
        self.flags |= RETURN;
    }

    fn run(&mut self, script: &[ShapeCommand]) {
        if self.flags & FINISHED != 0 {
            return;
        }
        if self.flags & TIMED != 0 {
            let remaining = self.time_left;
            self.time_left = remaining.wrapping_sub(1);
            if remaining < 0 {
                self.flags = self.flags & !(ACTIVE | OPTION4 | TIMED) | FINISHED;
                self.transition(-1, if self.target > 2 { 4 } else { 0 }, 4.);
                self.frames = 0;
                return;
            }
        }
        let remaining = self.frames;
        self.frames = remaining.wrapping_sub(1);
        if remaining > 0 {
            return;
        }
        if self.flags & RETURN != 0 {
            if self.flags & STARTED != 0 {
                self.flags = self.flags & !(RETURN | STARTED | ACTIVE | OPTION4 | TIMED) | FINISHED;
            } else {
                self.flags |= STARTED;
                self.transition(-1, 0, 10.);
                self.frames = 10;
            }
            return;
        }
        let Some(command) = script.get(self.command) else {
            return;
        };
        self.command += 1;
        self.frames = command.frames.into();
        match command.opcode {
            1 => self.transition(command.source, command.target, command.blend),
            2 => {
                self.flags |= FINISHED;
                self.command -= 1;
            }
            3 => {
                self.command = command.frames as usize;
                self.frames = 0;
            }
            _ => (),
        }
    }

    fn advance(&mut self, script: &[ShapeCommand]) {
        if self.flags & ACTIVE != 0 {
            self.run(script);
        }
        self.blend += self.step;
        if self.blend > 1. {
            self.blend = 1.;
        }
    }
}

pub(super) fn update(character: &Character, model: &mut crate::motion::Model, lod: usize) {
    if lod >= 2 || model.render_flags & 0x10 != 0 {
        return;
    }
    for (i, shape) in model.shapes.iter_mut().enumerate() {
        if model.parts & (0x100 << i) == 0 {
            continue;
        }
        let script = character
            .scripts
            .get(i)
            .and_then(|scripts| scripts.get(shape.animation as usize))
            .map_or(&[][..], Vec::as_slice);
        shape.advance(script);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blending_advances_during_wait_and_stops_one_tick_after_zero() {
        let script = [
            ShapeCommand {
                opcode: 1,
                frames: 1,
                source: -1,
                target: 2,
                blend: 4.,
            },
            ShapeCommand {
                opcode: 2,
                frames: 0,
                source: 0,
                target: 0,
                blend: 0.,
            },
        ];
        let mut shape = Shape::default();
        shape.set(3, 0.);
        shape.animate(1, true);
        shape.advance(&script);
        assert_eq!((shape.source, shape.target, shape.blend), (3, 2, 0.25));
        shape.advance(&script);
        assert_eq!(shape.flags, ACTIVE | OPTION4);
        shape.advance(&script);
        assert_eq!(shape.flags, ACTIVE | OPTION4 | FINISHED);
        assert_eq!(shape.blend, 0.75);
        shape.advance(&script);
        assert_eq!(shape.blend, 1.);
    }

    #[test]
    fn silence_waits_for_the_current_command_and_restarts() {
        let mut shape = Shape::default();
        shape.set(4, 0.);
        shape.speak(0);
        shape.silence();
        shape.advance(&[]);
        assert_eq!((shape.source, shape.target, shape.blend), (4, 0, 0.1));
        for _ in 0..10 {
            shape.advance(&[]);
        }
        assert_eq!(shape.flags, ACTIVE | OPTION4 | RETURN | STARTED);
        shape.advance(&[]);
        assert_eq!(shape.flags, FINISHED);
        shape.speak(1);
        assert_eq!(shape.flags, ACTIVE | OPTION4);
    }
}
