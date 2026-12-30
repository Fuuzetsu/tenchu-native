use super::{Player, Resources};
use crate::{
    character::Character,
    combat::Combat,
    coop::PARTNER,
    input::R1,
    items::Item,
    mission::{GameMode, HitEvent, Mission},
};
use tenchu_assets::{Result, kurenai::player::Hero};

fn scroll(code: i16) -> Option<i16> {
    match code {
        0x2777 => Some(1),
        0x277a..=0x277d => Some(code - 0x2778),
        _ => None,
    }
}

fn pickup_contents(
    c: &Character,
    item: &Item,
    mode: GameMode,
    combat: &Combat,
) -> Option<(i16, u8)> {
    let (code, count) = if item.code == 0x2774 {
        (item.stored_code, item.stored_count as u8)
    } else {
        (item.code, 1)
    };
    // Survival stages A–C give both heroes 10019. An interrupted throw
    // can drop this bomb, even when Rin owns or recovers it.
    if mode == GameMode::Survival && code == 10019 {
        return Some((code, count));
    }
    // Placements use the lead's variants, but either hero can drop an
    // interrupted throw. Keep the ground item intact until collection.
    let shared =
        c.id == PARTNER || combat.players[1].is_some() || combat.off_list.contains_key(&PARTNER);
    if c.control_type == 0 && shared {
        let hero = if c.definition == 0 {
            Hero::Rin
        } else {
            Hero::Ayame
        };
        Some((Item::hero_variant(code, hero)?, count))
    } else {
        Some((code, count))
    }
}

impl Player {
    pub(super) fn check_pickup(&mut self, m: &mut Mission, ignore_rice: bool) -> bool {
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
        if !primary {
            match item.code {
                0x2765..=0x2767 => return false,
                0x2719 if c.flags & 0x8000 != 0 || ignore_rice => {
                    item.kick_rice(c);
                    return false;
                }
                0x2719 if c.definition != 49 => {
                    c.poison_owner = item.owner;
                    c.change_action(0x63);
                    item.reserve(c);
                    self.item.held = Some(item.id);
                    return true;
                }
                _ if c.definition == 49 && scroll(item.code).is_none() => return false,
                _ => (),
            }
        }
        let Some((code, _)) = pickup_contents(c, item, m.mode, &m.combat) else {
            return false;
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

    fn acquire(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        let c = &mut self.actor;
        let primary = c.control_type == 0;
        m.hit_events.push(c.sound_event(0x51));
        let Some(id) = self.item.held.take() else {
            return Ok(());
        };
        let Some(item) = m.items.reserved_pickup(c, id) else {
            if primary && let Some(code) = m.items.retired_weapon(c.id, id) {
                c.receive_item(code, 1, false, &mut m.selection);
            }
            return Ok(());
        };
        item.body.flags |= 8;
        if primary && let Some(level) = scroll(item.code) {
            m.score.scroll((level - 1) as usize);
            m.hit_events.push(HitEvent::SimpleEffect(0x35));
            c.kaiden_points = c.kaiden_points.wrapping_add(level);
            return Ok(());
        }
        let (code, count) = pickup_contents(c, item, m.mode, &m.combat)
            .ok_or("Invalid Kurenai pickup for this hero")?;
        let category = item.code;
        c.receive_item(code, count, item.temporary, &mut m.selection);
        if !primary {
            c.check_guard_pickup(data, m, category)?;
        }
        Ok(())
    }

    fn crawl_pickup(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        if self.actor.step == 0 {
            self.air.steer_delay = 0;
            self.actor.step = 1;
        } else {
            let delay = self.air.steer_delay;
            self.air.steer_delay += 1;
            if delay >= 28 {
                if self.actor.step == 1 {
                    self.acquire(data, m)?;
                    self.air.steer_delay = 0;
                    self.actor.step = 2;
                } else {
                    self.crawl_neutral();
                }
            }
        }
        Ok(())
    }

    pub(super) fn pickup(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        if self.actor.action_flags & 0x40000 != 0 {
            return self.crawl_pickup(data, m);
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
            self.acquire(data, m)?;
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
    // enemyGetItemCheck receives the category of the object on the ground,
    // including 0x2774 for a wrapped item regardless of the contents.
    fn check_guard_pickup(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        category: i16,
    ) -> Result<()> {
        if (5100..=5300).contains(&self.category) {
            return Ok(());
        }
        match category {
            0x2711 | 0x274f | 0x2750 => self.action_flags2 &= !0x80000000000,
            0x2713 | 0x2715 | 0x2718 | 0x2723 | 0x272f | 0x2731 | 0x2734 | 0x2738 | 0x2749
            | 0x274b
                if !self.chase_exempt =>
            {
                if self.behavior_state < 8 {
                    self.behavior_state = 10;
                    self.behavior_step = 0;
                    self.item_evasion_cooldown = 0;
                }
                m.alert(data, self, 10, 0)?;
            }
            _ => (),
        }
        Ok(())
    }

    pub(crate) fn receive_item(
        &mut self,
        code: i16,
        count: u8,
        temporary: bool,
        selection: &mut crate::items::Selection,
    ) {
        if code == 0x2743 {
            self.status |= 0x40;
        }
        if code == 0x2760 {
            self.status |= 0x100;
        }
        // Player_GetItemSet skips the icon only for -1. SetAdditionItem
        // returns zero when a failed placement comes back to a full stack.
        self.inventory.acquire(code, count, temporary);
        if self.control_type == 0 && !self.inventory.held(code) {
            selection.mark_acquired(code);
        }
    }
}

impl crate::enemy::Enemy {
    pub(super) fn eat(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let a = &mut self.unit;
        match a.actor.step {
            0 => {
                a.actor.action_flags2 |= 8;
                a.actor.action_flags = 0x4000000;
                a.camera_action = 0;
                a.actor.think(8);
                a.change_motion(data, 0xea, 0)?;
                a.actor.step = 1;
            }
            1 if a.model.index >= 50 => {
                if let Some(id) = a.item.held
                    && let Some(item) = m.items.reserved_pickup(&a.actor, id)
                {
                    item.take_rice(&a.actor);
                }
                a.events.push(super::Event::AnimateShape {
                    channel: 1,
                    animation: 7,
                });
                a.actor.step = 2;
            }
            2 | 3 => {
                if a.actor.step == 2 && a.model.index >= 160 {
                    if let Some(id) = a.item.held.take()
                        && let Some(item) = m.items.reserved_pickup(&a.actor, id)
                    {
                        item.body.flags |= 8;
                    }
                    let seconds = if m.random.integer(3, timer()) == 1 {
                        4
                    } else {
                        15
                    };
                    let owner = a.actor.poison_owner;
                    m.poison(&mut a.actor, &a.model, seconds, 0, 1, owner);
                    self.state.ignore_rice = true;
                    a.events.push(super::Event::AnimateShape {
                        channel: 1,
                        animation: 2,
                    });
                    a.actor.step = 3;
                }
                if a.motion_end() {
                    a.actor.action_flags2 &= !8;
                    a.actor.action_flags &= !0x4000000;
                    return a.return_neutral(data, 24);
                }
            }
            _ => (),
        }
        if self.state.buttons & 0x20 != 0 {
            a.actor.change_action(1);
            a.actor.action_flags &= !0x4000000;
        }
        Ok(())
    }
}
