use super::{HitEvent, Mission, Player, Resources};
use tenchu_assets::Result;

impl Player {
    pub(super) fn place_item(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        let step = self.actor.step;
        match step {
            0 => {
                self.change_motion(data, 0x7b, self.item.blend)?;
                self.model.flags |= 1;
                let id = m.items.held(&self.actor, &data.items, self.item.code, 7)?;
                let item = m.items.item_mut(id).unwrap();
                item.mode = self.item.side;
                item.body.flags |= 0x8000;
                self.item.held = Some(id);
                self.actor.step = 1;
            }
            1 if self.motion_end() => {
                self.change_motion(data, 0x7c, 0)?;
                let item = self
                    .item
                    .held
                    .take()
                    .and_then(|id| m.items.item_mut(id))
                    .ok_or("Missing Kurenai placement item")?;
                item.body.flags &= !0x8000;
                m.hit_events.push(HitEvent::Sound(self.actor.id, 0x41));
                self.actor.step = 2;
            }
            2 if self.motion_end() => self.neutral_motion(data, 4, 4)?,
            _ => (),
        }
        Ok(())
    }
}
