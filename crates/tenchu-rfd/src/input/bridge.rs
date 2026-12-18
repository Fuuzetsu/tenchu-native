//! Copies only the pad fields still read by the original game tasks.
use super::{Input, Vibration, combined};
use crate::host::{Memory, op};
use tenchu_assets::Result;

impl Input {
    pub(crate) fn request(
        &mut self,
        ram: &mut Memory<'_>,
        op: u32,
        [a, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        match op {
            op::PollShared => {
                self.shared.read(combined(&self.pads));
                ram.write(a, bytemuck::bytes_of(&self.shared.frame))?;
            }
            op::InputCodes => return Ok(self.codes.check(a, b, ram.read(c)?)),
            _ => {
                let player = self
                    .players
                    .get_mut(a as usize)
                    .ok_or("Invalid RFD player")?;
                match op {
                    op::PollPad => {
                        let pad = self.pads.get(b as usize).copied().flatten();
                        // The pause menu clears this ring when returning to the title.
                        player.stick_history = ram.read(d)?;
                        let (ready, power) = player.poll(pad);
                        ram.write(d, bytemuck::bytes_of(&player.stick_history))?;
                        ram.write(c, bytemuck::bytes_of(&player.frame))?;
                        return Ok(u32::from(ready) | power.map_or(0, |p| 2 | (u32::from(p) << 8)));
                    }
                    op::Vibrate => {
                        player.vibration = Vibration {
                            start: Some(b as u8),
                            remaining: c as i32,
                        }
                    }
                    op::StopVibration => player.vibration = Vibration::default(),
                    _ => return Err("Invalid RFD controller service".into()),
                }
            }
        }
        Ok(0)
    }
}
