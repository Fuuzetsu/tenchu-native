use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn checkTrapContact(&self, surface: i32) {
        if (self.i32(surface + field::SurfaceTask_flags) & 1) != 0 {
            if self.distanceSquaredXZ(
                surface + field::SurfaceTask_contact,
                surface + field::SurfaceTask_center,
            ) <= 2500.0f32
            {
                {
                    let place = surface + field::SurfaceTask_flags;
                    self.put_i32(place, self.i32(place) | 2);
                };
                self.put_i32(
                    surface + field::SurfaceTask_step,
                    self.i32(surface + field::SurfaceTask_step).wrapping_add(1),
                );
            } else {
                self.put_i32(surface + field::SurfaceTask_flags, 0);
            }
        }
    }
    pub(crate) fn resetTrapContact(&self, surface: i32) {
        let mut contact: i32 = 0;
        {
            let place = surface + field::SurfaceTask_flags;
            self.put_i32(place, self.i32(place) | 8);
        };
        if self.distanceSquaredXZ(
            surface + field::SurfaceTask_contact,
            surface + field::SurfaceTask_center,
        ) > 2500.0f32
        {
            self.put_i32(surface + field::SurfaceTask_step, 0);
            self.put_i32(surface + field::SurfaceTask_flags, 0);
        }
        contact = surface + field::SurfaceTask_contact;
        self.storeVector(contact, surface + field::SurfaceTask_center);
        {
            let place = (surface + field::SurfaceTask_contact) + field::Vec4_x;
            self.put_f32(place, self.f32(place) + 100.0f32);
        };
    }
    pub(crate) fn updateSmokeTrap(&self, task: i32) {
        let locals = self.locals(80);
        let mut trap: i32 = 0;
        let pos = locals.at(0);
        let spec = locals.at(16);
        let mut x: i32 = 0;
        let mut z: i32 = 0;
        let mut dst: i32 = 0;
        trap = task;
        self.defaultVector(pos);
        if self.i8(data::stopMapTraps) != 0 {
            self.cleanupSmokeTrap(task);
            return;
        }
        let mut choice1 = self.i32((trap + field::SmokeTrap_surface) + field::SurfaceTask_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.checkTrapContact(trap + field::SmokeTrap_surface);
                    break 'cases1;
                }
                1 => {
                    dst = pos;
                    self.storeVector(
                        dst,
                        (trap + field::SmokeTrap_surface) + field::SurfaceTask_center,
                    );
                    x = ((100.0f32 + self.f32(pos + field::Vec4_x)) / 200.0f32) as i32;
                    self.put_f32(pos + field::Vec4_x, 200.0f32 * (x as f32));
                    z = ((100.0f32 + self.f32(pos + field::Vec4_z)) / 200.0f32) as i32;
                    self.put_f32(pos + field::Vec4_z, 200.0f32 * (z as f32));
                    dst = spec + field::WaHitSpec_position;
                    self.storeVector(dst, pos);
                    self.put_i32(spec + field::WaHitSpec_owner, 0);
                    self.put_u32(spec + field::WaHitSpec_flags, 0x22140);
                    self.put_f32(spec + field::WaHitSpec_power, 0.0f32);
                    self.put_f32(spec + field::WaHitSpec_radius, 100.0f32);
                    self.put_f32(spec + field::WaHitSpec_offset, 100.0f32);
                    self.put_i16(spec + field::WaHitSpec_priority, 0x59d9);
                    self.put_i32(spec + field::WaHitSpec_id, 0x278d);
                    self.put_i32(spec + field::WaHitSpec_effect, 9);
                    self.put_i32(spec + field::WaHitSpec_lifetime, 24);
                    self.put_i32(spec + field::WaHitSpec_delay, 24);
                    self.put_i32(trap + field::SmokeTrap_hit, self.spawnWaHit(spec));
                    {
                        let place = (trap + field::SmokeTrap_surface) + field::SurfaceTask_flags;
                        self.put_i32(place, self.i32(place) | 4);
                    };
                    {
                        let place = (trap + field::SmokeTrap_surface) + field::SurfaceTask_step;
                        self.put_i32(place, self.i32(place).wrapping_add(1));
                    };
                    break 'cases1;
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.waHitStopping(self.i32(trap + field::SmokeTrap_hit)) != 0 {
                        self.resetTrapContact(trap + field::SmokeTrap_surface);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn spawnTKemM(&self, position: i32) -> i32 {
        let trap: i32 = self.createTask(
            data::updateSmokeTrap,
            9150,
            128,
            1,
            2,
            data::smokeTrapName,
            data::cleanupSmokeTrap,
            data::cleanupSmokeTrap,
            0,
        );
        self.storeVector(
            (trap + field::SmokeTrap_surface) + field::SurfaceTask_center,
            position,
        );
        self.put_i32(
            (trap + field::SmokeTrap_surface) + field::SurfaceTask_kind,
            2,
        );
        trap + field::SmokeTrap_surface
    }
    pub(crate) fn cleanupSmokeTrap(&self, task: i32) -> i32 {
        self.endTask(task);
        1
    }
    pub(crate) fn updatePitTrap(&self, task: i32) {
        let locals = self.locals(16);
        let mut trap: i32 = 0;
        let mut i: i32 = 0;
        let cleared = locals.at(0);
        trap = task;
        if self.i8(data::stopMapTraps) != 0 {
            self.cleanupPitTrap(task);
            return;
        }
        match self.i32((trap + field::PitTrap_surface) + field::SurfaceTask_step) {
            0 => {
                self.checkTrapContact(trap + field::PitTrap_surface);
            }
            1 => {
                if {
                    let place = trap + field::PitTrap_timer;
                    let prior_value = self.i32(place);
                    self.put_i32(place, prior_value.wrapping_add(1));
                    prior_value
                } == 20
                {
                    self.put_u32(cleared + field::Local_tags, 0);
                    {
                        let place = (trap + field::PitTrap_surface) + field::SurfaceTask_flags;
                        self.put_i32(place, self.i32(place) | 4);
                    };
                    i = 0;
                    'cycle2: while i < 12 {
                        if self.i32((trap + field::PitTrap_faces) + i * 4) != 0 {
                            self.put_f32(
                                (self.i32((trap + field::PitTrap_faces) + i * 4)
                                    + field::Triangle_a)
                                    + field::Vec4_w,
                                self.f32(cleared + field::Local_value),
                            );
                        }
                        i = i.wrapping_add(1);
                    }
                    {
                        let place = (trap + field::PitTrap_surface) + field::SurfaceTask_flags;
                        self.put_i32(place, self.i32(place) | 2);
                    };
                }
                if {
                    let place = trap + field::PitTrap_timer;
                    let prior_value = self.i32(place);
                    self.put_i32(place, prior_value.wrapping_add(1));
                    prior_value
                } > 1000
                {
                    {
                        let place = (trap + field::PitTrap_surface) + field::SurfaceTask_step;
                        self.put_i32(place, self.i32(place).wrapping_add(1));
                    };
                }
            }
            2 => {
                {
                    let place = (trap + field::PitTrap_surface) + field::SurfaceTask_flags;
                    self.put_i32(place, self.i32(place) | 8);
                };
            }
            _ => {}
        }
    }
    pub(crate) fn spawnOtosM(&self, position: i32, faces: i32) -> i32 {
        let mut i: i32 = 0;
        let trap: i32 = self.createTask(
            data::updatePitTrap,
            9150,
            576,
            1,
            2,
            data::pitTrapName,
            data::cleanupPitTrap,
            data::cleanupPitTrap,
            0,
        );
        self.storeVector(
            (trap + field::PitTrap_surface) + field::SurfaceTask_center,
            position,
        );
        i = 0;
        'cycle1: while i < 12 {
            self.put_i32(
                (trap + field::PitTrap_faces) + i * 4,
                self.i32(faces + i * 4),
            );
            i = i.wrapping_add(1);
        }
        self.put_i32((trap + field::PitTrap_surface) + field::SurfaceTask_kind, 0);
        trap + field::PitTrap_surface
    }
    pub(crate) fn cleanupPitTrap(&self, task: i32) -> i32 {
        self.endTask(task);
        1
    }
    pub(crate) fn updateSpikeTrap(&self, task: i32) {
        let locals = self.locals(48);
        let offsets = locals.at(0);
        let mut i: i32 = 0;
        let mut x: i32 = 0;
        let mut z: i32 = 0;
        let mut trap: i32 = 0;
        let mut spike: i32 = 0;
        let pos = locals.at(32);
        let mut dst: i32 = 0;
        self.memset(offsets, 0, 32);
        self.put_i32(offsets + 0, -50);
        self.put_i32(offsets + 4, -50);
        self.put_i32(offsets + 8, 50);
        self.put_i32(offsets + 12, -50);
        self.put_i32(offsets + 16, -50);
        self.put_i32(offsets + 20, 50);
        self.put_i32(offsets + 24, 50);
        self.put_i32(offsets + 28, 50);
        trap = task;
        self.defaultVector(pos);
        if self.i8(data::stopMapTraps) != 0 {
            self.cleanupSpikeTrap(task);
            return;
        }
        let mut choice1 = self.i32((trap + field::SpikeTrap_surface) + field::SurfaceTask_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.checkTrapContact(trap + field::SpikeTrap_surface);
                    break 'cases1;
                }
                1 => {
                    dst = pos;
                    self.storeVector(
                        dst,
                        (trap + field::SpikeTrap_surface) + field::SurfaceTask_center,
                    );
                    x = ((100.0f32 + self.f32(pos + field::Vec4_x)) / 200.0f32) as i32;
                    self.put_f32(pos + field::Vec4_x, 200.0f32 * (x as f32));
                    z = ((100.0f32 + self.f32(pos + field::Vec4_z)) / 200.0f32) as i32;
                    self.put_f32(pos + field::Vec4_z, 200.0f32 * (z as f32));
                    spike = trap + field::SpikeTrap_spikes;
                    i = 0;
                    'cycle2: while i < 4 {
                        self.put_i32(
                            (trap + field::SpikeTrap_items) + i * 4,
                            self.createHeldObject(0, 0x2781, 11, 0, 0),
                        );
                        dst = pos;
                        self.storeVector(
                            dst,
                            (trap + field::SpikeTrap_surface) + field::SurfaceTask_center,
                        );
                        self.put_f32(
                            pos + field::Vec4_x,
                            (200.0f32 * (x as f32)) + (self.i32((offsets + i * 8) + 0) as f32),
                        );
                        self.put_f32(
                            pos + field::Vec4_z,
                            (200.0f32 * (z as f32)) + (self.i32((offsets + i * 8) + 4) as f32),
                        );
                        self.put_f32(spike + field::FallingSpike_startDistance, 0.0f32);
                        self.put_f32(spike + field::FallingSpike_slowDistance, 200.0f32);
                        self.put_f32(
                            (spike + field::FallingSpike_rotation) + field::Vec4_x,
                            -1.5707963705062866f32,
                        );
                        self.put_f32(
                            (spike + field::FallingSpike_rotation) + field::Vec4_y,
                            0.0f32,
                        );
                        self.put_f32(
                            (spike + field::FallingSpike_rotation) + field::Vec4_z,
                            0.0f32,
                        );
                        self.put_f32(
                            (spike + field::FallingSpike_rotation) + field::Vec4_w,
                            0.0f32,
                        );
                        self.put_f32(
                            (spike + field::FallingSpike_direction) + field::Vec4_x,
                            0.0f32,
                        );
                        self.put_f32(
                            (spike + field::FallingSpike_direction) + field::Vec4_y,
                            -1.0f32,
                        );
                        self.put_f32(
                            (spike + field::FallingSpike_direction) + field::Vec4_z,
                            0.0f32,
                        );
                        self.put_f32(
                            (spike + field::FallingSpike_direction) + field::Vec4_w,
                            0.0f32,
                        );
                        self.storeVector(spike + field::FallingSpike_start, pos);
                        {
                            let place = (spike + field::FallingSpike_start) + field::Vec4_y;
                            self.put_f32(place, self.f32(place) + 300.0f32);
                        };
                        dst = spike + field::FallingSpike_target;
                        self.storeVector(dst, pos);
                        dst = spike + field::FallingSpike_rest;
                        self.storeVector(dst, pos);
                        {
                            let place = (spike + field::FallingSpike_rest) + field::Vec4_y;
                            self.put_f32(place, self.f32(place) + 300.0f32);
                        };
                        dst = spike + field::FallingSpike_bottom;
                        self.storeVector(dst, pos);
                        self.put_f32(
                            spike + field::FallingSpike_distance,
                            (300.0f32 as f32).abs(),
                        );
                        self.put_i32(
                            self.i32((trap + field::SpikeTrap_items) + i * 4)
                                + field::HeldObject_actionData,
                            spike,
                        );
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = spike;
                                spike = prior_value.wrapping_add(112);
                            }
                        };
                    }
                    {
                        let place = (trap + field::SpikeTrap_surface) + field::SurfaceTask_flags;
                        self.put_i32(place, self.i32(place) | 4);
                    };
                    {
                        let place = (trap + field::SpikeTrap_surface) + field::SurfaceTask_step;
                        self.put_i32(place, self.i32(place).wrapping_add(1));
                    };
                    break 'cases1;
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    i = 0;
                    'cycle3: while i < 4 {
                        if !((self.u32(
                            self.i32((trap + field::SpikeTrap_items) + i * 4)
                                + field::HeldObject_flags,
                        ) & 0x200000)
                            != 0)
                        {
                            return;
                        }
                        i = i.wrapping_add(1);
                    }
                    self.resetTrapContact(trap + field::SpikeTrap_surface);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn spawnTRanM(&self, position: i32) -> i32 {
        let trap: i32 = self.createTask(
            data::updateSpikeTrap,
            9150,
            576,
            1,
            2,
            data::spikeTrapName,
            data::cleanupSpikeTrap,
            data::cleanupSpikeTrap,
            0,
        );
        self.storeVector(
            (trap + field::SpikeTrap_surface) + field::SurfaceTask_center,
            position,
        );
        self.put_i32(
            (trap + field::SpikeTrap_surface) + field::SurfaceTask_kind,
            1,
        );
        trap + field::SpikeTrap_surface
    }
    pub(crate) fn cleanupSpikeTrap(&self, task: i32) -> i32 {
        self.endTask(task);
        1
    }
    pub(crate) fn idleFallingSpike(&self, item: i32) {}
    pub(crate) fn updateFallingSpike(&self, item: i32) {
        let locals = self.locals(16);
        let mut spike: i32 = 0;
        let mut dest: i32 = 0;
        let mut velocity: i32 = 0;
        let tip = locals.at(0);
        spike = self.i32(item + field::HeldObject_actionData);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    velocity = item + field::HeldObject_fastVelocity;
                    self.scaleXYZ(velocity, 60.0f32, spike + field::FallingSpike_direction);
                    velocity = item + field::HeldObject_slowVelocity;
                    self.scaleXYZ(velocity, 20.0f32, spike + field::FallingSpike_direction);
                    dest = (item + 592) + field::HeldObject_direction;
                    self.storeVector(dest, spike + field::FallingSpike_target);
                    self.createEffect(53, 0, 0, item, 0);
                    self.put_f32(
                        item + field::HeldObject_startDistance,
                        self.f32(spike + field::FallingSpike_startDistance),
                    );
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.setItemRotation(
                        item + field::HeldObject_model,
                        spike + field::FallingSpike_rotation,
                        item,
                    );
                    self.setItemPosition(
                        item + field::HeldObject_model,
                        spike + field::FallingSpike_start,
                        item,
                    );
                    self.put_f32(item + field::HeldObject_distance, 0.0f32);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    {
                        let place = item + field::HeldObject_distance;
                        self.put_f32(place, self.f32(place) + 20.0f32);
                    };
                    if self.f32(item + field::HeldObject_distance)
                        < self.f32(spike + field::FallingSpike_slowDistance)
                    {
                        dest = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                        self.accumulateVector(dest, item + field::HeldObject_slowVelocity);
                    } else {
                        dest = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                        self.storeVector(dest, spike + field::FallingSpike_rest);
                        self.put_i16(
                            item + field::HeldObject_step,
                            self.i16(item + field::HeldObject_step).wrapping_add(1),
                        );
                    }
                    self.setItemPosition(
                        item + field::HeldObject_model,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        item,
                    );
                    break 'cases1;
                }
                3 => {
                    self.put_f32(item + field::HeldObject_distance, 0.0f32);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                4 => {
                    self.put_i32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                        0,
                    );
                    self.put_u32(
                        (item + field::HeldObject_hit) + field::Hitbox_flags,
                        0x2000c,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                        self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                    };
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        5.0f32,
                    );
                    self.advanceHitSerial(item);
                    self.enableItemHit(item);
                    self.playSoundAtActor(4, item);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                5 => {
                    {
                        let place = item + field::HeldObject_distance;
                        self.put_f32(place, self.f32(place) + 60.0f32);
                    };
                    if self.f32(item + field::HeldObject_distance)
                        < self.f32(spike + field::FallingSpike_distance)
                    {
                        dest = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                        self.accumulateVector(dest, item + field::HeldObject_fastVelocity);
                    } else {
                        dest = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                        self.storeVector(dest, spike + field::FallingSpike_bottom);
                        self.put_i16(
                            item + field::HeldObject_step,
                            self.i16(item + field::HeldObject_step).wrapping_add(1),
                        );
                    }
                    self.setItemPosition(
                        item + field::HeldObject_model,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        item,
                    );
                    self.defaultVector(tip);
                    dest = tip;
                    self.storeVector(
                        dest,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    );
                    {
                        let place = tip + field::Vec4_y;
                        self.put_f32(place, self.f32(place) - 150.0f32);
                    };
                    self.setHitSphere(item + field::HeldObject_hit, tip, 15.0f32, 0);
                    break 'cases1;
                    choice1 = 6;
                    continue 'cases1;
                }
                6 => {
                    self.put_i16(item + field::HeldObject_timer, 0);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 7;
                    continue 'cases1;
                }
                7 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_add(1));
                        changed
                    } as i32)
                        >= 40
                    {
                        self.put_f32(item + field::HeldObject_distance, 0.0f32);
                        self.put_i16(
                            item + field::HeldObject_step,
                            self.i16(item + field::HeldObject_step).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                8 => {
                    {
                        let place = item + field::HeldObject_distance;
                        self.put_f32(place, self.f32(place) + 20.0f32);
                    };
                    if self.f32(item + field::HeldObject_distance)
                        < self.f32(spike + field::FallingSpike_slowDistance)
                    {
                        dest = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                        self.subtractVector(dest, dest, item + field::HeldObject_fastVelocity);
                    } else {
                        dest = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                        self.storeVector(dest, spike + field::FallingSpike_rest);
                        self.put_i16(
                            item + field::HeldObject_step,
                            self.i16(item + field::HeldObject_step).wrapping_add(1),
                        );
                    }
                    self.setItemPosition(
                        item + field::HeldObject_model,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        item,
                    );
                    break 'cases1;
                }
                9 => {
                    self.disableItemHit(item);
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x200000);
                    };
                    self.releaseItem(item);
                    return;
                }
                _ => {}
            }
            break;
        }
        if (self.i16(item + field::HeldObject_step) as i32) > 4 {
            self.updateItemModel(item + field::HeldObject_model, 4098);
        }
    }
}
