use super::{CIRCLE, CROSS, PlayerInput, R2, SQUARE};
use crate::math::wrap;
use std::f32::consts::TAU;
use tenchu_assets::kurenai::input::{Command, InputTables};

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct CommandHistory {
    #[serde(with = "serde_big_array::BigArray")]
    angles: [f32; 60],
    index: usize,
    charge_frames: u8,
    charge_buffer: u8,
}

impl Default for CommandHistory {
    fn default() -> Self {
        Self {
            angles: [TAU; 60],
            index: 0,
            charge_frames: 0,
            charge_buffer: 0,
        }
    }
}

impl CommandHistory {
    pub fn recognize(
        &mut self,
        tables: &InputTables,
        input: &PlayerInput,
        stick: f32,
        camera: f32,
        yaw: f32,
        can_charge: bool,
    ) -> u32 {
        self.angles[self.index] = if input.level == 2 { stick } else { TAU };
        let pressed = input.buttons.buffered;
        let (group, base) = if pressed & SQUARE != 0 {
            (1, 1u32)
        } else if pressed & CROSS != 0 {
            (2, 0x100)
        } else if pressed & CIRCLE != 0 {
            (3, 0x1000000)
        } else {
            (0, 0x10000)
        };
        let mut matched = 0;
        for (slot, cmd) in tables.commands[group].iter().enumerate() {
            if (!cmd.lock_on || input.buttons.held & R2 != 0) && self.matches(cmd, camera, yaw) {
                matched |= base << slot;
            }
        }
        self.index = (self.index + 1) % 60;
        if can_charge && self.charge(input.buttons.held & SQUARE != 0) {
            matched |= 0x80;
        }
        matched
    }

    fn matches(&self, cmd: &Command, camera: f32, yaw: f32) -> bool {
        let mut reference = None;
        let mut step = 0;
        // The just-written sample isn't considered until the next call.
        for back in 1..=usize::from(cmd.window) {
            let sample = self.angles[(self.index + 60 - back) % 60];
            let valid = sample != TAU && sample != 2.0 * TAU;
            if !cmd.lock_on && reference.is_none() {
                if valid {
                    reference = Some(sample);
                }
                continue;
            }
            let target = cmd.steps[step];
            let accepted = if target == TAU {
                sample == TAU
            } else if valid {
                let angle = match reference {
                    Some(anchor) => wrap(sample - anchor),
                    None => wrap(wrap(camera - sample) - yaw).abs(),
                };
                wrap(angle - target).abs() < cmd.tolerance
            } else {
                false
            };
            if accepted {
                step += 1;
                if step == cmd.steps.len() {
                    return true;
                }
            }
        }
        false
    }

    fn charge(&mut self, held: bool) -> bool {
        if self.charge_buffer > 0 {
            self.charge_buffer -= 1;
            if self.charge_buffer == 0 {
                self.charge_frames = 0;
            }
            return true;
        }
        if held {
            self.charge_frames = (self.charge_frames + 1).min(60);
        } else if self.charge_frames == 60 {
            self.charge_buffer = 6;
        } else {
            self.charge_frames = 0;
        }
        false
    }
}
