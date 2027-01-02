use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn cleanupKnuckle(&self, task: i32) -> i32 {
        let knuckle: i32 = task;
        match self.i16(knuckle + field::Knuckle_cleanupStep) as i32 {
            0 => {
                self.put_i16(
                    knuckle + field::Knuckle_cleanupStep,
                    self.i16(knuckle + field::Knuckle_cleanupStep)
                        .wrapping_add(1),
                );
            }
            1 => {
                self.releaseItemModel(knuckle + field::Knuckle_model);
                self.endTask(task);
                return 1;
            }
            _ => {}
        }
        0
    }
    pub(crate) fn removeKnuckle(&self, task: i32) {
        let knuckle: i32 = task;
        match self.i16(knuckle + field::Knuckle_cleanupStep) as i32 {
            0 => {
                self.put_i16(
                    knuckle + field::Knuckle_cleanupStep,
                    self.i16(knuckle + field::Knuckle_cleanupStep)
                        .wrapping_add(1),
                );
            }
            1 => {
                self.releaseItemModel(knuckle + field::Knuckle_model);
                self.endTask(task);
            }
            _ => {}
        }
    }
    pub(crate) fn updateKnuckle(&self, task: i32) {
        let knuckle: i32 = task;
        if (self.u64(self.i32(knuckle + field::Knuckle_actor) + field::Actor_statusFlags)
            & 0x1000000)
            != 0
        {
            self.put_i32(task + field::Task_update, data::removeKnuckle);
            return;
        }
        if self.u32(
            (self.i32(knuckle + field::Knuckle_actor) + field::Actor_model)
                + field::ActorModel_lastUpdateFrame,
        ) == self.u32(data::frameCounter)
        {
            if ((self.u16(data::sceneFlags) as i32) & 1) != 0 {
                return;
            }
            self.updateItemModel(knuckle + field::Knuckle_model, 4098);
        }
    }
    pub(crate) fn setupKnuckle(&self, task: i32) {
        let mut weapon: i32 = 0;
        let knuckle: i32 = task;
        let mut choice1 = self.i16(knuckle + field::Knuckle_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    weapon = data::weaponModels + 144;
                    if !(self.initItemModel(
                        knuckle + field::Knuckle_model,
                        69,
                        self.i32(weapon + field::WeaponModel_resource),
                    ) != 0)
                    {
                        break 'cases1;
                    }
                    self.put_i16(
                        knuckle + field::Knuckle_step,
                        self.i16(knuckle + field::Knuckle_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.zeroVector((knuckle + field::Knuckle_model) + field::ItemModel_position);
                    self.put_f32(
                        ((knuckle + field::Knuckle_model) + field::ItemModel_position)
                            + field::Vec4_w,
                        1.0f32,
                    );
                    self.zeroVector((knuckle + field::Knuckle_model) + field::ItemModel_rotation);
                    if self.i32(knuckle + field::Knuckle_joint) == 7 {
                        self.put_f32(
                            ((knuckle + field::Knuckle_model) + field::ItemModel_rotation)
                                + field::Vec4_y,
                            3.1415927410125732f32,
                        );
                    }
                    self.setItemParent(
                        knuckle + field::Knuckle_model,
                        self.i32(knuckle + field::Knuckle_actor) + field::Actor_model,
                        self.i32(knuckle + field::Knuckle_joint),
                        0,
                    );
                    self.put_i32(task + field::Task_update, data::updateKnuckle);
                    self.put_i32(task + field::Task_alternate, data::updateKnuckle);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn attachKnuckle(&self, actor: i32, joint: i32) {
        let knuckle: i32 = self.createTask(
            data::setupKnuckle,
            9300,
            384,
            0,
            17,
            data::knuckleName,
            data::cleanupKnuckle,
            data::cleanupKnuckle,
            0,
        );
        if knuckle != 0 {
            self.put_i16(knuckle + field::Knuckle_step, 0);
            self.put_i16(knuckle + field::Knuckle_cleanupStep, 0);
            self.put_i32(knuckle + field::Knuckle_actor, actor);
            self.put_i32(knuckle + field::Knuckle_joint, joint);
        }
    }
}
