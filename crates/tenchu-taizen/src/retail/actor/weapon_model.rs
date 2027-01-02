use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn rememberBlade(&self, weapon: i32) {
        let mut end: i32 = 0;
        let start: i32 = (weapon + field::ActorEquipment_previous) + field::BladeSegment_start;
        self.storeVector(
            start,
            (weapon + field::ActorEquipment_current) + field::BladeSegment_start,
        );
        end = (weapon + field::ActorEquipment_previous) + field::BladeSegment_end;
        self.storeVector(
            end,
            (weapon + field::ActorEquipment_current) + field::BladeSegment_end,
        );
    }
    pub(crate) fn resetBladeHistory(&self, weapon: i32) {
        let mut i: i32 = 0;
        'cycle1: while i < 8 {
            self.storeVector(
                ((weapon + field::ActorEquipment_trail) + i * 32) + field::BladeSegment_start,
                (data::weaponModels + (self.u16(weapon + field::ActorEquipment_id) as i32) * 48)
                    + field::WeaponModel_start,
            );
            self.storeVector(
                ((weapon + field::ActorEquipment_trail) + i * 32) + field::BladeSegment_end,
                (data::weaponModels + (self.u16(weapon + field::ActorEquipment_id) as i32) * 48)
                    + field::WeaponModel_end,
            );
            i = i.wrapping_add(1);
        }
        self.saveAction(
            weapon + field::ActorEquipment_action,
            self.i32(weapon + field::ActorEquipment_owner),
        );
    }
    pub(crate) fn transformBlade(&self, weapon: i32, model: i32) {
        self.loadTransform((weapon + field::ActorEquipment_model) + field::ItemModel_transform);
        self.transformVector(
            ((weapon + field::ActorEquipment_trail)
                + (self.i16(weapon + field::ActorEquipment_frame) as i32) * 32)
                + field::BladeSegment_start,
            model + field::WeaponModel_start,
        );
        self.transformVector(
            ((weapon + field::ActorEquipment_trail)
                + (self.i16(weapon + field::ActorEquipment_frame) as i32) * 32)
                + field::BladeSegment_end,
            model + field::WeaponModel_end,
        );
    }
    pub(crate) fn copyBlade(&self, weapon: i32) {
        let mut point: i32 = ((weapon + field::ActorEquipment_trail)
            + (self.i16(weapon + field::ActorEquipment_frame) as i32) * 32)
            + field::BladeSegment_start;
        self.storeVector(
            (weapon + field::ActorEquipment_current) + field::BladeSegment_start,
            point,
        );
        point = ((weapon + field::ActorEquipment_trail)
            + (self.i16(weapon + field::ActorEquipment_frame) as i32) * 32)
            + field::BladeSegment_end;
        self.storeVector(
            (weapon + field::ActorEquipment_current) + field::BladeSegment_end,
            point,
        );
    }
    pub(crate) fn updateUnmodeledWeapon(&self, task: i32) {
        let mut owner: i32 = 0;
        let mut active: i32 = 0;
        let weapon: i32 = task;
        let model: i32 =
            data::weaponModels + (self.u16(weapon + field::ActorEquipment_id) as i32) * 48;
        self.rememberBlade(weapon);
        owner = self.i32(weapon + field::ActorEquipment_owner);
        let mut choice1 = self.u16(weapon + field::ActorEquipment_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.memset(weapon + field::ActorEquipment_model, 0, 304);
                    self.resetBladeHistory(weapon);
                    self.put_i32(task + field::Task_alternate, 0);
                    self.put_f32(
                        weapon + field::ActorEquipment_radius,
                        self.f32(model + field::WeaponModel_radius),
                    );
                    self.put_u16(
                        weapon + field::ActorEquipment_step,
                        self.u16(weapon + field::ActorEquipment_step)
                            .wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_u16(
                        weapon + field::ActorEquipment_step,
                        self.u16(weapon + field::ActorEquipment_step)
                            .wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    active = self.actionChanges(weapon + field::ActorEquipment_action);
                    if (active & 32) != 0 {
                        self.put_i32(task + field::Task_alternate, 0);
                        self.put_u16(
                            weapon + field::ActorEquipment_step,
                            self.u16(weapon + field::ActorEquipment_step)
                                .wrapping_add(1),
                        );
                        return;
                    }
                    break 'cases1;
                }
                3 => {
                    self.endTask(task);
                    return;
                }
                100 => {
                    self.put_i32(task + field::Task_alternate, 0);
                    self.put_u16(
                        weapon + field::ActorEquipment_step,
                        self.u16(weapon + field::ActorEquipment_step)
                            .wrapping_add(1),
                    );
                    return;
                }
                101 => {
                    self.put_u16(weapon + field::ActorEquipment_step, 0);
                    return;
                }
                _ => {}
            }
            break;
        }
        self.jointMatrix(
            (weapon + field::ActorEquipment_model) + field::ItemModel_transform,
            self.i32(weapon + field::ActorEquipment_parent),
            self.u16(weapon + field::ActorEquipment_joint) as i32,
            0,
        );
        self.transformBlade(weapon, model);
        self.copyBlade(weapon);
        if (self.i16(weapon + field::ActorEquipment_hand) as i32) == 1 {
            active =
                (self.i16((owner + field::Actor_weapon) + field::WeaponState_flags) as i32) & 2;
        } else if (self.i16(weapon + field::ActorEquipment_hand) as i32) == 2 {
            active =
                (self.i16((owner + field::Actor_weapon) + field::WeaponState_flags) as i32) & 4;
        } else {
            active = 0
        }
        if active != 0 {
            self.put_f32(weapon + field::ActorEquipment_opacity, 220.0f32);
            if (self.u32(data::frameCounter) & 1) != 0 {
                self.put_i16(
                    weapon + field::ActorEquipment_trailLength,
                    self.i16(weapon + field::ActorEquipment_trailLength)
                        .wrapping_add(1),
                );
            }
        } else {
            {
                let place = weapon + field::ActorEquipment_opacity;
                self.put_f32(place, self.f32(place) * 0.8500000238418579f32);
            };
            if self.f32(weapon + field::ActorEquipment_opacity) == 0.0f32 {
                self.put_i16(weapon + field::ActorEquipment_trailLength, 0);
            }
        }
        {
            let place = weapon + field::ActorEquipment_frame;
            self.put_i16(place, ((self.i16(place) as i32) & 7) as i16);
        };
    }
    pub(crate) fn updateWeaponModel(&self, task: i32) {
        let locals = self.locals(16);
        let mut weapon: i32 = 0;
        let mut model: i32 = 0;
        let mut owner: i32 = 0;
        let mut visible: i32 = 0;
        let mut ready: i32 = 0;
        let rotation = locals.at(0);
        let mut saved: i32 = 0;
        let mut dest: i32 = 0;
        weapon = task;
        self.defaultVector(rotation);
        model = data::weaponModels + (self.u16(weapon + field::ActorEquipment_id) as i32) * 48;
        self.rememberBlade(weapon);
        owner = self.i32(weapon + field::ActorEquipment_owner);
        visible = (((self.i16((owner + field::Actor_weapon) + field::WeaponState_flags) as i32)
            & 1)
            != 0) as i32;
        if !(((self.i16((owner + field::Actor_weapon) + field::WeaponState_flags) as i32) & 8) != 0)
        {
            visible = visible | ((self.u32(model + field::WeaponModel_flags) & 0x80000000) as i32);
        }
        if (((self.i16((owner + field::Actor_weapon) + field::WeaponState_flags) as i32) & 16) != 0)
            && ((self.i16(weapon + field::ActorEquipment_hand) as i32) == 2)
        {
            visible = 0;
        }
        let mut choice1 = self.u16(weapon + field::ActorEquipment_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    saved = rotation;
                    self.storeVector(
                        saved,
                        (weapon + field::ActorEquipment_model) + field::ItemModel_rotation,
                    );
                    ready = self.initItemModel(
                        weapon + field::ActorEquipment_model,
                        69,
                        self.i32(model + field::WeaponModel_resource),
                    );
                    dest = (weapon + field::ActorEquipment_model) + field::ItemModel_rotation;
                    self.storeVector(dest, rotation);
                    if !(ready != 0) {
                        return;
                    }
                    self.put_u16(
                        ((weapon + field::ActorEquipment_model) + field::ItemModel_params) + 2,
                        1,
                    );
                    self.put_u16(
                        ((weapon + field::ActorEquipment_model) + field::ItemModel_params) + 4,
                        2,
                    );
                    self.put_u16(
                        ((weapon + field::ActorEquipment_model) + field::ItemModel_params) + 6,
                        0,
                    );
                    self.resetBladeHistory(weapon);
                    self.put_i32(task + field::Task_alternate, data::drawAlternateWeapon);
                    self.put_f32(
                        weapon + field::ActorEquipment_radius,
                        self.f32(model + field::WeaponModel_radius),
                    );
                    self.put_u16(
                        weapon + field::ActorEquipment_step,
                        self.u16(weapon + field::ActorEquipment_step)
                            .wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.setItemParent(
                        weapon + field::ActorEquipment_model,
                        self.i32(weapon + field::ActorEquipment_parent),
                        self.u16(weapon + field::ActorEquipment_joint) as i32,
                        0,
                    );
                    self.put_u16(
                        weapon + field::ActorEquipment_step,
                        self.u16(weapon + field::ActorEquipment_step)
                            .wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if (self.actionChanges(weapon + field::ActorEquipment_action) & 32) != 0 {
                        self.put_i32(task + field::Task_alternate, 0);
                        self.put_u16(
                            weapon + field::ActorEquipment_step,
                            self.u16(weapon + field::ActorEquipment_step)
                                .wrapping_add(1),
                        );
                        return;
                    }
                    break 'cases1;
                }
                3 => {
                    self.releaseItemModel(weapon + field::ActorEquipment_model);
                    self.endTask(task);
                    return;
                }
                100 => {
                    self.put_i32(task + field::Task_alternate, 0);
                    self.put_u16(
                        weapon + field::ActorEquipment_step,
                        self.u16(weapon + field::ActorEquipment_step)
                            .wrapping_add(1),
                    );
                    return;
                }
                101 => {
                    self.put_u16(weapon + field::ActorEquipment_step, 0);
                    self.releaseItemModel(weapon + field::ActorEquipment_model);
                    return;
                }
                _ => {}
            }
            break;
        }
        self.transformItemModel(weapon + field::ActorEquipment_model);
        self.transformBlade(weapon, model);
        self.copyBlade(weapon);
        if visible != 0 {
            self.put_u16(
                (weapon + field::ActorEquipment_model) + field::ItemModel_param4,
                self.u16(
                    self.i32(weapon + field::ActorEquipment_parent) + field::ActorModel_param4,
                ),
            );
            self.put_u64(
                (weapon + field::ActorEquipment_model) + field::ItemModel_settings,
                self.u64(
                    self.i32(weapon + field::ActorEquipment_parent) + field::ActorModel_settings,
                ),
            );
            self.culled_weapon(weapon);
            if ((self
                .u32(self.i32(weapon + field::ActorEquipment_parent) + field::ActorModel_state)
                & 256)
                != 0)
                && (self.u32(
                    self.i32(weapon + field::ActorEquipment_parent)
                        + field::ActorModel_lastUpdateFrame,
                ) == self.u32(data::frameCounter))
            {
                self.updateItemModel(weapon + field::ActorEquipment_model, 4098);
            }
        }
        self.updateWeaponTrail(weapon);
        self.put_i16(
            weapon + field::ActorEquipment_frame,
            self.i16(weapon + field::ActorEquipment_frame)
                .wrapping_add(1),
        );
        {
            let place = weapon + field::ActorEquipment_frame;
            self.put_i16(place, ((self.i16(place) as i32) & 7) as i16);
        };
    }
    pub(crate) fn drawAlternateWeapon(&self, task: i32) {
        let weapon: i32 = task;
        let model: i32 =
            data::weaponModels + (self.u16(weapon + field::ActorEquipment_id) as i32) * 48;
        let owner: i32 = self.i32(weapon + field::ActorEquipment_owner);
        let mut visible: i32 = (((self.i16((owner + field::Actor_weapon) + field::WeaponState_flags)
            as i32)
            & 1)
            != 0) as i32;
        visible = visible | ((self.u32(model + field::WeaponModel_flags) & 0x80000000) as i32);
        if (((self.i16((owner + field::Actor_weapon) + field::WeaponState_flags) as i32) & 16) != 0)
            && ((self.i16(weapon + field::ActorEquipment_hand) as i32) == 2)
        {
            visible = 0;
        }
        if visible != 0 {
            self.put_u16(
                ((weapon + field::ActorEquipment_model) + field::ItemModel_params) + 0,
                self.u16(
                    (self.i32(weapon + field::ActorEquipment_parent) + field::ActorModel_params)
                        + 0,
                ),
            );
            self.transformItemModel(weapon + field::ActorEquipment_model);
            self.culled_weapon(weapon);
            if ((self
                .u32(self.i32(weapon + field::ActorEquipment_parent) + field::ActorModel_state)
                & 256)
                != 0)
                && (self.u32(
                    self.i32(weapon + field::ActorEquipment_parent)
                        + field::ActorModel_lastDrawFrame,
                ) == self.u32(data::frameCounter))
            {
                if self.updateItemModel(weapon + field::ActorEquipment_model, 4098) != -1 {
                    self.transformBlade(weapon, model);
                    if self.f32(weapon + field::ActorEquipment_opacity) != 0.0f32 {
                        self.drawWeaponTrail(weapon);
                    }
                }
            }
        }
    }
    pub(crate) fn updateWeaponTrail(&self, weapon: i32) {
        let mut i: i32 = 0;
        let history: i32 = weapon + field::ActorEquipment_history;
        let mut active: i32 = 0;
        if (self.i16(weapon + field::ActorEquipment_hand) as i32) == 1 {
            active = (self.i16(
                (self.i32(weapon + field::ActorEquipment_owner) + field::Actor_weapon)
                    + field::WeaponState_flags,
            ) as i32)
                & 2;
        } else if (self.i16(weapon + field::ActorEquipment_hand) as i32) == 2 {
            active = (self.i16(
                (self.i32(weapon + field::ActorEquipment_owner) + field::Actor_weapon)
                    + field::WeaponState_flags,
            ) as i32)
                & 4;
        }
        if (self.u32(data::stageExitFlags) & 1) != 0 {
            return;
        }
        if active != 0 {
            self.put_f32(weapon + field::ActorEquipment_opacity, 1.0f32);
            self.put_i16(
                weapon + field::ActorEquipment_trailLength,
                (if ((self.i16(weapon + field::ActorEquipment_trailLength) as i32) + 1) < 0 {
                    0
                } else if ((self.i16(weapon + field::ActorEquipment_trailLength) as i32) + 1) > 8 {
                    8
                } else {
                    (self.i16(weapon + field::ActorEquipment_trailLength) as i32) + 1
                }) as i16,
            );
        } else {
            if {
                let place = weapon + field::ActorEquipment_opacity;
                let changed = self.put_f32(place, self.f32(place) - 0.10000000149011612f32);
                changed
            } <= 0.0f32
            {
                self.put_f32(weapon + field::ActorEquipment_opacity, 0.0f32);
                self.put_i16(weapon + field::ActorEquipment_trailLength, 0);
                return;
            }
            self.drawWeaponTrail(weapon);
            return;
        }
        i = 0;
        'cycle1: while i < 8 {
            self.storeVector(
                (history + field::WeaponTrail_tips) + i * 16,
                ((weapon + field::ActorEquipment_trail)
                    + (((self.i16(weapon + field::ActorEquipment_frame) as i32) - i) & 7) * 32)
                    + field::BladeSegment_end,
            );
            self.storeVector(
                (history + field::WeaponTrail_bases) + i * 16,
                ((weapon + field::ActorEquipment_trail)
                    + (((self.i16(weapon + field::ActorEquipment_frame) as i32) - i) & 7) * 32)
                    + field::BladeSegment_start,
            );
            i = i.wrapping_add(1);
        }
        self.drawWeaponTrail(weapon);
        if (self.i16(history + field::WeaponTrail_age) as i32) < 7 {
            self.put_i16(
                history + field::WeaponTrail_age,
                self.i16(history + field::WeaponTrail_age).wrapping_add(1),
            );
        }
    }
}
