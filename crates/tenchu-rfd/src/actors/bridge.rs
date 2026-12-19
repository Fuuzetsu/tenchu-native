use super::{
    Actors, Condition, Source,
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
            op::ActorClear => {
                effects::clear(ram, a, b)?;
                0
            }
            op::ActorTimers => {
                let mut timers: Timers = ram.read(a)?;
                let actions = timers.advance(b != 0);
                ram.write(a, bytes_of(&timers))?;
                actions
            }
            op::ActorDefeat => defeat_state(ram, a, b)?,
            op::ActorBusy | op::ActorEligibility | op::ActorAreaTransition => {
                let status = Condition::read(ram, a, op)?;
                match op {
                    op::ActorBusy => u32::from(status.busy()),
                    op::ActorEligibility => status.eligibility(self),
                    _ => u32::from(
                        status.eligibility(self) == 1 && !status.busy() && b & 0x8000 == 0,
                    ),
                }
            }
            op::StageDefeatPending => u32::from(super::defeat_pending(ram, a, false)?),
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
                self.death_manager = a;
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
            op::DeathActive => u32::from(self.death_active(a, b, c)),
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

impl Condition {
    fn read(ram: &Memory<'_>, actor: u32, service: u32) -> Result<Self> {
        let state = ram.read::<u32>(actor + 800)?;
        let combat = ram.read::<u32>(actor + 1228)?;
        let health = ram.read::<f32>(actor + 72)?;
        let check = match service {
            op::ActorBusy => false,
            op::ActorDefeat => state & 0x8000 != 0,
            _ => health < 1.,
        };
        let revival = if check && combat & 0x10000000 == 0 {
            crate::items::placements::carried(ram, actor + 1840, 22)?.into()
        } else {
            0
        };
        Ok(Self {
            state,
            combat,
            health,
            revival,
            paired: ram.read(actor + 1180)?,
            action: ram.read(actor + 808)?,
        })
    }
}

pub(crate) fn defeat_state(ram: &mut Memory<'_>, actor: u32, source: u32) -> Result<u32> {
    if actor == 0 {
        return Ok(0);
    }
    let (state, change) = Condition::read(ram, actor, op::ActorDefeat)?.defeat();
    match change {
        Source::Keep => {}
        Source::Clear => ram.write(source, &[0; 4])?,
        Source::Attacker => {
            let attacker = ram.read::<u32>(actor + 1168)?;
            ram.write(
                source,
                bytes_of(&if attacker == actor { 0 } else { attacker }),
            )?;
        }
    }
    Ok(state)
}

impl Actors {
    pub(crate) fn death_active(&self, actor: u32, flags: u32, state: u32) -> bool {
        flags & 0x40000000 != 0
            && (state & 0x200 != 0
                || self
                    .deaths
                    .as_ref()
                    .is_some_and(|slots| slots.current() == actor))
    }
}
