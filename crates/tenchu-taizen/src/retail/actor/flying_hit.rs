use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn flyingHitStopping(&self, task: i32) -> i32 {
        (self.i8(task + field::FlyingHit_stopping) as i32) & 3
    }
    pub(crate) fn cleanupFlyingHit(&self, task: i32) -> i32 {
        let shot: i32 = task;
        match self.i16(shot + field::FlyingHit_step) as i32 {
            0 => {
                {
                    let place = shot + field::FlyingHit_stopping;
                    self.put_i8(place, ((self.i8(place) as i32) | 3) as i8);
                };
                self.put_i16(
                    shot + field::FlyingHit_step,
                    self.i16(shot + field::FlyingHit_step).wrapping_add(1),
                );
            }
            1 => {
                if self.i8(shot + field::FlyingHit_registered) != 0 {
                    self.unregisterHitbox(shot + field::FlyingHit_hit);
                }
                self.put_i16(
                    shot + field::FlyingHit_step,
                    self.i16(shot + field::FlyingHit_step).wrapping_add(1),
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
    pub(crate) fn endFlyingHit(&self, task: i32) {
        self.cleanupFlyingHit(task);
    }
    pub(crate) fn updateFlyingHit(&self, task: i32) {
        let mut position: i32 = 0;
        let shot: i32 = task;
        if (self.u32(data::stageExitFlags) & 1) != 0 {
            self.put_i16(shot + field::FlyingHit_step, 10);
        }
        'cases1: {
            match self.i16(shot + field::FlyingHit_step) as i32 {
                0 => {
                    self.put_i32(
                        shot + field::FlyingHit_timer,
                        self.i32(shot + field::FlyingHit_delay),
                    );
                    self.createEffect(
                        self.i32(shot + field::FlyingHit_initialEffect),
                        ((shot + field::FlyingHit_hit) + 80) + field::Hitbox_position,
                        (shot + field::FlyingHit_hit) + field::Hitbox_rotation,
                        shot,
                        0,
                    );
                    self.put_i16(
                        shot + field::FlyingHit_step,
                        self.i16(shot + field::FlyingHit_step).wrapping_add(1),
                    );
                }
                1 => {
                    if {
                        let place = shot + field::FlyingHit_timer;
                        let prior_value = self.i32(place);
                        let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                        changed
                    } < 0
                    {
                        self.put_i32(
                            shot + field::FlyingHit_timer,
                            self.i32(shot + field::FlyingHit_lifetime),
                        );
                        self.put_i16(
                            shot + field::FlyingHit_step,
                            self.i16(shot + field::FlyingHit_step).wrapping_add(1),
                        );
                    }
                    self.createEffect(
                        self.i32(shot + field::FlyingHit_trailEffect),
                        ((shot + field::FlyingHit_hit) + 80) + field::Hitbox_position,
                        (shot + field::FlyingHit_hit) + field::Hitbox_rotation,
                        shot,
                        0,
                    );
                }
                2 => {
                    if {
                        let place = shot + field::FlyingHit_timer;
                        let prior_value = self.i32(place);
                        let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                        changed
                    } < 0
                    {
                        self.put_i16(shot + field::FlyingHit_step, 10);
                        break 'cases1;
                    }
                    if self.traceTerrain(
                        ((shot + field::FlyingHit_hit) + 80) + field::Hitbox_position,
                        shot + field::FlyingHit_velocity,
                        0,
                        0xfffffff,
                        0x800000,
                        0,
                    ) != 0
                    {
                        self.put_i16(shot + field::FlyingHit_step, 10);
                    }
                    self.createEffect(
                        self.i32(shot + field::FlyingHit_trailEffect),
                        ((shot + field::FlyingHit_hit) + 80) + field::Hitbox_position,
                        (shot + field::FlyingHit_hit) + field::Hitbox_rotation,
                        shot,
                        0,
                    );
                    position = ((shot + field::FlyingHit_hit) + 80) + field::Hitbox_position;
                    self.accumulateVector(position, shot + field::FlyingHit_velocity);
                    self.setHitVolume(
                        shot + field::FlyingHit_hit,
                        ((shot + field::FlyingHit_hit) + 80) + field::Hitbox_position,
                        self.f32(((shot + field::FlyingHit_hit) + 80) + field::Hitbox_radius),
                        self.f32(((shot + field::FlyingHit_hit) + 80) + field::Hitbox_offset),
                        0,
                    );
                    if self.i32((shot + field::FlyingHit_hit) + field::Hitbox_lastContact) != 0 {
                        self.put_i16(shot + field::FlyingHit_step, 10);
                    }
                }
                10 => {
                    self.put_i16(shot + field::FlyingHit_step, 0);
                    self.put_i32(
                        ((shot + field::FlyingHit_hit) + field::Hitbox_task) + field::Task_update,
                        data::endFlyingHit,
                    );
                }
                _ => {}
            }
        }
    }
    pub(crate) fn spawnFlyingHit(&self, spec: i32) -> i32 {
        let mut dst: i32 = 0;
        let shot: i32 = self.createTask(
            data::updateFlyingHit,
            self.i16(spec + field::FlyingHitSpec_priority),
            320,
            0,
            17,
            data::flyingHitName,
            data::cleanupFlyingHit,
            data::cleanupFlyingHit,
            0,
        );
        if shot != 0 {
            self.initHitbox(
                shot + field::FlyingHit_hit,
                spec + field::FlyingHitSpec_position,
                spec + field::FlyingHitSpec_rotation,
                self.f32(spec + field::FlyingHitSpec_radius),
                self.f32(spec + field::FlyingHitSpec_offset),
                (self.i32(spec + field::FlyingHitSpec_id) as i16) as i32,
                self.i32(spec + field::FlyingHitSpec_owner),
            );
            self.put_u8((shot + field::FlyingHit_hit) + field::Hitbox_type, 2);
            self.put_i32(((shot + field::FlyingHit_hit) + 80) + field::Hitbox_mode, 0);
            self.put_u32(
                (shot + field::FlyingHit_hit) + field::Hitbox_flags,
                self.u32(spec + field::FlyingHitSpec_flags),
            );
            self.put_u16((shot + field::FlyingHit_hit) + field::Hitbox_group, 4);
            self.put_f32(
                (shot + field::FlyingHit_hit) + field::Hitbox_attackPower,
                self.f32(spec + field::FlyingHitSpec_power),
            );
            self.put_i16((shot + field::FlyingHit_hit) + field::Hitbox_guardDamage, 0);
            self.put_i8(
                shot + field::FlyingHit_registered,
                self.registerHitbox(shot + field::FlyingHit_hit) as i8,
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
                (shot + field::FlyingHit_hit) + field::Hitbox_serial,
                self.u16(data::hitSerial),
            );
            self.put_i8(shot + field::FlyingHit_stopping, 0);
            self.put_i16(shot + field::FlyingHit_step, 0);
            self.put_i32(shot + field::FlyingHit_timer, 0);
            dst = shot + field::FlyingHit_velocity;
            self.storeVector(dst, spec + field::FlyingHitSpec_velocity);
            self.put_i32(
                shot + field::FlyingHit_delay,
                self.i32(spec + field::FlyingHitSpec_delay),
            );
            self.put_i32(
                shot + field::FlyingHit_lifetime,
                self.i32(spec + field::FlyingHitSpec_lifetime),
            );
            self.put_i32(
                shot + field::FlyingHit_initialEffect,
                self.i32(spec + field::FlyingHitSpec_initialEffect),
            );
            self.put_i32(
                shot + field::FlyingHit_trailEffect,
                self.i32(spec + field::FlyingHitSpec_trailEffect),
            );
        }
        shot
    }
}
