use super::*;
use crate::enemy::profiles::{self, Role};
use tenchu_core::ai::profiles::Combat;

impl<S: ReadAt> Fight<'_, '_, S> {
    pub(super) fn profile(&mut self, context: u32, role: Role) -> Result<bool> {
        if role.combat == Combat::Original
            || self.combat & VISIBLE == 0
            || self.combat & CHANGING != 0
            || self.queued != 0
            || !matches!(self.phase, 0 | 1 | 10 | 12 | 20 | 30 | 40)
        {
            return Ok(false);
        }
        let tick = self.ram.read::<u32>(context + 12)?;
        let cycle = if self.pal { 75 } else { 90 };
        let phase = tick.wrapping_add(u32::from(role.slot) * 13) % cycle;
        let attacking = focus::attack_mask(self.ram, self.actor)? != 0;
        let settings = self.game.tools.tweaks.behavior;
        let mut combat = role.combat;
        if combat == Combat::Watchman {
            if attacking || wounded(self.ram, self.actor, 1. / 3.)? {
                combat = Combat::Cautious;
            } else if settings.watchman_shuriken
                && (500.0..1500.).contains(&self.distance)
                && self.game.tools.guards.can_throw(
                    role.slot,
                    tick,
                    if self.pal { 100 } else { 120 },
                )
                && profiles::can_aim(self.ram, self.actor, self.ram.read(context + 20)?)?
            {
                if target::turn_to_face(self.ram, self.actor, self.pal, 0.08726647)? {
                    self.ram.write(context + 52, bytes_of(&1u32))?;
                }
                return Ok(true);
            } else if self.distance > self.ranges.near + 200. {
                combat = Combat::Reckless;
            } else {
                combat = Combat::Flanker;
            }
        }
        match combat {
            Combat::Coward => {
                if self.game.tools.tweaks.reinforcement_call.count != 0 {
                    self.game.tools.guards.request_help(role.slot);
                }
                self.retreat()?;
            }
            Combat::Cautious if attacking || phase >= cycle / 3 => {
                self.turn()?;
                if self.distance < self.ranges.near + 50. {
                    self.buttons = DOWN;
                }
            }
            Combat::Flanker if self.distance <= self.ranges.near + 100. && phase < cycle / 2 => {
                self.turn()?;
                self.buttons = role.strafe(settings.seed);
            }
            _ if self.distance >= self.ranges.far => {
                self.phase = 0;
                self.step(context)?;
            }
            _ if !attention::facing(self.ram, self.actor, FRAC_PI_3)? => self.turn()?,
            _ => {
                self.phase = 40;
                self.attack()?;
            }
        }
        Ok(true)
    }
}
