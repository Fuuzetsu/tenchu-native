use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn cleanupWeaponChange(&self, task: i32) -> i32 {
        self.endTask(task);
        1
    }
    pub(crate) fn updateWeaponChange(&self, task: i32) {
        let mut weaponId: i32 = 0;
        let change: i32 = task;
        if (self.u32(data::stageExitFlags) & 1) != 0 {
            self.endTask(task);
            return;
        } else if self.i32(self.i32(change + field::WeaponChange_actor) + field::Actor_action) != 97
        {
            match self.i32(
                (self.i32(change + field::WeaponChange_actor) + field::Actor_inventory)
                    + field::Inventory_equipped,
            ) {
                0x2766 => weaponId = 21,
                0x2767 => weaponId = 32,
                _ => {
                    weaponId = self.u16(
                        self.i32(
                            self.i32(change + field::WeaponChange_actor) + field::Actor_profile,
                        ) + field::ActorProfile_weaponId,
                    ) as i32;
                    if self.i8(self
                        .i32(self.i32(change + field::WeaponChange_actor) + field::Actor_profile)
                        + field::ActorProfile_weaponMode)
                        != 0
                    {
                        self.sheatheWeapon(self.i32(change + field::WeaponChange_actor));
                        {
                            let place = (self.i32(change + field::WeaponChange_actor)
                                + field::Actor_weapon)
                                + field::WeaponState_restore;
                            self.put_i16(place, ((self.i16(place) as i32) | 1) as i16);
                        };
                    } else {
                        self.drawWeapon(self.i32(change + field::WeaponChange_actor));
                        {
                            let place = (self.i32(change + field::WeaponChange_actor)
                                + field::Actor_weapon)
                                + field::WeaponState_restore;
                            self.put_i16(place, ((self.i16(place) as i32) & !1) as i16);
                        };
                    }
                }
            }
            self.removeWeapon(self.i32(change + field::WeaponChange_actor));
            self.equipWeapon(weaponId, self.i32(change + field::WeaponChange_actor));
            self.endTask(task);
        }
    }
    pub(crate) fn restoreDefaultWeapon(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_stance, 0);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id)
                    as i32
                {
                    21 | 32 => {
                        self.playMotion(actor, 7, 4);
                    }
                    _ => {
                        self.playMotion(actor, 8, 4);
                    }
                }
                if self.i8(self.i32(actor + field::Actor_profile) + field::ActorProfile_weaponMode)
                    != 0
                {
                    {
                        let place = (actor + field::Actor_weapon) + field::WeaponState_restore;
                        self.put_i16(place, ((self.i16(place) as i32) | 1) as i16);
                    };
                }
                self.put_i32(
                    actor + field::Actor_motions,
                    self.i32(self.i32(actor + field::Actor_profile) + field::ActorProfile_motions),
                );
                self.put_i32(
                    actor + field::Actor_idleBlends,
                    self.i32(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_idleBlends,
                    ),
                );
                self.removeWeapon(actor);
                self.equipWeapon(
                    self.u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_weaponId)
                        as i32,
                    actor,
                );
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_parts;
                    self.put_u32(place, self.u32(place) & ((!1) as u32));
                };
                {
                    let place = actor + field::Actor_modifiers;
                    self.put_u16(place, ((self.u16(place) as i32) & !128) as u16);
                };
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 2, 2);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn useAlternateWeapon(&self, actor: i32) {
        let mut hidePart: i32 = 1;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_stance, 0);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.playMotion(actor, 7, 4);
                self.put_i32(
                    actor + field::Actor_motions,
                    self.i32(
                        self.i32(actor + field::Actor_profile)
                            + field::ActorProfile_alternateMotions,
                    ),
                );
                self.put_i32(
                    actor + field::Actor_idleBlends,
                    self.i32(
                        self.i32(actor + field::Actor_profile)
                            + field::ActorProfile_alternateBlends,
                    ),
                );
                if (self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id)
                    as i32)
                    == 17
                {
                    hidePart = 0;
                }
                self.removeWeapon(actor);
                self.equipWeapon(
                    if (self.i16(actor + field::Actor_throwItem) as i32) == 0x2766 {
                        21
                    } else {
                        32
                    },
                    actor,
                );
                self.drawWeapon(actor);
                if hidePart != 0 {
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_parts;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                }
                {
                    let place = (actor + field::Actor_weapon) + field::WeaponState_restore;
                    self.put_i16(place, ((self.i16(place) as i32) & !1) as i16);
                };
                {
                    let place = actor + field::Actor_modifiers;
                    self.put_u16(place, ((self.u16(place) as i32) | 128) as u16);
                };
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 2, 2);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn equipTemporaryWeapon(&self, actor: i32) {
        let change: i32 = self.createTask(
            data::updateWeaponChange,
            9101,
            68,
            0,
            17,
            data::weaponChangeName,
            data::cleanupWeaponChange,
            data::cleanupWeaponChange,
            0,
        );
        if change != 0 {
            self.put_i32(change + field::WeaponChange_actor, actor);
            self.removeWeapon(actor);
            self.equipWeapon(22, actor);
            self.drawWeapon(actor);
            {
                let place = (actor + field::Actor_weapon) + field::WeaponState_restore;
                self.put_i16(place, ((self.i16(place) as i32) & !1) as i16);
            };
        }
    }
}
