use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updatePlayerLife(&self, task: i32) {
        let mut stats: i32 = 0;
        let life: i32 = task;
        if (self.u32(data::stageExitFlags) & 1) != 0 {
            self.put_i32(
                (life + field::PlayerLifeTask_task) + field::Task_update,
                data::stopPlayerLife,
            );
            self.put_i32(
                (life + field::PlayerLifeTask_task) + field::Task_alternate,
                0,
            );
            return;
        }
        if !({
            stats = self.currentHudStats();
            stats
        } != 0)
        {
            return;
        }
        if !(self.playerHudVisible() != 0) {
            return;
        }
        if self.f32(life + field::PlayerLifeTask_health)
            < self.f32(stats + field::PlayerHealth_health)
        {
            self.put_f32(
                life + field::PlayerLifeTask_health,
                self.f32(stats + field::PlayerHealth_health),
            );
            self.put_f32(
                life + field::PlayerLifeTask_fallingHealth,
                self.f32(stats + field::PlayerHealth_health),
            );
            self.put_u16(life + field::PlayerLifeTask_step, 0);
        } else if self.f32(life + field::PlayerLifeTask_health)
            > self.f32(stats + field::PlayerHealth_health)
        {
            self.put_f32(
                life + field::PlayerLifeTask_health,
                self.f32(stats + field::PlayerHealth_health),
            );
            self.put_f32(
                life + field::PlayerLifeTask_risingHealth,
                self.f32(stats + field::PlayerHealth_health),
            );
            self.put_u16(life + field::PlayerLifeTask_step, 0);
        }
        if self.f32(life + field::PlayerLifeTask_risingHealth)
            < self.f32(stats + field::PlayerHealth_health)
        {
            {
                let place = life + field::PlayerLifeTask_risingHealth;
                self.put_f32(place, self.f32(place) + 1.0f32);
            };
            if self.f32(life + field::PlayerLifeTask_risingHealth)
                > self.f32(stats + field::PlayerHealth_maxHealth)
            {
                self.put_f32(
                    life + field::PlayerLifeTask_risingHealth,
                    self.f32(stats + field::PlayerHealth_maxHealth),
                );
            }
        }
        let mut choice1 = self.u16(life + field::PlayerLifeTask_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if self.f32(life + field::PlayerLifeTask_fallingHealth)
                        > self.f32(stats + field::PlayerHealth_health)
                    {
                        self.put_u16(life + field::PlayerLifeTask_delay, 40);
                        self.put_i16(life + field::PlayerLifeTask_flashFrame, 0);
                        self.put_u16(
                            life + field::PlayerLifeTask_step,
                            self.u16(life + field::PlayerLifeTask_step).wrapping_add(1),
                        );
                    } else {
                        break 'cases1;
                    }
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if (self.u16(life + field::PlayerLifeTask_delay) as i32) != 0 {
                        self.put_u16(
                            life + field::PlayerLifeTask_delay,
                            self.u16(life + field::PlayerLifeTask_delay).wrapping_sub(1),
                        );
                    } else {
                        if {
                            let place = life + field::PlayerLifeTask_fallingHealth;
                            let changed = self.put_f32(place, self.f32(place) - 1.0f32);
                            changed
                        } <= self.f32(stats + field::PlayerHealth_health)
                        {
                            self.put_u16(life + field::PlayerLifeTask_step, 0);
                        }
                        if self.f32(life + field::PlayerLifeTask_fallingHealth) < 0.0f32 {
                            self.put_f32(life + field::PlayerLifeTask_fallingHealth, 0.0f32);
                        }
                    }
                    if (self.i16(life + field::PlayerLifeTask_flashFrame) as i32) < 3 {
                        self.put_u32(life + field::PlayerLifeTask_color, 0x80000000);
                        self.put_i16(
                            life + field::PlayerLifeTask_flashFrame,
                            self.i16(life + field::PlayerLifeTask_flashFrame)
                                .wrapping_add(1),
                        );
                    } else if (self.i16(life + field::PlayerLifeTask_flashFrame) as i32) <= 18 {
                        self.put_u32(life + field::PlayerLifeTask_color, 0x8027a9ff);
                        self.put_i16(
                            life + field::PlayerLifeTask_flashFrame,
                            self.i16(life + field::PlayerLifeTask_flashFrame)
                                .wrapping_add(1),
                        );
                        self.put_i16(life + field::PlayerLifeTask_fade, 255);
                        self.put_i32(life + field::PlayerLifeTask_green, 169);
                        self.put_i32(life + field::PlayerLifeTask_blue, 39);
                        self.put_i32(life + field::PlayerLifeTask_red, 255);
                    } else {
                        self.put_u32(
                            life + field::PlayerLifeTask_color,
                            (self.i32(life + field::PlayerLifeTask_blue).wrapping_shl(16) as u32)
                                | (((self.i32(life + field::PlayerLifeTask_red) as u32)
                                    | 0x80000000)
                                    | (self.i32(life + field::PlayerLifeTask_green).wrapping_shl(8)
                                        as u32)),
                        );
                        if self.i16(life + field::PlayerLifeTask_fade) != 0 {
                            if (self.u32(stats + field::PlayerHealth_flags) & 32) != 0 {
                                {
                                    let place = life + field::PlayerLifeTask_green;
                                    self.put_i32(place, self.i32(place) - 12);
                                };
                                if self.i32(life + field::PlayerLifeTask_green) < 80 {
                                    self.put_i32(life + field::PlayerLifeTask_green, 80);
                                }
                                {
                                    let place = life + field::PlayerLifeTask_blue;
                                    self.put_i32(place, self.i32(place) - 12);
                                };
                                if self.i32(life + field::PlayerLifeTask_blue) < 0 {
                                    self.put_i32(life + field::PlayerLifeTask_blue, 0);
                                }
                                {
                                    let place = life + field::PlayerLifeTask_red;
                                    self.put_i32(place, self.i32(place) - 12);
                                };
                                if self.i32(life + field::PlayerLifeTask_red) < 0 {
                                    self.put_i32(life + field::PlayerLifeTask_red, 0);
                                }
                            } else {
                                {
                                    let place = life + field::PlayerLifeTask_green;
                                    self.put_i32(place, self.i32(place) - 12);
                                };
                                if self.i32(life + field::PlayerLifeTask_green) < 0 {
                                    self.put_i32(life + field::PlayerLifeTask_green, 0);
                                }
                                {
                                    let place = life + field::PlayerLifeTask_blue;
                                    self.put_i32(place, self.i32(place) - 12);
                                };
                                if self.i32(life + field::PlayerLifeTask_blue) < 0 {
                                    self.put_i32(life + field::PlayerLifeTask_blue, 0);
                                }
                                {
                                    let place = life + field::PlayerLifeTask_red;
                                    self.put_i32(place, self.i32(place) - 12);
                                };
                                if self.i32(life + field::PlayerLifeTask_red) < 32 {
                                    self.put_i32(life + field::PlayerLifeTask_red, 32);
                                }
                            }
                            self.put_i16(
                                life + field::PlayerLifeTask_fade,
                                self.i16(life + field::PlayerLifeTask_fade).wrapping_sub(1),
                            );
                        }
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.setDepthMode(0, 0);
        self.bindTexture(11);
        self.setBlendMode(1);
        if self.u16(life + field::PlayerLifeTask_step) != 0 {
            self.drawHealthLoss(life);
        }
        if self.f32(life + field::PlayerLifeTask_risingHealth) <= 0.0f32 {
            return;
        }
        if self.f32(stats + field::PlayerHealth_health) <= 20.0f32 {
            if (self.u16(life + field::PlayerLifeTask_blink) as i32) >= 5 {
                self.put_u16(life + field::PlayerLifeTask_blink, 0);
            }
            if (self.u16(life + field::PlayerLifeTask_blink) as i32) < 2 {
                self.put_i32(life + field::PlayerLifeTask_opacity, 128);
            } else {
                self.put_i32(life + field::PlayerLifeTask_opacity, 80);
            }
            self.put_u16(
                life + field::PlayerLifeTask_blink,
                self.u16(life + field::PlayerLifeTask_blink).wrapping_add(1),
            );
        } else {
            self.put_i32(life + field::PlayerLifeTask_opacity, 128);
        }
        self.drawHealthFill(life);
    }
    pub(crate) fn drawPlayerLife(&self, task: i32) {
        let life: i32 = task;
        let stats: i32 = self.currentHudStats();
        if !(stats != 0) {
            return;
        }
        if !(self.playerHudVisible() != 0) {
            return;
        }
        self.setDepthMode(0, 0);
        self.bindTexture(11);
        self.setBlendMode(1);
        if self.u16(life + field::PlayerLifeTask_step) != 0 {
            self.drawHealthLoss(life);
        }
        if self.f32(stats + field::PlayerHealth_health) <= 0.0f32 {
            return;
        }
        self.drawHealthFill(life);
    }
    pub(crate) fn drawHealthFill(&self, life: i32) {
        let mut width: i32 = 0;
        let stats: i32 = self.currentHudStats();
        let mut color: u32 = self
            .i32(life + field::PlayerLifeTask_opacity)
            .wrapping_shl(24) as u32;
        if !(stats != 0) {
            return;
        }
        width = (64.0f32
            * (self.f32(life + field::PlayerLifeTask_risingHealth)
                / self.f32(stats + field::PlayerHealth_maxHealth))) as i32;
        if width < 1 {
            width = 1;
        }
        if (self.u32(stats + field::PlayerHealth_flags) & 16) != 0 {
            color = color | 240;
        } else if (self.u32(stats + field::PlayerHealth_flags) & 32) != 0 {
            color = color | 0xf000;
        } else {
            color = color | 240
        }
        self.drawSprite(57, 238, 0, width as i16, 8, 134, 25, 20, 10, color);
    }
    pub(crate) fn drawHealthLoss(&self, life: i32) {
        let mut width: i32 = 0;
        let mut trailing: i32 = 0;
        let stats: i32 = self.currentHudStats();
        if !(stats != 0) {
            return;
        }
        width = (64.0f32
            * (self.f32(stats + field::PlayerHealth_health)
                / self.f32(stats + field::PlayerHealth_maxHealth))) as i32;
        if width < 0 {
            width = 0;
        }
        trailing = (64.0f32
            * (self.f32(life + field::PlayerLifeTask_fallingHealth)
                / self.f32(stats + field::PlayerHealth_maxHealth))) as i32;
        trailing = trailing - width;
        self.drawSprite(
            (width + 57) as i16,
            238,
            0,
            trailing as i16,
            8,
            134,
            25,
            20,
            10,
            self.u32(life + field::PlayerLifeTask_color),
        );
    }
}
