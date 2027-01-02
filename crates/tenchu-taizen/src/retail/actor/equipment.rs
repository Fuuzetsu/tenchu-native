use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn cleanupWeapon(&self, task: i32) -> i32 {
        let weapon: i32 = task;
        if self.i32(task + field::Task_update) != data::updateUnmodeledWeapon {
            self.releaseItemModel(weapon + field::ActorEquipment_model);
        }
        self.endTask(task);
        1
    }
    pub(crate) fn createWeapon(&self, id: i32, joint: i32, parent: i32, actor: i32) -> i32 {
        let weapon: i32 = self.createTask(
            data::updateWeaponModel,
            9300,
            1024,
            0,
            17,
            data::weaponName,
            data::cleanupWeapon,
            data::cleanupWeapon,
            0,
        );
        self.put_u16(weapon + field::ActorEquipment_reserved62, 0);
        self.put_u16(weapon + field::ActorEquipment_step, 0);
        self.put_u16(weapon + field::ActorEquipment_id, id as u16);
        self.put_i16(weapon + field::ActorEquipment_frame, 0);
        self.put_i32(weapon + field::ActorEquipment_reserved4C, 0);
        self.put_i32(weapon + field::ActorEquipment_other, 0);
        self.put_i16(weapon + field::ActorEquipment_trailLength, 0);
        self.put_f32(weapon + field::ActorEquipment_opacity, 0.0f32);
        self.put_i32(weapon + field::ActorEquipment_owner, actor);
        self.put_i32(weapon + field::ActorEquipment_parent, parent);
        self.put_u16(weapon + field::ActorEquipment_joint, joint as u16);
        self.put_i16(weapon + field::ActorEquipment_hand, 1);
        self.zeroVector((weapon + field::ActorEquipment_model) + field::ItemModel_rotation);
        self.put_i16(
            (weapon + field::ActorEquipment_history) + field::WeaponTrail_age,
            0,
        );
        match id {
            24 => {
                self.put_f32(
                    ((weapon + field::ActorEquipment_model) + field::ItemModel_rotation)
                        + field::Vec4_x,
                    -165.0f32 * 0.01745329238474369f32,
                );
                self.put_f32(
                    ((weapon + field::ActorEquipment_model) + field::ItemModel_rotation)
                        + field::Vec4_y,
                    80.0f32 * 0.01745329238474369f32,
                );
                self.put_i16(weapon + field::ActorEquipment_hand, 3);
            }
            22 => {
                self.put_u16(weapon + field::ActorEquipment_joint, 4);
                self.put_f32(
                    ((weapon + field::ActorEquipment_model) + field::ItemModel_rotation)
                        + field::Vec4_x,
                    1.5707963705062866f32,
                );
                self.put_f32(
                    ((weapon + field::ActorEquipment_model) + field::ItemModel_rotation)
                        + field::Vec4_y,
                    3.1415927410125732f32,
                );
                self.put_i32(
                    weapon + field::ActorEquipment_other,
                    self.createWeapon(24, 9, parent, actor),
                );
            }
            26 | 28 => {
                if joint == 5 {
                    self.put_i32(
                        weapon + field::ActorEquipment_other,
                        self.createWeapon(id, 7, parent, actor),
                    );
                } else {
                    self.put_f32(
                        ((weapon + field::ActorEquipment_model) + field::ItemModel_rotation)
                            + field::Vec4_y,
                        3.1415927410125732f32,
                    );
                    self.put_i16(weapon + field::ActorEquipment_hand, 2);
                }
            }
            2 | 27 => {
                if joint == 5 {
                    self.put_i32(
                        weapon + field::ActorEquipment_other,
                        self.createWeapon(id, 7, parent, actor),
                    );
                } else {
                    self.put_f32(
                        ((weapon + field::ActorEquipment_model) + field::ItemModel_rotation)
                            + field::Vec4_x,
                        3.1415927410125732f32,
                    );
                    self.put_f32(
                        ((weapon + field::ActorEquipment_model) + field::ItemModel_rotation)
                            + field::Vec4_y,
                        3.1415927410125732f32,
                    );
                    self.put_i16(weapon + field::ActorEquipment_hand, 2);
                }
            }
            8 => {
                self.put_i32(
                    weapon + field::ActorEquipment_other,
                    self.createWeapon(9, 7, parent, actor),
                );
            }
            9 => {
                self.put_f32(
                    ((weapon + field::ActorEquipment_model) + field::ItemModel_rotation)
                        + field::Vec4_x,
                    3.1415927410125732f32,
                );
                self.put_f32(
                    ((weapon + field::ActorEquipment_model) + field::ItemModel_rotation)
                        + field::Vec4_y,
                    3.1415927410125732f32,
                );
                self.put_i16(weapon + field::ActorEquipment_hand, 2);
            }
            0 => {
                self.put_i16(weapon + field::ActorEquipment_hand, 0);
                self.put_i32(
                    (weapon + field::ActorEquipment_task) + field::Task_update,
                    data::updateUnmodeledWeapon,
                );
            }
            10 => {
                self.put_i32(
                    weapon + field::ActorEquipment_other,
                    self.createWeapon(11, 7, parent, actor),
                );
            }
            11 => {
                self.put_f32(
                    ((weapon + field::ActorEquipment_model) + field::ItemModel_rotation)
                        + field::Vec4_x,
                    3.1415927410125732f32,
                );
                self.put_f32(
                    ((weapon + field::ActorEquipment_model) + field::ItemModel_rotation)
                        + field::Vec4_y,
                    3.1415927410125732f32,
                );
                self.put_i16(weapon + field::ActorEquipment_hand, 2);
            }
            15 => {
                self.put_i32(
                    weapon + field::ActorEquipment_other,
                    self.createWeapon(14, 7, parent, actor),
                );
            }
            14 => {
                self.put_f32(
                    ((weapon + field::ActorEquipment_model) + field::ItemModel_rotation)
                        + field::Vec4_x,
                    3.1415927410125732f32,
                );
                self.put_f32(
                    ((weapon + field::ActorEquipment_model) + field::ItemModel_rotation)
                        + field::Vec4_y,
                    3.1415927410125732f32,
                );
                self.put_i16(weapon + field::ActorEquipment_hand, 2);
            }
            18 => {
                self.put_i32(
                    weapon + field::ActorEquipment_other,
                    self.createWeapon(19, 7, parent, actor),
                );
            }
            19 => {
                self.put_i16(weapon + field::ActorEquipment_hand, 2);
            }
            6 => {
                self.put_i32(
                    weapon + field::ActorEquipment_other,
                    self.createWeapon(7, 7, parent, actor),
                );
            }
            7 => {
                self.put_i16(weapon + field::ActorEquipment_hand, 0);
                self.put_i32(
                    (weapon + field::ActorEquipment_task) + field::Task_update,
                    data::updateUnmodeledWeapon,
                );
            }
            12 => {
                self.put_i32(
                    weapon + field::ActorEquipment_other,
                    self.createWeapon(39, 5, parent, actor),
                );
            }
            39 => {
                self.put_i32(
                    (weapon + field::ActorEquipment_task) + field::Task_update,
                    data::updateUnmodeledWeapon,
                );
            }
            _ => {}
        }
        weapon
    }
    pub(crate) fn equipWeapon(&self, id: i32, actor: i32) {
        self.put_i32(
            actor + field::Actor_equipment,
            self.createWeapon(id, 5, actor + field::Actor_model, actor),
        );
        self.put_i32(
            actor + field::Actor_otherEquipment,
            self.i32(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_other),
        );
    }
    pub(crate) fn endWeapon(&self, task: i32) {
        let weapon: i32 = task;
        match self.u16(weapon + field::ActorEquipment_step) as i32 {
            0 => {
                self.endTask(task);
            }
            1 => {
                self.releaseItemModel(weapon + field::ActorEquipment_model);
                self.endTask(task);
            }
            2 => {
                self.releaseItemModel(weapon + field::ActorEquipment_model);
                self.endTask(task);
            }
            _ => {}
        }
    }
    pub(crate) fn removeWeapon(&self, actor: i32) {
        let weapon: i32 = self.i32(actor + field::Actor_equipment);
        if weapon != 0 {
            if self.i32(weapon + field::ActorEquipment_other) != 0 {
                self.put_i32(
                    (self.i32(weapon + field::ActorEquipment_other) + field::ActorEquipment_task)
                        + field::Task_update,
                    data::endWeapon,
                );
                self.put_i32(
                    (self.i32(weapon + field::ActorEquipment_other) + field::ActorEquipment_task)
                        + field::Task_alternate,
                    0,
                );
                self.put_u16(
                    self.i32(weapon + field::ActorEquipment_other) + field::ActorEquipment_step,
                    0,
                );
                self.put_i32(actor + field::Actor_otherEquipment, 0);
            }
            self.put_i32(
                (weapon + field::ActorEquipment_task) + field::Task_update,
                data::endWeapon,
            );
            self.put_i32(
                (weapon + field::ActorEquipment_task) + field::Task_alternate,
                0,
            );
            self.put_u16(weapon + field::ActorEquipment_step, 0);
            self.put_i32(actor + field::Actor_equipment, 0);
        }
    }
}
