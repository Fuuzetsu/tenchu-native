use super::{Control, Mission, Player, Resources, Stage};
use crate::{
    input::{R1, SQUARE, TRIANGLE},
    math::between,
    player::View,
};
use tenchu_assets::Result;

impl Player {
    pub(super) fn sight_turn(&mut self, view: View) {
        let delta = view.target - view.eye;
        self.aim_turn(between(delta.x, delta.z, 0.));
    }

    fn sight_item_start(&mut self, data: &Resources, m: &mut Mission, code: i16) -> Result<usize> {
        let id = m.items.held(&self.actor, &data.items, code, 7)?;
        m.items.item_mut(id).unwrap().mode = self.item.side;
        self.item.held = Some(id);
        Ok(id)
    }

    fn crawl_sight(
        &mut self,
        data: &Resources,
        stage: &Stage,
        view: View,
        m: &mut Mission,
    ) -> Result<()> {
        let blowgun = self.item.code == 0x2716;
        let fire = self.item.code == 0x274d;
        let held = self.input.buttons.held & TRIANGLE != 0;
        let cancel = self.input.buttons.buffered & (SQUARE | R1) != 0;
        match self.actor.step {
            0 => {
                self.actor.action_flags |= 0x20000;
                self.camera_action = 0x22;
                self.item.frames = 0;
                self.actor.step = 1;
            }
            1 | 2 => {
                if self.actor.step == 1 {
                    self.item.frames += 1;
                    if self.item.frames > 10 {
                        self.actor.step = 2;
                    }
                }
                if self.actor.step == 2 {
                    if !held {
                        self.item.frames = 0;
                        self.actor.step = 3;
                    } else if cancel {
                        self.actor.inventory.cancel(&data.items, self.item.code)?;
                        self.item.frames = 10;
                        if blowgun || fire {
                            self.model.flags &= !1;
                        }
                        self.actor.step = if blowgun || fire { 4 } else { 5 };
                    }
                }
            }
            3 => {
                self.item.frames += 1;
                if self.item.frames > 11 {
                    self.item.side = 3;
                    let code = if fire {
                        m.hit_events
                            .push(super::HitEvent::Sound(self.actor.id, 0x35));
                        self.item.code
                    } else if blowgun {
                        m.hit_events
                            .push(super::HitEvent::Sound(self.actor.id, 0x32));
                        0x2717
                    } else {
                        self.item.code
                    };
                    let id = self.sight_item_start(data, m, code)?;
                    let item = m.items.item_mut(id).unwrap();
                    item.body.position = view.eye;
                    item.aim_point = Some(crate::items::sight_target(stage, view, 1000.));
                    self.wall.camera = self.model.angles.y;
                    self.sight_turn(view);
                    self.item.frames = 0;
                    self.actor.step = 4;
                }
                return Ok(());
            }
            4 | 5 => {
                if self.actor.step == 4 {
                    self.item_turn();
                }
                self.item.frames += 1;
                if self.item.frames > 20 {
                    self.actor.action_flags &= !0x20000;
                    self.crawl_neutral();
                }
                return Ok(());
            }
            _ => return Ok(()),
        }
        if self.camera_action == 0x22 {
            self.reticle = Some(true);
        }
        Ok(())
    }

    pub(super) fn sight_item(
        &mut self,
        data: &Resources,
        stage: &Stage,
        control: Control,
        m: &mut Mission,
    ) -> Result<()> {
        let step = self.actor.step;
        let tube = matches!(self.item.code, 0x2716 | 0x271a);
        let bow = self.item.code == 0x2765;
        let cannon = self.item.code == 0x2746;
        let launcher = tube || cannon;
        let thrown = !launcher && !matches!(self.item.code, 0x274d | 0x2765);
        let fire = self.item.code == 0x274d;
        let camera = if tube { 0x26 } else { 0x25 };
        if step == 0 {
            self.item.motion = match self.item.code {
                0x2765 => 0xf1,
                0x2746 => 0x92,
                0x274d => 0x7d,
                0x2716 | 0x271a => 0x7f,
                _ => 0x78,
            };
            self.item.saved_motion = self.item.motion + 1;
        }
        if matches!(self.item.code, 0x2713 | 0x2716 | 0x272f | 0x274d)
            && self.actor.action_flags & 0x40000 != 0
        {
            return self.crawl_sight(data, stage, control.view, m);
        }
        let held = self.input.buttons.held & TRIANGLE != 0;
        match step {
            0 => {
                if bow {
                    self.actor.think(9);
                    self.actor.action_flags |= 0x20000;
                    self.equip_bow()?;
                } else {
                    self.actor.action_flags = 0x20000;
                }
                if bow || cannon {
                    self.item.side = 0;
                }
                if !matches!(self.camera_action, 0x25 | 0x26) {
                    self.camera_action = 0;
                }
                self.model.flags |= 1;
                self.change_motion(
                    data,
                    self.item.motion,
                    if bow { 0 } else { self.item.blend },
                )?;
                self.sight_item_start(data, m, self.item.code)?;
                if fire {
                    m.hit_events.push(super::HitEvent::Sound(self.actor.id, 10));
                }
                self.item.frames = 0;
                self.actor.step = 1;
                if !bow {
                    self.item.turn_complete = true;
                    return Ok(());
                }
            }
            1 | 2 => {
                if step == 1 {
                    self.item.frames += 1;
                    if self.item.frames > 6 {
                        self.camera_action = camera;
                        self.actor.step = 2;
                    } else {
                        if !held {
                            self.actor.step = 2;
                        }
                        if self.motion_end() {
                            self.actor.step = 3;
                        }
                    }
                } else if self.motion_end() {
                    self.actor.step = 3;
                }
            }
            3 if !held || self.camera_action != camera => {
                if !thrown {
                    self.item
                        .held
                        .and_then(|id| m.items.item_mut(id))
                        .ok_or("Missing Kurenai held weapon")?
                        .body
                        .flags |= 0x10000;
                }
                if launcher {
                    self.sight_item_start(data, m, self.item.code + 1)?;
                }
                self.change_motion(data, self.item.saved_motion, 0)?;
                self.model.flags |= 1;
                self.actor.step = 4;
                if self.actor.control_type == 0 {
                    if self.item.code != 0x271a && !bow {
                        self.item_message(m, 15, 20);
                    }
                    self.wall.camera = self.actor.rotation.y;
                    if self.camera_action == camera {
                        self.sight_turn(control.view);
                    }
                    if thrown {
                        self.item_message(m, 15, 20);
                    }
                }
                return Ok(());
            }
            4 | 5 => {
                if step == 4 && (self.motion_event & 1 != 0 || fire && self.motion_end()) {
                    let item = self
                        .item
                        .held
                        .take()
                        .and_then(|id| m.items.item_mut(id))
                        .ok_or("Missing Kurenai aimed projectile")?;
                    if !thrown {
                        item.body.flags |= 0x10000;
                    }
                    if !thrown && !cannon {
                        m.hit_events.push(super::HitEvent::Sound(
                            self.actor.id,
                            if tube { 0x32 } else { 0x35 },
                        ));
                    }
                    item.release(&self.model);
                    if !bow
                        && !fire
                        && self.actor.control_type == 0
                        && matches!(self.camera_action, 0x22 | 0x25 | 0x26)
                    {
                        item.aim_point =
                            Some(crate::items::sight_target(stage, control.view, 1000.));
                    }
                    self.actor.step = 5;
                }
                if self.motion_end() {
                    self.neutral_motion(data, 4, 4)?;
                } else {
                    self.item_turn();
                }
                return Ok(());
            }
            7 if !thrown => return self.neutral_motion(data, 4, 4),
            6 => {
                if self.motion_end() {
                    self.neutral_motion(data, 4, 4)?;
                }
                return Ok(());
            }
            _ => (),
        }
        if self.input.buttons.buffered & (R1 | SQUARE) != 0 {
            self.model.flags &= !1;
            self.actor.inventory.cancel(&data.items, self.item.code)?;
            self.camera_action = 0;
            self.kill_held(m);
            self.actor.step = if thrown { 6 } else { 7 };
        }
        if self.camera_action == camera {
            self.reticle = Some(true);
        }
        Ok(())
    }
}

impl Player {
    pub(super) fn bamboo_gun(
        &mut self,
        data: &Resources,
        view: View,
        m: &mut Mission,
    ) -> Result<()> {
        let step = self.actor.step;
        match step {
            0 => {
                self.actor.action_flags = 0x20000;
                self.camera_action = 0;
                self.model.hold(true);
                self.change_motion(data, 0xed, self.item.blend)?;
                self.item.side = 0;
                self.sight_item_start(data, m, 0x2749)?;
                self.item.frames = 0;
                self.item.turn_complete = true;
                self.actor.step = 1;
            }
            1 | 2 => {
                if self.actor.step == 1 && self.model.index > 20 {
                    self.wall.camera = self.actor.rotation.y;
                    if self.actor.control_type == 0 && self.camera_action == 0x25 {
                        self.sight_turn(view);
                    }
                    self.actor.step = 2;
                }
                if self.motion_end() {
                    self.item
                        .held
                        .and_then(|id| m.items.item_mut(id))
                        .ok_or("Missing Kurenai bamboo gun")?
                        .body
                        .flags |= 0x18000;
                    self.sight_item_start(data, m, 0x276f)?;
                    self.change_motion(data, 0xee, 0)?;
                    self.model.hold(true);
                    self.actor.step = 3;
                } else {
                    self.item_turn();
                }
            }
            3 | 4 => {
                if self.actor.step == 3 {
                    self.item_message(m, 15, 20);
                    let item = self
                        .item
                        .held
                        .take()
                        .and_then(|id| m.items.item_mut(id))
                        .ok_or("Missing Kurenai bamboo gun shot")?;
                    item.release(&self.model);
                    item.body.flags |= 0x10000;
                    self.actor.step = 4;
                }
                if self.motion_end() {
                    self.neutral_motion(data, 4, 4)?;
                }
            }
            5 | 6 if step == 6 || self.motion_end() => self.neutral_motion(data, 4, 4)?,
            _ => (),
        }
        Ok(())
    }
}
