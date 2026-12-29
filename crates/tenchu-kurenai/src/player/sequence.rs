use super::{Player, Resources};
use crate::{combat::Combat, math::wrap};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use tenchu_assets::{Result, kurenai::sequence::Event};

const DIRECTIONS: [f32; 8] = [
    0.0,
    -FRAC_PI_4,
    -FRAC_PI_2,
    -3.0 * FRAC_PI_4,
    PI,
    3.0 * FRAC_PI_4,
    FRAC_PI_2,
    FRAC_PI_4,
];
const GUARD: [u64; 5] = [1 << 47, 1 << 48, 1 << 21, 1 << 46, 1 << 51];

impl Player {
    pub(super) fn sequence(
        &mut self,
        data: &Resources,
        combat: &mut Combat,
        player: bool,
    ) -> Result<()> {
        let c = &mut self.actor;
        let clip = data.clip(c.motion)?;
        for command in self.model.commands(clip, &mut c.action_flags2) {
            if command
                .mask
                .is_some_and(|m| data.definition.sequence_mask & m == 0)
            {
                continue;
            }
            match command.event {
                Event::Motion { set, clear } => {
                    self.motion_event = (self.motion_event | set) & !clear
                }
                Event::AttackOn(attack) => {
                    c.attack_on(
                        attack,
                        combat,
                        self.status,
                        self.weapons.primary.kind,
                        player.then_some(self.abilities),
                    )?;
                    self.weapons.attach(c);
                    self.events.push(command.event);
                }
                Event::AttackOff(slot) => {
                    c.strike.disable(slot)?;
                    self.events.push(command.event);
                }
                Event::Weapon(_) | Event::AfterImage { .. } | Event::HideWeaponOnce => {
                    self.weapons
                        .event(command.event, c, &mut self.model, self.status);
                    self.events.push(command.event);
                }
                Event::ShowParts(mask) => self.model.parts |= mask,
                Event::HideParts(mask) => self.model.parts &= !mask,
                Event::Move {
                    direction,
                    speed,
                    damping,
                } => {
                    let angle = *DIRECTIONS
                        .get(direction as usize)
                        .ok_or("Invalid sequence movement direction")?;
                    self.command_angle = angle;
                    self.command_speed = speed as f32 / 1000.0;
                    self.command_move = Some(c.motion);
                    self.command_damping = damping as f32 / 1000.0;
                }
                Event::EndMove => self.command_move = None,
                Event::Guard { kind, enabled } => {
                    let mask = *GUARD
                        .get(kind as usize)
                        .ok_or("Invalid sequence guard type")?;
                    if enabled {
                        c.action_flags |= mask;
                    } else {
                        c.action_flags &= !mask;
                    }
                }
                Event::StealthCloth(enabled) => {
                    if enabled {
                        c.action_flags2 |= 0x400000000;
                    } else {
                        c.action_flags2 &= !0x400000000;
                    }
                    self.events.push(command.event);
                }
                Event::Nop => (),
                other => self.events.push(other),
            }
        }
        if let Some(motion) = self.command_move {
            if motion == c.motion {
                let angle = wrap(c.rotation.y + self.command_angle);
                let speed = self.command_speed;
                self.command_speed *= self.command_damping;
                self.add_movement(angle, speed);
            } else {
                self.command_move = None;
            }
        }
        Ok(())
    }
}
