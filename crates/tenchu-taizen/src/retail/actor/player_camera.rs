use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn setCameraHeightSource(&self, actor: i32, source: i32, action: i16, mode: i32) {
        let camera: i32 =
            self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4);
        if (camera != 0) && (self.i32(camera + field::PlayerCamera_subject) == actor) {
            self.put_i32(camera + field::PlayerCamera_height, source);
            self.put_u16(camera + field::PlayerCamera_heightAction, action as u16);
            self.put_u8(camera + field::PlayerCamera_heightMode, mode as u8);
        }
    }
    pub(crate) fn clearCameraHeightSource(&self, actor: i32) {
        if self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4) != 0 {
            self.put_u8(
                self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4)
                    + field::PlayerCamera_heightMode,
                0,
            );
        }
    }
    pub(crate) fn setCameraTurnSource(&self, actor: i32, source: i32, action: i16, mode: i32) {
        let camera: i32 =
            self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4);
        if (camera != 0) && (self.i32(camera + field::PlayerCamera_subject) == actor) {
            self.put_i32(camera + field::PlayerCamera_turn, source);
            self.put_u16(camera + field::PlayerCamera_turnAction, action as u16);
            self.put_u8(camera + field::PlayerCamera_turnMode, mode as u8);
        }
    }
    pub(crate) fn requestCameraReset(&self, actor: i32) {
        if self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4) != 0 {
            {
                let place = self
                    .i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4)
                    + field::PlayerCamera_flags;
                self.put_u16(place, ((self.u16(place) as i32) | 2) as u16);
            };
        }
    }
    pub(crate) fn startKillCamera(&self, actor: i32, victim: i32, camera: i32) {
        let mut player: i32 = 0;
        if (((((((camera != 34) && (camera != 35)) && (camera != 36)) && (camera != 37))
            && (camera != 38))
            && (camera != 39))
            && (camera != 40))
            && (camera != 41)
        {
            return;
        }
        if !(self.isPlayer(actor) != 0) && !(self.isPlayer(victim) != 0) {
            return;
        }
        if self.isPlayer(actor) != 0 {
            player = actor;
        } else if self.isPlayer(victim) != 0 {
            player = victim;
        }
        if (self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4) != 0)
            && !(((self.u16(
                self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4)
                    + field::PlayerCamera_flags,
            ) as i32)
                & 16)
                != 0)
        {
            self.startCameraClip(
                camera as i16,
                actor + field::Actor_model,
                if victim == 0 {
                    0
                } else {
                    victim + field::Actor_model
                },
                ((self.i16(player + field::Actor_slot) as i32) + 1) as u8,
                self.i16(player + field::Actor_slot) as i32,
            );
            self.put_i16(
                self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4)
                    + field::PlayerCamera_killAction,
                self.i32(actor + field::Actor_action) as i16,
            );
            self.put_i32(
                self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4)
                    + field::PlayerCamera_killer,
                actor,
            );
            {
                let place = self
                    .i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4)
                    + field::PlayerCamera_flags;
                self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
            };
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) & ((!1024) as u32));
            };
            self.put_f32(
                (actor + field::Actor_model) + field::ActorModel_lookYaw,
                0.0f32,
            );
            self.put_f32(
                (actor + field::Actor_model) + field::ActorModel_lookPitch,
                0.0f32,
            );
            if victim != 0 {
                {
                    let place = victim + field::Actor_flags;
                    self.put_u32(place, self.u32(place) & ((!1024) as u32));
                };
                self.put_f32(
                    (victim + field::Actor_model) + field::ActorModel_lookYaw,
                    0.0f32,
                );
                self.put_f32(
                    (victim + field::Actor_model) + field::ActorModel_lookPitch,
                    0.0f32,
                );
            }
        }
    }
    pub(crate) fn stopKillCamera(&self, actor: i32, mode: i32) {
        if self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4) != 0 {
            self.stopCameraClip(self.i16(actor + field::Actor_slot) as i32);
            self.put_i16(
                self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4)
                    + field::PlayerCamera_killAction,
                -1,
            );
            {
                let place = self
                    .i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4)
                    + field::PlayerCamera_flags;
                self.put_u16(place, ((self.u16(place) as i32) & !16) as u16);
            };
            if ((self.u16(
                self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4)
                    + field::PlayerCamera_flags,
            ) as i32)
                & 4)
                != 0
            {
                self.requestFade(
                    15,
                    (if mode == 0 {
                        0x20000000 | 1
                    } else {
                        0x20000000
                    }) as u32,
                );
                {
                    let place = self
                        .i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4)
                        + field::PlayerCamera_flags;
                    self.put_u16(place, ((self.u16(place) as i32) & !4) as u16);
                };
            }
        }
    }
    pub(crate) fn pausePlayerCamera(&self, task: i32) {}
    pub(crate) fn createPlayerCamera(&self, actor: i32) -> i32 {
        let camera: i32 = self.createTask(
            data::updatePlayerCamera,
            0x2a94,
            144,
            0,
            17,
            data::playerCameraName,
            0,
            0,
            0,
        );
        if camera != 0 {
            self.put_i32(
                (camera + field::PlayerCamera_task) + field::Task_alternate,
                data::pausePlayerCamera,
            );
            self.put_i32(camera + field::PlayerCamera_owner, actor);
            self.put_i32(
                camera + field::PlayerCamera_subject,
                self.i32(camera + field::PlayerCamera_owner),
            );
            self.put_u16(camera + field::PlayerCamera_savedStance, 0xffff);
            self.put_i16(camera + field::PlayerCamera_subjectAction, 0);
            self.put_i16(camera + field::PlayerCamera_aimFrames, 0);
            self.put_u16(camera + field::PlayerCamera_flags, 0);
            self.put_f32(camera + field::PlayerCamera_distance, 1000.0f32);
            self.put_u8(camera + field::PlayerCamera_turnMode, 0);
            self.put_u8(camera + field::PlayerCamera_heightMode, 0);
            self.put_i16(camera + field::PlayerCamera_preset, 0);
        }
        camera
    }
    pub(crate) fn cameraAiming(&self, camera: i32) -> i32 {
        (self.u16(camera + field::PlayerCamera_flags) as i32) & 1
    }
    pub(crate) fn cameraClose(&self, camera: i32) -> i32 {
        (self.f32(camera + field::PlayerCamera_distance) <= 100.0f32) as i32
    }
    pub(crate) fn updatePlayerCamera(&self, task: i32) {
        let mut source: i32 = 0;
        let camera: i32 = task;
        if (self.i32(camera + field::PlayerCamera_owner)
            != self.i32(camera + field::PlayerCamera_subject))
            && (self.i32(self.i32(camera + field::PlayerCamera_subject) + field::Actor_action)
                != (self.i16(camera + field::PlayerCamera_subjectAction) as i32))
        {
            self.put_i32(
                camera + field::PlayerCamera_subject,
                self.i32(camera + field::PlayerCamera_owner),
            );
            self.put_i16(camera + field::PlayerCamera_preset, 0);
            self.put_u16(camera + field::PlayerCamera_savedStance, 0xffff);
        }
        if (((self.u16(camera + field::PlayerCamera_flags) as i32) & 4) != 0)
            && ((self.i32(self.i32(camera + field::PlayerCamera_killer) + field::Actor_action)
                != (self.i16(camera + field::PlayerCamera_killAction) as i32))
                || (((self.u16(data::sceneFlags) as i32) & 1) != 0))
        {
            self.stopKillCamera(self.i32(camera + field::PlayerCamera_killer), 1);
        }
        self.put_u16(
            camera + field::PlayerCamera_stance,
            self.i16(self.i32(camera + field::PlayerCamera_subject) + field::Actor_stance) as u16,
        );
        {
            let place = camera + field::PlayerCamera_flags;
            self.put_u16(place, ((self.u16(place) as i32) & !1) as u16);
        };
        source = self.i32(camera + field::PlayerCamera_subject) + field::Actor_position;
        self.storeVector(camera + field::PlayerCamera_position, source);
        match self.u8(camera + field::PlayerCamera_heightMode) as i32 {
            0 => {}
            1 => {
                if self.i32(self.i32(camera + field::PlayerCamera_subject) + field::Actor_motion)
                    != (self.u16(camera + field::PlayerCamera_heightAction) as i32)
                {
                    self.put_u8(camera + field::PlayerCamera_heightMode, 0);
                } else {
                    self.put_f32(
                        (camera + field::PlayerCamera_position) + field::Vec4_y,
                        self.f32(self.i32(camera + field::PlayerCamera_height)),
                    );
                }
            }
            2 => {
                if self.i32(self.i32(camera + field::PlayerCamera_subject) + field::Actor_action)
                    != (self.u16(camera + field::PlayerCamera_heightAction) as i32)
                {
                    self.put_u8(camera + field::PlayerCamera_heightMode, 0);
                } else {
                    self.put_f32(
                        (camera + field::PlayerCamera_position) + field::Vec4_y,
                        self.f32(self.i32(camera + field::PlayerCamera_height)),
                    );
                }
            }
            _ => {}
        }
        source = self.i32(camera + field::PlayerCamera_subject) + field::Actor_collisionRotation;
        self.storeVector(camera + field::PlayerCamera_rotation, source);
        match self.u8(camera + field::PlayerCamera_turnMode) as i32 {
            0 => {}
            1 => {
                if self.i32(self.i32(camera + field::PlayerCamera_subject) + field::Actor_motion)
                    != (self.u16(camera + field::PlayerCamera_turnAction) as i32)
                {
                    self.put_u8(camera + field::PlayerCamera_turnMode, 0);
                } else {
                    self.put_f32(
                        (camera + field::PlayerCamera_rotation) + field::Vec4_y,
                        self.f32(self.i32(camera + field::PlayerCamera_turn)),
                    );
                }
            }
            2 => {
                if self.i32(self.i32(camera + field::PlayerCamera_subject) + field::Actor_action)
                    != (self.u16(camera + field::PlayerCamera_turnAction) as i32)
                {
                    self.put_u8(camera + field::PlayerCamera_turnMode, 0);
                } else {
                    self.put_f32(
                        (camera + field::PlayerCamera_rotation) + field::Vec4_y,
                        self.f32(self.i32(camera + field::PlayerCamera_turn)),
                    );
                }
            }
            _ => {}
        }
        if (self.u32(self.i32(camera + field::PlayerCamera_subject) + field::Actor_inputFlags)
            & 256)
            != 0
        {
            match self.u16(camera + field::PlayerCamera_stance) as i32 {
                0 | 1 | 2 => {
                    if (self.i16(camera + field::PlayerCamera_aimFrames) as i32) <= 7 {
                        {
                            let place = camera + field::PlayerCamera_stance;
                            self.put_u16(place, ((self.u16(place) as i32) | 0x8000) as u16);
                        };
                        self.put_i16(
                            camera + field::PlayerCamera_aimFrames,
                            self.i16(camera + field::PlayerCamera_aimFrames)
                                .wrapping_add(1),
                        );
                    } else {
                        self.put_u16(camera + field::PlayerCamera_stance, 26);
                        {
                            let place = camera + field::PlayerCamera_flags;
                            self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                        };
                    }
                }
                3 => {
                    self.put_u16(camera + field::PlayerCamera_stance, 27);
                    {
                        let place = camera + field::PlayerCamera_flags;
                        self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                    };
                    self.put_i16(camera + field::PlayerCamera_aimFrames, 8);
                }
                4 | 8 | 9 | 19 | 21 | 23 | 24 => {
                    {
                        let place = camera + field::PlayerCamera_stance;
                        self.put_u16(place, ((self.u16(place) as i32) | 0x8000) as u16);
                    };
                    {
                        let place = camera + field::PlayerCamera_flags;
                        self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                    };
                }
                5 | 6 | 7 => {
                    self.put_u16(camera + field::PlayerCamera_stance, 28);
                    {
                        let place = camera + field::PlayerCamera_flags;
                        self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                    };
                }
                10 => {
                    self.put_u16(camera + field::PlayerCamera_stance, 29);
                    {
                        let place = camera + field::PlayerCamera_flags;
                        self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                    };
                    self.put_i16(camera + field::PlayerCamera_aimFrames, 8);
                }
                11 => {
                    self.put_u16(camera + field::PlayerCamera_stance, 30);
                    {
                        let place = camera + field::PlayerCamera_flags;
                        self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                    };
                    self.put_i16(camera + field::PlayerCamera_aimFrames, 8);
                }
                12 => {
                    self.put_u16(camera + field::PlayerCamera_stance, 31);
                    {
                        let place = camera + field::PlayerCamera_flags;
                        self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                    };
                    self.put_i16(camera + field::PlayerCamera_aimFrames, 8);
                }
                13 => {
                    self.put_u16(camera + field::PlayerCamera_stance, 32);
                    {
                        let place = camera + field::PlayerCamera_flags;
                        self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                    };
                    self.put_i16(camera + field::PlayerCamera_aimFrames, 8);
                }
                14 => {
                    self.put_u16(camera + field::PlayerCamera_stance, 33);
                    {
                        let place = camera + field::PlayerCamera_flags;
                        self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                    };
                    self.put_i16(camera + field::PlayerCamera_aimFrames, 8);
                }
                15 => {
                    self.put_u16(camera + field::PlayerCamera_stance, 34);
                    {
                        let place = camera + field::PlayerCamera_flags;
                        self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                    };
                    self.put_i16(camera + field::PlayerCamera_aimFrames, 8);
                }
                16 => {
                    self.put_u16(camera + field::PlayerCamera_stance, 35);
                    {
                        let place = camera + field::PlayerCamera_flags;
                        self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                    };
                    self.put_i16(camera + field::PlayerCamera_aimFrames, 8);
                }
                18 => {
                    self.put_u16(camera + field::PlayerCamera_stance, 36);
                    {
                        let place = camera + field::PlayerCamera_flags;
                        self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                    };
                }
                20 => {
                    self.put_u16(camera + field::PlayerCamera_stance, 37);
                    {
                        let place = camera + field::PlayerCamera_flags;
                        self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                    };
                }
                22 => {
                    self.put_u16(camera + field::PlayerCamera_stance, 38);
                    {
                        let place = camera + field::PlayerCamera_flags;
                        self.put_u16(place, ((self.u16(place) as i32) | 38) as u16);
                    };
                }
                26 | 27 | 28 | 29 | 30 | 31 | 32 | 33 | 34 | 35 | 36 | 37 | 39 => {
                    {
                        let place = camera + field::PlayerCamera_flags;
                        self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                    };
                }
                _ => {}
            }
            if (self.u32(self.i32(camera + field::PlayerCamera_subject) + field::Actor_pressed)
                & 256)
                != 0
            {
                {
                    let place = camera + field::PlayerCamera_stance;
                    self.put_u16(place, ((self.u16(place) as i32) | 0x4000) as u16);
                };
            }
            {
                let place = camera + field::PlayerCamera_stance;
                self.put_u16(place, ((self.u16(place) as i32) | 0x8000) as u16);
            };
        } else if (self
            .u32(self.i32(camera + field::PlayerCamera_subject) + field::Actor_inputFlags)
            & 4096)
            != 0
        {
            match self.u16(camera + field::PlayerCamera_stance) as i32 {
                0 | 1 | 2 | 3 | 4 | 8 | 19 | 21 => {
                    self.put_u16(camera + field::PlayerCamera_stance, 25);
                    {
                        let place = camera + field::PlayerCamera_stance;
                        self.put_u16(place, ((self.u16(place) as i32) | 0x8000) as u16);
                    };
                }
                39 => {
                    {
                        let place = camera + field::PlayerCamera_flags;
                        self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                    };
                    {
                        let place = camera + field::PlayerCamera_stance;
                        self.put_u16(place, ((self.u16(place) as i32) | 0x8000) as u16);
                    };
                }
                _ => {}
            }
            self.put_i16(camera + field::PlayerCamera_aimFrames, 0);
        } else {
            let mut choice5 = self.u16(camera + field::PlayerCamera_stance) as i32;
            'cases5: loop {
                match choice5 {
                    26 | 27 | 28 | 29 | 30 | 31 | 32 | 33 | 34 | 35 | 36 | 37 | 38 | 39 => {
                        {
                            let place = camera + field::PlayerCamera_flags;
                            self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                        };
                        choice5 = 20;
                        continue 'cases5;
                    }
                    20 | 40 | 41 => {
                        {
                            let place = camera + field::PlayerCamera_stance;
                            self.put_u16(place, ((self.u16(place) as i32) | 0x8000) as u16);
                        };
                        break 'cases5;
                    }
                    _ => {}
                }
                break;
            }
            self.put_i16(camera + field::PlayerCamera_aimFrames, 0);
        }
        if ((self.u16(camera + field::PlayerCamera_flags) as i32) & 2) != 0 {
            {
                let place = camera + field::PlayerCamera_stance;
                self.put_u16(place, ((self.u16(place) as i32) | 8192) as u16);
            };
            {
                let place = camera + field::PlayerCamera_flags;
                self.put_u16(place, ((self.u16(place) as i32) & !2) as u16);
            };
        }
    }
}
