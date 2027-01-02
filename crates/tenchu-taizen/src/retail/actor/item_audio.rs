use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn requestItemLoop(&self, loop_: i32, item: i32) {
        let mut position: i32 = 0;
        if loop_ != 0 {
            if (self.u8(loop_ + field::ItemLoop_voice) as i32) == 255 {
                position = ((loop_ + field::ItemLoop_hit) + 80) + field::Hitbox_position;
                self.storeVector(
                    position,
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                );
                self.put_u8(
                    loop_ + field::ItemLoop_voice,
                    self.startActorLoop(self.u16(loop_ + field::ItemLoop_sound) as u32, loop_),
                );
                self.put_i32(loop_ + field::ItemLoop_source, item);
            } else if self.f32((item + field::HeldObject_model) + field::ItemModel_distanceSquared)
                < self.f32(
                    (self.i32(loop_ + field::ItemLoop_source) + field::HeldObject_model)
                        + field::ItemModel_distanceSquared,
                )
            {
                self.put_i32(loop_ + field::ItemLoop_source, item);
            }
            self.put_i16(loop_ + field::ItemLoop_step, 1);
        }
    }
    pub(crate) fn cleanupItemLoop(&self, task: i32) -> i32 {
        let loop_: i32 = task;
        if (self.u8(loop_ + field::ItemLoop_voice) as i32) != 255 {
            self.stopActorLoop(self.u8(loop_ + field::ItemLoop_voice));
        }
        self.put_i32(
            data::itemLoops + (self.i8(loop_ + field::ItemLoop_slot) as i32) * 4,
            0,
        );
        self.endTask(task);
        1
    }
    pub(crate) fn updateItemLoop(&self, task: i32) {
        let mut source: i32 = 0;
        let loop_: i32 = task;
        if (self.u32(data::stageExitFlags) & 1) != 0 {
            self.cleanupItemLoop(task);
            return;
        }
        let mut choice1 = self.i16(loop_ + field::ItemLoop_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    break 'cases1;
                }
                1 | 2 => {
                    source = ((self.i32(loop_ + field::ItemLoop_source) + field::HeldObject_hit)
                        + 80)
                        + field::Hitbox_position;
                    self.storeVector(
                        ((loop_ + field::ItemLoop_hit) + 80) + field::Hitbox_position,
                        source,
                    );
                    self.put_i16(
                        loop_ + field::ItemLoop_step,
                        self.i16(loop_ + field::ItemLoop_step).wrapping_add(1),
                    );
                    break 'cases1;
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.stopActorLoop(self.u8(loop_ + field::ItemLoop_voice));
                    self.put_u8(loop_ + field::ItemLoop_voice, 255);
                    self.put_i32(loop_ + field::ItemLoop_source, 0);
                    self.put_i16(loop_ + field::ItemLoop_step, 0);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn startItemLoopSound(&self, sound: i32, slot: i32) -> i32 {
        let locals = self.locals(16);
        let mut loop_: i32 = 0;
        let origin = locals.at(0);
        loop_ = self.createTask(
            data::updateItemLoop,
            9990,
            288,
            0,
            17,
            data::itemLoopName,
            data::cleanupItemLoop,
            data::cleanupItemLoop,
            0,
        );
        if loop_ != 0 {
            self.zeroVector(origin);
            self.initHitbox(
                loop_ + field::ItemLoop_hit,
                origin,
                origin,
                1.0f32,
                1.0f32,
                0x278a,
                0,
            );
            self.put_i32(
                ((loop_ + field::ItemLoop_hit) + field::Hitbox_task) + field::Task_alternate,
                data::updateItemLoop,
            );
            self.put_i32(loop_ + field::ItemLoop_source, 0);
            self.put_i16(loop_ + field::ItemLoop_step, 0);
            self.put_u16(loop_ + field::ItemLoop_sound, sound as u16);
            self.put_u8(loop_ + field::ItemLoop_voice, 255);
            self.put_i8(loop_ + field::ItemLoop_slot, slot as i8);
            self.put_i32(data::itemLoops + ((slot as i8) as i32) * 4, loop_);
        }
        loop_
    }
}
