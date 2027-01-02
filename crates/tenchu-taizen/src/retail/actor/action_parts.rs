use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn cleanupPartChange(&self, task: i32) -> i32 {
        self.endTask(task);
        1
    }
    pub(crate) fn updatePartChange(&self, task: i32) {
        let change: i32 = task;
        if ((self.u32(data::stageExitFlags) & 1) != 0)
            || !(self.i32(change + field::PartChange_actor) != 0)
        {
            self.endTask(task);
            return;
        }
        if self.i32(self.i32(change + field::PartChange_actor) + field::Actor_action)
            != (self.i16(change + field::PartChange_action) as i32)
        {
            if self.i8(change + field::PartChange_hide) != 0 {
                {
                    let place = (self.i32(change + field::PartChange_actor) + field::Actor_model)
                        + field::ActorModel_parts;
                    self.put_u32(
                        place,
                        self.u32(place)
                            & ((!(self.i8(change + field::PartChange_hide) as i32)) as u32),
                    );
                };
            }
            if self.i8(change + field::PartChange_show) != 0 {
                {
                    let place = (self.i32(change + field::PartChange_actor) + field::Actor_model)
                        + field::ActorModel_parts;
                    self.put_u32(
                        place,
                        self.u32(place) | (self.i8(change + field::PartChange_show) as u32),
                    );
                };
            }
            self.endTask(task);
            return;
        }
    }
    pub(crate) fn changeActionParts(&self, actor: i32, hide: i32, show: i32) {
        let change: i32 = self.createTask(
            data::updatePartChange,
            0x4e20,
            76,
            0,
            17,
            data::partChangeName,
            data::cleanupPartChange,
            data::cleanupPartChange,
            0,
        );
        if change != 0 {
            self.put_i8(change + field::PartChange_hide, hide as i8);
            self.put_i8(change + field::PartChange_show, show as i8);
            self.put_i32(change + field::PartChange_actor, actor);
            if self.i8(change + field::PartChange_hide) != 0 {
                {
                    let place = (self.i32(change + field::PartChange_actor) + field::Actor_model)
                        + field::ActorModel_parts;
                    self.put_u32(
                        place,
                        self.u32(place) | (self.i8(change + field::PartChange_hide) as u32),
                    );
                };
            }
            if self.i8(change + field::PartChange_show) != 0 {
                {
                    let place = (self.i32(change + field::PartChange_actor) + field::Actor_model)
                        + field::ActorModel_parts;
                    self.put_u32(
                        place,
                        self.u32(place)
                            & ((!(self.i8(change + field::PartChange_show) as i32)) as u32),
                    );
                };
            }
            self.put_i16(
                change + field::PartChange_action,
                self.i32(actor + field::Actor_action) as i16,
            );
            self.put_i16(change + field::PartChange_step, 0);
        }
    }
    pub(crate) fn playerDisplayHook(&self, actor: i32) {}
}
