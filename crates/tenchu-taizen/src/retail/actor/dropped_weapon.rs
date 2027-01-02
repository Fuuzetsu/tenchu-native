use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn dropWeaponItem(&self, actor: i32, position: i32, itemId: i32) -> i32 {
        let flags: i32 = 2;
        let item: i32 = self.allocateItem(
            data::updateDroppedWeapon,
            data::updateDroppedWeapon,
            flags as u16,
        );
        if item != 0 {
            self.zeroVector((item + 592) + field::HeldObject_offset);
            self.initHitbox(
                item + field::HeldObject_hit,
                position,
                (item + 592) + field::HeldObject_offset,
                20.0f32,
                -10.0f32,
                (itemId as i16) as i32,
                actor,
            );
            self.enableItemHit(item);
            self.initPickupVolume(item);
            self.put_i16(item + field::HeldObject_step, 0);
            self.put_i16(
                item + field::HeldObject_parameter,
                self.i32(actor + field::Actor_action) as i16,
            );
            self.put_i32(item + field::HeldObject_attachedTo, actor);
            self.put_i8(
                item + field::HeldObject_mode,
                self.put_i8(item + field::HeldObject_lineMode, 0),
            );
        }
        item
    }
    pub(crate) fn updateDroppedWeapon(&self, task: i32) {
        let mut owner: i32 = 0;
        let mut position: i32 = 0;
        let item: i32 = task;
        if ((self.i8(data::itemDelay) as i32) > 0) || (self.i8(data::stopMapTraps) != 0) {
            self.put_i16(item + field::HeldObject_step, 2);
        } else if (self.u32(item + field::HeldObject_flags) & 24) != 0 {
            if ((self.u32(item + field::HeldObject_flags) & 32) != 0)
                && (self.i32(item + field::HeldObject_attachedTo) != 0)
            {
                self.removeWeapon(self.i32(item + field::HeldObject_attachedTo));
                {
                    let place = self.i32(item + field::HeldObject_attachedTo) + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x400000);
                };
            }
            self.put_i16(item + field::HeldObject_step, 2);
        }
        if self.i32(item + field::HeldObject_attachedTo) != 0 {
            if (self.u64(self.i32(item + field::HeldObject_attachedTo) + field::Actor_actionFlags)
                & 0x40000000)
                != 0
            {
                {
                    let place = self.i32(item + field::HeldObject_attachedTo) + field::Actor_flags;
                    self.put_u32(place, self.u32(place) & ((!0x400000) as u32));
                };
                self.put_i16(item + field::HeldObject_step, 2);
            }
            if self.f32(self.i32(item + field::HeldObject_attachedTo) + field::Actor_health)
                >= 1.0f32
            {
                {
                    let place = self.i32(item + field::HeldObject_attachedTo) + field::Actor_flags;
                    self.put_u32(place, self.u32(place) & ((!0x400000) as u32));
                };
                self.put_i16(item + field::HeldObject_step, 2);
            }
        } else {
            self.put_i16(item + field::HeldObject_step, 2);
        }
        'cases1: {
            match self.i16(item + field::HeldObject_step) as i32 {
                0 => {
                    if self.nextItemHitPhase(item) != 0 {
                        break 'cases1;
                    }
                    owner = self.i32(item + field::HeldObject_attachedTo);
                    if !((self.u64(owner + field::Actor_actionFlags) & 0x20000004) != 0) {
                        position = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                        self.storeVector(position, owner + field::Actor_position);
                        self.setBodyCylinder(
                            item + field::HeldObject_hit,
                            20.0f32,
                            10.0f32,
                            (item + 592) + field::HeldObject_offset,
                        );
                    }
                }
                1 => {
                    if !(self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner) != 0)
                        || ((self.i16(item + field::HeldObject_parameter) as i32)
                            != self.i32(
                                self.i32(
                                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_owner,
                                ) + field::Actor_action,
                            ))
                    {
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) & ((!32) as u32));
                        };
                        self.put_i16(item + field::HeldObject_step, 0);
                    }
                }
                2 => {
                    self.disableItemHit(item);
                    self.releaseItem(item);
                }
                _ => {}
            }
        }
    }
}
