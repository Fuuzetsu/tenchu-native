use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startMiniMap(&self, mode: i32, layer: i32) {
        let mut screen: i32 = 0;
        if self.i32(data::miniMap) != 0 {
            return;
        }
        screen = self.put_i32(
            data::miniMap,
            self.createTask(
                data::updateMiniMap,
                0x61a8,
                0x4054,
                1,
                17,
                data::miniMapName,
                data::cleanupMiniMap,
                data::cleanupMiniMap,
                0,
            ),
        );
        self.put_i32(screen + field::MiniMap_step, 0);
        self.put_i32(screen + field::MiniMap_editorMode, mode);
        self.put_i32(screen + field::MiniMap_editorLayer, layer);
        self.put_i32(screen + field::MiniMap_enabled, 0);
        self.put_i32(screen + field::MiniMap_toggled, 0);
        self.put_i32(data::markerMode, 0);
        self.memset(screen + field::MiniMap_colors, 0, 0x4000);
    }
    pub(crate) fn cleanupMiniMap(&self, task: i32) -> i32 {
        self.stopMiniMap();
        1
    }
    pub(crate) fn stopMiniMap(&self) {
        if self.i32(data::miniMap) != 0 {
            self.endTask(self.i32(data::miniMap) + field::MiniMap_task);
            self.put_i32(data::miniMap, 0);
        }
    }
    pub(crate) fn updateMiniMap(&self, task: i32) {
        let locals = self.locals(16);
        let mut screen: i32 = 0;
        let mut tile: i32 = 0;
        let cell = locals.at(0);
        let mut object: i32 = 0;
        let mut z: i32 = 0;
        let mut x: i32 = 0;
        let mut layer: i32 = 0;
        let mut height: i32 = 0;
        let mut layers: i32 = 0;
        let mut depth: i32 = 0;
        let mut width: i32 = 0;
        let mut raised: i32 = 0;
        let mut index: i32 = 0;
        let mut level: i32 = 0;
        let mut color: u32 = 0;
        let mut placed: i32 = 0;
        screen = task;
        let mut choice1 = self.i32(screen + field::MiniMap_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    if !(self.i32(data::primaryPlayer) != 0)
                        && !(self.i32(screen + field::MiniMap_editorMode) != 0)
                    {
                        return;
                    }
                    layers = self.u8(self.i32(data::mapData) + field::MapData_layers) as i32;
                    depth = self.u8(data::stageMap + field::MapData_depth) as i32;
                    width = self.u8(data::stageMap + field::MapData_width) as i32;
                    layer = 0;
                    'cycle2: while layer < layers {
                        z = 0;
                        'cycle3: while z < depth {
                            x = 0;
                            'cycle4: while x < width {
                                tile = (self.i32(data::mapData) + field::MapData_tiles)
                                    + self.tileIndex(layer, z, x) * 44;
                                if (self.i32(screen + field::MiniMap_editorMode) != 0)
                                    && !(self.i8(tile + field::MapTile_miniMapDirty) != 0)
                                {
                                    x = x.wrapping_add(1);
                                    continue 'cycle4;
                                }
                                self.put_i8(tile + field::MapTile_miniMapDirty, 0);
                                self.put_i32(
                                    cell + field::Local_info,
                                    self.i32(data::tileInfo)
                                        + (self.u8(tile + field::MapTile_type) as i32) * 16,
                                );
                                height = self.i32(data::tileHeights)
                                    + (self.u8(tile + field::MapTile_model) as i32) * 8;
                                raised = 0;
                                index = self.findMapObject(layer, z, x);
                                if index >= 0 {
                                    placed = (self.i32(data::mapData) + field::MapData_objects)
                                        + index * 112;
                                    object = self.i32(data::objectInfo)
                                        + (self.u16(placed + field::MapObject_type) as i32) * 48;
                                    if (self.u32(object + field::MapObjectInfo_flags) & 0x40000000)
                                        != 0
                                    {
                                        raised = 1;
                                    }
                                }
                                if self.i8(tile + field::MapTile_objectIndex) != 0 {
                                    object = self.i32(data::objectInfo)
                                        + (self.u16(
                                            self.i32(
                                                (self.i32(data::mapData)
                                                    + field::MapData_indexedObjects)
                                                    + (self.i8(tile + field::MapTile_objectIndex)
                                                        as i32)
                                                        * 4,
                                            ) + field::MapObject_type,
                                        ) as i32)
                                            * 48;
                                    if (self.u32(object + field::MapObjectInfo_flags) & 0x40000000)
                                        != 0
                                    {
                                        raised = 1;
                                    }
                                }
                                if !(self.u8(tile + field::MapTile_type) != 0) {
                                    if layer == 0 {
                                        color = 0x80000000;
                                    } else {
                                        color = self.u32(
                                            (screen + field::MiniMap_colors)
                                                + self.tileIndex(layer - 1, z, x) * 4,
                                        )
                                    }
                                } else {
                                    if raised != 0 {
                                        level = ((self.f32(object + field::MapObjectInfo_maxY)
                                            + (((self.i16(
                                                (data::stageMap + field::MapData_layerHeights)
                                                    + layer * 2,
                                            )
                                                as i32)
                                                + (self.i16(height + field::TileHeight_height)
                                                    as i32))
                                                as f32))
                                            / 100.0f32)
                                            as i32;
                                    } else {
                                        level = ((((self.i16(
                                            (data::stageMap + field::MapData_layerHeights)
                                                + layer * 2,
                                        )
                                            as i32)
                                            + (self.i16(height + field::TileHeight_height) as i32))
                                            as f32)
                                            / 100.0f32)
                                            as i32
                                    }
                                    if level < 0 {
                                        if level == 14 {
                                            color = 0x80000000;
                                        } else if (self.u32(
                                            self.i32(cell + field::Local_info)
                                                + field::TileInfo_flags,
                                        ) & 0x10000000)
                                            != 0
                                        {
                                            if level == -1 {
                                                color = 0x80700000;
                                            } else {
                                                color = 0x805a0000
                                            }
                                        } else {
                                            color = 0x80000000 | ((48 + ((level + 9) * 8)) as u32)
                                        }
                                    } else if level > 0 {
                                        color = 0x80000000 | ((112 + (level * 8)) as u32);
                                    } else {
                                        color = 0x80000000
                                    }
                                }
                                self.put_u32(
                                    (screen + field::MiniMap_colors)
                                        + self.tileIndex(layer, z, x) * 4,
                                    color,
                                );
                                if (layer + 1) < layers {
                                    self.put_i8(
                                        ((self.i32(data::mapData) + field::MapData_tiles)
                                            + ((x as u32).wrapping_add(
                                                (self
                                                    .u32(
                                                        self.i32(data::mapData)
                                                            + field::MapData_layerSize,
                                                    )
                                                    .wrapping_mul((layer + 1) as u32)
                                                    as u32)
                                                    .wrapping_add(
                                                        ((self.u8(self.i32(data::mapData)
                                                            + field::MapData_width)
                                                            as i32)
                                                            * z)
                                                            as u32,
                                                    ),
                                            )
                                                as i32)
                                                * 44)
                                            + field::MapTile_miniMapDirty,
                                        1,
                                    );
                                }
                                x = x.wrapping_add(1);
                            }
                            z = z.wrapping_add(1);
                        }
                        layer = layer.wrapping_add(1);
                    }
                    if !(self.i32(screen + field::MiniMap_editorMode) != 0) {
                        self.put_i32(
                            screen + field::MiniMap_step,
                            self.i32(screen + field::MiniMap_step).wrapping_add(1),
                        );
                    }
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if (self.u32(data::buttonsPressed) & 1) != 0 {
                        self.put_i32(
                            screen + field::MiniMap_enabled,
                            1 - self.i32(screen + field::MiniMap_enabled),
                        );
                        self.put_i32(screen + field::MiniMap_toggled, 1);
                    } else {
                        self.put_i32(screen + field::MiniMap_toggled, 0);
                    }
                    if (self.i32(screen + field::MiniMap_editorMode) != 0)
                        && (self.i32(self.i32(screen + field::MiniMap_editorMode)) == 2)
                    {
                        self.put_i32(self.i32(screen + field::MiniMap_editorMode), 1);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.drawMiniMap(screen);
    }
    pub(crate) fn miniMapLayer(&self, y: f32) -> i32 {
        let mut layer: i32 = 0;
        if y > 20.0f32 {
            layer = 0;
        } else if y > -580.0f32 {
            layer = 1;
        } else if y > -980.0f32 {
            layer = 2;
        } else {
            layer = 3
        }
        if layer >= (self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) {
            layer = (self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) - 1;
        }
        layer
    }
    pub(crate) fn miniMapMarkerColor(&self, mut color: u32, position: i32) -> u32 {
        let mut tile: i32 = 0;
        let mut info: i32 = 0;
        let mut y: f32 = 0.0f32;
        let mut layer: i32 = 0;
        let mut z: i32 = 0;
        let mut x: i32 = 0;
        let mut block_id = 67;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    return color;
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    block_id = 2;
                    continue 'jump;
                }
                4 => {
                    return color;
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    block_id = 4;
                    continue 'jump;
                }
                6 => {
                    return (((color & 0xff000000)
                        | (((((color as u32).wrapping_shr(16) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(16))
                        | (((((color as u32).wrapping_shr(8) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(8))
                        | (((((color as u32).wrapping_shr(0) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(0);
                    block_id = 5;
                    continue 'jump;
                }
                7 => {
                    block_id = 6;
                    continue 'jump;
                }
                8 => {
                    return (((color & 0xff000000)
                        | (((((color as u32).wrapping_shr(16) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(16))
                        | (((((color as u32).wrapping_shr(8) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(8))
                        | (((((color as u32).wrapping_shr(0) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(0);
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    block_id = 8;
                    continue 'jump;
                }
                10 => {
                    return (((color & 0xff000000)
                        | (((((color as u32).wrapping_shr(16) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(16))
                        | (((((color as u32).wrapping_shr(8) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(8))
                        | (((((color as u32).wrapping_shr(0) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(0);
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    return color;
                    block_id = 10;
                    continue 'jump;
                }
                12 => {
                    return color;
                    block_id = 11;
                    continue 'jump;
                }
                13 => {
                    color = (((color & 0xff000000)
                        | (((((color as u32).wrapping_shr(16) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(16))
                        | (((((color as u32).wrapping_shr(8) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(8))
                        | (((((color as u32).wrapping_shr(0) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(0);
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    block_id = if self.u8(tile + field::MapTile_type) != 0 {
                        13
                    } else {
                        12
                    };
                }
                15 => {
                    tile = (self.i32(data::mapData) + field::MapData_tiles)
                        + self.tileIndex(layer, z, x) * 44;
                    block_id = 14;
                    continue 'jump;
                }
                16 => {
                    block_id = if layer
                        < (self.u8(self.i32(data::mapData) + field::MapData_layers) as i32)
                    {
                        15
                    } else {
                        11
                    };
                }
                17 => {
                    layer = layer.wrapping_add(1);
                    block_id = 16;
                    continue 'jump;
                }
                18 => {
                    block_id = 8;
                    continue 'jump;
                    block_id = 17;
                    continue 'jump;
                }
                19 => {
                    block_id = if !(self.f32(position + field::Vec4_y)
                        <= ((((self.i8(tile + field::MapTile_height) as i32) as f32) * 100.0f32)
                            + 20.0f32))
                    {
                        18
                    } else {
                        17
                    };
                }
                20 => {
                    block_id = 19;
                    continue 'jump;
                }
                21 => {
                    block_id = 10;
                    continue 'jump;
                    block_id = 20;
                    continue 'jump;
                }
                22 => {
                    block_id = if (self.u8(info + field::TileInfo_shape) as i32) == 29 {
                        21
                    } else {
                        20
                    };
                }
                23 => {
                    block_id = 56;
                    continue 'jump;
                    block_id = 22;
                    continue 'jump;
                }
                24 => {
                    layer = 1;
                    block_id = 23;
                    continue 'jump;
                }
                25 => {
                    block_id = 56;
                    continue 'jump;
                    block_id = 24;
                    continue 'jump;
                }
                26 => {
                    layer = 0;
                    block_id = 25;
                    continue 'jump;
                }
                27 => {
                    return color;
                    block_id = 26;
                    continue 'jump;
                }
                28 => {
                    return color;
                    block_id = 27;
                    continue 'jump;
                }
                29 => {
                    color = (((color & 0xff000000)
                        | (((((color as u32).wrapping_shr(16) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(16))
                        | (((((color as u32).wrapping_shr(8) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(8))
                        | (((((color as u32).wrapping_shr(0) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(0);
                    block_id = 28;
                    continue 'jump;
                }
                30 => {
                    block_id = if self.u8(tile + field::MapTile_type) != 0 {
                        29
                    } else {
                        28
                    };
                }
                31 => {
                    tile = (self.i32(data::mapData) + field::MapData_tiles)
                        + self.tileIndex(layer, z, x) * 44;
                    block_id = 30;
                    continue 'jump;
                }
                32 => {
                    block_id = if layer
                        < (self.u8(self.i32(data::mapData) + field::MapData_layers) as i32)
                    {
                        31
                    } else {
                        27
                    };
                }
                33 => {
                    layer = layer.wrapping_add(1);
                    block_id = 32;
                    continue 'jump;
                }
                34 => {
                    block_id = 4;
                    continue 'jump;
                    block_id = 33;
                    continue 'jump;
                }
                35 => {
                    block_id = if self.u8(tile + field::MapTile_type) != 0 {
                        34
                    } else {
                        33
                    };
                }
                36 => {
                    block_id = 35;
                    continue 'jump;
                }
                37 => {
                    block_id = 6;
                    continue 'jump;
                    block_id = 36;
                    continue 'jump;
                }
                38 => {
                    block_id = if ((self.u8(info + field::TileInfo_shape) as i32) == 31)
                        || ((self.u8(info + field::TileInfo_shape) as i32) == 32)
                    {
                        37
                    } else {
                        36
                    };
                }
                39 => {
                    block_id = 38;
                    continue 'jump;
                }
                40 => {
                    block_id = 2;
                    continue 'jump;
                    block_id = 39;
                    continue 'jump;
                }
                41 => block_id = if layer != 2 { 40 } else { 39 },
                42 => {
                    block_id = 41;
                    continue 'jump;
                }
                43 => {
                    block_id = 22;
                    continue 'jump;
                    block_id = 42;
                    continue 'jump;
                }
                44 => block_id = if layer == 1 { 43 } else { 42 },
                45 => {
                    block_id = 44;
                    continue 'jump;
                }
                46 => {
                    return color;
                    block_id = 45;
                    continue 'jump;
                }
                47 => {
                    color = (((color & 0xff000000)
                        | (((((color as u32).wrapping_shr(16) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(16))
                        | (((((color as u32).wrapping_shr(8) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(8))
                        | (((((color as u32).wrapping_shr(0) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(0);
                    block_id = 46;
                    continue 'jump;
                }
                48 => {
                    block_id = if self.u8(tile + field::MapTile_type) != 0 {
                        47
                    } else {
                        46
                    };
                }
                49 => {
                    tile = (self.i32(data::mapData) + field::MapData_tiles)
                        + self.tileIndex(layer + 1, z, z) * 44;
                    block_id = 48;
                    continue 'jump;
                }
                50 => {
                    return (((color & 0xff000000)
                        | (((((color as u32).wrapping_shr(16) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(16))
                        | (((((color as u32).wrapping_shr(8) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(8))
                        | (((((color as u32).wrapping_shr(0) & 255) as f32) * 0.5f32) as u32)
                            .wrapping_shl(0);
                    block_id = 49;
                    continue 'jump;
                }
                51 => {
                    block_id = if (self.u32(
                        (self.i32(data::tileInfo)
                            + (self.u8(tile + field::MapTile_type) as i32) * 16)
                            + field::TileInfo_flags,
                    ) & 2)
                        != 0
                    {
                        50
                    } else {
                        49
                    };
                }
                52 => {
                    block_id = 51;
                    continue 'jump;
                }
                53 => block_id = if layer == 0 { 52 } else { 45 },
                54 => {
                    z = ((self.f32(position + field::Vec4_z) + 100.0f32) / 200.0f32) as i32;
                    x = ((self.f32(position + field::Vec4_x) + 100.0f32) / 200.0f32) as i32;
                    tile = (self.i32(data::mapData) + field::MapData_tiles)
                        + self.tileIndex(layer, z, x) * 44;
                    info = self.i32(data::tileInfo)
                        + (self.u8(tile + field::MapTile_type) as i32) * 16;
                    block_id = 53;
                    continue 'jump;
                }
                55 => {
                    layer = (self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) - 1;
                    block_id = 54;
                    continue 'jump;
                }
                56 => {
                    block_id = if layer
                        >= (self.u8(self.i32(data::mapData) + field::MapData_layers) as i32)
                    {
                        55
                    } else {
                        54
                    };
                }
                57 => {
                    block_id = 56;
                    continue 'jump;
                }
                58 => {
                    layer = 2;
                    block_id = 57;
                    continue 'jump;
                }
                59 => {
                    layer = 3;
                    block_id = 57;
                    continue 'jump;
                }
                60 => block_id = if y > -980.0f32 { 58 } else { 59 },
                61 => {
                    block_id = 60;
                    continue 'jump;
                }
                62 => {
                    block_id = 24;
                    continue 'jump;
                    block_id = 61;
                    continue 'jump;
                }
                63 => block_id = if y > -580.0f32 { 62 } else { 61 },
                64 => {
                    block_id = 63;
                    continue 'jump;
                }
                65 => {
                    block_id = 26;
                    continue 'jump;
                    block_id = 64;
                    continue 'jump;
                }
                66 => block_id = if y > 20.0f32 { 65 } else { 64 },
                67 => {
                    y = self.f32(position + field::Vec4_y);
                    block_id = 66;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
        0
    }
}
