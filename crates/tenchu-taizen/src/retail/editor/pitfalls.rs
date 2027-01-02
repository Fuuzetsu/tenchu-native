use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn availablePitfallSlots(&self) -> i32 {
        32 - self.i32(data::activePitfalls)
    }
    pub(crate) fn startPitfalls(&self) {
        let mut pits: i32 = 0;
        let mut x: i32 = 0;
        let mut layer: i32 = 0;
        let mut z: i32 = 0;
        let mut i: i32 = 0;
        let mut tile: i32 = 0;
        let mut info: i32 = 0;
        if self.i32(data::pitfallTask) != 0 {
            return;
        }
        pits = self.put_i32(
            data::pitfallTask,
            self.createTask(
                data::updatePitfalls,
                7000,
                3664,
                1,
                17,
                data::pitfallName,
                data::cleanupPitfalls,
                data::cleanupPitfalls,
                0,
            ),
        );
        self.put_i32(data::activePitfalls, 0);
        self.put_i32(pits + field::PitfallTask_reserved44, 0);
        i = 0;
        'cycle1: while i < 32 {
            self.put_i16(
                ((pits + field::PitfallTask_pits) + i * 112) + field::Pitfall_tile,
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
                        + self.tileIndex(layer, z, x) * 44;
                    info = self.i32(data::tileInfo)
                        + (self.u8(tile + field::MapTile_type) as i32) * 16;
                    if ((self.u32(info + field::TileInfo_flags) & 32) != 0)
                        && ((self.i8(info + field::TileInfo_faceMode) as i32) == 1)
                    {
                        self.addPitfall(
                            layer as u32,
                            z as u32,
                            x as u32,
                            self.i8(tile + field::MapTile_rotation) as u8,
                            self.i8(info + field::TileInfo_doorType) as i32,
                        );
                    }
                    x = x.wrapping_add(1);
                }
                z = z.wrapping_add(1);
            }
            layer = layer.wrapping_add(1);
        }
    }
    pub(crate) fn cleanupPitfalls(&self, task: i32) -> i32 {
        self.stopPitfalls();
        1
    }
    pub(crate) fn stopPitfalls(&self) {
        let mut i: i32 = 0;
        let mut pit: i32 = 0;
        let pits: i32 = self.i32(data::pitfallTask);
        if !(self.i32(data::pitfallTask) != 0) {
            return;
        }
        i = 0;
        'cycle1: while i < 32 {
            pit = (pits + field::PitfallTask_pits) + i * 112;
            if (self.i16(pit + field::Pitfall_tile) as i32) != -1 {
                self.removeTileObjects(
                    self.u8(pit + field::Pitfall_layer) as i32,
                    self.u8(pit + field::Pitfall_z) as i32,
                    self.u8(pit + field::Pitfall_x) as i32,
                );
            }
            i = i.wrapping_add(1);
        }
        if self.i32(data::pitfallTask) != 0 {
            self.endTask(self.i32(data::pitfallTask) + field::PitfallTask_task);
        }
        self.put_i32(data::pitfallTask, 0);
    }
    pub(crate) fn updatePitfalls(&self, task: i32) {
        let locals = self.locals(16);
        let mut pits: i32 = 0;
        let mut pit: i32 = 0;
        let mut i: i32 = 0;
        let mut processed: i32 = 0;
        let mut changed: i8 = 0;
        let position = locals.at(0);
        let mut tile: i32 = 0;
        let mut matrix: i32 = 0;
        let mut source: i32 = 0;
        let mut translation: i32 = 0;
        let mut angle: f32 = 0.0f32;
        pits = task;
        {
            i = 0;
            processed = 0;
        };
        'cycle1: while processed < self.i32(data::activePitfalls) {
            pit = (pits + field::PitfallTask_pits) + i * 112;
            if (self.i16(pit + field::Pitfall_tile) as i32) == -1 {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if i > (32 - 1) {
                break 'cycle1;
            }
            changed = 0;
            match self.i32(pit + field::Pitfall_step) {
                0 => {
                    self.put_i8(pit + field::Pitfall_delay, 0);
                    self.put_i32(pit + field::Pitfall_step, 1);
                }
                1 => {
                    if self.cellHasSurface(
                        (self.u8(pit + field::Pitfall_x) as i32)
                            + ((self.u8(pit + field::Pitfall_z) as i32)
                                * (self.u8(data::stageMap + field::MapData_width) as i32)),
                        self.u8(pit + field::Pitfall_layer) as i32,
                        2,
                    ) != 0
                    {
                        self.clearBytes(position, 16);
                        self.put_f32(
                            position + field::Vec4_x,
                            200.0f32 * ((self.u8(pit + field::Pitfall_x) as u32) as f32),
                        );
                        self.put_f32(
                            position + field::Vec4_z,
                            200.0f32 * ((self.u8(pit + field::Pitfall_z) as u32) as f32),
                        );
                        self.createEffect(10, position, 0, 0, 0);
                        self.playSound(1009, 4095, 4095);
                        self.put_i32(pit + field::Pitfall_step, 2);
                        self.put_i32(data::pitfallTriggered, 1);
                    }
                }
                2 => {
                    if self.cellHasSurface(
                        (self.u8(pit + field::Pitfall_x) as i32)
                            + ((self.u8(pit + field::Pitfall_z) as i32)
                                * (self.u8(data::stageMap + field::MapData_width) as i32)),
                        self.u8(pit + field::Pitfall_layer) as i32,
                        4,
                    ) != 0
                    {
                        self.playSound(1013, 4095, 4095);
                        self.put_i32(pit + field::Pitfall_step, 3);
                        self.put_i32(data::pitfallTriggered, 0);
                    }
                }
                3 => {
                    {
                        let place = (pit + field::Pitfall_offset) + field::Vec4_y;
                        self.put_f32(place, self.f32(place) - 20.0f32);
                    };
                    changed = ((changed as i32) | 1) as i8;
                    if self.cellHasSurface(
                        (self.u8(pit + field::Pitfall_x) as i32)
                            + ((self.u8(pit + field::Pitfall_z) as i32)
                                * (self.u8(data::stageMap + field::MapData_width) as i32)),
                        self.u8(pit + field::Pitfall_layer) as i32,
                        8,
                    ) != 0
                    {
                        self.put_i32(pit + field::Pitfall_step, 4);
                    }
                }
                4 => {}
                5 => {
                    changed = ((changed as i32) | 1) as i8;
                    self.put_i8(
                        pit + field::Pitfall_delay,
                        self.i8(pit + field::Pitfall_delay).wrapping_add(1),
                    );
                    if (self.i8(pit + field::Pitfall_delay) as i32) >= 2 {
                        self.put_i32(pit + field::Pitfall_step, 0);
                    }
                }
                _ => {}
            }
            tile = (self.i32(data::mapData) + field::MapData_tiles)
                + (self.i16(pit + field::Pitfall_tile) as i32) * 44;
            if (self.i8(pit + field::Pitfall_rotation) as i32)
                != (self.i8(tile + field::MapTile_rotation) as i32)
            {
                self.put_i8(
                    pit + field::Pitfall_rotation,
                    self.i8(tile + field::MapTile_rotation),
                );
                changed = ((changed as i32) | 1) as i8;
            }
            self.defaultMatrix(pit + field::Pitfall_matrix);
            translation = ((pit + field::Pitfall_matrix) + field::Matrix_column) + 48;
            self.accumulateVector(translation, pit + field::Pitfall_offset);
            angle = 0.01745329238474369f32
                * (((self.i8(pit + field::Pitfall_rotation) as i32) * 90) as f32);
            matrix = pit + field::Pitfall_matrix;
            source = pit + field::Pitfall_matrix;
            self.rotateMatrixY(matrix, source, angle);
            if changed != 0 {
                self.rotateTileObject(
                    self.u8(pit + field::Pitfall_layer) as i32,
                    self.u8(pit + field::Pitfall_z) as i32,
                    self.u8(pit + field::Pitfall_x) as i32,
                    0,
                );
            }
            processed = processed.wrapping_add(1);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn addPitfall(&self, layer: u32, z: u32, x: u32, rotation: u8, type_: i32) -> i32 {
        let mut pit: i32 = 0;
        let mut slot: i32 = 0;
        let mut matrix: i32 = 0;
        let mut source: i32 = 0;
        let mut translation: i32 = 0;
        let mut angle: f32 = 0.0f32;
        let pits: i32 = self.i32(data::pitfallTask);
        if !(self.i32(data::pitfallTask) != 0) {
            return 0;
        }
        if self.i32(data::activePitfalls) >= 32 {
            return 0;
        }
        slot = self.freePitfallSlot(layer as i32, z as i32, x as i32);
        if slot == -1 {
            return 0;
        }
        if self.placeSingleObject(layer as i32, z as i32, x as i32, type_ as u32, 0, 0) != 2 {
            return 0;
        }
        pit = (pits + field::PitfallTask_pits) + slot * 112;
        self.put_i32(pit + field::Pitfall_step, 0);
        self.put_i16(
            pit + field::Pitfall_tile,
            self.tileIndex(layer as i32, z as i32, x as i32) as i16,
        );
        self.put_u8(pit + field::Pitfall_layer, layer as u8);
        self.put_u8(pit + field::Pitfall_z, z as u8);
        self.put_u8(pit + field::Pitfall_x, x as u8);
        self.put_i8(pit + field::Pitfall_rotation, rotation as i8);
        self.put_f32((pit + field::Pitfall_base) + field::Vec4_x, 0.0f32);
        self.put_f32((pit + field::Pitfall_base) + field::Vec4_y, 0.0f32);
        self.put_f32((pit + field::Pitfall_base) + field::Vec4_z, 0.0f32);
        self.put_f32((pit + field::Pitfall_base) + field::Vec4_w, 0.0f32);
        self.storeVector(pit + field::Pitfall_offset, pit + field::Pitfall_base);
        self.put_i32(pit + field::Pitfall_step, 0);
        self.defaultMatrix(pit + field::Pitfall_matrix);
        translation = ((pit + field::Pitfall_matrix) + field::Matrix_column) + 48;
        self.accumulateVector(translation, pit + field::Pitfall_offset);
        angle = 0.01745329238474369f32
            * (((self.i8(pit + field::Pitfall_rotation) as i32) * 90) as f32);
        matrix = pit + field::Pitfall_matrix;
        source = pit + field::Pitfall_matrix;
        self.rotateMatrixY(matrix, source, angle);
        self.setTileObjectMatrix(
            layer as i32,
            z as i32,
            x as i32,
            0,
            pit + field::Pitfall_matrix,
        );
        self.put_i32(
            data::activePitfalls,
            self.i32(data::activePitfalls).wrapping_add(1),
        );
        1
    }
    pub(crate) fn removePitfall(&self, layer: i32, z: i32, x: i32) -> i32 {
        let mut pit: i32 = 0;
        let mut i: i32 = 0;
        let mut processed: i32 = 0;
        let pits: i32 = self.i32(data::pitfallTask);
        let tile: i32 = self.tileIndex(layer, z, x);
        {
            i = 0;
            processed = 0;
        };
        'cycle1: while processed < self.i32(data::activePitfalls) {
            if i > (32 - 1) {
                break 'cycle1;
            }
            pit = (pits + field::PitfallTask_pits) + i * 112;
            if (self.i16(pit + field::Pitfall_tile) as i32) == tile {
                self.put_i16(pit + field::Pitfall_tile, -1);
                self.removeTileObjects(layer, z, x);
                self.put_i32(
                    data::activePitfalls,
                    self.i32(data::activePitfalls).wrapping_sub(1),
                );
                return 1;
            }
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn canAddPitfall(&self) -> i32 {
        if !(self.i32(data::pitfallTask) != 0) {
            return 1;
        }
        (self.i32(data::activePitfalls) < 32) as i32
    }
    pub(crate) fn freePitfallSlot(&self, layer: i32, z: i32, x: i32) -> i32 {
        let mut i: i32 = 0;
        let mut slot: i32 = 0;
        let pits: i32 = self.i32(data::pitfallTask);
        let tile: i32 = self.tileIndex(layer, z, x);
        if !(self.i32(data::pitfallTask) != 0) {
            return -1;
        }
        slot = -1;
        i = 0;
        'cycle1: while i < 32 {
            if (self.i16(((pits + field::PitfallTask_pits) + i * 112) + field::Pitfall_tile) as i32)
                == -1
            {
                return i;
            }
            if (slot == -1)
                && ((self.i16(((pits + field::PitfallTask_pits) + i * 112) + field::Pitfall_tile)
                    as i32)
                    == -1)
            {
                slot = i;
            }
            i = i.wrapping_add(1);
        }
        slot
    }
    pub(crate) fn resetPitfalls(&self) {
        let mut i: i32 = 0;
        let mut processed: i32 = 0;
        let mut pit: i32 = 0;
        let mut matrix: i32 = 0;
        let mut source: i32 = 0;
        let mut translation: i32 = 0;
        let mut angle: f32 = 0.0f32;
        let pits: i32 = self.i32(data::pitfallTask);
        {
            i = 0;
            processed = 0;
        };
        'cycle1: while processed < self.i32(data::activePitfalls) {
            pit = (pits + field::PitfallTask_pits) + i * 112;
            if (self.i16(pit + field::Pitfall_tile) as i32) == -1 {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if i > (32 - 1) {
                break 'cycle1;
            }
            self.storeVector(pit + field::Pitfall_offset, pit + field::Pitfall_base);
            self.put_i32(pit + field::Pitfall_step, 5);
            self.defaultMatrix(pit + field::Pitfall_matrix);
            translation = ((pit + field::Pitfall_matrix) + field::Matrix_column) + 48;
            self.accumulateVector(translation, pit + field::Pitfall_offset);
            angle = self.i8(pit + field::Pitfall_rotation) as f32;
            matrix = pit + field::Pitfall_matrix;
            source = pit + field::Pitfall_matrix;
            self.rotateMatrixY(matrix, source, angle);
            self.rotateTileObject(
                self.u8(pit + field::Pitfall_layer) as i32,
                self.u8(pit + field::Pitfall_z) as i32,
                self.u8(pit + field::Pitfall_x) as i32,
                0,
            );
            processed = processed.wrapping_add(1);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn drawPitfall(&self, id: i32) {
        let mut model: i32 = 0;
        let mut batch: i32 = 0;
        let mut i: i32 = 0;
        let mut vertices: i32 = 0;
        if !(self.i32(data::pitfallTask) != 0) {
            return;
        }
        model = self.i32(data::tileModels) + id * 12;
        batch = self.i32(model + field::TileModel_batches);
        i = 0;
        'cycle1: while i < 6 {
            if (self.u16(batch + field::DrawBatch_count) as i32) != 0 {
                self.bindTexture((self.u8(batch + field::DrawBatch_texture) as i32) + 587);
                vertices = self.i32(batch + field::DrawBatch_data);
                vertices = vertices + 16;
                self.sceGuDrawArray(
                    3,
                    449,
                    self.u16(batch + field::DrawBatch_count) as i32,
                    0,
                    vertices,
                );
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = batch;
                    batch = prior_value.wrapping_add(8);
                }
            };
        }
    }
}
