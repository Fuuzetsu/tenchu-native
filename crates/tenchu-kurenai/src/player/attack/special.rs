use super::{Combat, Player, Resources};
use crate::{combat::Opponent, coop::RoomHolds, input::SQUARE, math::wrap};
use tenchu_assets::{Result, kurenai::sequence::Attack};

impl Player {
    fn arcana_target<'a>(
        &self,
        combat: &'a Combat,
        rooms: Option<&RoomHolds>,
    ) -> Option<&'a Opponent> {
        let mut fallback = None;
        let radius = 500.0 + self.actor.radius;
        for target in &combat.targets {
            if !(1000..10000).contains(&target.category)
                || target.action_flags & 0x1c020 != 0
                || target.action_flags2 & 0x800000 != 0
                || rooms.is_some_and(|r| !r.can_target(self.actor.id, target.id))
            {
                continue;
            }
            let v = target.position - self.actor.position;
            let reach = radius + target.radius;
            if v.y.abs() <= 200.0 && v.x * v.x + v.z * v.z <= reach * reach {
                if target.action_flags & 0x20000000400 == 0 {
                    return Some(target);
                }
                fallback = Some(target);
            }
        }
        fallback
    }

    fn arcana_strike(&mut self, data: &Resources, combat: &mut Combat, combo: bool) -> Result<()> {
        self.change_motion(data, 142, 0)?;
        let c = &mut self.actor;
        c.flags |= 0x40;
        if combo {
            c.action_flags2 &= !0x200000000;
        }
        c.command_speed = 80.0;
        c.command_damping = 0.82;
        c.time = 0;
        c.step = 3;
        let attack = Attack {
            slot: 0,
            shape: 5,
            bones: [15, 19],
            radius: 0,
            height: 0,
            offset: [0; 3],
            flags: if combo { 0x20281 } else { 0x281 },
            damage: 10,
            impact: 10,
        };
        c.attack_on(attack, combat, self.weapons.primary.kind)?;
        self.weapons.attach(c);
        if combo {
            c.action_flags2 |= 0x200;
        }
        Ok(())
    }

    pub(in crate::player) fn arcana(
        &mut self,
        data: &Resources,
        combat: &mut Combat,
        rooms: Option<&RoomHolds>,
    ) -> Result<()> {
        const END: [i32; 6] = [25, 24, 23, 22, 21, 0];
        let step = self.actor.step;
        match step {
            0 => {
                self.actor.think(9);
                self.actor.action_flags = 0x10;
                self.actor.action_flags2 |= 8;
                self.camera_action = 0;
                self.change_motion(data, 141, 2)?;
                self.model.hold(true);
                self.actor.damage.target = None;
                self.air.steer_delay = 0;
                self.actor.action_flags2 &= !0x200000000;
                self.actor.step = 1;
            }
            1 | 2 => {
                if step == 2 {
                    self.offset_prohibition = 2;
                }
                if self.motion_end() {
                    self.arcana_strike(data, combat, step == 2)?;
                }
            }
            3 => {
                if (10..=20).contains(&self.model.index) {
                    self.add_movement(self.actor.rotation.y, self.actor.command_speed.min(45.0));
                    self.actor.command_speed *= self.actor.command_damping;
                }
                if self.input.buttons.held & SQUARE != 0 && self.actor.time == 0 {
                    let end = END[self.air.steer_delay as usize];
                    self.actor.time = if (15..=end).contains(&self.model.index) {
                        1
                    } else {
                        2
                    };
                }
                self.offset_prohibition = 2;
                if self.motion_end() {
                    self.actor.target = None;
                    self.air.steer_delay += 1;
                    if self.air.steer_delay < 5
                        && self.actor.time == 1
                        && self.actor.action_flags2 & 0x200000000 != 0
                        && let Some(next) = self.arcana_target(combat, rooms)
                    {
                        self.actor.target = Some(next.id);
                        let delta = self.actor.stage_position - next.position;
                        self.set_yaw(wrap(crate::math::atan2(delta.x, delta.z)));
                        self.actor.step = 2;
                    } else {
                        self.actor.step = if self.actor.damage.target.is_some() {
                            5
                        } else {
                            4
                        };
                    }
                }
            }
            4 if self.motion_end() => {
                self.actor.strike.disable(0)?;
                self.change_motion(data, 143, 0)?;
                self.actor.action_flags2 &= !0x200;
                self.actor.step = 7;
            }
            5 if self.motion_end() => {
                self.actor.strike.disable(0)?;
                self.model.hold(true);
                self.attack.arcana_wait = 60.0;
                self.actor.step = 6;
            }
            6 => {
                self.attack.arcana_wait -= 1.0;
                if self.attack.arcana_wait < 0.0 {
                    self.change_motion(data, 143, 0)?;
                    self.actor.flags &= !0x40;
                    self.actor.step = 7;
                }
            }
            7 if self.motion_end() => self.neutral_motion(data, 0, 0)?,
            _ => (),
        }
        Ok(())
    }
}
