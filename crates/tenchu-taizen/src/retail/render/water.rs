use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startWater(&self) -> i32 {
        let mut state: i32 = 0;
        let mut x: i32 = 0;
        let mut layer: i32 = 0;
        let mut z: i32 = 0;
        let mut i: i32 = 0;
        let mut tile: i32 = 0;
        let mut info: i32 = 0;
        if self.i32(data::water) != 0 {
            return 0;
        }
        state = self.createTask(
            data::updateWater,
            0x4e1f,
            0x4068,
            1,
            17,
            data::waterName,
            data::cleanupWater,
            data::cleanupWater,
            0,
        );
        self.put_i32(
            (state + field::WaterTask_task) + field::Task_alternate,
            data::drawWater,
        );
        self.put_i32(data::water, state);
        self.put_i32(state + field::WaterTask_count, 0);
        self.put_i32(
            state + field::WaterTask_texture,
            self.i32(self.i32(
                data::mapWaterTextures
                    + (self.i8(data::currentStage + field::MissionStage_mapMode) as i32) * 4,
            )),
        );
        i = 0;
        'cycle1: while i < 2048 {
            self.put_i16(
                ((state + field::WaterTask_tiles) + i * 8) + field::WaterTile_slot,
                -1,
            );
            i = i.wrapping_add(1);
        }
        layer = 0;
        'cycle2: while layer < (self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) {
            z = 0;
            'cycle3: while z < (self.u8(self.i32(data::mapData) + field::MapData_depth) as i32) {
                x = 0;
                'cycle4: while x < (self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                {
                    tile = (self.i32(data::mapData) + field::MapData_tiles)
                        + ((x as u32).wrapping_add(
                            (self
                                .u32(self.i32(data::mapData) + field::MapData_layerSize)
                                .wrapping_mul(layer as u32) as u32)
                                .wrapping_add(
                                    ((self.u8(self.i32(data::mapData) + field::MapData_width)
                                        as i32)
                                        * z) as u32,
                                ),
                        ) as i32)
                            * 44;
                    info = self.i32(data::tileInfo)
                        + (self.u8(tile + field::MapTile_type) as i32) * 16;
                    if (self.u32(info + field::TileInfo_flags) & 0x10000000) != 0 {
                        self.addWaterTile(
                            layer as u32,
                            z as u32,
                            x as u32,
                            self.i8(tile + field::MapTile_rotation) as i32,
                        );
                    }
                    x = x.wrapping_add(1);
                }
                z = z.wrapping_add(1);
            }
            layer = layer.wrapping_add(1);
        }
        state + field::WaterTask_task
    }
    pub(crate) fn cleanupWater(&self, task: i32) -> i32 {
        self.stopWater();
        1
    }
    pub(crate) fn stopWater(&self) {
        if self.i32(data::water) != 0 {
            self.endTask(self.i32(data::water) + field::WaterTask_task);
        }
        self.put_i32(data::water, 0);
    }
    pub(crate) fn updateWater(&self, task: i32) {
        let state: i32 = task;
        match self.i32(state + field::WaterTask_step) {
            0 => {
                self.put_i32(data::waterEnabled, 1);
                self.put_i32(
                    state + field::WaterTask_step,
                    self.i32(state + field::WaterTask_step).wrapping_add(1),
                );
            }
            1 => {
                {
                    let place = state + field::WaterTask_slowU;
                    self.put_f32(place, self.f32(place) + (1.0f32 / 135.0f32));
                };
                if self.f32(state + field::WaterTask_slowU) > 1.0f32 {
                    {
                        let place = state + field::WaterTask_slowU;
                        self.put_f32(place, self.f32(place) - 1.0f32);
                    };
                }
                {
                    let place = state + field::WaterTask_fastU;
                    self.put_f32(place, self.f32(place) + (1.0f32 / 60.0f32));
                };
                if self.f32(state + field::WaterTask_fastU) > 1.0f32 {
                    {
                        let place = state + field::WaterTask_fastU;
                        self.put_f32(place, self.f32(place) - 1.0f32);
                    };
                }
            }
            _ => {}
        }
        self.drawWater(task);
    }
    pub(crate) fn addWaterTile(&self, layer: u32, z: u32, x: u32, rotation: i32) -> i32 {
        let mut i: i32 = 0;
        let mut tile: i32 = 0;
        let state: i32 = self.i32(data::water);
        let slot: i16 = self.tileIndex(layer as i32, z as i32, x as i32) as i16;
        if !(self.i32(data::water) != 0) {
            return 0;
        }
        i = self.waterSlot(layer as i32, z as i32, x as i32);
        if i == -1 {
            return 0;
        }
        if (self.i16(((state + field::WaterTask_tiles) + i * 8) + field::WaterTile_slot) as i32)
            == (slot as i32)
        {
            return 1;
        }
        tile = (state + field::WaterTask_tiles) + i * 8;
        self.put_i16(tile + field::WaterTile_slot, slot);
        self.put_u8(tile + field::WaterTile_layer, layer as u8);
        self.put_u8(tile + field::WaterTile_z, z as u8);
        self.put_u8(tile + field::WaterTile_x, x as u8);
        self.put_u8(tile + field::WaterTile_rotation, rotation as u8);
        self.put_i32(
            state + field::WaterTask_count,
            self.i32(state + field::WaterTask_count).wrapping_add(1),
        );
        1
    }
    pub(crate) fn removeWaterTile(&self, layer: u32, z: u32, x: u32) -> i32 {
        let mut i: i32 = 0;
        let mut seen: i32 = 0;
        let state: i32 = self.i32(data::water);
        let slot: i16 = self.tileIndex(layer as i32, z as i32, x as i32) as i16;
        if !(self.i32(data::water) != 0) {
            return 0;
        }
        {
            i = 0;
            seen = 0;
        };
        'cycle1: while seen < self.i32(state + field::WaterTask_count) {
            if (self.i16(((state + field::WaterTask_tiles) + i * 8) + field::WaterTile_slot) as i32)
                == -1
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if i >= 2048 {
                break 'cycle1;
            }
            if (self.i16(((state + field::WaterTask_tiles) + i * 8) + field::WaterTile_slot) as i32)
                == (slot as i32)
            {
                self.put_i16(
                    ((state + field::WaterTask_tiles) + i * 8) + field::WaterTile_slot,
                    -1,
                );
                self.put_i32(
                    state + field::WaterTask_count,
                    self.i32(state + field::WaterTask_count).wrapping_sub(1),
                );
                break 'cycle1;
            }
            i = i.wrapping_add(1);
        }
        1
    }
    pub(crate) fn waterSlot(&self, layer: i32, z: i32, x: i32) -> i32 {
        let state: i32 = self.i32(data::water);
        let slot: i16 = self.tileIndex(layer, z, x) as i16;
        let mut empty: i32 = -1;
        let mut i: i32 = 0;
        'cycle1: while i < 2048 {
            if (self.i16(((state + field::WaterTask_tiles) + i * 8) + field::WaterTile_slot) as i32)
                == (slot as i32)
            {
                return i;
            }
            if ((self.i16(((state + field::WaterTask_tiles) + i * 8) + field::WaterTile_slot)
                as i32)
                == -1)
                && (empty == -1)
            {
                empty = i;
            }
            i = i.wrapping_add(1);
        }
        empty
    }
    pub(crate) fn waterVertex(&self, v: i32, u: u16, t: u16, x: f32, y: f32, z: f32) {
        self.put_u16(v + field::TextureVertex_u, u);
        self.put_u16(v + field::TextureVertex_v, t);
        self.put_u32(v + field::TextureVertex_color, 0xc0ffffff);
        self.put_f32(v + field::TextureVertex_x, x);
        self.put_f32(v + field::TextureVertex_y, y);
        self.put_f32(v + field::TextureVertex_z, z);
    }
    pub(crate) fn drawWater(&self, task: i32) {
        let start = self.display.cursor.get() as usize;
        self.drawWaterCommands(task);
        self.display
            .water
            .set((start, self.display.cursor.get() as usize));
    }
    fn drawWaterCommands(&self, task: i32) {
        let locals = self.locals(96);
        let mut state: i32 = 0;
        let position = locals.at(0);
        let eye = locals.at(16);
        let world = locals.at(32);
        let mut x: f32 = 0.0f32;
        let mut y: f32 = 0.0f32;
        let mut z: f32 = 0.0f32;
        let mut range: f32 = 0.0f32;
        let mut i: i32 = 0;
        let mut seen: i32 = 0;
        let mut vertices: i32 = 0;
        let mut vertices2: i32 = 0;
        state = task;
        self.memset(position, 0, 16);
        self.put_f32(position + 0, 0.0f32);
        self.put_f32(position + 4, 0.0f32);
        self.put_f32(position + 8, 0.0f32);
        self.put_f32(position + 12, 1.0f32);
        self.memset(eye, 0, 16);
        self.put_f32(eye + 0, 0.0f32);
        self.put_f32(eye + 4, 0.0f32);
        self.put_f32(eye + 8, 0.0f32);
        self.put_f32(eye + 12, 1.0f32);
        if !(self.i32(data::waterEnabled) != 0) {
            return;
        }
        self.setBlendMode(1);
        self.sceGuDisable(0);
        self.sceGuEnable(1);
        self.sceGuDepthMask(1);
        self.sceGuDisable(5);
        self.sceGuDisable(10);
        self.sceGuEnable(7);
        self.sceGuTexWrap(0, 0);
        self.sceGuEnable(8);
        self.memset(world, 0, 64);
        self.put_f32(((world + field::Matrix_element) + 0) + 0, 1.0f32);
        self.put_f32(((world + field::Matrix_element) + 16) + 4, 1.0f32);
        self.put_f32(((world + field::Matrix_element) + 32) + 8, 1.0f32);
        self.put_f32(((world + field::Matrix_element) + 48) + 12, 1.0f32);
        self.sceGuSetMatrix(2, world);
        y = -60.0f32;
        range = 141.0f32 + self.f32(data::mapDrawDistance);
        range = range * range;
        self.put_f32(
            eye + field::Vec4_x,
            self.f32((self.i32(data::mapView) + field::ActorView_eye) + field::Vec4_x),
        );
        self.put_f32(
            eye + field::Vec4_z,
            self.f32((self.i32(data::mapView) + field::ActorView_eye) + field::Vec4_z),
        );
        self.bindTexture(self.i32(state + field::WaterTask_texture) + 587);
        self.sceGuTexOffset(
            self.f32(state + field::WaterTask_slowU),
            self.f32(state + field::WaterTask_slowV),
        );
        {
            i = 0;
            seen = 0;
        };
        'cycle1: while seen < self.i32(state + field::WaterTask_count) {
            if (self.i16(((state + field::WaterTask_tiles) + i * 8) + field::WaterTile_slot) as i32)
                == -1
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if i >= 2048 {
                break 'cycle1;
            }
            x = (200.0f32
                * ((self.u8(((state + field::WaterTask_tiles) + i * 8) + field::WaterTile_x) as u32)
                    as f32))
                - 100.0f32;
            z = -((200.0f32
                * ((self.u8(((state + field::WaterTask_tiles) + i * 8) + field::WaterTile_z) as u32)
                    as f32))
                - 100.0f32);
            self.put_f32(position + field::Vec4_x, x);
            self.put_f32(position + field::Vec4_z, -z);
            if self.distanceSquaredXYZ(position, eye) >= range {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            'cycle2: loop {
                self.sceGuTexOffset(
                    self.f32(state + field::WaterTask_slowU),
                    self.f32(state + field::WaterTask_slowV),
                );
                vertices = self.textureVertices();
                self.waterVertex(
                    {
                        let prior_value = vertices;
                        vertices = prior_value.wrapping_add(20);
                        prior_value
                    },
                    0,
                    0,
                    x,
                    y,
                    z,
                );
                self.waterVertex(
                    {
                        let prior_value = vertices;
                        vertices = prior_value.wrapping_add(20);
                        prior_value
                    },
                    0x8000,
                    0,
                    x + 200.0f32,
                    y,
                    z,
                );
                self.waterVertex(
                    {
                        let prior_value = vertices;
                        vertices = prior_value.wrapping_add(20);
                        prior_value
                    },
                    0,
                    0x8000,
                    x,
                    y,
                    z - 200.0f32,
                );
                self.waterVertex(
                    {
                        let prior_value = vertices;
                        vertices = prior_value.wrapping_add(20);
                        prior_value
                    },
                    0x8000,
                    0x8000,
                    x + 200.0f32,
                    y,
                    z - 200.0f32,
                );
                self.drawTextureQuad();
                if !(0 != 0) {
                    break 'cycle2;
                }
            }
            'cycle3: loop {
                self.sceGuTexOffset(
                    self.f32(state + field::WaterTask_fastU),
                    self.f32(state + field::WaterTask_fastV),
                );
                vertices2 = self.textureVertices();
                self.waterVertex(
                    {
                        let prior_value = vertices2;
                        vertices2 = prior_value.wrapping_add(20);
                        prior_value
                    },
                    0,
                    0,
                    x,
                    y + 1.0f32,
                    z,
                );
                self.waterVertex(
                    {
                        let prior_value = vertices2;
                        vertices2 = prior_value.wrapping_add(20);
                        prior_value
                    },
                    0x8000,
                    0,
                    x + 200.0f32,
                    y + 1.0f32,
                    z,
                );
                self.waterVertex(
                    {
                        let prior_value = vertices2;
                        vertices2 = prior_value.wrapping_add(20);
                        prior_value
                    },
                    0,
                    0x8000,
                    x,
                    y + 1.0f32,
                    z - 200.0f32,
                );
                self.waterVertex(
                    {
                        let prior_value = vertices2;
                        vertices2 = prior_value.wrapping_add(20);
                        prior_value
                    },
                    0x8000,
                    0x8000,
                    x + 200.0f32,
                    y + 1.0f32,
                    z - 200.0f32,
                );
                self.drawTextureQuad();
                if !(0 != 0) {
                    break 'cycle3;
                }
            }
            seen = seen.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        self.sceGuDisable(8);
        self.sceGuDisable(4);
        self.sceGuDisable(7);
        self.sceGuTexWrap(1, 1);
        self.sceGuTexOffset(0.0f32, 0.0f32);
    }
    pub(crate) fn drawWaterPreview(&self) {
        let mut x: f32 = 0.0f32;
        let mut y: f32 = 0.0f32;
        let mut z: f32 = 0.0f32;
        let mut vertices: i32 = 0;
        let mut vertices2: i32 = 0;
        let state: i32 = self.i32(data::water);
        if self.i32(data::water) != 0 {
            self.setBlendMode(1);
            self.sceGuDisable(0);
            self.sceGuEnable(1);
            self.sceGuDepthMask(1);
            self.sceGuDisable(10);
            self.sceGuTexWrap(0, 0);
            self.bindTexture(self.i32(state + field::WaterTask_texture) + 587);
            self.sceGuTexOffset(
                self.f32(state + field::WaterTask_slowU),
                self.f32(state + field::WaterTask_slowV),
            );
            x = -100.0f32;
            z = 100.0f32;
            y = -60.0f32;
            'cycle1: loop {
                self.sceGuTexOffset(
                    self.f32(state + field::WaterTask_slowU),
                    self.f32(state + field::WaterTask_slowV),
                );
                vertices = self.textureVertices();
                self.waterVertex(
                    {
                        let prior_value = vertices;
                        vertices = prior_value.wrapping_add(20);
                        prior_value
                    },
                    0,
                    0,
                    x,
                    y,
                    z,
                );
                self.waterVertex(
                    {
                        let prior_value = vertices;
                        vertices = prior_value.wrapping_add(20);
                        prior_value
                    },
                    0x8000,
                    0,
                    x + 200.0f32,
                    y,
                    z,
                );
                self.waterVertex(
                    {
                        let prior_value = vertices;
                        vertices = prior_value.wrapping_add(20);
                        prior_value
                    },
                    0,
                    0x8000,
                    x,
                    y,
                    z - 200.0f32,
                );
                self.waterVertex(
                    {
                        let prior_value = vertices;
                        vertices = prior_value.wrapping_add(20);
                        prior_value
                    },
                    0x8000,
                    0x8000,
                    x + 200.0f32,
                    y,
                    z - 200.0f32,
                );
                self.drawTextureQuad();
                if !(0 != 0) {
                    break 'cycle1;
                }
            }
            'cycle2: loop {
                self.sceGuTexOffset(
                    self.f32(state + field::WaterTask_fastU),
                    self.f32(state + field::WaterTask_fastV),
                );
                vertices2 = self.textureVertices();
                self.waterVertex(
                    {
                        let prior_value = vertices2;
                        vertices2 = prior_value.wrapping_add(20);
                        prior_value
                    },
                    0,
                    0,
                    x,
                    y + 1.0f32,
                    z,
                );
                self.waterVertex(
                    {
                        let prior_value = vertices2;
                        vertices2 = prior_value.wrapping_add(20);
                        prior_value
                    },
                    0x8000,
                    0,
                    x + 200.0f32,
                    y + 1.0f32,
                    z,
                );
                self.waterVertex(
                    {
                        let prior_value = vertices2;
                        vertices2 = prior_value.wrapping_add(20);
                        prior_value
                    },
                    0,
                    0x8000,
                    x,
                    y + 1.0f32,
                    z - 200.0f32,
                );
                self.waterVertex(
                    {
                        let prior_value = vertices2;
                        vertices2 = prior_value.wrapping_add(20);
                        prior_value
                    },
                    0x8000,
                    0x8000,
                    x + 200.0f32,
                    y + 1.0f32,
                    z - 200.0f32,
                );
                self.drawTextureQuad();
                if !(0 != 0) {
                    break 'cycle2;
                }
            }
            self.sceGuDisable(4);
            self.sceGuDisable(7);
            self.sceGuTexWrap(1, 1);
            self.sceGuTexOffset(0.0f32, 0.0f32);
        }
    }
}
