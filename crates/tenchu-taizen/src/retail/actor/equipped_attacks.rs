use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor05Attack52(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commandAttack52);
                self.commandAttack52(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor05Special52);
                self.actor05Special52(actor);
            }
        }
    }
    pub(crate) fn actor08Attack53(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack53);
                self.commonAttack53(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor08Attack58);
                self.actor08Attack58(actor);
            }
        }
    }
    pub(crate) fn actor09Attack53(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack53);
                self.commonAttack53(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor09Special53);
                self.actor09Special53(actor);
            }
        }
    }
    pub(crate) fn actor04Attack53(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack53);
                self.commonAttack53(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor04Special53);
                self.actor04Special53(actor);
            }
        }
    }
    pub(crate) fn actor12Attack53(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack53);
                self.commonAttack53(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor12Special53);
                self.actor12Special53(actor);
            }
        }
    }
    pub(crate) fn actor10Attack53(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack53);
                self.commonAttack53(actor);
            }
            _ => {
                self.put_i32(
                    actor + field::Actor_updateAction,
                    data::actor10ReverseAttack,
                );
                self.actor10ReverseAttack(actor);
            }
        }
    }
    pub(crate) fn actor11Attack53(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack53);
                self.commonAttack53(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor11Special53);
                self.actor11Special53(actor);
            }
        }
    }
    pub(crate) fn actor13Attack53(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack53);
                self.commonAttack53(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor13Special53);
                self.actor13Special53(actor);
            }
        }
    }
    pub(crate) fn actor13Attack52(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack52);
                self.commonAttack52(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor13Special52);
                self.actor13Special52(actor);
            }
        }
    }
    pub(crate) fn actor25Attack53(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack53);
                self.commonAttack53(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor25Special53);
                self.actor25Special53(actor);
            }
        }
    }
    pub(crate) fn actor26Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
        }
    }
    pub(crate) fn actor31Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor31Special);
                self.actor31Special(actor);
            }
        }
    }
    pub(crate) fn actor31Attack53(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack53);
                self.commonAttack53(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor31Special);
                self.actor31Special(actor);
            }
        }
    }
    pub(crate) fn actor31Attack52(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack52);
                self.commonAttack52(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor31Special);
                self.actor31Special(actor);
            }
        }
    }
}
