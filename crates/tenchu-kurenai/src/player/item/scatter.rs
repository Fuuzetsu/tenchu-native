use super::{Control, Mission, Player, Resources};
use crate::{input::L1, math::normalized};
use tenchu_assets::Result;

impl Player {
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
                self.item.held = Some(m.spread_shuriken(&self.actor, &data.items)?);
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
                let item = self
                    .item
                    .held
                    .take()
                    .and_then(|id| m.items.item_mut(id))
                    .ok_or("Missing Kurenai spread manager")?;
                item.body.flags |= 0x4000;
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
