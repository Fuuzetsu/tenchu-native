use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startSkyDome(&self) {
        let mut sky: i32 = 0;
        let stage: i32 = data::currentStage;
        let mut style: i32 = 0;
        match self.i8(stage + field::MissionStage_mapMode) as i32 {
            0 => style = -1,
            1 => style = -1,
            2 => style = -1,
            3 => style = -1,
            4 => style = -1,
            5 => style = 0,
            6 => style = 0,
            7 => style = 0,
            8 => style = 0,
            9 => style = 0,
            10 => style = 0,
            11 => style = -1,
            12 => style = 0,
            _ => {}
        }
        if style == -1 {
            return;
        }
        self.buildSkyDome(style);
        sky = self.createTask(
            data::updateSkyDome,
            50,
            76,
            0,
            17,
            data::skyName,
            data::cleanupSkyDome,
            data::cleanupSkyDome,
            0,
        );
        self.put_i32(
            (sky + field::SkyDome_task) + field::Task_alternate,
            data::drawSkyDome,
        );
        self.put_i32(sky + field::SkyDome_style, style);
        self.put_f32(sky + field::SkyDome_u, 0.0f32);
        self.put_f32(sky + field::SkyDome_v, 0.0f32);
        self.put_i32(data::skyTask, sky + field::SkyDome_task);
    }
    pub(crate) fn cleanupSkyDome(&self, task: i32) -> i32 {
        if task != 0 {
            self.endTask(task);
        } else if self.i32(data::skyTask) != 0 {
            self.endTask(self.i32(data::skyTask));
        }
        self.put_i32(data::skyTask, 0);
        1
    }
    pub(crate) fn buildSkyDome(&self, style: i32) {
        let mut column: i32 = 0;
        let mut ringRadius: f32 = 0.0f32;
        let mut height: f32 = 0.0f32;
        let mut horizon: f32 = 0.0f32;
        let mut angle: f32 = 0.0f32;
        let mut longitude: f32 = 0.0f32;
        let mut dx: f32 = 0.0f32;
        let mut dz: f32 = 0.0f32;
        let mut red: i32 = 0;
        let mut blue: i32 = 0;
        let mut green: i32 = 0;
        let mut alpha: i32 = 0;
        let sky: i32 = data::skySettings + style * 40;
        let mut vertex: i32 = data::skyVertices;
        let mut index: i32 = data::skyIndices;
        let mut row: i32 = 0;
        'cycle1: while row < 8 {
            angle = 0.01745329238474369f32 * ((90.0f32 / ((8 - 1) as f32)) * (row as f32));
            ringRadius = self.preciseCos(angle);
            height = self.preciseSin(angle);
            horizon = 1.0f32 - height;
            column = 0;
            'cycle2: while column < 16 {
                angle = 0.01745329238474369f32 * (22.5f32 * (column as f32));
                longitude = 0.01745329238474369f32
                    * ((22.5f32 * (column as f32)) + self.f32(sky + field::SkySettings_rotation));
                dx = self.preciseCos(longitude);
                dz = self.preciseSin(longitude);
                self.put_f32(
                    vertex + field::SkyVertex_x,
                    (self.i32(sky + field::SkySettings_radius) as f32) * (ringRadius * dx),
                );
                self.put_f32(
                    vertex + field::SkyVertex_y,
                    self.f32(sky + field::SkySettings_heightScale)
                        * (height * (self.i32(sky + field::SkySettings_radius) as f32)),
                );
                self.put_f32(
                    vertex + field::SkyVertex_z,
                    (self.i32(sky + field::SkySettings_radius) as f32) * (ringRadius * dz),
                );
                alpha = ((((self.u8((sky + field::SkySettings_zenith) + field::SkyColor_a) as u32)
                    as f32)
                    * height)
                    + (((self.u8((sky + field::SkySettings_horizon) + field::SkyColor_a) as u32)
                        as f32)
                        * horizon)) as i32;
                blue = ((((self.u8((sky + field::SkySettings_zenith) + field::SkyColor_b) as u32)
                    as f32)
                    * height)
                    + (((self.u8((sky + field::SkySettings_horizon) + field::SkyColor_b) as u32)
                        as f32)
                        * horizon)) as i32;
                green = ((((self.u8((sky + field::SkySettings_zenith) + field::SkyColor_g) as u32)
                    as f32)
                    * height)
                    + (((self.u8((sky + field::SkySettings_horizon) + field::SkyColor_g) as u32)
                        as f32)
                        * horizon)) as i32;
                red = ((((self.u8((sky + field::SkySettings_zenith) + field::SkyColor_r) as u32)
                    as f32)
                    * height)
                    + (((self.u8((sky + field::SkySettings_horizon) + field::SkyColor_r) as u32)
                        as f32)
                        * horizon)) as i32;
                self.put_u32(
                    vertex + field::SkyVertex_color,
                    (red as u32)
                        | (((green as i32).wrapping_shl(8) as u32)
                            | ((alpha as u32).wrapping_shl(24)
                                | ((blue as i32).wrapping_shl(16) as u32))),
                );
                self.put_f32(
                    vertex + field::SkyVertex_u,
                    ((self.i16(sky + field::SkySettings_repeatU) as i32) as f32)
                        * (0.5f32
                            * (1.0f32
                                + ((1.0f32 - ((row as f32) / 7.0f32)) * self.preciseCos(angle)))),
                );
                self.put_f32(
                    vertex + field::SkyVertex_v,
                    ((self.i16(sky + field::SkySettings_repeatV) as i32) as f32)
                        * (0.5f32
                            * (1.0f32
                                + ((1.0f32 - ((row as f32) / 7.0f32)) * self.preciseSin(angle)))),
                );
                {
                    let prior_value = vertex;
                    vertex = prior_value.wrapping_add(24);
                };
                column = column.wrapping_add(1);
            }
            row = row.wrapping_add(1);
        }
        row = 0;
        'cycle3: while row < (8 - 1) {
            column = 0;
            'cycle4: while column < 16 {
                self.put_u16(
                    {
                        let prior_value = index;
                        index = prior_value.wrapping_add(2);
                        prior_value
                    },
                    (column + (row * 16)) as u16,
                );
                self.put_u16(
                    {
                        let prior_value = index;
                        index = prior_value.wrapping_add(2);
                        prior_value
                    },
                    (column + ((row + 1) * 16)) as u16,
                );
                column = column.wrapping_add(1);
            }
            self.put_u16(
                {
                    let prior_value = index;
                    index = prior_value.wrapping_add(2);
                    prior_value
                },
                (row * 16) as u16,
            );
            self.put_u16(
                {
                    let prior_value = index;
                    index = prior_value.wrapping_add(2);
                    prior_value
                },
                ((row + 1) * 16) as u16,
            );
            row = row.wrapping_add(1);
        }
    }
    pub(crate) fn updateSkyDome(&self, task: i32) {
        let sky: i32 = task;
        let settings: i32 = data::skySettings + self.i32(sky + field::SkyDome_style) * 40;
        let scale: f32 = 10.0f32 / (self.i32(settings + field::SkySettings_radius) as f32);
        {
            let place = sky + field::SkyDome_u;
            self.put_f32(
                place,
                self.f32(place) + (self.f32(settings + field::SkySettings_speedU) * scale),
            );
        };
        if 1.0f32 < self.f32(sky + field::SkyDome_u) {
            {
                let place = sky + field::SkyDome_u;
                self.put_f32(place, self.f32(place) - 1.0f32);
            };
        }
        {
            let place = sky + field::SkyDome_v;
            self.put_f32(
                place,
                self.f32(place) + (self.f32(settings + field::SkySettings_speedV) * scale),
            );
        };
        if 1.0f32 < self.f32(sky + field::SkyDome_v) {
            {
                let place = sky + field::SkyDome_v;
                self.put_f32(place, self.f32(place) - 1.0f32);
            };
        }
        self.drawSkyDome(task);
    }
    pub(crate) fn drawSkyDome(&self, task: i32) {
        let locals = self.locals(80);
        let mut sky: i32 = 0;
        let mut settings: i32 = 0;
        let center = locals.at(0);
        let world = locals.at(16);
        sky = task;
        settings = data::skySettings + self.i32(sky + field::SkyDome_style) * 40;
        self.memset(world, 0, 64);
        self.put_f32(world + 0, 1.0f32);
        self.put_f32(world + 4, 0.0f32);
        self.put_f32(world + 8, 0.0f32);
        self.put_f32(world + 12, 0.0f32);
        self.put_f32(world + 16, 0.0f32);
        self.put_f32(world + 20, 1.0f32);
        self.put_f32(world + 24, 0.0f32);
        self.put_f32(world + 28, 0.0f32);
        self.put_f32(world + 32, 0.0f32);
        self.put_f32(world + 36, 0.0f32);
        self.put_f32(world + 40, 1.0f32);
        self.put_f32(world + 44, 0.0f32);
        self.put_f32(world + 48, 0.0f32);
        self.put_f32(world + 52, 0.0f32);
        self.put_f32(world + 56, 0.0f32);
        self.put_f32(world + 60, 1.0f32);
        if !(self.getTexture((self.u8(settings + field::SkySettings_texture) as i32) + 13) != 0) {
            return;
        }
        self.jointPosition(
            center,
            self.i32(data::primaryPlayer) + field::Actor_model,
            0,
        );
        self.put_f32(center + field::Vec4_y, -self.f32(center + field::Vec4_y));
        self.put_f32(center + field::Vec4_z, -self.f32(center + field::Vec4_z));
        self.put_f32((world + 48) + 0, self.f32(center + field::Vec4_x));
        self.put_f32(
            (world + 48) + 4,
            self.f32(center + field::Vec4_y)
                + (self.i32(settings + field::SkySettings_height) as f32),
        );
        self.put_f32((world + 48) + 8, self.f32(center + field::Vec4_z));
        self.prepareSceneList();
        self.selectCommandList(1);
        self.geWorldMatrix(world);
        self.geDepthTesting(0);
        self.geDepthWrite(0);
        self.geBlendMode((self.u8(settings + field::SkySettings_blend) as i32) + 1);
        self.geFog(0);
        self.geLighting(0);
        self.geAlphaTesting(0);
        self.geClipping(0);
        self.geCulling(0);
        self.geTexturing(1);
        self.geTextureWrap(5);
        self.geTextureFilter(3);
        self.geBindTexture((self.u8(settings + field::SkySettings_texture) as i32) + 13);
        self.geTextureFunction(0, 0);
        self.geShadeMode(1);
        self.geTextureOffset(
            self.f32(sky + field::SkyDome_u),
            self.f32(sky + field::SkyDome_v),
        );
        self.geDrawIndexed(data::skyVertices, data::skyIndices, 238, 4, 4511);
        self.geTextureFunction(1, 1);
        self.geShadeMode(0);
        self.geTextureOffset(0.0f32, 0.0f32);
    }
}
