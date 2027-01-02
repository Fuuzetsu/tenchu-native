use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateLockGauge(&self, task: i32) {
        let gauge: i32 = task;
        let stats: i32 = self.currentHudStats();
        if !(stats != 0) {
            return;
        }
        if (self.u32(data::stageExitFlags) & 1) != 0 {
            self.put_i32(task + field::Task_update, data::stopLockGauge);
            self.put_i32(task + field::Task_alternate, 0);
            return;
        }
        if self.i32(data::playerHud + field::PlayerHud_hideLock) == 1 {
            self.put_i32(gauge + field::LockTask_alpha, 0);
            self.put_i32(gauge + field::LockTask_target, 0);
            self.put_i32(stats + field::PlayerHealth_lockTarget, 0);
            return;
        }
        if self.i32(stats + field::PlayerHealth_lockTarget) != 0 {
            self.put_f32(
                gauge + field::LockTask_health,
                self.f32(self.i32(stats + field::PlayerHealth_lockTarget) + field::Actor_health),
            );
            self.put_f32(
                gauge + field::LockTask_maxHealth,
                self.f32(self.i32(stats + field::PlayerHealth_lockTarget) + field::Actor_maxHealth),
            );
            self.put_i32(
                gauge + field::LockTask_target,
                self.i32(stats + field::PlayerHealth_lockTarget),
            );
            self.put_i32(gauge + field::LockTask_alpha, 255);
        } else {
            if self.i32(gauge + field::LockTask_alpha) <= 0 {
                return;
            }
            {
                let place = gauge + field::LockTask_alpha;
                self.put_i32(place, ((self.i32(place) as f32) - 8.5f32) as i32);
            };
            if self.i32(gauge + field::LockTask_alpha) < 0 {
                self.put_i32(gauge + field::LockTask_alpha, 0);
            }
        }
        if !(self.i32(gauge + field::LockTask_target) != 0) {
            return;
        }
        self.jointMatrix(
            gauge + field::LockTask_transform,
            self.i32(gauge + field::LockTask_target) + field::Actor_model,
            0,
            0,
        );
        self.put_i32(stats + field::PlayerHealth_lockTarget, 0);
        self.drawLockGauge(task);
    }
    pub(crate) fn drawLockGauge(&self, task: i32) {
        let locals = self.locals(80);
        let mut gauge: i32 = 0;
        let mut stats: i32 = 0;
        let clip = locals.at(0);
        let point = locals.at(64);
        let mut width: i32 = 0;
        let mut color: u32 = 0;
        let mut p: i32 = 0;
        gauge = task;
        stats = self.currentHudStats();
        self.memset(point, 0, 16);
        self.put_f32(point + 0, 0.0f32);
        self.put_f32(point + 4, 0.0f32);
        self.put_f32(point + 8, 0.0f32);
        self.put_f32(point + 12, 1.0f32);
        self.put_f32(
            point + field::Vec4_x,
            self.f32(
                (((gauge + field::LockTask_transform) + field::Matrix_column) + 48) + field::Vec4_x,
            ),
        );
        self.put_f32(
            point + field::Vec4_y,
            180.0f32
                - self.f32(
                    (((gauge + field::LockTask_transform) + field::Matrix_column) + 48)
                        + field::Vec4_y,
                ),
        );
        self.put_f32(
            point + field::Vec4_z,
            -self.f32(
                (((gauge + field::LockTask_transform) + field::Matrix_column) + 48) + field::Vec4_z,
            ),
        );
        if !(stats != 0) {
            return;
        }
        if !(self.playerHudVisible() != 0) {
            return;
        }
        if !(self.i32(gauge + field::LockTask_target) != 0) {
            return;
        }
        self.multiplyMatrices(clip, data::projectionMatrix, data::viewMatrix);
        self.loadTransform(clip);
        p = point;
        self.transformVector(p, p);
        self.put_f32(
            point + field::Vec4_x,
            0.5f32 + (0.5f32 * (self.f32(point + field::Vec4_x) / self.f32(point + field::Vec4_w))),
        );
        self.put_f32(
            point + field::Vec4_y,
            0.5f32
                + (-0.5f32 * (self.f32(point + field::Vec4_y) / self.f32(point + field::Vec4_w))),
        );
        self.put_f32(
            point + field::Vec4_z,
            0.5f32
                + (-0.5f32 * (self.f32(point + field::Vec4_z) / self.f32(point + field::Vec4_w))),
        );
        if (((self.f32(point + field::Vec4_x) < 0.0f32)
            || (self.f32(point + field::Vec4_y) < 0.0f32))
            || (self.f32(point + field::Vec4_x) > 1.0f32))
            || (self.f32(point + field::Vec4_y) > 1.0f32)
        {
            return;
        }
        {
            let place = point + field::Vec4_x;
            self.put_f32(place, self.f32(place) * 480.0f32);
        };
        {
            let place = point + field::Vec4_y;
            self.put_f32(place, self.f32(place) * 272.0f32);
        };
        self.setDepthMode(0, 0);
        self.bindTexture(11);
        self.setBlendMode(1);
        color = (self.i32(gauge + field::LockTask_alpha).wrapping_shl(24) | 0x808080) as u32;
        self.drawSprite(
            (self.f32(point + field::Vec4_x) - 18.0f32) as i16,
            (self.f32(point + field::Vec4_y) - 5.0f32) as i16,
            0,
            36,
            5,
            134,
            25,
            20,
            10,
            color,
        );
        if self.actorAilments(self.i32(gauge + field::LockTask_target)) != 0 {
            color = (self.i32(gauge + field::LockTask_alpha).wrapping_shl(24) | 8192) as u32;
        } else {
            color = (self.i32(gauge + field::LockTask_alpha).wrapping_shl(24) | 96) as u32
        }
        width = (32.0f32
            * (self.f32(gauge + field::LockTask_health)
                / self.f32(gauge + field::LockTask_maxHealth))) as i32;
        self.drawSprite(
            (self.f32(point + field::Vec4_x) - 16.0f32) as i16,
            (self.f32(point + field::Vec4_y) - 4.0f32) as i16,
            0,
            width as i16,
            3,
            134,
            25,
            20,
            10,
            color,
        );
    }
}
