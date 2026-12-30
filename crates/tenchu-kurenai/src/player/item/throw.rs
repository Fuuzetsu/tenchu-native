use super::{Control, HitEvent, Mission, Player, Resources};
use crate::{
    input::L1,
    math::{between, normalized},
};
use tenchu_assets::Result;

impl Player {
    pub(super) fn item_message(&self, m: &mut Mission, kind: u8, frames: i16) {
        if self.actor.control_type == 0 {
            m.hit_events.push(HitEvent::Communication {
                sender: self.actor.id,
                target: None,
                kind,
                frames,
            });
        }
    }

    fn throw_start(&mut self, data: &Resources, control: Control, m: &mut Mission) -> Result<()> {
        self.item.blend = 0;
        if self.actor.action_flags & 0x80000008 == 0 {
            self.item.motion = match self.item.code {
                0x2720 => 0xeb,
                0x2721 | 0x2737 => 0xec,
                _ => 0x76,
            };
            self.item.side = 0;
        }
        self.change_motion(data, self.item.motion, self.item.blend)?;
        self.item.turn_complete = true;
        if self.input.buttons.held & L1 != 0 && self.item.side == 0 {
            self.wall.camera = self.actor.rotation.y;
            let delta = control.view.target - control.view.eye;
            self.aim_turn(between(delta.x, delta.z, 0.));
        }
        let id = m.items.held(&self.actor, &data.items, self.item.code, 7)?;
        let item = m.items.item_mut(id).unwrap();
        item.mode = self.item.side;
        item.body.flags |= 0x8000;
        self.item.held = Some(id);
        self.item_message(m, 11, 30);
        self.actor.step = 1;
        Ok(())
    }

    pub(super) fn finish_throw(&mut self, data: &Resources) -> Result<()> {
        match self.item.side {
            1 | 2 => {
                self.actor.action_flags2 &= !8;
                self.change_motion(data, self.item.saved_motion, 16)?;
                self.actor.change_action(0x1c);
                self.actor.step = self.item.saved_step;
            }
            8 => {
                self.change_motion(data, self.item.saved_motion, 0)?;
                self.actor.change_action(0x66);
                self.actor.step = self.item.saved_step;
            }
            _ => self.neutral_motion(data, 4, 4)?,
        }
        Ok(())
    }

    pub(super) fn throw_item(
        &mut self,
        data: &Resources,
        control: Control,
        m: &mut Mission,
    ) -> Result<()> {
        if self.actor.step == 0 {
            return self.throw_start(data, control, m);
        }
        if self.actor.step <= 2 {
            let mut item = m.items.action_item(self.actor.id, self.item.held)?;
            if self.actor.step == 1 && self.motion_event & 2 != 0 {
                if let Some(item) = &mut item {
                    item.body.flags &= !0x8000;
                }
                self.actor.step += 1;
            }
            if self.motion_event & 1 != 0 {
                m.hit_events.push(self.actor.sound_event(0x31));
                if let Some(item) = item {
                    item.release(&self.model);
                    if self.actor.control_type == 0
                        && self.input.buttons.held & L1 != 0
                        && item.mode == 0
                    {
                        let view = control.view;
                        item.aim_point =
                            Some(normalized(view.target - view.eye) * 2000. + view.eye);
                    }
                }
                self.item.held = None;
                if matches!(self.item.code, 0x2715 | 0x2723) {
                    self.item_message(m, 15, 20);
                }
                self.actor.step += 1;
            }
            self.item_turn();
        }
        if self.motion_end() {
            self.finish_throw(data)?;
        }
        Ok(())
    }
}
