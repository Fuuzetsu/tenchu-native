use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateEnemyLife(&self, task: i32) {
        let locals = self.locals(192);
        let mut life: i32 = 0;
        let mut stats: i32 = 0;
        let next = locals.at(0);
        let mut bar: i32 = 0;
        life = task;
        stats = self.currentHudStats();
        if (self.u32(data::stageExitFlags) & 1) != 0 {
            self.put_i32(task + field::Task_update, data::stopEnemyLife);
            self.put_i32(task + field::Task_alternate, 0);
            return;
        }
        if !(stats != 0) {
            return;
        }
        self.put_u32(next + field::DamageList_count, 0);
        self.put_u16(
            life + field::EnemyLifeTask_last,
            self.u32(data::playerHud + field::PlayerHud_hitCount)
                .wrapping_sub(1) as u16,
        );
        self.put_u16(life + field::EnemyLifeTask_source, 0);
        'cycle1: while (self.u16(life + field::EnemyLifeTask_source) as u32)
            < self.u32(data::playerHud + field::PlayerHud_hitCount)
        {
            if self.u32(next + field::DamageList_count) >= 5 {
                break 'cycle1;
            }
            self.memcpy(
                (next + field::DamageList_bars)
                    + (self.u32(next + field::DamageList_count) as i32) * 36,
                (data::playerHud + field::PlayerHud_hits)
                    + (self.u16(life + field::EnemyLifeTask_last) as i32) * 36,
                36,
            );
            self.put_u32(
                next + field::DamageList_count,
                self.u32(next + field::DamageList_count).wrapping_add(1),
            );
            self.put_u16(
                life + field::EnemyLifeTask_last,
                self.u16(life + field::EnemyLifeTask_last).wrapping_sub(1),
            );
            self.put_u16(
                life + field::EnemyLifeTask_source,
                self.u16(life + field::EnemyLifeTask_source).wrapping_add(1),
            );
        }
        self.put_u16(
            life + field::EnemyLifeTask_count,
            self.u32(next + field::DamageList_count) as u16,
        );
        self.put_u16(life + field::EnemyLifeTask_source, 0);
        'cycle2: while (self.u16(life + field::EnemyLifeTask_source) as u32)
            < self.u32((data::playerHud + field::PlayerHud_visible) + field::DamageList_count)
        {
            if self.u32(next + field::DamageList_count) >= 5 {
                break 'cycle2;
            }
            if self.u16(
                (((data::playerHud + field::PlayerHud_visible) + field::DamageList_bars)
                    + (self.u16(life + field::EnemyLifeTask_source) as i32) * 36)
                    + field::DamageBar_frames,
            ) != 0
            {
                self.put_u16(life + field::EnemyLifeTask_last, 0);
                'cycle3: while (self.u16(life + field::EnemyLifeTask_last) as i32)
                    < (self.u16(life + field::EnemyLifeTask_count) as i32)
                {
                    if (self.u16(
                        (((data::playerHud + field::PlayerHud_visible) + field::DamageList_bars)
                            + (self.u16(life + field::EnemyLifeTask_source) as i32) * 36)
                            + field::DamageBar_instanceId,
                    ) as i32)
                        == (self.u16(
                            ((next + field::DamageList_bars)
                                + (self.u16(life + field::EnemyLifeTask_last) as i32) * 36)
                                + field::DamageBar_instanceId,
                        ) as i32)
                    {
                        if ((self.u16(
                            ((next + field::DamageList_bars)
                                + (self.u16(life + field::EnemyLifeTask_last) as i32) * 36)
                                + field::DamageBar_previousHealth,
                        ) as i32) as f32)
                            > 0.0f32
                        {
                            self.put_u16(
                                ((next + field::DamageList_bars)
                                    + (self.u16(life + field::EnemyLifeTask_last) as i32) * 36)
                                    + field::DamageBar_previousHealth,
                                self.u16(
                                    (((data::playerHud + field::PlayerHud_visible)
                                        + field::DamageList_bars)
                                        + (self.u16(life + field::EnemyLifeTask_source) as i32)
                                            * 36)
                                        + field::DamageBar_previousHealth,
                                ),
                            );
                        }
                        break 'cycle3;
                    }
                    self.put_u16(
                        life + field::EnemyLifeTask_last,
                        self.u16(life + field::EnemyLifeTask_last).wrapping_add(1),
                    );
                }
                if (self.u16(life + field::EnemyLifeTask_last) as i32)
                    == (self.u16(life + field::EnemyLifeTask_count) as i32)
                {
                    self.memcpy(
                        (next + field::DamageList_bars)
                            + (self.u32(next + field::DamageList_count) as i32) * 36,
                        ((data::playerHud + field::PlayerHud_visible) + field::DamageList_bars)
                            + (self.u16(life + field::EnemyLifeTask_source) as i32) * 36,
                        36,
                    );
                    self.put_u32(
                        next + field::DamageList_count,
                        self.u32(next + field::DamageList_count).wrapping_add(1),
                    );
                }
            }
            self.put_u16(
                life + field::EnemyLifeTask_source,
                self.u16(life + field::EnemyLifeTask_source).wrapping_add(1),
            );
        }
        self.memcpy(data::playerHud + field::PlayerHud_visible, next, 184);
        self.put_u32(data::playerHud + field::PlayerHud_hitCount, 0);
        if !(self.playerHudVisible() != 0) {
            return;
        }
        if !(self.u32((data::playerHud + field::PlayerHud_visible) + field::DamageList_count) != 0)
        {
            return;
        }
        self.put_u16(life + field::EnemyLifeTask_index, 0);
        'cycle4: while (self.u16(life + field::EnemyLifeTask_index) as u32)
            < self.u32((data::playerHud + field::PlayerHud_visible) + field::DamageList_count)
        {
            bar = ((data::playerHud + field::PlayerHud_visible) + field::DamageList_bars)
                + (self.u16(life + field::EnemyLifeTask_index) as i32) * 36;
            if (self.u16(bar + field::DamageBar_frames) as i32) < 8 {
                self.put_i32(
                    bar + field::DamageBar_alpha,
                    (self.u16(bar + field::DamageBar_frames) as i32).wrapping_shl(4),
                );
            }
            self.put_u16(
                bar + field::DamageBar_frames,
                self.u16(bar + field::DamageBar_frames).wrapping_sub(1),
            );
            if (self.u16(bar + field::DamageBar_health) as i32)
                > (self.u16(bar + field::DamageBar_previousHealth) as i32)
            {
                self.put_u16(
                    bar + field::DamageBar_previousHealth,
                    self.u16(bar + field::DamageBar_health),
                );
            } else if (self.u16(bar + field::DamageBar_health) as i32)
                != (self.u16(bar + field::DamageBar_previousHealth) as i32)
            {
                if (self.u16(bar + field::DamageBar_delay) as i32) > 36 {
                    self.put_u32(bar + field::DamageBar_color, 0x80000000);
                    self.put_u16(
                        bar + field::DamageBar_delay,
                        self.u16(bar + field::DamageBar_delay).wrapping_sub(1),
                    );
                } else if (self.u16(bar + field::DamageBar_delay) as i32) > 20 {
                    self.put_u32(bar + field::DamageBar_color, 0x8027a9ff);
                    self.put_u16(
                        bar + field::DamageBar_delay,
                        self.u16(bar + field::DamageBar_delay).wrapping_sub(1),
                    );
                    self.put_i32(bar + field::DamageBar_green, 169);
                    self.put_i32(bar + field::DamageBar_blue, 39);
                    self.put_i32(bar + field::DamageBar_red, 255);
                } else {
                    if self.u16(bar + field::DamageBar_delay) != 0 {
                        self.put_u16(
                            bar + field::DamageBar_delay,
                            self.u16(bar + field::DamageBar_delay).wrapping_sub(1),
                        );
                    } else {
                        self.put_u16(
                            bar + field::DamageBar_previousHealth,
                            self.u16(bar + field::DamageBar_previousHealth)
                                .wrapping_sub(1),
                        );
                    }
                    self.put_u32(
                        bar + field::DamageBar_color,
                        (self.i32(bar + field::DamageBar_red)
                            | (self.i32(bar + field::DamageBar_green).wrapping_shl(8)
                                | (self.i32(bar + field::DamageBar_alpha).wrapping_shl(24)
                                    | self.i32(bar + field::DamageBar_blue).wrapping_shl(16))))
                            as u32,
                    );
                    if ((self.u16(bar + field::DamageBar_flags) as i32) & 32) != 0 {
                        {
                            let place = bar + field::DamageBar_green;
                            self.put_i32(place, self.i32(place) - 12);
                        };
                        {
                            let place = bar + field::DamageBar_blue;
                            self.put_i32(place, self.i32(place) - 12);
                        };
                        {
                            let place = bar + field::DamageBar_red;
                            self.put_i32(place, self.i32(place) - 12);
                        };
                        if self.i32(bar + field::DamageBar_green) < 80 {
                            self.put_i32(bar + field::DamageBar_green, 80);
                        }
                        if self.i32(bar + field::DamageBar_blue) < 0 {
                            self.put_i32(bar + field::DamageBar_blue, 0);
                        }
                        if self.i32(bar + field::DamageBar_red) < 0 {
                            self.put_i32(bar + field::DamageBar_red, 0);
                        }
                    } else {
                        {
                            let place = bar + field::DamageBar_green;
                            self.put_i32(place, self.i32(place) - 12);
                        };
                        {
                            let place = bar + field::DamageBar_blue;
                            self.put_i32(place, self.i32(place) - 12);
                        };
                        {
                            let place = bar + field::DamageBar_red;
                            self.put_i32(place, self.i32(place) - 12);
                        };
                        if self.i32(bar + field::DamageBar_green) < 0 {
                            self.put_i32(bar + field::DamageBar_green, 0);
                        }
                        if self.i32(bar + field::DamageBar_blue) < 0 {
                            self.put_i32(bar + field::DamageBar_blue, 0);
                        }
                        if self.i32(bar + field::DamageBar_red) < 32 {
                            self.put_i32(bar + field::DamageBar_red, 32);
                        }
                    }
                }
            }
            self.put_u16(
                life + field::EnemyLifeTask_index,
                self.u16(life + field::EnemyLifeTask_index).wrapping_add(1),
            );
        }
        self.drawEnemyLife(task);
    }
    pub(crate) fn drawEnemyLife(&self, task: i32) {
        let life: i32 = task;
        let stats: i32 = self.currentHudStats();
        if !(stats != 0) {
            return;
        }
        if !(self.playerHudVisible() != 0) {
            return;
        }
        if !(self.u32((data::playerHud + field::PlayerHud_visible) + field::DamageList_count) != 0)
        {
            return;
        }
        self.setDepthMode(0, 0);
        self.bindTexture(11);
        self.setBlendMode(1);
        self.drawEnemyFrames(life);
        self.drawEnemyBars(life);
    }
    pub(crate) fn drawEnemyFrames(&self, life: i32) {
        let mut color: u32 = 0;
        let mut x: i16 = 0;
        let mut y: i16 = 0;
        self.put_u16(life + field::EnemyLifeTask_index, 0);
        'cycle1: while (self.u16(life + field::EnemyLifeTask_index) as u32)
            < self.u32((data::playerHud + field::PlayerHud_visible) + field::DamageList_count)
        {
            x = self.i32(
                ((life + field::EnemyLifeTask_offsets)
                    + (self.u16(life + field::EnemyLifeTask_index) as i32) * 8)
                    + field::EnemyLifeTask_x,
            ) as i16;
            y = self.i32(
                ((life + field::EnemyLifeTask_offsets)
                    + (self.u16(life + field::EnemyLifeTask_index) as i32) * 8)
                    + field::EnemyLifeTask_y,
            ) as i16;
            color = (self
                .i32(
                    (((data::playerHud + field::PlayerHud_visible) + field::DamageList_bars)
                        + (self.u16(life + field::EnemyLifeTask_index) as i32) * 36)
                        + field::DamageBar_alpha,
                )
                .wrapping_shl(24)
                | 0xffffff) as u32;
            self.drawSprite(x, y, 0, 84, 24, 0, 84, 84, 24, color);
            self.drawSprite(
                ((x as i32) + 7) as i16,
                ((y as i32) + 9) as i16,
                0,
                72,
                12,
                180,
                12,
                72,
                12,
                color,
            );
            self.put_u16(
                life + field::EnemyLifeTask_index,
                self.u16(life + field::EnemyLifeTask_index).wrapping_add(1),
            );
        }
    }
    pub(crate) fn drawEnemyBars(&self, life: i32) {
        let mut x: i16 = 0;
        let mut y: i16 = 0;
        let mut color: u32 = 0;
        self.put_u16(life + field::EnemyLifeTask_index, 0);
        'cycle1: while (self.u16(life + field::EnemyLifeTask_index) as u32)
            < self.u32((data::playerHud + field::PlayerHud_visible) + field::DamageList_count)
        {
            x = self.i32(
                ((life + field::EnemyLifeTask_offsets)
                    + (self.u16(life + field::EnemyLifeTask_index) as i32) * 8)
                    + field::EnemyLifeTask_x,
            ) as i16;
            y = self.i32(
                ((life + field::EnemyLifeTask_offsets)
                    + (self.u16(life + field::EnemyLifeTask_index) as i32) * 8)
                    + field::EnemyLifeTask_y,
            ) as i16;
            self.put_i32(
                life + field::EnemyLifeTask_width,
                (64.0f32
                    * ((self.u16(
                        (((data::playerHud + field::PlayerHud_visible) + field::DamageList_bars)
                            + (self.u16(life + field::EnemyLifeTask_index) as i32) * 36)
                            + field::DamageBar_previousHealth,
                    ) as f32)
                        / (self.u16(
                            (((data::playerHud + field::PlayerHud_visible)
                                + field::DamageList_bars)
                                + (self.u16(life + field::EnemyLifeTask_index) as i32) * 36)
                                + field::DamageBar_maxHealth,
                        ) as f32))) as i32,
            );
            if self.i32(life + field::EnemyLifeTask_width) <= 0 {
                self.put_i32(life + field::EnemyLifeTask_width, 1);
            }
            color = self.u32(
                (((data::playerHud + field::PlayerHud_visible) + field::DamageList_bars)
                    + (self.u16(life + field::EnemyLifeTask_index) as i32) * 36)
                    + field::DamageBar_color,
            );
            if (self.u16(
                (((data::playerHud + field::PlayerHud_visible) + field::DamageList_bars)
                    + (self.u16(life + field::EnemyLifeTask_index) as i32) * 36)
                    + field::DamageBar_health,
            ) as i32)
                != (self.u16(
                    (((data::playerHud + field::PlayerHud_visible) + field::DamageList_bars)
                        + (self.u16(life + field::EnemyLifeTask_index) as i32) * 36)
                        + field::DamageBar_previousHealth,
                ) as i32)
            {
                self.drawSprite(
                    ((x as i32) + 12) as i16,
                    ((y as i32) + 13) as i16,
                    0,
                    self.i32(life + field::EnemyLifeTask_width) as i16,
                    5,
                    134,
                    25,
                    20,
                    10,
                    color,
                );
            }
            if (self.u16(
                (((data::playerHud + field::PlayerHud_visible) + field::DamageList_bars)
                    + (self.u16(life + field::EnemyLifeTask_index) as i32) * 36)
                    + field::DamageBar_health,
            ) as i32)
                > 0
            {
                self.put_i32(
                    life + field::EnemyLifeTask_width,
                    (64.0f32
                        * ((self.u16(
                            (((data::playerHud + field::PlayerHud_visible)
                                + field::DamageList_bars)
                                + (self.u16(life + field::EnemyLifeTask_index) as i32) * 36)
                                + field::DamageBar_health,
                        ) as f32)
                            / (self.u16(
                                (((data::playerHud + field::PlayerHud_visible)
                                    + field::DamageList_bars)
                                    + (self.u16(life + field::EnemyLifeTask_index) as i32) * 36)
                                    + field::DamageBar_maxHealth,
                            ) as f32))) as i32,
                );
                if self.i32(life + field::EnemyLifeTask_width) <= 0 {
                    self.put_i32(life + field::EnemyLifeTask_width, 1);
                }
                self.drawSprite(
                    ((x as i32) + 12) as i16,
                    ((y as i32) + 13) as i16,
                    0,
                    self.i32(life + field::EnemyLifeTask_width) as i16,
                    5,
                    134,
                    25,
                    20,
                    10,
                    (if ((self.u16(
                        (((data::playerHud + field::PlayerHud_visible) + field::DamageList_bars)
                            + (self.u16(life + field::EnemyLifeTask_index) as i32) * 36)
                            + field::DamageBar_flags,
                    ) as i32)
                        & 32)
                        != 0
                    {
                        self.i32(
                            (((data::playerHud + field::PlayerHud_visible)
                                + field::DamageList_bars)
                                + (self.u16(life + field::EnemyLifeTask_index) as i32) * 36)
                                + field::DamageBar_alpha,
                        )
                        .wrapping_shl(24)
                            | 0xf000
                    } else {
                        self.i32(
                            (((data::playerHud + field::PlayerHud_visible)
                                + field::DamageList_bars)
                                + (self.u16(life + field::EnemyLifeTask_index) as i32) * 36)
                                + field::DamageBar_alpha,
                        )
                        .wrapping_shl(24)
                            | 240
                    }) as u32,
                );
            }
            self.drawHudNumber(
                (x as i32) + 55,
                (y as i32) + 21,
                self.u16(
                    (((data::playerHud + field::PlayerHud_visible) + field::DamageList_bars)
                        + (self.u16(life + field::EnemyLifeTask_index) as i32) * 36)
                        + field::DamageBar_health,
                ) as i32,
                0x80ffffff,
                0,
            );
            self.put_u16(
                life + field::EnemyLifeTask_index,
                self.u16(life + field::EnemyLifeTask_index).wrapping_add(1),
            );
        }
    }
    pub(crate) fn drawHudNumber(&self, x: i32, y: i32, mut value: i32, color: u32, style: i32) {
        let mut width: u16 = 0;
        let mut height: u16 = 0;
        let mut u: u16 = 0;
        let mut v: u16 = 0;
        let mut digit: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < 3 {
            if i == 2 {
                digit = value;
            } else if i == 0 {
                digit = value / 100;
                value = value - (digit * 100);
                if !(digit != 0) {
                    i = i.wrapping_add(1);
                    continue 'cycle1;
                }
            } else {
                if digit == 0 {
                    digit = value / 10;
                    if !(digit != 0) {
                        i = i.wrapping_add(1);
                        continue 'cycle1;
                    }
                } else {
                    digit = value / 10
                }
                value = value - (digit * 10);
            }
            match style {
                0 => {
                    width = 9;
                    height = 12;
                    u = (132 + ((digit % 5) * (width as i32))) as u16;
                    v = ((digit / 5) * (height as i32)) as u16;
                }
                1 => {
                    width = 11;
                    height = 24;
                    u = (digit * (width as i32)) as u16;
                    v = 228;
                }
                _ => {}
            }
            self.drawSprite(
                (x + (i * (width as i32))) as i16,
                y as i16,
                0,
                width as i16,
                height as i16,
                u,
                v,
                width,
                height,
                color,
            );
            i = i.wrapping_add(1);
        }
    }
}
