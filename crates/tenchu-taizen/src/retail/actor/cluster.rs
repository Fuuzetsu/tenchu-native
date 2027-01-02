use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn createCluster(&self, actor: i32, mode: i32, action: i16) -> i32 {
        let locals = self.locals(16);
        let mut launcher: i32 = 0;
        let mut i: i32 = 0;
        let origin = locals.at(0);
        self.defaultVector(origin);
        launcher = self.allocateItem(data::updateCluster, data::updateCluster, 3);
        if launcher != 0 {
            self.zeroVector(origin);
            self.initHitbox(
                launcher + field::HeldObject_hit,
                origin,
                origin,
                10.0f32,
                -10.0f32,
                0x2714,
                actor,
            );
            self.advanceHitSerial(launcher);
            self.put_i8(launcher + field::HeldObject_mode, mode as i8);
            self.put_i16(launcher + field::HeldObject_step, 0);
            self.put_f32(
                (launcher + field::HeldObject_cluster) + field::HeldObject_spread,
                0.0f32,
            );
            self.put_i32(
                (launcher + field::HeldObject_cluster) + field::HeldObject_loaded,
                0,
            );
            self.put_i32(
                (launcher + field::HeldObject_cluster) + field::HeldObject_released,
                0,
            );
            self.put_i32(
                (launcher + field::HeldObject_cluster) + field::HeldObject_count,
                0,
            );
            self.put_i32(
                (launcher + field::HeldObject_cluster) + field::HeldObject_registered,
                0,
            );
            self.put_i16(
                (launcher + field::HeldObject_cluster) + field::HeldObject_action,
                action,
            );
            i = 0;
            'cycle1: while i < 4 {
                self.put_i32(
                    ((launcher + field::HeldObject_cluster) + field::HeldObject_shots) + i * 4,
                    0,
                );
                i = i.wrapping_add(1);
            }
        }
        launcher
    }
    pub(crate) fn updateCluster(&self, task: i32) {
        let locals = self.locals(64);
        let mut launcher: i32 = 0;
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        let mut shot: i32 = 0;
        let min = locals.at(0);
        let max = locals.at(16);
        let center = locals.at(32);
        let rotation = locals.at(48);
        let mut point: i32 = 0;
        let mut radius: f32 = 0.0f32;
        launcher = task;
        self.defaultVector(min);
        self.defaultVector(max);
        self.defaultVector(center);
        self.defaultVector(rotation);
        if (((self.u32(data::stageExitFlags) & 1) != 0) || ((self.i8(data::itemDelay) as i32) > 0))
            || (self.i8(data::stopMapTraps) != 0)
        {
            i = 0;
            'cycle1: while i < 4 {
                shot = self.i32(
                    ((launcher + field::HeldObject_cluster) + field::HeldObject_shots) + i * 4,
                );
                if shot != 0 {
                    self.put_i32(shot + field::HeldObject_parent, 0);
                }
                i = i.wrapping_add(1);
            }
            self.unregisterHitbox(launcher + field::HeldObject_hit);
            self.releaseItem(launcher);
            return;
        }
        let mut choice2 = self.i16(launcher + field::HeldObject_step) as i32;
        'cases2: loop {
            match choice2 {
                0 => {
                    match self.randomBelow(3) {
                        1 => {
                            self.put_f32(
                                (launcher + field::HeldObject_cluster) + field::HeldObject_spread,
                                3.1415927410125732f32 / 9.0f32,
                            );
                        }
                        2 => {
                            self.put_f32(
                                (launcher + field::HeldObject_cluster) + field::HeldObject_spread,
                                -3.1415927410125732f32 / 9.0f32,
                            );
                        }
                        _ => {
                            self.put_f32(
                                (launcher + field::HeldObject_cluster) + field::HeldObject_spread,
                                0.0f32,
                            );
                        }
                    }
                    self.put_i32(
                        (launcher + field::HeldObject_cluster) + field::HeldObject_registered,
                        0,
                    );
                    self.put_i32(
                        (launcher + field::HeldObject_cluster) + field::HeldObject_loaded,
                        0,
                    );
                    choice2 = 2;
                    continue 'cases2;
                }
                2 | 4 | 6 => {
                    self.put_i32(
                        ((launcher + field::HeldObject_cluster) + field::HeldObject_shots)
                            + self.i32(
                                (launcher + field::HeldObject_cluster) + field::HeldObject_loaded,
                            ) * 4,
                        self.createChildItem(
                            self.i32(
                                ((launcher + field::HeldObject_hit) + 80) + field::Hitbox_owner,
                            ),
                            0x2714,
                            self.i8(launcher + field::HeldObject_mode) as i32,
                            7,
                            self.i16(
                                (launcher + field::HeldObject_cluster) + field::HeldObject_action,
                            ),
                            launcher,
                        ),
                    );
                    if self.i32(
                        ((launcher + field::HeldObject_cluster) + field::HeldObject_shots)
                            + self.i32(
                                (launcher + field::HeldObject_cluster) + field::HeldObject_loaded,
                            ) * 4,
                    ) != 0
                    {
                        self.put_i16(
                            self.i32(
                                ((launcher + field::HeldObject_cluster) + field::HeldObject_shots)
                                    + self.i32(
                                        (launcher + field::HeldObject_cluster)
                                            + field::HeldObject_loaded,
                                    ) * 4,
                            ) + field::HeldObject_shotIndex,
                            self.i32(
                                (launcher + field::HeldObject_cluster) + field::HeldObject_loaded,
                            ) as i16,
                        );
                        self.put_f32(
                            self.i32(
                                ((launcher + field::HeldObject_cluster) + field::HeldObject_shots)
                                    + self.i32(
                                        (launcher + field::HeldObject_cluster)
                                            + field::HeldObject_loaded,
                                    ) * 4,
                            ) + field::HeldObject_turnPerFrame,
                            self.f32(
                                (launcher + field::HeldObject_cluster) + field::HeldObject_spread,
                            ),
                        );
                        self.put_i16(
                            self.i32(
                                ((launcher + field::HeldObject_cluster) + field::HeldObject_shots)
                                    + self.i32(
                                        (launcher + field::HeldObject_cluster)
                                            + field::HeldObject_loaded,
                                    ) * 4,
                            ) + field::HeldObject_landed,
                            0,
                        );
                        self.put_i8(
                            self.i32(
                                ((launcher + field::HeldObject_cluster) + field::HeldObject_shots)
                                    + self.i32(
                                        (launcher + field::HeldObject_cluster)
                                            + field::HeldObject_loaded,
                                    ) * 4,
                            ) + field::HeldObject_mode,
                            self.i8(launcher + field::HeldObject_mode),
                        );
                        self.advanceHitSerial(self.i32(
                            ((launcher + field::HeldObject_cluster) + field::HeldObject_shots)
                                + self.i32(
                                    (launcher + field::HeldObject_cluster)
                                        + field::HeldObject_loaded,
                                ) * 4,
                        ));
                    }
                    {
                        let place =
                            (launcher + field::HeldObject_cluster) + field::HeldObject_loaded;
                        self.put_i32(place, self.i32(place).wrapping_add(1));
                    };
                    self.put_i16(
                        launcher + field::HeldObject_step,
                        self.i16(launcher + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases2;
                }
                1 | 3 | 5 => {
                    self.put_i16(
                        launcher + field::HeldObject_step,
                        self.i16(launcher + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases2;
                }
                7 => {
                    if !(self.i32(((launcher + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                        != 0)
                        || (self.i32(
                            self.i32(
                                ((launcher + field::HeldObject_hit) + 80) + field::Hitbox_owner,
                            ) + field::Actor_action,
                        ) != (self
                            .i16((launcher + field::HeldObject_cluster) + field::HeldObject_action)
                            as i32))
                    {
                        i = 0;
                        'cycle4: while i < 4 {
                            if self.i32(
                                ((launcher + field::HeldObject_cluster) + field::HeldObject_shots)
                                    + i * 4,
                            ) != 0
                            {
                                self.put_i8(
                                    self.i32(
                                        ((launcher + field::HeldObject_cluster)
                                            + field::HeldObject_shots)
                                            + i * 4,
                                    ) + field::HeldObject_mode,
                                    7,
                                );
                            }
                            i = i.wrapping_add(1);
                        }
                        self.put_i16(
                            launcher + field::HeldObject_step,
                            self.i16(launcher + field::HeldObject_step).wrapping_add(1),
                        );
                        break 'cases2;
                    }
                    if !(self
                        .i32((launcher + field::HeldObject_cluster) + field::HeldObject_released)
                        != 0)
                    {
                        break 'cases2;
                    }
                    self.put_i16(
                        launcher + field::HeldObject_step,
                        self.i16(launcher + field::HeldObject_step).wrapping_add(1),
                    );
                    choice2 = 8;
                    continue 'cases2;
                }
                8 => {
                    i = 0;
                    'cycle5: while i < 4 {
                        if self.i32(
                            ((launcher + field::HeldObject_cluster) + field::HeldObject_shots)
                                + i * 4,
                        ) != 0
                        {
                            self.throwHeldItem(self.i32(
                                ((launcher + field::HeldObject_cluster) + field::HeldObject_shots)
                                    + i * 4,
                            ));
                        }
                        i = i.wrapping_add(1);
                    }
                    self.put_i16(
                        launcher + field::HeldObject_step,
                        self.i16(launcher + field::HeldObject_step).wrapping_add(1),
                    );
                    self.put_i32(
                        (launcher + field::HeldObject_cluster) + field::HeldObject_count,
                        self.i32((launcher + field::HeldObject_cluster) + field::HeldObject_loaded),
                    );
                    self.put_i32(
                        (launcher + field::HeldObject_cluster) + field::HeldObject_loaded,
                        0,
                    );
                    break 'cases2;
                }
                9 => {
                    count = 0;
                    i = 0;
                    'cycle6: while i < 4 {
                        shot = self.i32(
                            ((launcher + field::HeldObject_cluster) + field::HeldObject_shots)
                                + i * 4,
                        );
                        if shot != 0 {
                            if self.i16(shot + field::HeldObject_landed) != 0 {
                                count = count.wrapping_add(1);
                            }
                        } else {
                            count = count.wrapping_add(1)
                        }
                        i = i.wrapping_add(1);
                    }
                    if count
                        != self
                            .i32((launcher + field::HeldObject_cluster) + field::HeldObject_count)
                    {
                        break 'cases2;
                    }
                    self.put_i16(
                        launcher + field::HeldObject_step,
                        self.i16(launcher + field::HeldObject_step).wrapping_add(1),
                    );
                    choice2 = 10;
                    continue 'cases2;
                }
                10 => {
                    count = 0;
                    self.put_f32(min + field::Vec4_x, 1000000.0f32);
                    self.put_f32(min + field::Vec4_y, 1000000.0f32);
                    self.put_f32(min + field::Vec4_z, 1000000.0f32);
                    self.put_f32(min + field::Vec4_w, 1.0f32);
                    self.put_f32(max + field::Vec4_x, -1000000.0f32);
                    self.put_f32(max + field::Vec4_y, -1000000.0f32);
                    self.put_f32(max + field::Vec4_z, -1000000.0f32);
                    self.put_f32(max + field::Vec4_w, 1.0f32);
                    i = 0;
                    'cycle7: while i < 4 {
                        shot = self.i32(
                            ((launcher + field::HeldObject_cluster) + field::HeldObject_shots)
                                + i * 4,
                        );
                        if !(shot != 0) {
                            i = i.wrapping_add(1);
                            continue 'cycle7;
                        }
                        count = count.wrapping_add(1);
                        if self.f32(min + field::Vec4_x)
                            > self.f32(
                                (((shot + field::HeldObject_hit) + 80) + field::Hitbox_position)
                                    + field::Vec4_x,
                            )
                        {
                            self.put_f32(
                                min + field::Vec4_x,
                                self.f32(
                                    (((shot + field::HeldObject_hit) + 80)
                                        + field::Hitbox_position)
                                        + field::Vec4_x,
                                ),
                            );
                        }
                        if self.f32(min + field::Vec4_y)
                            > self.f32(
                                (((shot + field::HeldObject_hit) + 80) + field::Hitbox_position)
                                    + field::Vec4_y,
                            )
                        {
                            self.put_f32(
                                min + field::Vec4_y,
                                self.f32(
                                    (((shot + field::HeldObject_hit) + 80)
                                        + field::Hitbox_position)
                                        + field::Vec4_y,
                                ),
                            );
                        }
                        if self.f32(min + field::Vec4_z)
                            > self.f32(
                                (((shot + field::HeldObject_hit) + 80) + field::Hitbox_position)
                                    + field::Vec4_z,
                            )
                        {
                            self.put_f32(
                                min + field::Vec4_z,
                                self.f32(
                                    (((shot + field::HeldObject_hit) + 80)
                                        + field::Hitbox_position)
                                        + field::Vec4_z,
                                ),
                            );
                        }
                        if self.f32(max + field::Vec4_x)
                            < self.f32(
                                (((shot + field::HeldObject_hit) + 80) + field::Hitbox_position)
                                    + field::Vec4_x,
                            )
                        {
                            self.put_f32(
                                max + field::Vec4_x,
                                self.f32(
                                    (((shot + field::HeldObject_hit) + 80)
                                        + field::Hitbox_position)
                                        + field::Vec4_x,
                                ),
                            );
                        }
                        if self.f32(max + field::Vec4_y)
                            < self.f32(
                                (((shot + field::HeldObject_hit) + 80) + field::Hitbox_position)
                                    + field::Vec4_y,
                            )
                        {
                            self.put_f32(
                                max + field::Vec4_y,
                                self.f32(
                                    (((shot + field::HeldObject_hit) + 80)
                                        + field::Hitbox_position)
                                        + field::Vec4_y,
                                ),
                            );
                        }
                        if self.f32(max + field::Vec4_z)
                            < self.f32(
                                (((shot + field::HeldObject_hit) + 80) + field::Hitbox_position)
                                    + field::Vec4_z,
                            )
                        {
                            self.put_f32(
                                max + field::Vec4_z,
                                self.f32(
                                    (((shot + field::HeldObject_hit) + 80)
                                        + field::Hitbox_position)
                                        + field::Vec4_z,
                                ),
                            );
                        }
                        i = i.wrapping_add(1);
                    }
                    if count != 0 {
                        self.put_i32(
                            (launcher + field::HeldObject_cluster) + field::HeldObject_count,
                            count,
                        );
                        point = center;
                        self.storeVector(point, min);
                        {
                            let place = center + field::Vec4_x;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + (0.5f32
                                        * (self.f32(max + field::Vec4_x)
                                            - self.f32(min + field::Vec4_x))),
                            );
                        };
                        self.put_f32(center + field::Vec4_y, self.f32(max + field::Vec4_y));
                        {
                            let place = center + field::Vec4_z;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + (0.5f32
                                        * (self.f32(max + field::Vec4_z)
                                            - self.f32(min + field::Vec4_z))),
                            );
                        };
                        self.put_f32(center + field::Vec4_w, 1.0f32);
                        self.defaultVector(rotation);
                        radius = 0.5f32 * self.squareRoot(self.distanceSquaredXZ(max, min));
                        if radius < 10.0f32 {
                            radius = 10.0f32;
                        }
                        self.initHitbox(
                            launcher + field::HeldObject_hit,
                            center,
                            rotation,
                            radius,
                            (self.f32(min + field::Vec4_y) - self.f32(max + field::Vec4_y))
                                - 10.0f32,
                            0x2714,
                            self.i32(
                                ((launcher + field::HeldObject_hit) + 80) + field::Hitbox_owner,
                            ),
                        );
                    }
                    self.put_i32(
                        ((launcher + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                        0,
                    );
                    self.put_u32(
                        (launcher + field::HeldObject_hit) + field::Hitbox_flags,
                        0x2000e,
                    );
                    self.advanceHitSerial(launcher);
                    self.put_f32(
                        (launcher + field::HeldObject_hit) + field::Hitbox_attackPower,
                        3.0f32,
                    );
                    if !(self
                        .i32((launcher + field::HeldObject_cluster) + field::HeldObject_registered)
                        != 0)
                    {
                        self.registerHitbox(launcher + field::HeldObject_hit);
                        {
                            let place = (launcher + field::HeldObject_cluster)
                                + field::HeldObject_registered;
                            self.put_i32(place, self.i32(place).wrapping_add(1));
                        };
                    }
                    self.put_i16(launcher + field::HeldObject_step, 11);
                    break 'cases2;
                }
                11 => {
                    if !(self.nextItemHitPhase(launcher) != 0) {
                        self.setHitVolume(
                            launcher + field::HeldObject_hit,
                            ((launcher + field::HeldObject_hit) + 80) + field::Hitbox_position,
                            self.f32(
                                ((launcher + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                            ),
                            self.f32(
                                ((launcher + field::HeldObject_hit) + 80) + field::Hitbox_offset,
                            ),
                            0,
                        );
                    }
                    count = 0;
                    i = 0;
                    'cycle8: while i < 4 {
                        shot = self.i32(
                            ((launcher + field::HeldObject_cluster) + field::HeldObject_shots)
                                + i * 4,
                        );
                        if shot != 0 {
                            count = count.wrapping_add(1);
                        }
                        i = i.wrapping_add(1);
                    }
                    if !(count != 0) {
                        self.unregisterHitbox(launcher + field::HeldObject_hit);
                        self.releaseItem(launcher);
                    } else if self
                        .i32((launcher + field::HeldObject_cluster) + field::HeldObject_count)
                        != count
                    {
                        self.put_i16(launcher + field::HeldObject_step, 10);
                    }
                    break 'cases2;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn throwItem10004(&self, item: i32) {
        let mut sideYaw: f32 = 0.0f32;
        let mut yaw: f32 = 0.0f32;
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                match self.i8(item + field::HeldObject_mode) as i32 {
                    2 => {
                        yaw = self.addYaw(
                            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                            ((2.0f32 * 3.1415927410125732f32) / 3.0f32)
                                + self.f32(item + field::HeldObject_turnPerFrame),
                        );
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 0.0f32);
                        sideYaw = self.wrapAngle(
                            1.5707963705062866f32
                                + self
                                    .f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                        );
                        {
                            let place = (((item + field::HeldObject_hit) + 80)
                                + field::Hitbox_position)
                                + field::Vec4_x;
                            self.put_f32(
                                place,
                                self.f32(place) - (30.0f32 * self.angleSin(sideYaw)),
                            );
                        };
                        {
                            let place = (((item + field::HeldObject_hit) + 80)
                                + field::Hitbox_position)
                                + field::Vec4_z;
                            self.put_f32(
                                place,
                                self.f32(place) - (30.0f32 * self.angleCos(sideYaw)),
                            );
                        };
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 256);
                        };
                    }
                    1 => {
                        yaw = self.addYaw(
                            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                            ((-2.0f32 * 3.1415927410125732f32) / 3.0f32)
                                + self.f32(item + field::HeldObject_turnPerFrame),
                        );
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 0.0f32);
                        sideYaw = self.wrapAngle(
                            1.5707963705062866f32
                                + self
                                    .f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                        );
                        {
                            let place = (((item + field::HeldObject_hit) + 80)
                                + field::Hitbox_position)
                                + field::Vec4_x;
                            self.put_f32(
                                place,
                                self.f32(place) + (30.0f32 * self.angleSin(sideYaw)),
                            );
                        };
                        {
                            let place = (((item + field::HeldObject_hit) + 80)
                                + field::Hitbox_position)
                                + field::Vec4_z;
                            self.put_f32(
                                place,
                                self.f32(place) + (30.0f32 * self.angleCos(sideYaw)),
                            );
                        };
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 256);
                        };
                    }
                    5 | 7 => {
                        yaw = self.addYaw(
                            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                            3.1415927410125732f32 + self.f32(item + field::HeldObject_turnPerFrame),
                        );
                        self.put_f32(
                            (item + field::HeldObject_velocity) + field::Vec4_y,
                            -10.0f32 - self.randomFraction(),
                        );
                    }
                    8 | 10 => {
                        yaw = self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y);
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 0.0f32);
                    }
                    _ => {
                        yaw = self.addYaw(
                            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                            3.1415927410125732f32 + self.f32(item + field::HeldObject_turnPerFrame),
                        );
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 0.0f32);
                    }
                }
                if (self.i8(item + field::HeldObject_mode) as i32) == 10 {
                    self.put_f32(item + field::HeldObject_speed, 0.0f32);
                    yaw = 0.0f32;
                } else {
                    match self.i16(item + field::HeldObject_shotIndex) as i32 {
                        0 => {
                            self.put_f32(item + field::HeldObject_speed, 1.5f32);
                        }
                        1 => {
                            self.put_f32(item + field::HeldObject_speed, 5.0f32);
                            yaw = self.addYaw(yaw, 3.1415927410125732f32 / 4.0f32);
                        }
                        2 => {
                            self.put_f32(item + field::HeldObject_speed, 5.0f32);
                        }
                        _ => {
                            self.put_f32(item + field::HeldObject_speed, 5.0f32);
                            yaw = self.addYaw(yaw, -3.1415927410125732f32 / 4.0f32);
                        }
                    }
                }
                self.put_f32(item + field::HeldObject_bounceSpeed, -1.0f32);
                self.flatItemDirection((item + 592) + field::HeldObject_direction, yaw);
                self.horizontalVelocity(item);
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
                self.put_i16(item + field::HeldObject_timer, 0);
                self.put_i16(item + field::HeldObject_bounces, 0);
                self.put_f32(item + field::HeldObject_gravity, 0.5f32);
                self.put_f32(item + field::HeldObject_drag, 0.05999999865889549f32);
            }
            1 => {
                if !(self.i16(item + field::HeldObject_shotIndex) != 0) {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        > 10
                    {
                        self.put_i16(
                            item + field::HeldObject_step,
                            self.i16(item + field::HeldObject_step).wrapping_add(1),
                        );
                    }
                } else {
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                }
            }
            _ => {}
        }
        self.launchVelocity(
            item,
            (owner + field::Actor_model) + field::ActorModel_position,
            1,
        );
        self.updateThrownItem(item);
        self.drawItem(item);
    }
    pub(crate) fn landItem10004(&self, item: i32) {
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if !({
                        let place = item + field::HeldObject_bounces;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } != 0)
                    {
                        self.put_f32(item + field::HeldObject_bounceSpeed, -3.0f32);
                    }
                    if (self.i16(item + field::HeldObject_bounces) as i32) > 2 {
                        self.put_i32(
                            ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                            0,
                        );
                        {
                            let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                            self.put_u16(place, ((self.u16(place) as i32) | 5) as u16);
                        };
                        self.put_u32(
                            (item + field::HeldObject_hit) + field::Hitbox_flags,
                            0x2000e,
                        );
                        self.put_f32(
                            (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                            3.0f32,
                        );
                        self.put_i16(
                            item + field::HeldObject_landed,
                            self.i16(item + field::HeldObject_landed).wrapping_add(1),
                        );
                        self.put_i16(item + field::HeldObject_step, 2);
                        self.drawItem(item);
                        return;
                    }
                    self.put_f32(item + field::HeldObject_speed, 4.0f32);
                    self.put_f32(
                        (item + field::HeldObject_velocity) + field::Vec4_y,
                        self.f32(item + field::HeldObject_bounceSpeed),
                    );
                    {
                        let place = item + field::HeldObject_bounceSpeed;
                        self.put_f32(place, self.f32(place) * 0.4000000059604645f32);
                    };
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                2 | 3 => {
                    if self.checkItemGround(item) == 2 {
                        self.setItemAction(item, data::throwItem10004);
                        self.put_i8(item + field::HeldObject_mode, 10);
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) & ((!4) as u32));
                        };
                    }
                    self.drawItem(item);
                    self.setHitVolume(
                        item + field::HeldObject_hit,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        10.0f32,
                        -10.0f32,
                        0,
                    );
                    return;
                }
                _ => {
                    self.horizontalVelocity(item);
                    self.updateThrownItem(item);
                    self.drawItem(item);
                    break 'cases1;
                }
            }
            break;
        }
    }
}
