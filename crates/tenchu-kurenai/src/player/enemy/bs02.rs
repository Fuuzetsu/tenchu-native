use super::{Actor, Enemy, Mission, Resources, Result, Roster};
use crate::{math::normalized, player::jump::FallEnd};
use tenchu_assets::kurenai::sequence::Event;

impl Enemy {
    pub(super) fn bs02_melee(
        &mut self,
        roster: &Roster,
        data: &Resources,
        player: &Actor,
    ) -> Result<()> {
        let a = &mut self.unit;
        if a.actor.step == 0 {
            a.attack.bs02_far = a.actor.action == 0x41
                || roster.actor(a.actor.target, player).is_some_and(|target| {
                    let d = target.actor.position - a.actor.stage_position;
                    d.x * d.x + d.z * d.z > 40000.
                });
        }
        if !a.attack.bs02_far {
            return a.fixed_attack(data, 0x55, 0, 9);
        }
        let step = a.actor.step;
        match step {
            0 => {
                a.actor.think(9);
                a.actor.action_flags |= 0x10;
                a.actor.action_flags2 |= 8;
                a.change_motion(data, 0x54, 0)?;
                a.start_fixed_fall(10., 0.2);
                a.attack.cancel_step = 0;
                a.actor.step = 1;
            }
            1 if a.motion_end() => {
                a.change_motion(data, 0x55, 0)?;
                a.actor.step = 2;
            }
            2 => match a.fixed_fall() {
                FallEnd::Ground => {
                    a.end_fixed_fall();
                    a.neutral_motion(data, 0, 0)?;
                }
                FallEnd::Air => a.actor.change_action(0x19),
                FallEnd::Playing => (),
            },
            _ => (),
        }
        Ok(())
    }

    pub(super) fn bs02_burst(
        &mut self,
        roster: &Roster,
        data: &Resources,
        player: &Actor,
        m: &mut Mission,
    ) -> Result<()> {
        let a = &mut self.unit;
        let tracking = a.actor.action == 0x35;
        let spread = matches!(a.actor.action, 0x38 | 0x3b);
        match a.actor.step {
            0 => {
                let motion = match a.actor.action {
                    0x35 => 0x5d,
                    0x36 | 0x3a => 0x5a,
                    0x37 | 0x39 => 0x59,
                    _ => 0x5c,
                };
                a.actor.think(9);
                a.actor.action_flags = 0x10;
                a.actor.action_flags2 |= 8;
                a.change_motion(data, motion, 0)?;
                a.model.hold(true);
                a.weapons.event(Event::Weapon(true), &a.actor, &mut a.model);
                if spread {
                    a.item.held = Some(m.spread_item(&a.actor, &data.items, 0x2772)?);
                } else {
                    a.prepare_shot(data, m, 0x2771, 7)?;
                }
                a.actor.step = 1;
            }
            1 if tracking => {
                if a.motion_end() {
                    a.change_motion(data, 0x58, 0)?;
                    a.actor.step = 2;
                }
            }
            4 => {
                if a.motion_end() {
                    a.neutral_motion(data, 0, 0)?;
                }
            }
            step => {
                let firing_step = if tracking { 2 } else { 1 };
                if step == firing_step && a.motion_event & 1 != 0 {
                    if spread {
                        a.release_spread(m)?;
                        a.actor.step += 1;
                    } else {
                        let axis = if tracking {
                            None
                        } else {
                            let gun = a
                                .weapons
                                .secondary
                                .as_ref()
                                .ok_or("Missing Kurenai BS02 gun")?;
                            Some(normalized(gun.current.end - gun.current.start))
                        };
                        let shot = a
                            .item
                            .held
                            .take()
                            .and_then(|id| m.items.item_mut(id))
                            .ok_or("Missing Kurenai BS02 shot")?;
                        shot.fire_machine_gun(a, &m.combat, axis);
                        a.prepare_shot(data, m, 0x2771, 7)?;
                        a.motion_event &= !1;
                    }
                }
                if a.motion_end() {
                    if tracking {
                        a.change_motion(data, 0x5b, 0)?;
                        a.actor.step = 4;
                    } else {
                        a.neutral_motion(data, 0, 0)?;
                    }
                }
            }
        }
        if tracking {
            self.look_target(roster, player, 0.1);
        }
        Ok(())
    }
}
