use super::{Player, Resources};
use crate::{
    input::R1,
    mission::{HitEvent, Mission},
};
use tenchu_assets::Result;

fn scroll(code: i16) -> Option<i16> {
    match code {
        0x2777 => Some(1),
        0x277a..=0x277d => Some(code - 0x2778),
        _ => None,
    }
}

impl Player {
    pub(super) fn check_pickup(&mut self, m: &mut Mission) -> bool {
        let c = &mut self.actor;
        let primary = c.control_type == 0;
        let life = if primary {
            c.life
        } else {
            m.player_life.current
        };
        if life < 1.
            || !(0..=10).contains(&c.action)
            || (c.action == 10 && c.step != 13)
            || c.hit_confirmed != 0
        {
            return false;
        }
        let Some(object) = m.combat.object(c.last_hit).filter(|o| o.item_attack() == 1) else {
            return false;
        };
        let Some(item) = m.items.item_mut(object.id) else {
            return false;
        };
        if item.body.flags & 0x24 != 4 {
            return false;
        }
        if !primary && matches!(item.code, 0x2765..=0x2767) {
            return false;
        }
        let code = if item.code == 0x2774 {
            item.stored_code
        } else {
            item.code
        };
        if scroll(item.code).is_none() && !c.inventory.has_room(code) {
            if primary {
                c.inventory.full_message_hidden = 0;
                c.inventory.full_message_time = 60;
            }
            return false;
        }
        c.change_action(0x62);
        item.reserve(c);
        self.item.held = Some(item.id);
        true
    }

    fn acquire(&mut self, m: &mut Mission) -> Result<()> {
        let c = &mut self.actor;
        let primary = c.control_type == 0;
        m.hit_events.push(HitEvent::Sound(c.id, 0x51));
        let item = self
            .item
            .held
            .take()
            .and_then(|id| m.items.item_mut(id))
            .ok_or("Missing Kurenai pickup")?;
        item.body.flags |= 8;
        if primary && let Some(level) = scroll(item.code) {
            m.score.scroll((level - 1) as usize);
            m.hit_events.push(HitEvent::SimpleEffect(0x35));
            c.kaiden_points = c.kaiden_points.wrapping_add(level);
            return Ok(());
        }
        let (code, count) = if item.code == 0x2774 {
            (item.stored_code, item.stored_count as u8)
        } else {
            (item.code, 1)
        };
        c.receive_item(code, count, &mut m.selection);
        Ok(())
    }

    fn crawl_pickup(&mut self, m: &mut Mission) -> Result<()> {
        if self.actor.step == 0 {
            self.air.steer_delay = 0;
            self.actor.step = 1;
        } else {
            let delay = self.air.steer_delay;
            self.air.steer_delay += 1;
            if delay >= 28 {
                if self.actor.step == 1 {
                    self.acquire(m)?;
                    self.air.steer_delay = 0;
                    self.actor.step = 2;
                } else {
                    self.actor.change_action(10);
                    self.camera_action = 18;
                    self.actor.action_flags = 0x40000;
                    self.actor.step = 13;
                }
            }
        }
        Ok(())
    }

    pub(super) fn pickup(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        if self.actor.action_flags & 0x40000 != 0 {
            return self.crawl_pickup(m);
        }
        if self.actor.step == 0 {
            self.actor.action_flags2 |= 8;
            self.actor.think(5);
            self.change_motion(
                data,
                0x74,
                if self.actor.action_flags & 2 != 0 {
                    8
                } else {
                    0
                },
            )?;
            self.actor.step = 1;
            return Ok(());
        }
        if self.actor.step == 1 && self.model.index >= 28 {
            self.acquire(m)?;
            self.actor.step = 2;
        }
        if self.motion_end() {
            if self.input.buttons.held & R1 != 0 {
                self.crouch(data)?;
            } else {
                self.return_neutral(data, 0x19)?;
            }
        }
        Ok(())
    }
}

impl crate::character::Character {
    pub(crate) fn receive_item(
        &mut self,
        code: i16,
        count: u8,
        selection: &mut crate::items::Selection,
    ) {
        if code == 0x2743 {
            self.status |= 0x40;
        }
        if code == 0x2760 {
            self.status |= 0x100;
        }
        if self.inventory.add(code, count) && self.control_type == 0 {
            selection.mark_acquired(code);
        }
    }
}
