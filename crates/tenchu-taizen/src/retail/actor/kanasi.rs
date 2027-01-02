use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor09Attack61(&self, actor: i32) {
        let locals = self.locals(32);
        let down = locals.at(0);
        let position = locals.at(16);
        let mut target: i32 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 93, 0);
            }
            1 => {
                if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                    self.memset(down, 0, 16);
                    self.put_f32(down + 0, 0.0f32);
                    self.put_f32(down + 4, -1.0f32);
                    self.put_f32(down + 8, 0.0f32);
                    self.put_f32(down + 12, 0.0f32);
                    target = self.findNearbyActor(actor, 1000.0f32, 200.0f32, 0, 15);
                    if !(target != 0) {
                        self.getActorPosition(actor, position);
                    } else {
                        self.getActorPosition(target, position);
                    }
                    self.put_f32(position + field::Vec4_y, self.findGroundHeight(position));
                    self.spawnKanasi(actor, position, 65.0f32, -20.0f32, 0x4e20);
                    self.createEffect(100, actor + field::Actor_position, down, actor, 0);
                    {
                        let place = actor + field::Actor_motionEvents;
                        self.put_i8(place, ((self.i8(place) as i32) & !1) as i8);
                    };
                }
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 11);
    }
    pub(crate) fn actor105Attack53(&self, actor: i32) {
        let locals = self.locals(32);
        let down = locals.at(0);
        let position = locals.at(16);
        let mut target: i32 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 105, 0);
            }
            1 => {
                if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                    self.memset(down, 0, 16);
                    self.put_f32(down + 0, 0.0f32);
                    self.put_f32(down + 4, -1.0f32);
                    self.put_f32(down + 8, 0.0f32);
                    self.put_f32(down + 12, 0.0f32);
                    target = self.findNearbyActor(actor, 1000.0f32, 200.0f32, 0, 1);
                    if !(target != 0) {
                        self.getActorPosition(actor, position);
                    } else {
                        self.getActorPosition(target, position);
                    }
                    self.put_f32(position + field::Vec4_y, self.findGroundHeight(position));
                    self.spawnKanasi(actor, position, 65.0f32, -20.0f32, 0x4e20);
                    self.createEffect(100, actor + field::Actor_position, down, actor, 0);
                    {
                        let place = actor + field::Actor_motionEvents;
                        self.put_i8(place, ((self.i8(place) as i32) & !1) as i8);
                    };
                }
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 11);
    }
    pub(crate) fn cleanupKanasi(&self, task: i32) -> i32 {
        let trap: i32 = task;
        if self.i16(trap + field::TimedHitbox_registered) != 0 {
            self.unregisterHitbox(trap + field::TimedHitbox_hit);
        }
        self.endTask(task);
        1
    }
    pub(crate) fn disableKanasi(&self, trap: i32) {
        if self.i16(trap + field::TimedHitbox_registered) != 0 {
            self.unregisterHitbox(trap + field::TimedHitbox_hit);
            self.put_i16(trap + field::TimedHitbox_registered, 0);
        }
    }
    pub(crate) fn updateKanasi(&self, task: i32) {
        let trap: i32 = task;
        if ((self.u32(data::stageExitFlags) & 1) != 0)
            || (((self.i16(trap + field::TimedHitbox_flags) as i32) & 4) != 0)
        {
            self.put_i16(trap + field::TimedHitbox_step, 10);
        }
        let mut choice1 = self.i16(trap + field::TimedHitbox_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if ({
                        let place = trap + field::TimedHitbox_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        > 0
                    {
                        return;
                    }
                    self.createEffect(
                        101,
                        ((trap + field::TimedHitbox_hit) + 80) + field::Hitbox_position,
                        0,
                        0,
                        0,
                    );
                    self.put_i16(
                        trap + field::TimedHitbox_timer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            25
                        } else {
                            30
                        }) as i16,
                    );
                    self.put_i16(
                        trap + field::TimedHitbox_step,
                        self.i16(trap + field::TimedHitbox_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if ({
                        let place = trap + field::TimedHitbox_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        self.disableKanasi(trap);
                        self.put_i16(trap + field::TimedHitbox_step, 10);
                        return;
                    }
                    if !(self.i32((trap + field::TimedHitbox_hit) + field::Hitbox_lastContact) != 0)
                    {
                        break 'cases1;
                    }
                    self.put_i32(
                        trap + field::TimedHitbox_victim,
                        self.i32((trap + field::TimedHitbox_hit) + field::Hitbox_lastContact),
                    );
                    self.put_i16(
                        trap + field::TimedHitbox_step,
                        self.i16(trap + field::TimedHitbox_step).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if ({
                        let place = trap + field::TimedHitbox_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        self.disableKanasi(trap);
                        self.put_i16(trap + field::TimedHitbox_step, 10);
                        return;
                    }
                    if self.i32(self.i32(trap + field::TimedHitbox_victim) + field::Actor_action)
                        == 39
                    {
                        self.createEffect(
                            102,
                            self.i32(trap + field::TimedHitbox_victim) + field::Actor_position,
                            0,
                            0,
                            0,
                        );
                        self.disableKanasi(trap);
                        {
                            let place = trap + field::TimedHitbox_flags;
                            self.put_i16(place, ((self.i16(place) as i32) | 1) as i16);
                        };
                        self.put_i16(
                            trap + field::TimedHitbox_step,
                            self.i16(trap + field::TimedHitbox_step).wrapping_add(1),
                        );
                    }
                    return;
                }
                3 => {
                    if self.i32(self.i32(trap + field::TimedHitbox_victim) + field::Actor_action)
                        != 39
                    {
                        {
                            let place = trap + field::TimedHitbox_flags;
                            self.put_i16(place, ((self.i16(place) as i32) | 2) as i16);
                        };
                        self.disableKanasi(trap);
                        self.put_i16(trap + field::TimedHitbox_step, 10);
                    }
                    return;
                }
                10 => {
                    self.cleanupKanasi(task);
                    return;
                }
                _ => {}
            }
            break;
        }
        self.setHitVolume(
            trap + field::TimedHitbox_hit,
            ((trap + field::TimedHitbox_hit) + 80) + field::Hitbox_position,
            self.f32(((trap + field::TimedHitbox_hit) + 80) + field::Hitbox_radius),
            self.f32(((trap + field::TimedHitbox_hit) + 80) + field::Hitbox_offset),
            0,
        );
    }
    pub(crate) fn spawnKanasi(
        &self,
        actor: i32,
        position: i32,
        radius: f32,
        offset: f32,
        priority: i16,
    ) -> i32 {
        let locals = self.locals(16);
        let mut trap: i32 = 0;
        let rotation = locals.at(0);
        trap = self.createTask(
            data::updateKanasi,
            priority,
            288,
            0,
            17,
            data::kanasiName,
            data::cleanupKanasi,
            data::cleanupKanasi,
            0,
        );
        if trap != 0 {
            self.zeroVector(rotation);
            self.initHitbox(
                trap + field::TimedHitbox_hit,
                position,
                rotation,
                radius,
                offset,
                0x278b,
                actor,
            );
            self.put_u8((trap + field::TimedHitbox_hit) + field::Hitbox_type, 2);
            self.put_u32(
                (trap + field::TimedHitbox_hit) + field::Hitbox_flags,
                0x1022216,
            );
            self.put_u16((trap + field::TimedHitbox_hit) + field::Hitbox_group, 4);
            self.put_u32(
                (trap + field::TimedHitbox_hit) + field::Hitbox_reserved8C,
                0,
            );
            self.put_i16(
                (trap + field::TimedHitbox_hit) + field::Hitbox_guardDamage,
                0,
            );
            self.put_i32(
                ((trap + field::TimedHitbox_hit) + 80) + field::Hitbox_mode,
                0,
            );
            self.put_i16(
                trap + field::TimedHitbox_registered,
                self.registerHitbox(trap + field::TimedHitbox_hit) as i16,
            );
            self.put_i16(trap + field::TimedHitbox_step, 0);
            self.put_i32(trap + field::TimedHitbox_victim, 0);
            self.put_i16(trap + field::TimedHitbox_flags, 0);
            self.put_i16(
                trap + field::TimedHitbox_timer,
                (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    12
                } else {
                    15
                }) as i16,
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
                (trap + field::TimedHitbox_hit) + field::Hitbox_serial,
                self.u16(data::hitSerial),
            );
        }
        trap
    }
    pub(crate) fn cleanupQuickHit(&self, task: i32) -> i32 {
        let hit: i32 = task;
        if self.i16(hit + field::TimedHitbox_registered) != 0 {
            self.unregisterHitbox(hit + field::TimedHitbox_hit);
        }
        self.endTask(task);
        1
    }
    pub(crate) fn updateQuickHit(&self, task: i32) {
        let hit: i32 = task;
        if ((self.u32(data::stageExitFlags) & 1) != 0)
            || (({
                let place = hit + field::TimedHitbox_timer;
                let prior_value = self.i16(place);
                let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                changed
            } as i32)
                < 0)
        {
            self.cleanupQuickHit(task);
            return;
        }
        self.setHitVolume(
            hit + field::TimedHitbox_hit,
            ((hit + field::TimedHitbox_hit) + 80) + field::Hitbox_position,
            40.0f32,
            -10.0f32,
            0,
        );
    }
    pub(crate) fn spawnQuickHits(&self, actor: i32, range: f32, height: f32, duration: i32) {
        let mut other: i32 = 0;
        let mut hit: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < (self.i16(data::actorCount) as i32) {
            if ((self.i16(self.i32(self.i32(data::actorList) + i * 4) + field::Actor_id) as i32)
                >= 10000)
                && ((self.i16(self.i32(self.i32(data::actorList) + i * 4) + field::Actor_id)
                    as i32)
                    < 0x278e)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            other = self.i32(self.i32(data::actorList) + i * 4);
            if ((actor == other) || ((self.u64(other + field::Actor_actionFlags) & 0x10406) != 0))
                || (((self.u8(other + field::Actor_damageFlags) as i32) & 32) != 0)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if (((self.f32((actor + field::Actor_position) + field::Vec4_y)
                - self.f32((other + field::Actor_position) + field::Vec4_y))
                as f32)
                .abs()
                < height)
                && (self.squareRoot(self.distanceSquaredXZ(
                    other + field::Actor_position,
                    actor + field::Actor_position,
                )) < range)
            {
                hit = self.createTask(
                    data::updateQuickHit,
                    0x4e20,
                    288,
                    0,
                    17,
                    data::quickHitName,
                    data::cleanupQuickHit,
                    data::cleanupQuickHit,
                    0,
                );
                if hit != 0 {
                    self.initHitbox(
                        hit + field::TimedHitbox_hit,
                        other + field::Actor_position,
                        other + field::Actor_collisionRotation,
                        10.0f32,
                        -10.0f32,
                        0x278b,
                        actor,
                    );
                    self.put_u8((hit + field::TimedHitbox_hit) + field::Hitbox_type, 2);
                    self.put_u32(
                        (hit + field::TimedHitbox_hit) + field::Hitbox_flags,
                        0x223c0,
                    );
                    self.put_u32((hit + field::TimedHitbox_hit) + field::Hitbox_reserved8C, 0);
                    self.put_i16(
                        (hit + field::TimedHitbox_hit) + field::Hitbox_guardDamage,
                        0,
                    );
                    self.put_i32(
                        ((hit + field::TimedHitbox_hit) + 80) + field::Hitbox_mode,
                        0,
                    );
                    self.put_i16(
                        hit + field::TimedHitbox_registered,
                        self.registerHitbox(hit + field::TimedHitbox_hit) as i16,
                    );
                    self.put_i32(hit + field::TimedHitbox_victim, other);
                    self.put_i16(hit + field::TimedHitbox_timer, duration as i16);
                    self.put_i16(hit + field::TimedHitbox_step, 0);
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
                        (hit + field::TimedHitbox_hit) + field::Hitbox_serial,
                        self.u16(data::hitSerial),
                    );
                }
            }
            i = i.wrapping_add(1);
        }
    }
}
