use super::{Mission, Player, Resources, Stage};
use crate::{
    combat::Combat,
    input::{CROSS, L1, R1, SQUARE, TRIANGLE},
    items::{sight_hit, sight_target},
    math::normalized,
    player::View,
};
use glam::Vec3;
use tenchu_assets::Result;

fn in_sight(combat: &Combat, player: usize, stage: &Stage, view: View, origin: Vec3) -> bool {
    let (target, obstruction) = sight_hit(stage, view, 2000.);
    let distance = obstruction.unwrap_or(800.).min(800.);
    let direction = normalized(target - origin);
    let reach = distance + 20. - 5.;
    for enemy in combat.targets_for(player) {
        if !(1000..10000).contains(&enemy.category) {
            continue;
        }
        let Some(pose) = combat.poses.get(&enemy.id) else {
            continue;
        };
        let point = pose.bones[1].w_axis.truncate();
        let travel = (point - origin).length();
        if reach + enemy.radius <= travel {
            continue;
        }
        let offset = point - (origin + direction * (travel + 10.).min(distance));
        if offset.y.abs() < 20. + (pose.height / 2.).abs()
            && offset.with_y(0.).length() < enemy.radius + 20.
        {
            return true;
        }
    }
    false
}

impl Player {
    fn ready_tether(&mut self, data: &Resources, m: &mut Mission, spikes: bool) -> Result<()> {
        self.model.hold(true);
        self.change_motion(data, 0x78, if spikes { 6 } else { self.item.blend })?;
        let id = m.items.held(
            &self.actor,
            &data.items,
            self.item.code,
            if spikes { 1 } else { 7 },
        )?;
        if spikes {
            m.items.item_mut(id).unwrap().mode = 6;
        }
        self.item.held = Some(id);
        m.hit_events.push(self.actor.sound_event(10));
        self.actor.step = 1;
        Ok(())
    }

    fn cast_tether(&mut self, m: &mut Mission, aim: Option<Vec3>) -> Result<()> {
        if let Some(item) = m.items.action_item(self.actor.id, self.item.held)? {
            item.aim_point = aim;
            item.release(&self.model);
        }
        m.hit_events.push(self.actor.sound_event(0x54));
        self.actor.step += 1;
        Ok(())
    }

    fn tether_end(&self, m: &mut Mission) -> Result<u8> {
        let Some(item) = m.items.action_item(self.actor.id, self.item.held)? else {
            return Ok(1);
        };
        Ok(if item.body.flags & 0x408 != 0 {
            1
        } else if item.body.flags & 0x4000 != 0 {
            2
        } else {
            0
        })
    }

    pub(super) fn iron_spikes(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        let step = self.actor.step;
        match step {
            0 => {
                self.actor.action_flags = 0;
                self.ready_tether(data, m, true)?;
                self.aim_turn(self.attack.item_aim.unwrap_or(self.item.aim));
            }
            1 if self.motion_end() => {
                self.change_motion(data, 0x79, 0)?;
                self.actor.step = 2;
            }
            2 if self.model.index >= 14 => {
                self.cast_tether(m, None)?;
                self.item.frames = 240;
            }
            3 if self.model.index >= 22 => {
                self.change_motion(data, 0x85, 4)?;
                self.actor.step = 4;
            }
            4 => {
                let end = self.tether_end(m)?;
                if end == 0 {
                    self.item.frames -= 1;
                }
                if end != 0 || self.item.frames < 0 {
                    self.change_motion(data, 0x84, 2)?;
                    self.actor.step = 5;
                }
                return Ok(());
            }
            5 => {
                if self.model.index >= 10 {
                    self.actor.action_flags2 &= !8;
                    self.actor.action_flags &= !2;
                    let b = self.input.buttons;
                    if (b.held | b.buffered) & SQUARE != 0 {
                        if b.held & R1 != 0 {
                            self.actor.change_action(0x36);
                            return Ok(());
                        }
                        if self.model.index >= 20 {
                            self.actor.change_action(0x33);
                            self.actor.action_flags &= !2;
                            return Ok(());
                        }
                    }
                    if b.held & CROSS != 0 {
                        self.actor.change_action(0xb);
                        return Ok(());
                    }
                }
                if self.motion_end() {
                    self.model.hold(false);
                    self.neutral_motion(data, 4, 4)?;
                }
                return Ok(());
            }
            _ => (),
        }
        self.item_turn();
        Ok(())
    }

    pub(super) fn rope_snare(
        &mut self,
        data: &Resources,
        stage: &Stage,
        view: View,
        m: &mut Mission,
    ) -> Result<()> {
        let step = self.actor.step;
        let b = self.input.buttons;
        match step {
            0 => {
                self.actor.action_flags = 0x20000;
                if !matches!(self.camera_action, 0x25 | 0x26) {
                    self.camera_action = 0;
                }
                self.ready_tether(data, m, false)?;
                self.item.frames = 0;
                self.item.turn_disabled = true;
                return Ok(());
            }
            1 if self.motion_end() => self.actor.step = 2,
            2 => {
                self.item.frames += 1;
                if self.item.frames >= 4 {
                    self.camera_action = 0x25;
                    self.actor.step = 3;
                }
            }
            3 if b.held & TRIANGLE == 0 || self.camera_action != 0x25 => {
                self.change_motion(data, 0x79, 0)?;
                self.wall.camera = self.model.angles.y;
                if self.actor.control_type == 0 {
                    self.item_message(m, 15, 20);
                    self.wall.camera = self.actor.rotation.y;
                    if self.camera_action == 0x25 {
                        self.sight_turn(view);
                    }
                }
                self.actor.step = 4;
                return Ok(());
            }
            4 => {
                if self.model.index >= 16 {
                    self.cast_tether(m, Some(sight_target(stage, view, 2000.)))?;
                }
                self.item_turn();
                return Ok(());
            }
            5 | 6 => {
                if step == 5 && self.model.index >= 22 {
                    self.change_motion(data, 0x85, 6)?;
                    self.actor.step = 6;
                }
                let end = self.tether_end(m)?;
                if end != 0 {
                    if b.held & L1 == 0 {
                        self.camera_action = 0;
                    }
                    self.change_motion(data, 0x84, 2)?;
                    self.actor.step = if end == 2 { 7 } else { 8 };
                }
                return Ok(());
            }
            7..=9 => {
                if step == 9 || self.motion_end() {
                    self.model.hold(false);
                    self.neutral_motion(data, 4, 4)?;
                }
                return Ok(());
            }
            _ => (),
        }
        if b.buffered & (R1 | SQUARE) != 0 {
            self.model.hold(false);
            self.actor.inventory.cancel(&data.items, 0x2748)?;
            self.camera_action = 0;
            self.kill_held(m);
            self.actor.step = 9;
        }
        if self.camera_action == 0x25 {
            self.reticle = Some(in_sight(
                &m.combat,
                self.actor.id,
                stage,
                view,
                self.model.bone_position(9),
            ));
        }
        Ok(())
    }
}
