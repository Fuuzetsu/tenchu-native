use super::{
    Actors, Condition, Opponent,
    effects::{self, Timers},
    facing,
    tasks::{Deaths, Negative, Ramp, Suspension},
};
use crate::host::{Memory, op};
use bytemuck::bytes_of;
use tenchu_assets::Result;

fn controls(change: (Ramp, Suspension)) -> u32 {
    let ramp = match change.0 {
        Ramp::None => 0,
        Ramp::Start => 1,
        Ramp::StartUnpaused => 2,
        Ramp::Stop => 3,
    };
    ramp | suspension(change.1)
}

fn suspension(action: Suspension) -> u32 {
    match action {
        Suspension::None => 0,
        Suspension::Pause => 4,
        Suspension::Resume => 8,
    }
}

impl Actors {
    pub(crate) fn request(
        &mut self,
        ram: &mut Memory<'_>,
        op: u32,
        [a, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        let player = (a & 1) as usize;
        let split = a & 2 != 0;
        Ok(match op {
            op::ActorPoison => {
                let mut attack: super::attack::Attack = ram.read(a)?;
                let calls = attack.tick();
                ram.write(a, bytes_of(&attack))?;
                calls
            }
            op::SetAction..=op::AirAnimation => {
                return super::actions::request(ram, op, [a, b, c, d]);
            }
            op::TurnHeading..=op::AttackDamage => return self.strike(ram, op, [a, b, c, d]),
            op::ActorSerial => self.serial().into(),
            op::ActorFacing => facing(f32::from_bits(a)).into(),
            op::ActorLevel => effects::level(a, b as u8),
            op::ActorTimers | op::ActorClear => {
                let mut timers: Timers = ram.read(a)?;
                let actions = if op == op::ActorClear {
                    timers.clear();
                    effects::CLEAR_SOURCE
                } else {
                    timers.advance(b != 0)
                };
                ram.write(a, bytes_of(&timers))?;
                actions
            }
            op::ActorBusy | op::ActorEligibility | op::ActorDefeat | op::ActorAreaTransition => {
                let status: Condition = ram.read(a)?;
                match op {
                    op::ActorBusy => u32::from(status.busy()),
                    op::ActorEligibility => status.eligibility(self),
                    op::ActorDefeat => {
                        let (state, source) = status.defeat();
                        state | ((source as u32) << 8)
                    }
                    _ => u32::from(
                        status.eligibility(self) == 1 && !status.busy() && b & 0x8000 == 0,
                    ),
                }
            }
            op::StageDefeatPending => {
                u32::from(ram.read::<[Opponent; 6]>(a)?.iter().any(Opponent::pending))
            }
            op::ActorReset => {
                self.pauses = 0;
                self.blockers = 0;
                0
            }
            op::ActorBlock => {
                self.blockers = self.blockers.wrapping_add(a as i16);
                0
            }
            op::ActorPause => match a as i32 {
                1 => suspension(self.pause()),
                -1 => suspension(self.resume()),
                _ => self.pauses as u32,
            },
            op::DeathReset => {
                self.deaths = (a != 0).then(Deaths::default);
                0
            }
            op::DeathTrack => u32::from(self.deaths.as_mut().is_some_and(|slots| slots.track(a))),
            op::DeathAdvance => {
                if let Some(slots) = &mut self.deaths {
                    slots.advance();
                }
                0
            }
            op::DeathActive => u32::from(
                b & 0x40000000 != 0
                    && (c & 0x200 != 0
                        || self
                            .deaths
                            .as_ref()
                            .is_some_and(|slots| slots.current() == a)),
            ),
            op::NegativeReset => {
                self.negative[player] = Negative::default();
                0
            }
            op::NegativeStart => controls(self.start(player, b as i32, c as i32, d != 0, split)),
            op::NegativeStop => controls(self.stop(player, split)),
            op::NegativeUpdate => controls(self.update(player, b as i32, split)),
            _ => unreachable!(),
        })
    }
}
