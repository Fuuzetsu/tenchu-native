use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startPlayerHud(&self, mode: i32) {
        let hud: i32 = self.createTask(
            data::updateHudFrame,
            0x61a8,
            68,
            1,
            17,
            data::hudTaskName,
            data::cleanupHudFrame,
            data::cleanupHudFrame,
            0,
        );
        self.put_i32(
            (hud + field::HudTask_task) + field::Task_alternate,
            data::updateHudFrame,
        );
        self.resetHudDetection(0.0f32, 2);
        if mode == 0 {
            self.put_u8(data::hidePlayerHud, 0);
        } else {
            self.put_u8(data::hidePlayerHud, 1);
        }
        self.startSensor(hud);
        self.startPlayerLife(hud);
        self.startEnemyLife(hud);
        self.startLockGauge(hud);
    }
    pub(crate) fn stopHudFrame(&self, task: i32) {
        let hud: i32 = task;
        if !(self.u16(hud + field::HudTask_children) != 0) {
            self.put_i16(hud + field::HudTask_state, 10);
            self.endTask(task);
        }
    }
    pub(crate) fn cleanupHudFrame(&self, task: i32) -> i32 {
        let hud: i32 = task;
        self.stopHudFrame(task);
        if (self.i16(hud + field::HudTask_state) as i32) == 10 {
            return 1;
        }
        0
    }
    pub(crate) fn updateHudFrame(&self, task: i32) {
        let stats: i32 = self.currentHudStats();
        if (self.u32(data::stageExitFlags) & 1) != 0 {
            self.put_i32(task + field::Task_update, data::stopHudFrame);
            self.put_i32(task + field::Task_alternate, 0);
            return;
        }
        if !(stats != 0) {
            return;
        }
        if !(self.playerHudVisible() != 0) {
            return;
        }
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.bindTexture(11);
        self.drawSprite(0, 220, 0, 132, 48, 0, 0, 132, 48, 0xffffffff);
        self.drawSprite(53, 236, 0, 72, 12, 180, 0, 72, 12, 0xffffffff);
    }
    pub(crate) fn startSensor(&self, parent: i32) {
        let sensor: i32 = self.createTask(
            data::updateSensor,
            0x61ab,
            112,
            1,
            17,
            data::sensorName,
            data::cleanupSensor,
            data::cleanupSensor,
            0,
        );
        self.put_i32(
            (sensor + field::SensorTask_task) + field::Task_alternate,
            data::drawSensor,
        );
        self.put_i16(sensor + field::SensorTask_step, 0);
        self.put_i16(sensor + field::SensorTask_stopped, 0);
        self.put_i32(
            sensor + field::SensorTask_children,
            parent + field::HudTask_children,
        );
        self.put_u16(sensor + field::SensorTask_bit, 1);
        self.put_u32(sensor + field::SensorTask_display, 0);
        self.put_i32(sensor + field::SensorTask_healthAlpha, 128);
        self.put_i32(sensor + field::SensorTask_proximityAlpha, 128);
        {
            let place = parent + field::HudTask_children;
            self.put_u16(
                place,
                ((self.u16(place) as i32) | (self.u16(sensor + field::SensorTask_bit) as i32))
                    as u16,
            );
        };
    }
    pub(crate) fn stopSensor(&self, task: i32) {
        let sensor: i32 = task;
        if !(self.i16(sensor + field::SensorTask_stopped) != 0) {
            {
                let place = self.i32(sensor + field::SensorTask_children);
                self.put_u16(
                    place,
                    ((self.u16(place) as i32)
                        & (((!(self.u16(sensor + field::SensorTask_bit) as i32)) as u16) as i32))
                        as u16,
                );
            };
            self.endTask(sensor + field::SensorTask_task);
            self.put_i16(
                sensor + field::SensorTask_stopped,
                self.i16(sensor + field::SensorTask_stopped).wrapping_add(1),
            );
        }
    }
    pub(crate) fn cleanupSensor(&self, task: i32) -> i32 {
        let sensor: i32 = task;
        self.stopSensor(task);
        if (self.i16(sensor + field::SensorTask_stopped) as i32) == 1 {
            return 1;
        }
        0
    }
    pub(crate) fn startPlayerLife(&self, parent: i32) {
        let mut life: i32 = 0;
        let stats: i32 = self.currentHudStats();
        if !(stats != 0) {
            return;
        }
        life = self.createTask(
            data::updatePlayerLife,
            0x61a9,
            116,
            1,
            17,
            data::playerLifeName,
            data::cleanupPlayerLife,
            data::cleanupPlayerLife,
            0,
        );
        if life != 0 {
            self.put_u16(life + field::PlayerLifeTask_step, 0);
            self.put_u16(life + field::PlayerLifeTask_stopped, 0);
            self.put_u16(life + field::PlayerLifeTask_blink, 0);
            self.put_i32(
                life + field::PlayerLifeTask_children,
                parent + field::HudTask_children,
            );
            self.put_u16(life + field::PlayerLifeTask_bit, 4);
            self.put_i32(
                (life + field::PlayerLifeTask_task) + field::Task_alternate,
                data::drawPlayerLife,
            );
            {
                let place = parent + field::HudTask_children;
                self.put_u16(
                    place,
                    ((self.u16(place) as i32) | (self.u16(life + field::PlayerLifeTask_bit) as i32))
                        as u16,
                );
            };
            self.put_i32(life + field::PlayerLifeTask_opacity, 128);
            self.put_f32(
                life + field::PlayerLifeTask_health,
                self.f32(stats + field::PlayerHealth_maxHealth),
            );
            self.put_f32(
                life + field::PlayerLifeTask_risingHealth,
                self.f32(stats + field::PlayerHealth_maxHealth),
            );
            self.put_f32(
                life + field::PlayerLifeTask_fallingHealth,
                self.f32(stats + field::PlayerHealth_maxHealth),
            );
        }
    }
    pub(crate) fn cleanupPlayerLife(&self, task: i32) -> i32 {
        let life: i32 = task;
        self.stopPlayerLife(task);
        ((self.u16(life + field::PlayerLifeTask_stopped) as i32) == 1) as i32
    }
    pub(crate) fn stopPlayerLife(&self, task: i32) {
        let life: i32 = task;
        if !(self.u16(life + field::PlayerLifeTask_stopped) != 0) {
            self.endTask(task);
            {
                let place = self.i32(life + field::PlayerLifeTask_children);
                self.put_u16(
                    place,
                    ((self.u16(place) as i32)
                        & (((!(self.u16(life + field::PlayerLifeTask_bit) as i32)) as u16) as i32))
                        as u16,
                );
            };
            self.put_u16(
                life + field::PlayerLifeTask_stopped,
                self.u16(life + field::PlayerLifeTask_stopped)
                    .wrapping_add(1),
            );
        }
    }
    pub(crate) fn startEnemyLife(&self, parent: i32) {
        let life: i32 = self.createTask(
            data::updateEnemyLife,
            0x61a9,
            124,
            1,
            17,
            data::enemyLifeName,
            data::cleanupEnemyLife,
            data::cleanupEnemyLife,
            0,
        );
        if life != 0 {
            self.put_u16(life + field::EnemyLifeTask_index, 0);
            self.put_u16(life + field::EnemyLifeTask_source, 0);
            self.put_u16(life + field::EnemyLifeTask_last, 0);
            self.put_u16(life + field::EnemyLifeTask_stopped, 0);
            self.put_i32(
                life + field::EnemyLifeTask_children,
                parent + field::HudTask_children,
            );
            self.put_u16(life + field::EnemyLifeTask_bit, 8);
            self.put_u16(life + field::EnemyLifeTask_count, 0);
            'cycle1: while (self.u16(life + field::EnemyLifeTask_count) as i32) < 5 {
                self.put_i32(
                    ((life + field::EnemyLifeTask_offsets)
                        + (self.u16(life + field::EnemyLifeTask_count) as i32) * 8)
                        + field::EnemyLifeTask_x,
                    (self.u16(life + field::EnemyLifeTask_count) as i32) * 96,
                );
                self.put_i32(
                    ((life + field::EnemyLifeTask_offsets)
                        + (self.u16(life + field::EnemyLifeTask_count) as i32) * 8)
                        + field::EnemyLifeTask_y,
                    0,
                );
                self.put_u16(
                    life + field::EnemyLifeTask_count,
                    self.u16(life + field::EnemyLifeTask_count).wrapping_add(1),
                );
            }
            self.put_i32(
                (life + field::EnemyLifeTask_task) + field::Task_alternate,
                data::drawEnemyLife,
            );
            {
                let place = parent + field::HudTask_children;
                self.put_u16(
                    place,
                    ((self.u16(place) as i32) | (self.u16(life + field::EnemyLifeTask_bit) as i32))
                        as u16,
                );
            };
        }
        self.put_u32(data::playerHud + field::PlayerHud_hitCount, 0);
        self.put_u32(
            (data::playerHud + field::PlayerHud_visible) + field::DamageList_count,
            0,
        );
    }
    pub(crate) fn stopEnemyLife(&self, task: i32) {
        let life: i32 = task;
        if !(self.u16(life + field::EnemyLifeTask_stopped) != 0) {
            self.endTask(task);
            {
                let place = self.i32(life + field::EnemyLifeTask_children);
                self.put_u16(
                    place,
                    ((self.u16(place) as i32)
                        & (((!(self.u16(life + field::EnemyLifeTask_bit) as i32)) as u16) as i32))
                        as u16,
                );
            };
            self.put_u16(
                life + field::EnemyLifeTask_stopped,
                self.u16(life + field::EnemyLifeTask_stopped)
                    .wrapping_add(1),
            );
        }
    }
    pub(crate) fn cleanupEnemyLife(&self, task: i32) -> i32 {
        let life: i32 = task;
        self.stopEnemyLife(task);
        if (self.u16(life + field::EnemyLifeTask_stopped) as i32) == 1 {
            return 1;
        }
        0
    }
    pub(crate) fn startLockGauge(&self, parent: i32) {
        let mut i: i32 = 0;
        let mut player: i32 = 0;
        let gauge: i32 = self.createTask(
            data::updateLockGauge,
            0x61a9,
            176,
            1,
            17,
            data::lockGaugeName,
            data::cleanupLockGauge,
            data::cleanupLockGauge,
            0,
        );
        if gauge != 0 {
            self.put_u16(gauge + field::LockTask_step, 0);
            self.put_u16(gauge + field::LockTask_stopped, 0);
            self.put_i32(
                gauge + field::LockTask_children,
                parent + field::HudTask_children,
            );
            self.put_u16(gauge + field::LockTask_bit, 32);
            self.put_i32(gauge + field::LockTask_alpha, 0);
            self.put_i32(
                (gauge + field::LockTask_task) + field::Task_alternate,
                data::drawLockGauge,
            );
            {
                let place = parent + field::HudTask_children;
                self.put_u16(
                    place,
                    ((self.u16(place) as i32) | (self.u16(gauge + field::LockTask_bit) as i32))
                        as u16,
                );
            };
            i = 0;
            'cycle1: while i < 2 {
                player = (data::playerHud + field::PlayerHud_players) + i * 28;
                self.put_i32(player + field::PlayerHealth_lockTarget, 0);
                i = i.wrapping_add(1);
            }
            self.put_i32(data::playerHud + field::PlayerHud_hideLock, 0);
        }
    }
    pub(crate) fn stopLockGauge(&self, task: i32) {
        let gauge: i32 = task;
        if !(self.u16(gauge + field::LockTask_stopped) != 0) {
            {
                let place = self.i32(gauge + field::LockTask_children);
                self.put_u16(
                    place,
                    ((self.u16(place) as i32)
                        & (((!(self.u16(gauge + field::LockTask_bit) as i32)) as u16) as i32))
                        as u16,
                );
            };
            self.endTask(gauge + field::LockTask_task);
            self.put_u16(
                gauge + field::LockTask_stopped,
                self.u16(gauge + field::LockTask_stopped).wrapping_add(1),
            );
        }
    }
    pub(crate) fn cleanupLockGauge(&self, task: i32) -> i32 {
        let gauge: i32 = task;
        self.stopLockGauge(task);
        if (self.u16(gauge + field::LockTask_stopped) as i32) == 1 {
            return 1;
        }
        0
    }
}
