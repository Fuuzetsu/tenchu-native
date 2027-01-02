use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn prepareMeshLayout(&self) {
        let locals = self.locals(304);
        let origin = locals.at(0);
        let far = locals.at(16);
        let size = locals.at(32);
        let mut tile: i32 = 0;
        let mut info: i32 = 0;
        let mut extra: i32 = 0;
        let mut model: i32 = 0;
        let mut count: i32 = 0;
        let mut height: i32 = 0;
        let mut x: i32 = 0;
        let mut block: i32 = 0;
        let mut i: i32 = 0;
        let mut z: i32 = 0;
        let mut layer: i32 = 0;
        let mut ceiling: f32 = 0.0f32;
        let mut face: i32 = 0;
        let rotation = locals.at(48);
        let min = locals.at(112);
        let max = locals.at(128);
        let start = locals.at(144);
        let end = locals.at(160);
        let mut object: i32 = 0;
        let rotation2 = locals.at(176);
        let min2 = locals.at(240);
        let max2 = locals.at(256);
        let start2 = locals.at(272);
        let end2 = locals.at(288);
        let mut row: i32 = 0;
        let mut col: i32 = 0;
        let mut part: i32 = 0;
        let mut width: i32 = 0;
        let mut depth: i32 = 0;
        let mut left: i32 = 0;
        let mut top: i32 = 0;
        let mut midX: i32 = 0;
        let mut midZ: i32 = 0;
        let mut entry: i32 = 0;
        let mut offset: i32 = 0;
        extra = 0;
        self.put_f32(origin + field::Vec4_x, -200.0f32);
        self.put_f32(origin + field::Vec4_z, 200.0f32);
        self.put_f32(far + field::Vec4_x, 200.0f32);
        self.put_f32(far + field::Vec4_z, -200.0f32);
        self.put_f32(origin + field::Vec4_w, 0.0f32);
        self.put_f32(far + field::Vec4_w, 0.0f32);
        layer = 0;
        'cycle1: while layer < (self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) {
            self.put_i32(
                (self.i32(data::meshLayout) + layer * 8) + field::MeshLayer_index,
                layer,
            );
            z = 0;
            'cycle2: while z < (self.u8(self.i32(data::mapData) + field::MapData_depth) as i32) {
                x = 0;
                'cycle3: while x < (self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                {
                    block = self
                        .i32((self.i32(data::meshLayout) + layer * 8) + field::MeshLayer_blocks)
                        + (x + (z
                            * (self.u8(self.i32(data::mapData) + field::MapData_width) as i32)))
                            * 64;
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
                    height = self.i32(data::tileHeights)
                        + (self.u8(tile + field::MapTile_model) as i32) * 8;
                    if (self.i8(info + field::TileInfo_faceGroup) as i32) == 42 {
                        self.put_i32(block + field::MeshBlock_shape, 1);
                    } else if (((((((self.i8(info + field::TileInfo_faceGroup) as i32) == 2)
                        || ((self.i8(info + field::TileInfo_faceGroup) as i32) == 6))
                        || ((self.i8(info + field::TileInfo_faceGroup) as i32) == 21))
                        || ((self.i8(info + field::TileInfo_faceGroup) as i32) == 25))
                        || ((self.i8(info + field::TileInfo_faceGroup) as i32) == 30))
                        || ((self.i8(info + field::TileInfo_faceGroup) as i32) == 34))
                        || ((self.i8(info + field::TileInfo_faceGroup) as i32) == 38)
                    {
                        self.put_i32(
                            block + field::MeshBlock_shape,
                            (self.i8(info + field::TileInfo_faceGroup) as i32)
                                + (self.i8(tile + field::MapTile_rotation) as i32),
                        );
                    } else {
                        self.put_i32(
                            block + field::MeshBlock_shape,
                            self.i8(info + field::TileInfo_faceGroup) as i32,
                        );
                    }
                    self.put_f32(origin + field::Vec4_x, (200.0f32 * (x as f32)) - 100.0f32);
                    self.put_f32(far + field::Vec4_x, (200.0f32 * (x as f32)) + 100.0f32);
                    self.put_f32(origin + field::Vec4_z, (200.0f32 * (z as f32)) - 100.0f32);
                    self.put_f32(far + field::Vec4_z, (200.0f32 * (z as f32)) + 100.0f32);
                    if (self.i8(height + field::TileHeight_level) as i32) < 0 {
                        self.put_f32(
                            origin + field::Vec4_y,
                            -(100.0f32
                                * (((self.i8(info + field::TileInfo_lowerBase) as i32)
                                    + (self.i8(height + field::TileHeight_level) as i32))
                                    as f32)),
                        );
                        self.put_f32(
                            far + field::Vec4_y,
                            -(100.0f32
                                * ((self.i8(info + field::TileInfo_lowerBase) as i32) as f32)),
                        );
                    } else {
                        self.put_f32(
                            origin + field::Vec4_y,
                            -(100.0f32
                                * ((self.i8(info + field::TileInfo_upperBase) as i32) as f32)),
                        );
                        if (self.i8(info + field::TileInfo_faceGroup) as i32) == 13 {
                            self.put_f32(
                                far + field::Vec4_y,
                                -(100.0f32
                                    * (((self.i8(info + field::TileInfo_upperBase) as i32) + 2)
                                        as f32)),
                            );
                        } else {
                            self.put_f32(
                                far + field::Vec4_y,
                                -((100.0f32
                                    * (((self.i8(info + field::TileInfo_upperBase) as i32)
                                        + (self.i8(height + field::TileHeight_level) as i32))
                                        as f32))
                                    - ((self.i16(
                                        (data::stageMap + field::MapData_layerHeights) + layer * 2,
                                    ) as i32) as f32)),
                            );
                        }
                    }
                    self.memcpy(block + field::MeshBlock_origin, origin, 16);
                    self.subtractVector(size, far, origin);
                    self.memcpy(block + field::MeshBlock_size, size, 16);
                    i = 0;
                    'cycle4: while i < 4 {
                        face = if layer == 0 {
                            i
                        } else if ((i + 2) - (self.i8(tile + field::MapTile_rotation) as i32)) < 0 {
                            ((i + 2) - (self.i8(tile + field::MapTile_rotation) as i32)) + 4
                        } else if ((i + 2) - (self.i8(tile + field::MapTile_rotation) as i32)) > 3 {
                            ((i + 2) - (self.i8(tile + field::MapTile_rotation) as i32)) - 4
                        } else {
                            (i + 2) - (self.i8(tile + field::MapTile_rotation) as i32)
                        };
                        if ((self.i8(tile + field::MapTile_visibleFaces) as i32)
                            & (1 as i32).wrapping_shl(face as u32))
                            != 0
                        {
                            if !(((self.i8((tile + field::MapTile_side) + i) as i32) & 64) != 0) {
                                if ((self.i8(tile + field::MapTile_height) as i32) < 0)
                                    && (((self.i8((tile + field::MapTile_side) + i) as i32) & 63)
                                        != 0)
                                {
                                    if ((self.i8(height + field::TileHeight_level) as i32)
                                        + ((self.i8((tile + field::MapTile_side) + i) as i32) & 63))
                                        == -4
                                    {
                                        self.put_f32(
                                            (block + field::MeshBlock_height) + i * 4,
                                            -(100.0f32
                                                * ((((self.i8((tile + field::MapTile_side) + i)
                                                    as i32)
                                                    & 63)
                                                    + 1)
                                                    as f32)),
                                        );
                                    } else {
                                        self.put_f32(
                                            (block + field::MeshBlock_height) + i * 4,
                                            -(100.0f32
                                                * (((self.i8((tile + field::MapTile_side) + i)
                                                    as i32)
                                                    & 63)
                                                    as f32)),
                                        );
                                    }
                                } else {
                                    self.put_f32(
                                        (block + field::MeshBlock_height) + i * 4,
                                        self.f32(size + field::Vec4_y),
                                    );
                                }
                            } else {
                                self.put_f32((block + field::MeshBlock_height) + i * 4, 0.0f32);
                            }
                        } else {
                            self.put_f32((block + field::MeshBlock_height) + i * 4, 0.0f32);
                        }
                        if ((self.u8(tile + field::MapTile_joinedSides) as i32)
                            & (1 as i32).wrapping_shl(face as u32))
                            != 0
                        {
                            {
                                let place = (block + field::MeshBlock_height) + i * 4;
                                self.put_f32(place, self.f32(place) + 10000.0f32);
                            };
                        }
                        i = i.wrapping_add(1);
                    }
                    self.put_i32(block + field::MeshBlock_flags, 0);
                    {
                        let place = block + field::MeshBlock_flags;
                        self.put_i32(
                            place,
                            self.i32(place)
                                | (self.i8(info + field::TileInfo_surfaceMode) as i32)
                                    .wrapping_shl(8),
                        );
                    };
                    {
                        let place = block + field::MeshBlock_flags;
                        self.put_i32(
                            place,
                            self.i32(place)
                                | (self.i8(info + field::TileInfo_faceMode) as i32)
                                    .wrapping_shl(12),
                        );
                    };
                    {
                        let place = block + field::MeshBlock_flags;
                        self.put_i32(
                            place,
                            self.i32(place)
                                | (self.u8(info + field::TileInfo_material) as i32)
                                    .wrapping_shl(24),
                        );
                    };
                    if (self.u32(info + field::TileInfo_flags) & 16) != 0 {
                        'cycle5: loop {
                            block = self.i32(
                                (self.i32(data::meshLayout)
                                    + (if (self.i8(data::currentStage + field::MissionStage_mapMode)
                                        as i32)
                                        == 12
                                    {
                                        self.u8(data::stageMap + field::MapData_layers) as i32
                                    } else {
                                        (self.u8(data::stageMap + field::MapData_layers) as i32) + 1
                                    }) * 8)
                                    + field::MeshLayer_blocks,
                            ) + extra * 64;
                            self.put_i32(block + field::MeshBlock_shape, 20);
                            self.put_f32(min + field::Vec4_x, -100.0f32);
                            self.put_f32(min + field::Vec4_y, 0.0f32);
                            self.put_f32(min + field::Vec4_z, -2.0f32);
                            self.put_f32(min + field::Vec4_w, 0.0f32);
                            self.put_f32(max + field::Vec4_x, 0.0f32);
                            self.put_f32(max + field::Vec4_y, 0.0f32);
                            self.put_f32(max + field::Vec4_z, 2.0f32);
                            self.put_f32(max + field::Vec4_w, 0.0f32);
                            'cycle6: loop {
                                self.rotateMatrixY(
                                    rotation,
                                    data::identityMatrix,
                                    (3.1415927410125732f32
                                        * (((self.i8(tile + field::MapTile_rotation) as i32) * -90)
                                            as f32))
                                        / 180.0f32,
                                );
                                self.loadTransform(rotation);
                                self.transformVector(start, min);
                                self.transformVector(end, max);
                                self.minVector(min, start, end);
                                self.maxVector(max, start, end);
                                if !(0 != 0) {
                                    break 'cycle6;
                                }
                            }
                            {
                                let place = min + field::Vec4_x;
                                self.put_f32(place, self.f32(place) + (200.0f32 * (x as f32)));
                            };
                            {
                                let place = max + field::Vec4_x;
                                self.put_f32(place, self.f32(place) + (200.0f32 * (x as f32)));
                            };
                            {
                                let place = min + field::Vec4_z;
                                self.put_f32(place, self.f32(place) + (200.0f32 * (z as f32)));
                            };
                            {
                                let place = max + field::Vec4_z;
                                self.put_f32(place, self.f32(place) + (200.0f32 * (z as f32)));
                            };
                            if layer == 1 {
                                self.put_f32(min + field::Vec4_y, -300.0f32);
                                self.put_f32(max + field::Vec4_y, -100.0f32);
                            } else {
                                self.put_f32(min + field::Vec4_y, -800.0f32);
                                self.put_f32(max + field::Vec4_y, -600.0f32);
                            }
                            'cycle7: loop {
                                self.memcpy(block + field::MeshBlock_origin, min, 16);
                                self.subtractVector(size, max, min);
                                self.memcpy(block + field::MeshBlock_size, size, 16);
                                self.put_f32(
                                    (block + field::MeshBlock_height) + 0,
                                    self.f32(size + field::Vec4_y),
                                );
                                self.put_f32(
                                    (block + field::MeshBlock_height) + 4,
                                    self.f32(size + field::Vec4_y),
                                );
                                self.put_f32(
                                    (block + field::MeshBlock_height) + 8,
                                    self.f32(size + field::Vec4_y),
                                );
                                self.put_f32(
                                    (block + field::MeshBlock_height) + 12,
                                    self.f32(size + field::Vec4_y),
                                );
                                if !(0 != 0) {
                                    break 'cycle7;
                                }
                            }
                            self.put_i32(block + field::MeshBlock_flags, 128);
                            extra = extra.wrapping_add(1);
                            if !(0 != 0) {
                                break 'cycle5;
                            }
                        }
                        'cycle8: loop {
                            block = self.i32(
                                (self.i32(data::meshLayout)
                                    + (if (self.i8(data::currentStage + field::MissionStage_mapMode)
                                        as i32)
                                        == 12
                                    {
                                        self.u8(data::stageMap + field::MapData_layers) as i32
                                    } else {
                                        (self.u8(data::stageMap + field::MapData_layers) as i32) + 1
                                    }) * 8)
                                    + field::MeshLayer_blocks,
                            ) + extra * 64;
                            self.put_i32(block + field::MeshBlock_shape, 20);
                            self.put_f32(min + field::Vec4_x, 0.0f32);
                            self.put_f32(min + field::Vec4_y, 0.0f32);
                            self.put_f32(min + field::Vec4_z, -2.0f32);
                            self.put_f32(min + field::Vec4_w, 0.0f32);
                            self.put_f32(max + field::Vec4_x, 100.0f32);
                            self.put_f32(max + field::Vec4_y, 0.0f32);
                            self.put_f32(max + field::Vec4_z, 2.0f32);
                            self.put_f32(max + field::Vec4_w, 0.0f32);
                            'cycle9: loop {
                                self.rotateMatrixY(
                                    rotation,
                                    data::identityMatrix,
                                    (3.1415927410125732f32
                                        * (((self.i8(tile + field::MapTile_rotation) as i32) * -90)
                                            as f32))
                                        / 180.0f32,
                                );
                                self.loadTransform(rotation);
                                self.transformVector(start, min);
                                self.transformVector(end, max);
                                self.minVector(min, start, end);
                                self.maxVector(max, start, end);
                                if !(0 != 0) {
                                    break 'cycle9;
                                }
                            }
                            {
                                let place = min + field::Vec4_x;
                                self.put_f32(place, self.f32(place) + (200.0f32 * (x as f32)));
                            };
                            {
                                let place = max + field::Vec4_x;
                                self.put_f32(place, self.f32(place) + (200.0f32 * (x as f32)));
                            };
                            {
                                let place = min + field::Vec4_z;
                                self.put_f32(place, self.f32(place) + (200.0f32 * (z as f32)));
                            };
                            {
                                let place = max + field::Vec4_z;
                                self.put_f32(place, self.f32(place) + (200.0f32 * (z as f32)));
                            };
                            if layer == 1 {
                                self.put_f32(min + field::Vec4_y, -300.0f32);
                                self.put_f32(max + field::Vec4_y, -100.0f32);
                            } else {
                                self.put_f32(min + field::Vec4_y, -800.0f32);
                                self.put_f32(max + field::Vec4_y, -600.0f32);
                            }
                            'cycle10: loop {
                                self.memcpy(block + field::MeshBlock_origin, min, 16);
                                self.subtractVector(size, max, min);
                                self.memcpy(block + field::MeshBlock_size, size, 16);
                                self.put_f32(
                                    (block + field::MeshBlock_height) + 0,
                                    self.f32(size + field::Vec4_y),
                                );
                                self.put_f32(
                                    (block + field::MeshBlock_height) + 4,
                                    self.f32(size + field::Vec4_y),
                                );
                                self.put_f32(
                                    (block + field::MeshBlock_height) + 8,
                                    self.f32(size + field::Vec4_y),
                                );
                                self.put_f32(
                                    (block + field::MeshBlock_height) + 12,
                                    self.f32(size + field::Vec4_y),
                                );
                                if !(0 != 0) {
                                    break 'cycle10;
                                }
                            }
                            self.put_i32(block + field::MeshBlock_flags, 128);
                            extra = extra.wrapping_add(1);
                            if !(0 != 0) {
                                break 'cycle8;
                            }
                        }
                    }
                    x = x.wrapping_add(1);
                }
                z = z.wrapping_add(1);
            }
            layer = layer.wrapping_add(1);
        }
        if (((((self.i8(data::currentStage + field::MissionStage_mapMode) as i32) == 5)
            || ((self.i8(data::currentStage + field::MissionStage_mapMode) as i32) == 6))
            || ((self.i8(data::currentStage + field::MissionStage_mapMode) as i32) == 7))
            || ((self.i8(data::currentStage + field::MissionStage_mapMode) as i32) == 8))
            || ((self.i8(data::currentStage + field::MissionStage_mapMode) as i32) == 9)
        {
            ceiling = -2000.0f32;
        } else {
            ceiling = -1000.0f32
        }
        if (self.i8(data::currentStage + field::MissionStage_mapMode) as i32) != 12 {
            self.put_i32(
                (self.i32(data::meshLayout) + layer * 8) + field::MeshLayer_index,
                layer,
            );
            z = 0;
            'cycle11: while z < (self.u8(self.i32(data::mapData) + field::MapData_depth) as i32) {
                x = 0;
                'cycle12: while x < (self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                {
                    block = self
                        .i32((self.i32(data::meshLayout) + layer * 8) + field::MeshLayer_blocks)
                        + (x + (z
                            * (self.u8(self.i32(data::mapData) + field::MapData_width) as i32)))
                            * 64;
                    self.memset(block, 0, (2 as u32).wrapping_mul(4));
                    if ((self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) >= 3)
                        && (self.u8(((self.i32(data::mapData) + field::MapData_tiles)
                            + ((x as u32).wrapping_add(
                                (self
                                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                                    .wrapping_mul(2) as u32)
                                    .wrapping_add(
                                        ((self.u8(self.i32(data::mapData) + field::MapData_width)
                                            as i32)
                                            * z) as u32,
                                    ),
                            ) as i32)
                                * 44)
                            + field::MapTile_type)
                            != 0)
                    {
                        self.put_i32(block + field::MeshBlock_shape, 10);
                    } else {
                        self.put_i32(block + field::MeshBlock_shape, 42);
                        self.put_f32(
                            (block + field::MeshBlock_origin) + field::Vec4_x,
                            (200.0f32 * (x as f32)) - 100.0f32,
                        );
                        self.put_f32((block + field::MeshBlock_origin) + field::Vec4_y, ceiling);
                        self.put_f32(
                            (block + field::MeshBlock_origin) + field::Vec4_z,
                            (200.0f32 * (z as f32)) - 100.0f32,
                        );
                        self.put_f32((block + field::MeshBlock_origin) + field::Vec4_w, 0.0f32);
                    }
                    x = x.wrapping_add(1);
                }
                z = z.wrapping_add(1);
            }
            layer = layer.wrapping_add(1);
        }
        {
            i = 0;
            count = 0;
        };
        'cycle13: while count < self.i32(self.i32(data::mapData) + field::MapData_extraCount) {
            if i >= 256 {
                break 'cycle13;
            }
            object = (self.i32(data::mapData) + field::MapData_objects) + i * 112;
            model =
                self.i32(data::objectInfo) + (self.u16(object + field::MapObject_type) as i32) * 48;
            tile = (self.i32(data::mapData) + field::MapData_tiles)
                + (self.i16(object + field::MapObject_tile) as i32) * 44;
            height =
                self.i32(data::tileHeights) + (self.u8(tile + field::MapTile_model) as i32) * 8;
            if !(self.u8(model + field::MapObjectInfo_part) != 0)
                && ((self.u32(model + field::MapObjectInfo_flags) & 0x80000000) != 0)
            {
                block = self
                    .i32((self.i32(data::meshLayout) + layer * 8) + field::MeshLayer_blocks)
                    + extra * 64;
                self.put_i32(block + field::MeshBlock_shape, 20);
                self.put_f32(
                    min2 + field::Vec4_x,
                    self.f32(model + field::MapObjectInfo_minX),
                );
                self.put_f32(
                    min2 + field::Vec4_y,
                    self.f32(model + field::MapObjectInfo_minY),
                );
                self.put_f32(
                    min2 + field::Vec4_z,
                    self.f32(model + field::MapObjectInfo_minZ),
                );
                self.put_f32(min2 + field::Vec4_w, 0.0f32);
                self.put_f32(
                    max2 + field::Vec4_x,
                    self.f32(model + field::MapObjectInfo_maxX),
                );
                self.put_f32(
                    max2 + field::Vec4_y,
                    self.f32(model + field::MapObjectInfo_maxY),
                );
                self.put_f32(
                    max2 + field::Vec4_z,
                    self.f32(model + field::MapObjectInfo_maxZ),
                );
                self.put_f32(max2 + field::Vec4_w, 0.0f32);
                'cycle14: loop {
                    self.rotateMatrixY(
                        rotation2,
                        data::identityMatrix,
                        (3.1415927410125732f32
                            * (((self.i8(object + field::MapObject_rotation) as i32) * -90)
                                as f32))
                            / 180.0f32,
                    );
                    self.loadTransform(rotation2);
                    self.transformVector(start2, min2);
                    self.transformVector(end2, max2);
                    self.minVector(min2, start2, end2);
                    self.maxVector(max2, start2, end2);
                    if !(0 != 0) {
                        break 'cycle14;
                    }
                }
                {
                    let place = min2 + field::Vec4_x;
                    self.put_f32(
                        place,
                        self.f32(place)
                            + (200.0f32 * ((self.u8(object + field::MapObject_x) as u32) as f32)),
                    );
                };
                {
                    let place = max2 + field::Vec4_x;
                    self.put_f32(
                        place,
                        self.f32(place)
                            + (200.0f32 * ((self.u8(object + field::MapObject_x) as u32) as f32)),
                    );
                };
                {
                    let place = min2 + field::Vec4_z;
                    self.put_f32(
                        place,
                        self.f32(place)
                            + (200.0f32 * ((self.u8(object + field::MapObject_z) as u32) as f32)),
                    );
                };
                {
                    let place = max2 + field::Vec4_z;
                    self.put_f32(
                        place,
                        self.f32(place)
                            + (200.0f32 * ((self.u8(object + field::MapObject_z) as u32) as f32)),
                    );
                };
                self.put_f32(
                    min2 + field::Vec4_y,
                    -(self.f32(min2 + field::Vec4_y)
                        + (((self.i16(
                            (data::stageMap + field::MapData_layerHeights)
                                + (self.u8(object + field::MapObject_layer) as i32) * 2,
                        ) as i32)
                            + (self.i16(height + field::TileHeight_height) as i32))
                            as f32)),
                );
                self.put_f32(
                    max2 + field::Vec4_y,
                    -(self.f32(max2 + field::Vec4_y)
                        + (((self.i16(
                            (data::stageMap + field::MapData_layerHeights)
                                + (self.u8(object + field::MapObject_layer) as i32) * 2,
                        ) as i32)
                            + (self.i16(height + field::TileHeight_height) as i32))
                            as f32)),
                );
                'cycle15: loop {
                    self.memcpy(block + field::MeshBlock_origin, min2, 16);
                    self.subtractVector(size, max2, min2);
                    self.memcpy(block + field::MeshBlock_size, size, 16);
                    self.put_f32(
                        (block + field::MeshBlock_height) + 0,
                        self.f32(size + field::Vec4_y),
                    );
                    self.put_f32(
                        (block + field::MeshBlock_height) + 4,
                        self.f32(size + field::Vec4_y),
                    );
                    self.put_f32(
                        (block + field::MeshBlock_height) + 8,
                        self.f32(size + field::Vec4_y),
                    );
                    self.put_f32(
                        (block + field::MeshBlock_height) + 12,
                        self.f32(size + field::Vec4_y),
                    );
                    if !(0 != 0) {
                        break 'cycle15;
                    }
                }
                self.put_i32(block + field::MeshBlock_flags, 0);
                if (self.u32(model + field::MapObjectInfo_flags) & 0x1000000) != 0 {
                    {
                        let place = block + field::MeshBlock_flags;
                        self.put_i32(place, self.i32(place) | 2);
                    };
                }
                if !((self.u32(model + field::MapObjectInfo_flags) & 0x2000000) != 0) {
                    {
                        let place = block + field::MeshBlock_flags;
                        self.put_i32(place, self.i32(place) | 1);
                    };
                }
                if !((self.u32(model + field::MapObjectInfo_flags) & 0x4000000) != 0) {
                    {
                        let place = block + field::MeshBlock_flags;
                        self.put_i32(place, self.i32(place) | 16);
                    };
                }
                count = count.wrapping_add(1);
                extra = extra.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        {
            i = 0;
            count = 0;
        };
        'cycle16: while count < self.i32(self.i32(data::mapData) + field::MapData_objectCount) {
            if i >= 256 {
                break 'cycle16;
            }
            object = (self.i32(data::mapData) + field::MapData_objects) + i * 112;
            model =
                self.i32(data::objectInfo) + (self.u16(object + field::MapObject_type) as i32) * 48;
            tile = (self.i32(data::mapData) + field::MapData_tiles)
                + (self.i16(object + field::MapObject_tile) as i32) * 44;
            height =
                self.i32(data::tileHeights) + (self.u8(tile + field::MapTile_model) as i32) * 8;
            if !(self.u8(model + field::MapObjectInfo_part) != 0) {
                i = i.wrapping_add(1);
                continue 'cycle16;
            }
            part = (self.u8(model + field::MapObjectInfo_part) as i32) - 1;
            if (self.i8(model + field::MapObjectInfo_parts) as i32) == 1 {
                entry = self.i32(data::meshParts) + {
                    let prior_value = count;
                    count = prior_value.wrapping_add(1);
                    prior_value
                } * 32;
                self.put_f32((entry + field::MeshPart_position) + field::Vec4_w, 0.0f32);
                self.put_f32(
                    (entry + field::MeshPart_position) + field::Vec4_x,
                    200.0f32 * ((self.u8(object + field::MapObject_x) as u32) as f32),
                );
                self.put_f32(
                    (entry + field::MeshPart_position) + field::Vec4_z,
                    200.0f32 * ((self.u8(object + field::MapObject_z) as u32) as f32),
                );
                self.put_f32(
                    (entry + field::MeshPart_position) + field::Vec4_y,
                    (-((self.i16(
                        (data::stageMap + field::MapData_layerHeights)
                            + (self.u8(object + field::MapObject_layer) as i32) * 2,
                    ) as i32)
                        + (self.i16(height + field::TileHeight_height) as i32)))
                        as f32,
                );
                self.put_i32(
                    entry + field::MeshPart_rotation,
                    self.i8(object + field::MapObject_rotation) as i32,
                );
                offset = self
                    .i32((self.i32(data::extraTileRanges) + part * 8) + field::ModelEntry_offset);
                self.put_i32(
                    entry + field::MeshPart_data,
                    self.i32(data::extraData) + offset,
                );
            } else {
                width = self.f32((model + 8) + field::MapObjectInfo_width) as i32;
                depth = self.f32((model + 8) + field::MapObjectInfo_depth) as i32;
                midX = if (width % 2) == 1 {
                    width / 2
                } else {
                    (width / 2) - 1
                };
                midZ = depth / 2;
                if (self.i8(object + field::MapObject_rotation) as i32) == 0 {
                    left = (self.u8(object + field::MapObject_x) as i32) - midX;
                    top = (self.u8(object + field::MapObject_z) as i32) - midZ;
                    row = (top + depth) - 1;
                    'cycle17: while row >= top {
                        col = left;
                        'cycle18: while col < (left + width) {
                            entry = self.i32(data::meshParts) + {
                                let prior_value = count;
                                count = prior_value.wrapping_add(1);
                                prior_value
                            } * 32;
                            self.put_f32(
                                (entry + field::MeshPart_position) + field::Vec4_x,
                                200.0f32 * (col as f32),
                            );
                            self.put_f32(
                                (entry + field::MeshPart_position) + field::Vec4_z,
                                200.0f32 * (row as f32),
                            );
                            self.put_f32(
                                (entry + field::MeshPart_position) + field::Vec4_y,
                                (-((self.i16(
                                    (data::stageMap + field::MapData_layerHeights)
                                        + (self.u8(object + field::MapObject_layer) as i32) * 2,
                                ) as i32)
                                    + (self.i16(height + field::TileHeight_height) as i32)))
                                    as f32,
                            );
                            self.put_i32(
                                entry + field::MeshPart_rotation,
                                self.i8(object + field::MapObject_rotation) as i32,
                            );
                            offset = self.i32(
                                (self.i32(data::extraTileRanges) + part * 8)
                                    + field::ModelEntry_offset,
                            );
                            self.put_i32(
                                entry + field::MeshPart_data,
                                self.i32(data::extraData) + offset,
                            );
                            part = part.wrapping_add(1);
                            col = col.wrapping_add(1);
                        }
                        row = row.wrapping_sub(1);
                    }
                } else if (self.i8(object + field::MapObject_rotation) as i32) == 1 {
                    left = if (depth % 2) == 1 {
                        (self.u8(object + field::MapObject_x) as i32) - midZ
                    } else {
                        (self.u8(object + field::MapObject_x) as i32) - ((depth - midZ) - 1)
                    };
                    top = (self.u8(object + field::MapObject_z) as i32) - midX;
                    row = width;
                    width = depth;
                    depth = row;
                    col = left;
                    'cycle19: while col < (left + width) {
                        row = top;
                        'cycle20: while row < (top + depth) {
                            entry = self.i32(data::meshParts) + {
                                let prior_value = count;
                                count = prior_value.wrapping_add(1);
                                prior_value
                            } * 32;
                            self.put_f32(
                                (entry + field::MeshPart_position) + field::Vec4_w,
                                0.0f32,
                            );
                            self.put_f32(
                                (entry + field::MeshPart_position) + field::Vec4_x,
                                200.0f32 * (col as f32),
                            );
                            self.put_f32(
                                (entry + field::MeshPart_position) + field::Vec4_z,
                                200.0f32 * (row as f32),
                            );
                            self.put_f32(
                                (entry + field::MeshPart_position) + field::Vec4_y,
                                (-((self.i16(
                                    (data::stageMap + field::MapData_layerHeights)
                                        + (self.u8(object + field::MapObject_layer) as i32) * 2,
                                ) as i32)
                                    + (self.i16(height + field::TileHeight_height) as i32)))
                                    as f32,
                            );
                            self.put_i32(
                                entry + field::MeshPart_rotation,
                                self.i8(object + field::MapObject_rotation) as i32,
                            );
                            self.put_i32(
                                entry + field::MeshPart_data,
                                self.i32(data::extraData)
                                    + self.i32(
                                        (self.i32(data::extraTileRanges) + part * 8)
                                            + field::ModelEntry_offset,
                                    ) * 1,
                            );
                            part = part.wrapping_add(1);
                            row = row.wrapping_add(1);
                        }
                        col = col.wrapping_add(1);
                    }
                } else if (self.i8(object + field::MapObject_rotation) as i32) == 2 {
                    left = if (width % 2) == 1 {
                        (self.u8(object + field::MapObject_x) as i32) - midX
                    } else {
                        (self.u8(object + field::MapObject_x) as i32) - ((width - midX) - 1)
                    };
                    top = if (depth % 2) == 1 {
                        (self.u8(object + field::MapObject_z) as i32) - midZ
                    } else {
                        (self.u8(object + field::MapObject_z) as i32) - ((depth - midZ) - 1)
                    };
                    row = top;
                    'cycle21: while row < (top + depth) {
                        col = (left + width) - 1;
                        'cycle22: while col >= left {
                            entry = self.i32(data::meshParts) + {
                                let prior_value = count;
                                count = prior_value.wrapping_add(1);
                                prior_value
                            } * 32;
                            self.put_f32(
                                (entry + field::MeshPart_position) + field::Vec4_x,
                                200.0f32 * (col as f32),
                            );
                            self.put_f32(
                                (entry + field::MeshPart_position) + field::Vec4_z,
                                200.0f32 * (row as f32),
                            );
                            self.put_f32(
                                (entry + field::MeshPart_position) + field::Vec4_y,
                                (-((self.i16(
                                    (data::stageMap + field::MapData_layerHeights)
                                        + (self.u8(object + field::MapObject_layer) as i32) * 2,
                                ) as i32)
                                    + (self.i16(height + field::TileHeight_height) as i32)))
                                    as f32,
                            );
                            self.put_i32(
                                entry + field::MeshPart_rotation,
                                self.i8(object + field::MapObject_rotation) as i32,
                            );
                            self.put_i32(
                                entry + field::MeshPart_data,
                                self.i32(data::extraData)
                                    + self.i32(
                                        (self.i32(data::extraTileRanges) + part * 8)
                                            + field::ModelEntry_offset,
                                    ) * 1,
                            );
                            part = part.wrapping_add(1);
                            col = col.wrapping_sub(1);
                        }
                        row = row.wrapping_add(1);
                    }
                } else if (self.i8(object + field::MapObject_rotation) as i32) == 3 {
                    left = (self.u8(object + field::MapObject_x) as i32) - midZ;
                    top = if (width % 2) == 1 {
                        (self.u8(object + field::MapObject_z) as i32) - midX
                    } else {
                        (self.u8(object + field::MapObject_z) as i32) - ((width - midX) - 1)
                    };
                    row = width;
                    width = depth;
                    depth = row;
                    col = (left + width) - 1;
                    'cycle23: while col >= left {
                        row = (top + depth) - 1;
                        'cycle24: while row >= top {
                            entry = self.i32(data::meshParts) + {
                                let prior_value = count;
                                count = prior_value.wrapping_add(1);
                                prior_value
                            } * 32;
                            self.put_f32(
                                (entry + field::MeshPart_position) + field::Vec4_x,
                                200.0f32 * (col as f32),
                            );
                            self.put_f32(
                                (entry + field::MeshPart_position) + field::Vec4_z,
                                200.0f32 * (row as f32),
                            );
                            self.put_f32(
                                (entry + field::MeshPart_position) + field::Vec4_y,
                                (-((self.i16(
                                    (data::stageMap + field::MapData_layerHeights)
                                        + (self.u8(object + field::MapObject_layer) as i32) * 2,
                                ) as i32)
                                    + (self.i16(height + field::TileHeight_height) as i32)))
                                    as f32,
                            );
                            self.put_i32(
                                entry + field::MeshPart_rotation,
                                self.i8(object + field::MapObject_rotation) as i32,
                            );
                            self.put_i32(
                                entry + field::MeshPart_data,
                                self.i32(data::extraData)
                                    + self.i32(
                                        (self.i32(data::extraTileRanges) + part * 8)
                                            + field::ModelEntry_offset,
                                    ) * 1,
                            );
                            part = part.wrapping_add(1);
                            row = row.wrapping_sub(1);
                        }
                        col = col.wrapping_sub(1);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
}
