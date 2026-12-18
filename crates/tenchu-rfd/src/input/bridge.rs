//! Copies only the pad fields still read by the original game tasks.
use super::{Input, Pulse, Vibration, combined};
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
            op::HitVibration => {
                let owners = ram.read::<[u32; 2]>(b)?;
                for (i, enabled) in [c, d].into_iter().enumerate() {
                    if enabled != 0 && owners[i] == a {
                        self.players[i].vibration = Vibration {
                            pulse: Pulse::Hit,
                            start: Some(100),
                            remaining: 18,
                        };
                    }
                }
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
                        if power.is_some() {
                            self.pulses[b as usize] = player.vibration.pulse;
                        }
                        ram.write(d, bytemuck::bytes_of(&player.stick_history))?;
                        ram.write(c, bytemuck::bytes_of(&player.frame))?;
                        return Ok(u32::from(ready) | power.map_or(0, |p| 2 | (u32::from(p) << 8)));
                    }
                    op::Vibrate => {
                        player.vibration = Vibration {
                            pulse: *Pulse::ALL
                                .get(d as usize)
                                .ok_or("Invalid RFD vibration source")?,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Pad;

    #[test]
    fn identical_strength_can_replace_another_action_on_the_same_port() -> Result<()> {
        let mut input = Input::default();
        input.pads[2] = Some(Pad::default());
        let mut ram = Memory(&mut [0; 128]);
        let poll = [1, 2, 8, 64];
        input.request(&mut ram, op::Vibrate, [1, 100, 18, Pulse::Hit as u32])?;
        for _ in 0..3 {
            input.request(&mut ram, op::PollPad, poll)?;
        }
        assert_eq!(input.pulses, [Pulse::Options; 4]);
        let first = input.request(&mut ram, op::PollPad, poll)?;
        assert_eq!(first, 3 | (100 << 8));
        input.request(&mut ram, op::Vibrate, [1, 100, 2, Pulse::Slam as u32])?;
        assert_eq!(input.pulses[2], Pulse::Hit);
        assert_eq!(input.request(&mut ram, op::PollPad, poll)?, first);
        assert_eq!(
            input.pulses,
            [Pulse::Options, Pulse::Options, Pulse::Slam, Pulse::Options]
        );
        assert_eq!(input.request(&mut ram, op::PollPad, poll)?, 1);
        assert_eq!(input.request(&mut ram, op::PollPad, poll)?, 3);
        Ok(())
    }
}
