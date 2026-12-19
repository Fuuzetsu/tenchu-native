//! Motor requests share the per-player duration and pulse source.
use super::{Input, Pulse, Vibration};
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
            _ => {
                let player = self
                    .players
                    .get_mut(a as usize)
                    .ok_or("Invalid RFD player")?;
                match op {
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
        input.request(&mut ram, op::Vibrate, [1, 100, 18, Pulse::Hit as u32])?;
        for _ in 0..3 {
            input.poll(1, 2);
        }
        assert_eq!(input.pulses, [Pulse::Options; 4]);
        let first = input.poll(1, 2);
        assert_eq!(first, (true, Some(100)));
        input.request(&mut ram, op::Vibrate, [1, 100, 2, Pulse::Slam as u32])?;
        assert_eq!(input.pulses[2], Pulse::Hit);
        assert_eq!(input.poll(1, 2), first);
        assert_eq!(
            input.pulses,
            [Pulse::Options, Pulse::Options, Pulse::Slam, Pulse::Options]
        );
        assert_eq!(input.poll(1, 2), (true, None));
        assert_eq!(input.poll(1, 2), (true, Some(0)));
        Ok(())
    }
}
