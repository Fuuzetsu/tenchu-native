use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn waHitStopping(&self, area: i32) -> i32 {
        self.i8(area + field::WaHit_stopping) as i32
    }
    pub(crate) fn cleanupWaHit(&self, task: i32) -> i32 {
        let area: i32 = task;
        match self.i16(area + field::WaHit_step) as i32 {
            0 => {
                self.put_i8(area + field::WaHit_stopping, 1);
                self.put_i16(
                    area + field::WaHit_step,
                    self.i16(area + field::WaHit_step).wrapping_add(1),
                );
            }
            1 => {
                if self.i8(area + field::WaHit_registered) != 0 {
                    self.unregisterHitbox(area + field::WaHit_hit);
                }
                self.put_i16(
                    area + field::WaHit_step,
                    self.i16(area + field::WaHit_step).wrapping_add(1),
                );
            }
            2 => {
                self.endTask(task);
                return 1;
            }
            _ => {}
        }
        0
    }
    pub(crate) fn endWaHit(&self, task: i32) {
        self.cleanupWaHit(task);
    }
    pub(crate) fn updateWaHit(&self, task: i32) {
        let area: i32 = task;
        if (self.u32(data::stageExitFlags) & 1) != 0 {
            self.put_i16(area + field::WaHit_step, 10);
        }
        match self.i16(area + field::WaHit_step) as i32 {
            0 => {
                self.put_i32(
                    area + field::WaHit_timer,
                    self.i32(area + field::WaHit_delay),
                );
                self.put_i16(
                    area + field::WaHit_step,
                    self.i16(area + field::WaHit_step).wrapping_add(1),
                );
            }
            1 => {
                if {
                    let place = area + field::WaHit_timer;
                    let prior_value = self.i32(place);
                    let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                    changed
                } < 0
                {
                    self.put_i32(
                        area + field::WaHit_timer,
                        self.i32(area + field::WaHit_lifetime),
                    );
                    self.createEffect(
                        self.i32(area + field::WaHit_effect),
                        ((area + field::WaHit_hit) + 80) + field::Hitbox_position,
                        0,
                        0,
                        0,
                    );
                    self.put_i16(
                        area + field::WaHit_step,
                        self.i16(area + field::WaHit_step).wrapping_add(1),
                    );
                }
            }
            2 => {
                if {
                    let place = area + field::WaHit_timer;
                    let prior_value = self.i32(place);
                    let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                    changed
                } < 0
                {
                    self.put_i16(area + field::WaHit_step, 10);
                    return;
                }
                self.setHitVolume(
                    area + field::WaHit_hit,
                    ((area + field::WaHit_hit) + 80) + field::Hitbox_position,
                    self.f32(((area + field::WaHit_hit) + 80) + field::Hitbox_radius),
                    self.f32(((area + field::WaHit_hit) + 80) + field::Hitbox_offset),
                    0,
                );
                if self.i32((area + field::WaHit_hit) + field::Hitbox_lastContact) != 0 {
                    self.put_i16(area + field::WaHit_step, 10);
                }
            }
            10 => {
                self.put_i16(area + field::WaHit_step, 0);
                self.put_i32(
                    ((area + field::WaHit_hit) + field::Hitbox_task) + field::Task_update,
                    data::endWaHit,
                );
                return;
            }
            _ => {}
        }
    }
    pub(crate) fn spawnWaHit(&self, spec: i32) -> i32 {
        let locals = self.locals(16);
        let mut area: i32 = 0;
        let rotation = locals.at(0);
        area = self.createTask(
            data::updateWaHit,
            self.i16(spec + field::WaHitSpec_priority),
            304,
            0,
            17,
            data::waHitName,
            data::cleanupWaHit,
            data::cleanupWaHit,
            0,
        );
        if area != 0 {
            self.zeroVector(rotation);
            self.initHitbox(
                area + field::WaHit_hit,
                spec + field::WaHitSpec_position,
                rotation,
                self.f32(spec + field::WaHitSpec_radius),
                self.f32(spec + field::WaHitSpec_offset),
                (self.i32(spec + field::WaHitSpec_id) as i16) as i32,
                self.i32(spec + field::WaHitSpec_owner),
            );
            self.put_u8((area + field::WaHit_hit) + field::Hitbox_type, 2);
            self.put_i32(((area + field::WaHit_hit) + 80) + field::Hitbox_mode, 0);
            self.put_u32(
                (area + field::WaHit_hit) + field::Hitbox_flags,
                self.u32(spec + field::WaHitSpec_flags),
            );
            self.put_u16((area + field::WaHit_hit) + field::Hitbox_group, 4);
            self.put_f32(
                (area + field::WaHit_hit) + field::Hitbox_attackPower,
                self.f32(spec + field::WaHitSpec_power),
            );
            self.put_i16((area + field::WaHit_hit) + field::Hitbox_guardDamage, 0);
            self.put_i8(
                area + field::WaHit_registered,
                self.registerHitbox(area + field::WaHit_hit) as i8,
            );
            if ({
                let place = data::hitSerial;
                let prior_value = self.u16(place);
                let changed = self.put_u16(place, prior_value.wrapping_add(1));
                changed
            } as i32)
                >= 0xc350
            {
                self.put_u16(data::hitSerial, 0);
            }
            self.put_u16(
                (area + field::WaHit_hit) + field::Hitbox_serial,
                self.u16(data::hitSerial),
            );
            self.put_i8(area + field::WaHit_stopping, 0);
            self.put_i16(area + field::WaHit_step, 0);
            self.put_i32(
                area + field::WaHit_timer,
                self.i32(area + field::WaHit_delay),
            );
            self.put_i32(
                area + field::WaHit_lifetime,
                self.i32(spec + field::WaHitSpec_lifetime),
            );
            self.put_i32(
                area + field::WaHit_delay,
                self.i32(spec + field::WaHitSpec_delay),
            );
            self.put_i32(
                area + field::WaHit_effect,
                self.i32(spec + field::WaHitSpec_effect),
            );
        }
        area
    }
    pub(crate) fn cleanupZanEn(&self, task: i32) -> i32 {
        self.endTask(task);
        1
    }
    pub(crate) fn updateZanEn(&self, task: i32) {
        let sound: i32 = task;
        if (self.u32(data::stageExitFlags) & 1) != 0 {
            self.put_i16(sound + field::ZanEn_step, 10);
        }
        match self.i16(sound + field::ZanEn_step) as i32 {
            0 => {
                self.playSoundAtActor(20, self.i32(sound + field::ZanEn_actor));
                self.put_i16(
                    sound + field::ZanEn_step,
                    self.i16(sound + field::ZanEn_step).wrapping_add(1),
                );
            }
            1 => {
                self.put_i16(sound + field::ZanEn_step, 10);
            }
            10 => {
                self.endTask(task);
            }
            _ => {}
        }
    }
    pub(crate) fn spawnZanEn(&self, actor: i32) {
        let sound: i32 = self.createTask(
            data::updateZanEn,
            0x4e20,
            76,
            1,
            3,
            data::zanEnName,
            data::cleanupZanEn,
            data::cleanupZanEn,
            0,
        );
        if sound != 0 {
            self.put_i16(sound + field::ZanEn_step, 0);
            self.put_i16(sound + field::ZanEn_timer, 0);
            self.put_i32(sound + field::ZanEn_actor, actor);
        }
    }
}
