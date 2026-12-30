use super::{Control, Mission, Player, Resources};
use crate::{input::L1, math::normalized};
use tenchu_assets::Result;

impl Player {
    pub(super) fn caltrops(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        if self.actor.step == 0 {
            if self.actor.action_flags & 0x80000008 == 0 {
                self.item.motion = 0x77;
                self.item.side = 0;
            }
            self.item.held = Some(m.scatter_caltrops(&self.actor, &data.items, self.item.side)?);
            self.change_motion(data, self.item.motion, self.item.blend)?;
            self.actor.step = 1;
        } else {
            if self.actor.step == 1 && self.motion_event & 1 != 0 {
                m.hit_events.push(self.actor.sound_event(0x36));
                if let Some(id) = self.item.held.take() {
                    if let Some(item) = m.items.action_item(self.actor.id, Some(id))? {
                        item.scatter_requested = true;
                    }
                    self.actor.step = 2;
                }
            }
            if self.motion_end() && matches!(self.item.side, 0 | 1 | 2 | 8) {
                self.finish_throw(data)?;
            }
        }
        Ok(())
    }

    pub(in crate::player) fn release_spread<'a>(
        &mut self,
        m: &'a mut Mission,
    ) -> Result<&'a mut crate::items::Item> {
        let item = self
            .item
            .held
            .take()
            .and_then(|id| m.items.item_mut(id))
            .ok_or("Missing Kurenai spread manager")?;
        item.body.flags |= 0x4000;
        Ok(item)
    }

    pub(super) fn spread_throw(
        &mut self,
        data: &Resources,
        control: Control,
        m: &mut Mission,
    ) -> Result<()> {
        let step = self.actor.step;
        match step {
            0 => {
                self.camera_action = 0;
                self.model.flags |= 1;
                self.change_motion(data, 0x78, self.item.blend)?;
                self.item.held = Some(m.spread_item(&self.actor, &data.items, 0x2742)?);
                self.actor.step = 1;
            }
            1 if self.motion_end() => {
                self.change_motion(data, 0x79, 0)?;
                self.wall.camera = self.actor.rotation.y;
                self.item.turn_complete = true;
                self.item_message(m, 15, 20);
                if self.camera_action == 0x25 {
                    self.sight_turn(control.view);
                }
                self.actor.step = 2;
            }
            2 if self.motion_event & 1 != 0 => {
                let item = self.release_spread(m)?;
                if self.actor.control_type == 0 && self.input.buttons.held & L1 != 0 {
                    item.aim_point = Some(normalized(control.view.target - control.view.eye));
                }
                self.actor.step = 3;
            }
            3 => {
                if self.motion_end() {
                    self.neutral_motion(data, 4, 4)?;
                } else {
                    self.item_turn();
                }
            }
            _ => (),
        }
        Ok(())
    }
}
