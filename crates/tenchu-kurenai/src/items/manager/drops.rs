//! Corpse drops are allocated during the character callback. The item
//! manager then initializes throws and advances the separate weapon task.
use super::{Character, Combat, Hit, Item, Manager, Player, State, Vec3};
use crate::math::wrap;
use std::f32::consts::PI;
use tenchu_assets::{
    Result,
    kurenai::items::{BASE, Items},
};

impl Manager {
    pub(crate) fn enemy_drop(
        &mut self,
        c: &Character,
        code: i16,
        facing: f32,
        points: i16,
    ) -> Result<()> {
        let wrapped = matches!(
            code,
            0x2714
                | 0x271f
                | 0x2732
                | 0x2733
                | 0x2739
                | 0x2742
                | 0x2743
                | 0x2745
                | 0x2748
                | 0x274d
                | 0x274e
                | 0x2760..=0x2763
        );
        self.allocate(Some(c.id), if wrapped { 0x2774 } else { code })?;
        let item = self.items.last_mut().unwrap();
        item.temporary = c.inventory.practice_source(code);
        item.mode = 5;
        item.attached_bone = 1;
        item.user_action = c.action;
        item.drop_facing = facing;
        if wrapped {
            item.stored_code = code;
            item.stored_count = 1;
        } else {
            item.stored_count = points;
        }
        Ok(())
    }

    pub(crate) fn drop_weapon(
        &mut self,
        c: &Character,
        code: i16,
        position: Vec3,
        combat: &mut Combat,
    ) -> Result<()> {
        self.allocate(Some(c.id), code)?;
        let item = self.items.last_mut().unwrap();
        item.body.flags = 2;
        item.body.radius = 20.;
        item.body.position = position;
        item.state = State::WeaponDrop(c.id);
        item.user_action = c.action;
        item.enter(combat);
        item.body.flags |= 4;
        item.pickup_body(combat, true);
        Ok(())
    }

    pub(super) fn weapon_tick(
        &mut self,
        i: usize,
        source: Option<&mut Player>,
        combat: &mut Combat,
    ) -> Result<bool> {
        let item = &mut self.items[i];
        let Some(source) = source else {
            item.remove(combat);
            return Ok(true);
        };
        let c = &mut source.actor;
        let mut retire = self.delete_timer > 0 || self.delete_all;
        if !retire && item.body.flags & 0x18 != 0 {
            if item.body.flags & 0x20 != 0 {
                source.weapons.equip(0)?;
                c.flags |= 0x400000;
            }
            retire = true;
        }
        if c.action_flags & 0x40000000 != 0 || c.life >= 1. {
            c.flags &= !0x400000;
            retire = true;
        }
        if retire {
            item.remove(combat);
            return Ok(true);
        }
        if item.step == 1 {
            if combat
                .object(item.owner)
                .is_none_or(|o| o.action != item.user_action)
            {
                item.body.flags &= !0x20;
                item.step = 0;
            }
            return Ok(false);
        }
        let active = item.advance_hit(&mut self.hit_phase, combat);
        if let Some(o) = combat.object_mut(Some(item.id)) {
            o.owner = item.owner;
            o.item_flags = item.body.flags;
            if active && c.action_flags & 0x20000004 == 0 {
                item.body.position = c.stage_position;
                o.position = item.body.position;
                o.body = Hit::Cylinder {
                    center: o.position,
                    offset: Vec3::ZERO,
                    radius: 20.,
                    height: 10.,
                };
            }
        }
        Ok(false)
    }
}

impl Item {
    pub(super) fn initialize_drop(&mut self, owner: &Player, data: &Items) -> Result<State> {
        self.body.position = owner.model.bone_position(self.attached_bone);
        self.drop_facing = wrap(owner.model.rotation.y + (self.drop_facing + PI));
        self.body.offset = data
            .world
            .get((self.code - BASE) as usize)
            .ok_or("Missing Kurenai drop definition")?
            .body_offset;
        Ok(State::Drop)
    }

    pub(super) fn scroll(&self) -> bool {
        matches!(self.code, 0x2777 | 0x277a..=0x277d)
    }

    pub(super) fn ordinary_move(&self) -> bool {
        matches!(self.code, 0x271e | 0x2731..=0x2734 | 0x274e..=0x2751 | 0x2761..=0x2764 | 0x2774 | 0x2777 | 0x277a..=0x277f)
    }
}
