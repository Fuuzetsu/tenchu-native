use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn spawnMissionFlag(&self, position: i32, kind: i32) -> i32 {
        let flag: i32 = self.createTask(
            data::updateMissionFlag,
            7000,
            128,
            1,
            17,
            data::flagTaskName,
            data::cleanupMissionFlag,
            data::cleanupMissionFlag,
            0,
        );
        self.put_i32(flag + field::MissionFlag_kind, kind);
        self.put_i32(
            data::flagPlayers + self.i32(flag + field::MissionFlag_kind) * 4,
            0,
        );
        self.put_i32(data::firstFlagPlayer, -1);
        self.put_i32(
            (flag + field::MissionFlag_task) + field::Task_alternate,
            data::updateMissionFlag,
        );
        self.put_f32(flag + field::MissionFlag_range, 500.0f32);
        self.put_f32(flag + field::MissionFlag_vertical, 6.2831854820251465f32);
        self.put_f32(flag + field::MissionFlag_horizontal, 6.2831854820251465f32);
        self.storeVector(flag + field::MissionFlag_position, position);
        self.put_i32(data::flagPosition, flag + field::MissionFlag_position);
        self.put_f32((flag + field::MissionFlag_position) + field::Vec4_w, 1.0f32);
        1
    }
    pub(crate) fn inFlagView(
        &self,
        flag: i32,
        player: i32,
        scale: f32,
        distance: f32,
        ignoreHorizontal: i32,
        horizontalScale: f32,
        verticalScale: f32,
    ) -> i32 {
        let locals = self.locals(48);
        let center = locals.at(0);
        let delta = locals.at(16);
        let squared = locals.at(32);
        let mut halfHeight: f32 = 0.0f32;
        let mut angle: f32 = 0.0f32;
        let mut spread: f32 = 0.0f32;
        let mut lower: f32 = 0.0f32;
        let mut upper: f32 = 0.0f32;
        let mut limit: f32 = 0.0f32;
        let mut dst: i32 = 0;
        let mut offset: i32 = 0;
        let mut pos: i32 = 0;
        let mut result: i32 = 0;
        self.defaultVector(center);
        self.defaultVector(delta);
        self.defaultVector(squared);
        halfHeight =
            ((self.f32((player + 80) + field::Actor_collisionOffset) * scale) as f32).abs();
        dst = center;
        self.storeVector(dst, player + field::Actor_position);
        {
            let place = center + field::Vec4_y;
            self.put_f32(place, self.f32(place) - halfHeight);
        };
        self.put_f32(center + field::Vec4_w, 1.0f32);
        offset = delta;
        pos = center;
        self.subtractXYZ(offset, pos, flag + field::MissionFlag_position);
        self.squareVector(squared, delta);
        angle = self.relativeBearing(
            self.f32(delta + field::Vec4_x),
            self.f32(delta + field::Vec4_z),
            3.1415927410125732f32,
        );
        spread = self.bearing(self.f32((player + 80) + field::Actor_radius), distance);
        lower = angle - spread;
        upper = angle + spread;
        limit = self.f32(flag + field::MissionFlag_horizontal) * horizontalScale;
        if ((((lower as f32).abs() < limit) || ((upper as f32).abs() < limit))
            || ((lower < limit) && (limit < upper)))
            || (ignoreHorizontal != 0)
        {
            result = result | 1;
            angle = self.bearing(
                self.f32(delta + field::Vec4_y),
                self.squareRoot(
                    self.f32(squared + field::Vec4_x) + self.f32(squared + field::Vec4_z),
                ),
            );
            spread = self.bearing(halfHeight, distance);
            lower = angle - spread;
            upper = angle + spread;
            limit = self.f32(flag + field::MissionFlag_vertical) * verticalScale;
            if (((lower as f32).abs() < limit) || ((upper as f32).abs() < limit))
                || ((lower < limit) && (limit < upper))
            {
                result = result | 2;
            }
        }
        (result == 3) as i32
    }
    pub(crate) fn findFlagPlayers(&self, flag: i32) -> i32 {
        let locals = self.locals(32);
        let mut player: i32 = 0;
        let mut mask: i32 = 0;
        let mut i: u32 = 0;
        let delta = locals.at(0);
        let start = locals.at(16);
        let mut dst: i32 = 0;
        let mut range: f32 = 0.0f32;
        let mut scale: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        mask = 0;
        self.defaultVector(delta);
        self.defaultVector(start);
        dst = start;
        self.storeVector(dst, flag + field::MissionFlag_position);
        self.put_f32(start + field::Vec4_w, 1.0f32);
        i = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            player = self.i32(data::players + (i as i32) * 4);
            range = self.f32(flag + field::MissionFlag_range);
            scale = 1.0f32;
            distance = self.squareRoot(self.distanceSquaredXYZ(
                flag + field::MissionFlag_position,
                (player + 80) + field::Actor_collisionCenter,
            ));
            if distance > range {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if self.inFlagView(flag, player, 1.0f32, distance, 1, scale, scale) != 0 {
                if (self.u64(player + field::Actor_actionFlags) & 0x20000000) != 0 {
                    dst = delta;
                    self.storeVector(dst, player + field::Actor_position);
                    {
                        let place = delta + field::Vec4_y;
                        self.put_f32(place, self.f32(place) - 50.0f32);
                    };
                } else {
                    self.jointPosition(delta, player + field::Actor_model, 9);
                }
                dst = delta;
                self.subtractVector(dst, dst, start);
                self.put_f32(delta + field::Vec4_w, 0.0f32);
                if self.clearSight(start, delta, (!16) as u32, 0x4010) != 0 {
                    mask = mask | (1 as i32).wrapping_shl(i as u32);
                    if self.i32(data::firstFlagPlayer) == -1 {
                        self.put_i32(data::firstFlagPlayer, i as i32);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        mask
    }
    pub(crate) fn updateMissionFlag(&self, task: i32) {
        let mut mask: i32 = 0;
        let flag: i32 = task;
        if (self.u32(data::stageExitFlags) & 1) != 0 {
            self.cleanupMissionFlag(task);
            return;
        }
        if ((self.u16(data::stageState) as i32) == 13)
            || ((self.u16(data::stageState) as i32) == 14)
        {
            if self.i32(flag + field::MissionFlag_disabled) == 0 {
                mask = self.findFlagPlayers(flag);
                if mask != 0 {
                    self.put_i32(
                        data::flagPlayers + self.i32(flag + field::MissionFlag_kind) * 4,
                        mask,
                    );
                } else {
                    self.put_i32(
                        data::flagPlayers + self.i32(flag + field::MissionFlag_kind) * 4,
                        0,
                    );
                }
            } else {
                self.put_i32(
                    data::flagPlayers + self.i32(flag + field::MissionFlag_kind) * 4,
                    0,
                );
            }
            return;
        }
    }
    pub(crate) fn cleanupMissionFlag(&self, task: i32) -> i32 {
        let flag: i32 = task;
        self.put_i32(
            data::flagPlayers + self.i32(flag + field::MissionFlag_kind) * 4,
            0,
        );
        self.put_i32(data::flagPosition, 0);
        self.endTask(task);
        1
    }
    pub(crate) fn flagPlayerMask(&self, kind: i32) -> i32 {
        self.i32(data::flagPlayers + kind * 4)
    }
    pub(crate) fn getFirstFlagPlayer(&self) -> i32 {
        self.i32(data::firstFlagPlayer)
    }
    pub(crate) fn getMissionFlagPosition(&self, position: i32) -> i32 {
        if !(self.i32(data::flagPosition) != 0) {
            return 0;
        }
        self.storeVector(position, self.i32(data::flagPosition));
        1
    }
}
