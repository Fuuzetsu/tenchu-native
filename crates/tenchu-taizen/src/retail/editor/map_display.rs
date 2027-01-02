use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn cellVertex(&self, v: i32, color: u32, x: f32, y: f32, z: f32) {
        self.put_u32(v + field::ColorVertex_color, color);
        self.put_f32(v + field::ColorVertex_x, x);
        self.put_f32(v + field::ColorVertex_y, y);
        self.put_f32(v + field::ColorVertex_z, z);
    }
    pub(crate) fn countVertex(&self, v: i32, u: u16, t: u16, color: u32, x: f32, y: f32) {
        self.put_u16(v + field::TextureVertex_u, u);
        self.put_u16(v + field::TextureVertex_v, t);
        self.put_u32(v + field::TextureVertex_color, color);
        self.put_f32(v + field::TextureVertex_x, x);
        self.put_f32(v + field::TextureVertex_y, y);
        self.put_f32(v + field::TextureVertex_z, 0.0f32);
    }
    pub(crate) fn drawMapEditor(&self, editor: i32) {
        let locals = self.locals(704);
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut player: i32 = 0;
        let mut actor: i32 = 0;
        let mut height: i32 = 0;
        let mut model: i32 = 0;
        let mut id: i32 = 0;
        let pos = locals.at(0);
        let matrix = locals.at(16);
        let mut yaw: f32 = 0.0f32;
        let mut translation: i32 = 0;
        let mut item: i32 = 0;
        let mut height2: i32 = 0;
        let pos2 = locals.at(80);
        let model2 = locals.at(96);
        let facing = locals.at(160);
        let mut y: f32 = 0.0f32;
        let mut translation2: i32 = 0;
        let mut width: i32 = 0;
        let mut depth: i32 = 0;
        let mut midX: i32 = 0;
        let mut midZ: i32 = 0;
        let mut left: i32 = 0;
        let mut top: i32 = 0;
        let mut level: i32 = 0;
        let mut tint: u32 = 0;
        let mut tile: i32 = 0;
        let mut y2: f32 = 0.0f32;
        let mut info: i32 = 0;
        let mut color: u32 = 0;
        let mut height3: i32 = 0;
        let matrix2 = locals.at(224);
        let mut surface: i32 = 0;
        let mut v: i32 = 0;
        let mut height4: i32 = 0;
        let matrix3 = locals.at(288);
        let mut v2: i32 = 0;
        let pos3 = locals.at(352);
        let advance = locals.at(368);
        let facing2 = locals.at(432);
        let model3 = locals.at(496);
        let mut x: f32 = 0.0f32;
        let digits = locals.at(560);
        let mut item2: i32 = 0;
        let mut height5: i32 = 0;
        let mut count: i32 = 0;
        let mut camera: i32 = 0;
        let mut digit: i32 = 0;
        let mut u0: u16 = 0;
        let mut u1: u16 = 0;
        let mut v0: u16 = 0;
        let mut v1: u16 = 0;
        let mut v3: i32 = 0;
        let mut translation3: i32 = 0;
        let pos4 = locals.at(592);
        let model4 = locals.at(608);
        let mut height6: i32 = 0;
        let mut yaw2: f32 = 0.0f32;
        let mut translation4: i32 = 0;
        let mut look: i32 = 0;
        let mut placement: i32 = 0;
        let mut next: i32 = 0;
        let mut selected: i32 = 0;
        let mut level2: i32 = 0;
        let mut cursorDir: i32 = 0;
        let mut cursorNext: i32 = 0;
        let mut cursorLayer: i32 = 0;
        let mut cursorZ: i32 = 0;
        let mut cursorX: i32 = 0;
        let mut haveCursor: i32 = 0;
        let mut actor2: i32 = 0;
        let mut step: i32 = 0;
        let mut layer: i32 = 0;
        let mut z: i32 = 0;
        let mut x2: i32 = 0;
        let mut sprite: i32 = 0;
        let mut number: i32 = 0;
        let mut direction: i32 = 0;
        let mut reverse: i32 = 0;
        let mut tile2: i32 = 0;
        let mut slope: i32 = 0;
        let mut m: i32 = 0;
        let mut slope2: i32 = 0;
        let mut id2: i32 = 0;
        let mut id3: i32 = 0;
        let mut first: i32 = 0;
        let digits2 = locals.at(672);
        let mut fraction: f32 = 0.0f32;
        let mut height7: f32 = 0.0f32;
        let mut sprite2: i32 = 0;
        let mut slot: i32 = 0;
        let mut tab: i32 = 0;
        let mut top2: i16 = 0;
        let mut left2: i16 = 0;
        let mut scaleX: f32 = 0.0f32;
        let mut scaleZ: f32 = 0.0f32;
        let mut actor3: i32 = 0;
        let mut item3: i32 = 0;
        let mut row: i32 = 0;
        let mut column: i32 = 0;
        let mut color2: u32 = 0;
        let mut style: i32 = 0;
        let mut zTens: i32 = 0;
        let mut zOnes: i32 = 0;
        let mut xOnes: i32 = 0;
        let mut xTens: i32 = 0;
        let mut sprite3: i32 = 0;
        let mut tile3: i32 = 0;
        let mut remaining: i32 = 0;
        let digits3 = locals.at(688);
        let mut sprite4: i32 = 0;
        let mut tile4: i32 = 0;
        let mut x3: i32 = 0;
        let mut y3: i32 = 0;
        let mut tile5: i32 = 0;
        self.sceGuDepthFunc(5);
        self.put_u8(
            data::stageMap + field::MapData_displayLayer,
            self.i32(editor + field::MapEditor_layer) as u8,
        );
        self.queueMapDrawing(editor + field::MapEditor_mapEntry, 0);
        self.sceGuDisable(4);
        self.sceGuEnable(1);
        self.sceGuEnable(10);
        self.sceGuEnable(7);
        self.sceGuDepthMask(0);
        self.sceGuMaterial(2, 0xffffff);
        player = 0;
        i = 0;
        'cycle1: while i < self.i32(data::placementCount) {
            actor = (self.i32(data::mapData) + field::MapData_placements) + i * 432;
            height = self.i32(data::tileHeights)
                + (self.u8(self.stageTileAt(
                    self.u8(actor + field::Placement_layer) as i32,
                    self.u8(actor + field::Placement_z) as i32,
                    self.u8(actor + field::Placement_x) as i32,
                ) + field::MapTile_model) as i32)
                    * 8;
            if ((self.i16(actor + field::Placement_slot) as i32) == -1)
                || !(self.u8(actor + field::Placement_active) != 0)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if (self.u8(actor + field::Placement_layer) as i32)
                > self.i32(editor + field::MapEditor_layer)
            {
                if !(self.i32(editor + field::MapEditor_editingRoute) != 0)
                    || (self.i32(editor + field::MapEditor_placement) != i)
                {
                    i = i.wrapping_add(1);
                    continue 'cycle1;
                }
            }
            id = self.i32(
                data::specialCharacters + (self.u8(actor + field::Placement_index) as i32) * 4,
            );
            if id == 55 {
                model = (editor + field::MapEditor_models) + 108;
            } else if id == 56 {
                model = (editor + field::MapEditor_models) + 120;
            } else if (((id == 84) || (id == 85)) || (id == 134)) || (id == 135) {
                model = (editor + field::MapEditor_models) + 84;
            } else if ((self.u16(actor + field::Placement_flags) as i32) & 2) != 0 {
                model = (editor + field::MapEditor_models) + 48;
            } else if ((self.u16(actor + field::Placement_flags) as i32) & 8) != 0 {
                model = (editor + field::MapEditor_models) + 72;
            } else if ((self.u16(actor + field::Placement_flags) as i32) & 4) != 0 {
                model = (editor + field::MapEditor_models) + 60;
            } else if ((self.u16(actor + field::Placement_flags) as i32) & 16) != 0 {
                model = (editor + field::MapEditor_models) + 96;
            } else if ((self.u16(actor + field::Placement_flags) as i32) & 512) != 0 {
                if id == 141 {
                    model = (editor + field::MapEditor_models) + 132;
                } else if id == 142 {
                    model = (editor + field::MapEditor_models) + 144;
                } else if id == 143 {
                    model = (editor + field::MapEditor_models) + 156;
                } else if id == 144 {
                    model = (editor + field::MapEditor_models) + 168;
                } else if id == 145 {
                    model = (editor + field::MapEditor_models) + 180;
                }
            } else {
                model = (editor + field::MapEditor_models) + player * 12;
                player = player.wrapping_add(1);
            }
            self.clearBytes(pos, 16);
            self.put_f32(
                pos + field::Vec4_x,
                self.f32((actor + field::Placement_position) + field::Vec4_x),
            );
            self.put_f32(
                pos + field::Vec4_y,
                ((self.i16(
                    (data::stageMap + field::MapData_layerHeights)
                        + (self.u8(actor + field::Placement_layer) as i32) * 2,
                ) as i32)
                    + (self.i16(height + field::TileHeight_height) as i32)) as f32,
            );
            self.put_f32(
                pos + field::Vec4_z,
                -self.f32((actor + field::Placement_position) + field::Vec4_z),
            );
            yaw = 0.01745329238474369f32
                * (((self.i8(actor + field::Placement_direction) as i32) * -90) as f32);
            self.rotateMatrixY(matrix, data::identityMatrix, yaw);
            translation = (matrix + field::Matrix_column) + 48;
            self.accumulateVector(translation, pos);
            self.sceGuSetMatrix(2, matrix);
            self.drawPreviewModel(model);
            i = i.wrapping_add(1);
        }
        self.sceGuDisable(7);
        self.sceGuDisable(10);
        i = 0;
        'cycle2: while i < self.i32(data::itemPlacementCount) {
            item = (self.i32(data::mapData) + field::MapData_items) + i * 12;
            height2 = self.i32(data::tileHeights)
                + (self.u8(self.stageTileAt(
                    self.u8(item + field::ItemPlacement_layer) as i32,
                    self.u8(item + field::ItemPlacement_z) as i32,
                    self.u8(item + field::ItemPlacement_x) as i32,
                ) + field::MapTile_model) as i32)
                    * 8;
            if (((self.u8(item + field::ItemPlacement_layer) as i32)
                > self.i32(editor + field::MapEditor_layer))
                || ((self.i16(item + field::ItemPlacement_slot) as i32) == -1))
                || !(self.u8(item + field::ItemPlacement_type) != 0)
            {
                i = i.wrapping_add(1);
                continue 'cycle2;
            }
            self.put_f32(
                (((editor + field::MapEditor_items) + i * 304) + field::ItemModel_position)
                    + field::Vec4_x,
                200.0f32 * ((self.u8(item + field::ItemPlacement_x) as u32) as f32),
            );
            self.put_f32(
                (((editor + field::MapEditor_items) + i * 304) + field::ItemModel_position)
                    + field::Vec4_y,
                (-5 - ((self.i16(
                    (data::stageMap + field::MapData_layerHeights)
                        + (self.u8(item + field::ItemPlacement_layer) as i32) * 2,
                ) as i32)
                    + (self.i16(height2 + field::TileHeight_height) as i32)))
                    as f32,
            );
            self.put_f32(
                (((editor + field::MapEditor_items) + i * 304) + field::ItemModel_position)
                    + field::Vec4_z,
                -(-200.0f32 * ((self.u8(item + field::ItemPlacement_z) as u32) as f32)),
            );
            self.selectItemModel((editor + field::MapEditor_items) + i * 304, 100);
            self.updateItemModel((editor + field::MapEditor_items) + i * 304, 2);
            if ((self.i32(editor + field::MapEditor_layer)
                == (self.u8(item + field::ItemPlacement_layer) as i32))
                && (self.i32(editor + field::MapEditor_x)
                    == (self.u8(item + field::ItemPlacement_x) as i32)))
                && (self.i32(editor + field::MapEditor_z)
                    == (self.u8(item + field::ItemPlacement_z) as i32))
            {
                i = i.wrapping_add(1);
                continue 'cycle2;
            }
            self.clearBytes(pos2, 16);
            y = ((self.i16(
                (data::stageMap + field::MapData_layerHeights)
                    + (self.u8(item + field::ItemPlacement_layer) as i32) * 2,
            ) as i32)
                + (self.i16(height2 + field::TileHeight_height) as i32)) as f32;
            self.put_f32(
                pos2 + field::Vec4_x,
                self.f32(
                    (((editor + field::MapEditor_items) + i * 304) + field::ItemModel_position)
                        + field::Vec4_x,
                ),
            );
            self.put_f32(pos2 + field::Vec4_y, 240.0f32 + y);
            self.put_f32(
                pos2 + field::Vec4_z,
                -self.f32(
                    (((editor + field::MapEditor_items) + i * 304) + field::ItemModel_position)
                        + field::Vec4_z,
                ),
            );
            self.rotateMatrixY(facing, data::identityMatrix, 0.0f32);
            self.put_f32(
                ((facing + field::Matrix_column) + 48) + field::Vec4_x,
                0.0f32,
            );
            self.put_f32(
                ((facing + field::Matrix_column) + 48) + field::Vec4_y,
                0.0f32,
            );
            self.put_f32(
                ((facing + field::Matrix_column) + 48) + field::Vec4_z,
                0.0f32,
            );
            self.transposeMatrix(facing, facing);
            self.rotateMatrixY(
                model2,
                data::identityMatrix,
                self.wrapAngle(
                    0.01745329238474369f32
                        * ((self.i32(editor + field::MapEditor_viewAngle) + 90) as f32),
                ),
            );
            self.multiplyMatrices(model2, facing, model2);
            translation2 = (model2 + field::Matrix_column) + 48;
            self.accumulateVector(translation2, pos2);
            self.sceGuSetMatrix(2, model2);
            self.setBlendMode(1);
            self.put_u32(
                data::itemMarkerColor,
                ((((self.u8(data::mapColors + 0) as i32)
                    | (self.u8(data::mapColors + 1) as i32).wrapping_shl(8))
                    | (self.u8(data::mapColors + 2) as i32).wrapping_shl(16))
                    | ((255.0f32
                        * self.angleSin(
                            0.01745329238474369f32
                                * (self.i32(editor + field::MapEditor_itemPulse) as f32),
                        )) as i32)
                        .wrapping_shl(24)) as u32,
            );
            self.sceGuAmbient(
                ((((self.u8(data::mapColors + 0) as i32)
                    | (self.u8(data::mapColors + 1) as i32).wrapping_shl(8))
                    | (self.u8(data::mapColors + 2) as i32).wrapping_shl(16))
                    | ((255.0f32
                        * self.angleSin(
                            0.01745329238474369f32
                                * (self.i32(editor + field::MapEditor_itemPulse) as f32),
                        )) as i32)
                        .wrapping_shl(24)) as u32,
            );
            self.drawPreviewModel((editor + field::MapEditor_models) + 204);
            self.sceGuAmbient(
                (((self.u8(data::mapColors + 0) as u32) | 0xff000000)
                    | ((self.u8(data::mapColors + 1) as i32).wrapping_shl(8) as u32))
                    | ((self.u8(data::mapColors + 2) as i32).wrapping_shl(16) as u32),
            );
            self.put_i32(
                editor + field::MapEditor_itemPulse,
                if (self.i32(editor + field::MapEditor_itemPulse) + 2) < 0 {
                    ((self.i32(editor + field::MapEditor_itemPulse) + 2) + 180) + 1
                } else if (self.i32(editor + field::MapEditor_itemPulse) + 2) > 180 {
                    ((self.i32(editor + field::MapEditor_itemPulse) + 2) - 180) - 1
                } else {
                    self.i32(editor + field::MapEditor_itemPulse) + 2
                },
            );
            i = i.wrapping_add(1);
        }
        if self.i32(editor + field::MapEditor_step) == 1 {
            tile = (self.i32(data::mapData) + field::MapData_tiles)
                + ((self.i32(editor + field::MapEditor_x) as u32).wrapping_add(
                    (self
                        .u32(self.i32(data::mapData) + field::MapData_layerSize)
                        .wrapping_mul(self.i32(editor + field::MapEditor_layer) as u32)
                        as u32)
                        .wrapping_add(
                            ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                * self.i32(editor + field::MapEditor_z))
                                as u32,
                        ),
                ) as i32)
                    * 44;
            info = self.i32(data::objectInfo)
                + self.i32(self.i32(editor + field::MapEditor_selected)) * 48;
            if (self.i32(editor + field::MapEditor_category) == 0)
                && ((self.u32(info + field::MapObjectInfo_flags) & 16) != 0)
            {
                level = self.i8(tile + field::MapTile_height) as i32;
                width = self.f32((info + 8) + field::MapObjectInfo_width) as i32;
                depth = self.f32((info + 8) + field::MapObjectInfo_depth) as i32;
                midX = if (width % 2) == 1 {
                    width / 2
                } else {
                    (width / 2) - 1
                };
                midZ = depth / 2;
                if self.i32(editor + field::MapEditor_rotation) == 0 {
                    left = self.i32(editor + field::MapEditor_x) - midX;
                    top = self.i32(editor + field::MapEditor_z) - midZ;
                } else if self.i32(editor + field::MapEditor_rotation) == 1 {
                    left = if (depth % 2) == 1 {
                        self.i32(editor + field::MapEditor_x) - midZ
                    } else {
                        self.i32(editor + field::MapEditor_x) - ((depth - midZ) - 1)
                    };
                    top = self.i32(editor + field::MapEditor_z) - midX;
                    i = width;
                    width = depth;
                    depth = i;
                } else if self.i32(editor + field::MapEditor_rotation) == 2 {
                    left = if (width % 2) == 1 {
                        self.i32(editor + field::MapEditor_x) - midX
                    } else {
                        self.i32(editor + field::MapEditor_x) - ((width - midX) - 1)
                    };
                    top = if (depth % 2) == 1 {
                        self.i32(editor + field::MapEditor_z) - midZ
                    } else {
                        self.i32(editor + field::MapEditor_z) - ((depth - midZ) - 1)
                    };
                } else if self.i32(editor + field::MapEditor_rotation) == 3 {
                    left = self.i32(editor + field::MapEditor_x) - midZ;
                    top = if (width % 2) == 1 {
                        self.i32(editor + field::MapEditor_z) - midX
                    } else {
                        self.i32(editor + field::MapEditor_z) - ((width - midX) - 1)
                    };
                    i = width;
                    width = depth;
                    depth = i;
                }
                color = 0x80ff0000;
                if (left < 0) || (top < 0) {
                    color = 0x800000ff;
                }
                if ((left + width)
                    > (self.u8(self.i32(data::mapData) + field::MapData_width) as i32))
                    || ((top + depth)
                        > (self.u8(self.i32(data::mapData) + field::MapData_depth) as i32))
                {
                    color = 0x800000ff;
                }
                i = top;
                'cycle3: while i < (top + depth) {
                    j = left;
                    'cycle4: while j < (left + width) {
                        tile = (self.i32(data::mapData) + field::MapData_tiles)
                            + ((j as u32).wrapping_add(
                                (self
                                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                                    .wrapping_mul(self.i32(editor + field::MapEditor_layer) as u32)
                                    as u32)
                                    .wrapping_add(
                                        ((self.u8(self.i32(data::mapData) + field::MapData_width)
                                            as i32)
                                            * i) as u32,
                                    ),
                            ) as i32)
                                * 44;
                        if (!(self.u8(tile + field::MapTile_type) != 0)
                            || (level != (self.i8(tile + field::MapTile_height) as i32)))
                            || (self.i8(tile + field::MapTile_objectIndex) != 0)
                        {
                            color = 0x800000ff;
                            break 'cycle4;
                        }
                        if self.findMapObject(self.i32(editor + field::MapEditor_layer), i, j) >= 0
                        {
                            color = 0x800000ff;
                            break 'cycle4;
                        }
                        if self.placementAt(self.i32(editor + field::MapEditor_layer), i, j) > 0 {
                            color = 0x800000ff;
                            break 'cycle4;
                        }
                        if self.hasItemPlacement(self.i32(editor + field::MapEditor_layer), i, j)
                            > 0
                        {
                            color = 0x800000ff;
                            break 'cycle4;
                        }
                        if self.routeUsesTile(self.i32(editor + field::MapEditor_layer), i, j) > 0 {
                            color = 0x800000ff;
                            break 'cycle4;
                        }
                        surface = self.i32(data::tileInfo)
                            + (self.u8(tile + field::MapTile_type) as i32) * 16;
                        if (self.u16(
                            data::footprintTerrain
                                + (self.u8(surface + field::TileInfo_shape) as i32) * 2,
                        ) as i32)
                            == 1
                        {
                            color = 0x800000ff;
                            break 'cycle4;
                        }
                        j = j.wrapping_add(1);
                    }
                    i = i.wrapping_add(1);
                }
                if color == 0x80ff0000 {
                    color = ((self
                        .i32(editor + field::MapEditor_highlight)
                        .wrapping_shl(16) as u32)
                        | 0x8000ff00)
                        | (self.i32(editor + field::MapEditor_highlight) as u32);
                } else {
                    color = (self
                        .i32(editor + field::MapEditor_highlight)
                        .wrapping_shl(16) as u32)
                        | 0x8000ffff
                }
                tile = (self.i32(data::mapData) + field::MapData_tiles)
                    + ((self.i32(editor + field::MapEditor_x) as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(self.i32(editor + field::MapEditor_layer) as u32)
                            as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * self.i32(editor + field::MapEditor_z))
                                    as u32,
                            ),
                    ) as i32)
                        * 44;
                height3 =
                    self.i32(data::tileHeights) + (self.u8(tile + field::MapTile_model) as i32) * 8;
                y2 = (((self.i16(
                    (data::stageMap + field::MapData_layerHeights)
                        + self.i32(editor + field::MapEditor_layer) * 2,
                ) as i32)
                    + (self.i16(height3 + field::TileHeight_height) as i32))
                    + 25) as f32;
                self.memset(matrix2, 0, 64);
                self.put_f32(
                    ((matrix2 + field::Matrix_column) + 0) + field::Vec4_x,
                    1.0f32,
                );
                self.put_f32(
                    ((matrix2 + field::Matrix_column) + 16) + field::Vec4_y,
                    1.0f32,
                );
                self.put_f32(
                    ((matrix2 + field::Matrix_column) + 32) + field::Vec4_z,
                    1.0f32,
                );
                self.put_f32(
                    ((matrix2 + field::Matrix_column) + 48) + field::Vec4_w,
                    1.0f32,
                );
                self.sceGuSetMatrix(2, matrix2);
                self.sceGuDisable(7);
                self.sceGuDepthMask(1);
                self.sceGuEnable(1);
                self.sceGuDisable(5);
                self.sceGuDisable(10);
                self.setBlendMode(1);
                i = top;
                'cycle5: while i < (top + depth) {
                    j = left;
                    'cycle6: while j < (left + width) {
                        if (self.i32(editor + field::MapEditor_x) == j)
                            && (self.i32(editor + field::MapEditor_z) == i)
                        {
                            tint = 0x8000ff00;
                        } else {
                            tint = color
                        }
                        v = self.colorVertices();
                        self.cellVertex(
                            {
                                let prior_value = v;
                                v = prior_value.wrapping_add(16);
                                prior_value
                            },
                            tint,
                            (200.0f32 * (j as f32)) - 100.0f32,
                            y2,
                            (-200.0f32 * (i as f32)) - 100.0f32,
                        );
                        self.cellVertex(
                            {
                                let prior_value = v;
                                v = prior_value.wrapping_add(16);
                                prior_value
                            },
                            tint,
                            (200.0f32 * (j as f32)) + 100.0f32,
                            y2,
                            (-200.0f32 * (i as f32)) - 100.0f32,
                        );
                        self.cellVertex(
                            {
                                let prior_value = v;
                                v = prior_value.wrapping_add(16);
                                prior_value
                            },
                            tint,
                            (200.0f32 * (j as f32)) - 100.0f32,
                            y2,
                            (-200.0f32 * (i as f32)) + 100.0f32,
                        );
                        self.cellVertex(
                            {
                                let prior_value = v;
                                v = prior_value.wrapping_add(16);
                                prior_value
                            },
                            tint,
                            (200.0f32 * (j as f32)) + 100.0f32,
                            y2,
                            (-200.0f32 * (i as f32)) + 100.0f32,
                        );
                        self.drawColorQuad();
                        j = j.wrapping_add(1);
                    }
                    i = i.wrapping_add(1);
                }
                self.sceGuEnable(10);
                self.sceGuEnable(5);
                self.hideTileHighlight();
            } else if (self.u8(self.i32(data::mapData) + field::MapData_highlight) != 0)
                && !(self.u8(tile + field::MapTile_type) != 0)
            {
                height4 =
                    self.i32(data::tileHeights) + (self.u8(tile + field::MapTile_model) as i32) * 8;
                y2 = (((self.i16(
                    (data::stageMap + field::MapData_layerHeights)
                        + self.i32(editor + field::MapEditor_layer) * 2,
                ) as i32)
                    + (self.i16(height4 + field::TileHeight_height) as i32))
                    + 15) as f32;
                self.memset(matrix3, 0, 64);
                self.put_f32(
                    ((matrix3 + field::Matrix_column) + 0) + field::Vec4_x,
                    1.0f32,
                );
                self.put_f32(
                    ((matrix3 + field::Matrix_column) + 16) + field::Vec4_y,
                    1.0f32,
                );
                self.put_f32(
                    ((matrix3 + field::Matrix_column) + 32) + field::Vec4_z,
                    1.0f32,
                );
                self.put_f32(
                    ((matrix3 + field::Matrix_column) + 48) + field::Vec4_w,
                    1.0f32,
                );
                self.sceGuSetMatrix(2, matrix3);
                self.sceGuDisable(7);
                self.sceGuDepthMask(1);
                self.sceGuEnable(1);
                self.setBlendMode(1);
                v2 = self.colorVertices();
                self.cellVertex(
                    {
                        let prior_value = v2;
                        v2 = prior_value.wrapping_add(16);
                        prior_value
                    },
                    0x800000ff,
                    (200.0f32 * (self.i32(editor + field::MapEditor_x) as f32)) - 100.0f32,
                    y2,
                    (-200.0f32 * (self.i32(editor + field::MapEditor_z) as f32)) - 100.0f32,
                );
                self.cellVertex(
                    {
                        let prior_value = v2;
                        v2 = prior_value.wrapping_add(16);
                        prior_value
                    },
                    0x800000ff,
                    (200.0f32 * (self.i32(editor + field::MapEditor_x) as f32)) + 100.0f32,
                    y2,
                    (-200.0f32 * (self.i32(editor + field::MapEditor_z) as f32)) - 100.0f32,
                );
                self.cellVertex(
                    {
                        let prior_value = v2;
                        v2 = prior_value.wrapping_add(16);
                        prior_value
                    },
                    0x800000ff,
                    (200.0f32 * (self.i32(editor + field::MapEditor_x) as f32)) - 100.0f32,
                    y2,
                    (-200.0f32 * (self.i32(editor + field::MapEditor_z) as f32)) + 100.0f32,
                );
                self.cellVertex(
                    {
                        let prior_value = v2;
                        v2 = prior_value.wrapping_add(16);
                        prior_value
                    },
                    0x800000ff,
                    (200.0f32 * (self.i32(editor + field::MapEditor_x) as f32)) + 100.0f32,
                    y2,
                    (-200.0f32 * (self.i32(editor + field::MapEditor_z) as f32)) + 100.0f32,
                );
                self.sceGuDisable(5);
                self.sceGuDisable(10);
                self.drawColorQuad();
                self.sceGuEnable(10);
                self.sceGuEnable(5);
            } else {
                self.showTileHighlight();
            }
            if (self.i32(editor + field::MapEditor_category) == 2)
                && (self.hasItemPlacement(
                    self.i32(editor + field::MapEditor_layer),
                    self.i32(editor + field::MapEditor_z),
                    self.i32(editor + field::MapEditor_x),
                ) != 0)
            {
                self.clearBytes(pos3, 16);
                self.memset(digits, 0, 20);
                self.put_i32(digits + 0, 0);
                self.put_i32(digits + 4, 0);
                self.put_i32(digits + 8, 11);
                self.put_i32(digits + 12, 0);
                self.put_i32(digits + 16, 0);
                item2 = (self.i32(data::mapData) + field::MapData_items)
                    + self.findMapItem(
                        self.i32(editor + field::MapEditor_layer),
                        self.i32(editor + field::MapEditor_z),
                        self.i32(editor + field::MapEditor_x),
                    ) * 12;
                count = self.u8(item2 + field::ItemPlacement_count) as i32;
                self.put_i32(digits + 0, count / 10);
                self.put_i32(digits + 4, count % 10);
                count = self.i32(
                    data::mapItemLimits + (self.u8(item2 + field::ItemPlacement_type) as i32) * 4,
                ) - self.i32(
                    (self.i32(data::mapData) + field::MapData_itemTotals)
                        + (self.u8(item2 + field::ItemPlacement_type) as i32) * 4,
                );
                self.put_i32(digits + 12, count / 10);
                self.put_i32(digits + 16, count % 10);
                height5 =
                    self.i32(data::tileHeights) + (self.u8(tile + field::MapTile_model) as i32) * 8;
                y2 = ((self.i16(
                    (data::stageMap + field::MapData_layerHeights)
                        + self.i32(editor + field::MapEditor_layer) * 2,
                ) as i32)
                    + (self.i16(height5 + field::TileHeight_height) as i32))
                    as f32;
                self.put_f32(
                    pos3 + field::Vec4_x,
                    200.0f32 * (self.i32(editor + field::MapEditor_x) as f32),
                );
                self.put_f32(pos3 + field::Vec4_y, 100.0f32 + y2);
                self.put_f32(
                    pos3 + field::Vec4_z,
                    -200.0f32 * (self.i32(editor + field::MapEditor_z) as f32),
                );
                self.defaultMatrix(advance);
                camera = facing2;
                self.copyMatrix(camera, data::viewMatrix);
                self.put_f32(
                    ((facing2 + field::Matrix_column) + 48) + field::Vec4_x,
                    0.0f32,
                );
                self.put_f32(
                    ((facing2 + field::Matrix_column) + 48) + field::Vec4_y,
                    0.0f32,
                );
                self.put_f32(
                    ((facing2 + field::Matrix_column) + 48) + field::Vec4_z,
                    0.0f32,
                );
                self.transposeMatrix(facing2, facing2);
                self.bindTexture(242);
                self.sceGuDisable(7);
                self.sceGuDisable(10);
                self.sceGuDepthMask(1);
                self.sceGuEnable(1);
                self.sceGuDisable(0);
                self.setBlendMode(1);
                x = -75.0f32;
                self.put_f32(
                    ((advance + field::Matrix_column) + 48) + field::Vec4_x,
                    -60.0f32,
                );
                i = 0;
                'cycle7: while i < 5 {
                    digit = data::mapDigits + self.i32(digits + i * 4) * 48;
                    u0 = ((32768.0f32 * self.f32(digit + field::Sprite_u)) / 512.0f32) as u16;
                    u1 = ((32768.0f32
                        * (self.f32(digit + field::Sprite_u) + self.f32(digit + field::Sprite_du)))
                        / 512.0f32) as u16;
                    v0 = ((32768.0f32 * self.f32(digit + field::Sprite_v)) / 256.0f32) as u16;
                    v1 = ((32768.0f32
                        * (self.f32(digit + field::Sprite_v) + self.f32(digit + field::Sprite_dv)))
                        / 256.0f32) as u16;
                    self.multiplyMatrices(model3, facing2, advance);
                    translation3 = (model3 + field::Matrix_column) + 48;
                    self.accumulateVector(translation3, pos3);
                    self.sceGuSetMatrix(2, model3);
                    v3 = self.textureVertices();
                    self.countVertex(
                        v3 + 0,
                        u0,
                        v0,
                        self.u32(digit + field::Sprite_color),
                        -30.0f32,
                        30.0f32,
                    );
                    self.countVertex(
                        v3 + 20,
                        u1,
                        v0,
                        self.u32(digit + field::Sprite_color),
                        30.0f32,
                        30.0f32,
                    );
                    self.countVertex(
                        v3 + 40,
                        u0,
                        v1,
                        self.u32(digit + field::Sprite_color),
                        -30.0f32,
                        -30.0f32,
                    );
                    self.countVertex(
                        v3 + 60,
                        u1,
                        v1,
                        self.u32(digit + field::Sprite_color),
                        30.0f32,
                        -30.0f32,
                    );
                    self.drawTextureQuad();
                    {
                        let place = ((advance + field::Matrix_column) + 48) + field::Vec4_x;
                        self.put_f32(place, self.f32(place) + 30.0f32);
                    };
                    {
                        i = i.wrapping_add(1);
                        x = x + 30.0f32;
                    };
                }
                self.sceGuEnable(10);
            } else if !(self.i32(editor + field::MapEditor_editingRoute) != 0) {
                self.clearBytes(pos4, 16);
                height6 =
                    self.i32(data::tileHeights) + (self.u8(tile + field::MapTile_model) as i32) * 8;
                y2 = ((self.i16(
                    (data::stageMap + field::MapData_layerHeights)
                        + self.i32(editor + field::MapEditor_layer) * 2,
                ) as i32)
                    + (self.i16(height6 + field::TileHeight_height) as i32))
                    as f32;
                self.put_f32(
                    pos4 + field::Vec4_x,
                    200.0f32 * (self.i32(editor + field::MapEditor_x) as f32),
                );
                if self.i32(editor + field::MapEditor_category) == 2 {
                    self.put_f32(pos4 + field::Vec4_y, 240.0f32 + y2);
                } else {
                    self.put_f32(pos4 + field::Vec4_y, y2);
                }
                self.put_f32(
                    pos4 + field::Vec4_z,
                    -200.0f32 * (self.i32(editor + field::MapEditor_z) as f32),
                );
                yaw2 =
                    0.01745329238474369f32 * (self.i32(editor + field::MapEditor_cursorYaw) as f32);
                self.rotateMatrixY(model4, data::identityMatrix, yaw2);
                translation4 = (model4 + field::Matrix_column) + 48;
                self.accumulateVector(translation4, pos4);
                self.sceGuSetMatrix(2, model4);
                self.sceGuDisable(5);
                self.sceGuDisable(10);
                if self.i32(editor + field::MapEditor_category) == 2 {
                    self.drawPreviewModel((editor + field::MapEditor_models) + 204);
                } else {
                    self.drawPreviewModel((editor + field::MapEditor_models) + 192);
                }
                self.sceGuEnable(10);
                self.sceGuEnable(5);
                self.put_i32(
                    editor + field::MapEditor_cursorYaw,
                    if (self.i32(editor + field::MapEditor_cursorYaw) + 15) < 0 {
                        ((self.i32(editor + field::MapEditor_cursorYaw) + 15) + 360) + 1
                    } else if (self.i32(editor + field::MapEditor_cursorYaw) + 15) > 360 {
                        ((self.i32(editor + field::MapEditor_cursorYaw) + 15) - 360) - 1
                    } else {
                        self.i32(editor + field::MapEditor_cursorYaw) + 15
                    },
                );
            }
        }
        haveCursor = 0;
        look = 0;
        i = 0;
        'cycle8: while i < 102 {
            self.memset((editor + field::MapEditor_markers) + i * 18, 0, 18);
            i = i.wrapping_add(1);
        }
        self.put_i32(editor + field::MapEditor_markerCount, 0);
        if self.i32(editor + field::MapEditor_editingRoute) != 0 {
            placement = self.i32(editor + field::MapEditor_placement);
        } else {
            placement = self.findPlacement(
                self.i32(editor + field::MapEditor_layer),
                self.i32(editor + field::MapEditor_z),
                self.i32(editor + field::MapEditor_x),
            )
        }
        actor2 = (self.i32(data::mapData) + field::MapData_placements) + placement * 432;
        if (placement >= 0)
            && ((self.i32(editor + field::MapEditor_editingRoute) != 0)
                || ((self.i32(editor + field::MapEditor_hasPlacement) == 1)
                    && (self.canEditPatrol(
                        self.i32(editor + field::MapEditor_layer),
                        self.i32(editor + field::MapEditor_z),
                        self.i32(editor + field::MapEditor_x),
                    ) != 0)))
        {
            self.bindTexture(243);
            self.sceGuDisable(5);
            self.sceGuDisable(10);
            self.sceGuDisable(7);
            self.sceGuEnable(0);
            self.setBlendMode(1);
            self.sceGuDepthMask(0);
            self.sceGuEnable(1);
            layer = self.u8(actor2 + field::Placement_layer) as i32;
            z = self.u8(actor2 + field::Placement_z) as i32;
            x2 = self.u8(actor2 + field::Placement_x) as i32;
            direction = -1;
            reverse = 0;
            i = 0;
            'cycle9: while i < (self.i8(actor2 + field::Placement_routeLength) as i32) {
                step = (actor2 + field::Placement_route) + i * 4;
                if (self.i8(step + field::RouteCommand_action) as i32) == 1 {
                    direction = self.i8(step + field::RouteCommand_direction) as i32;
                    break 'cycle9;
                }
                if (self.i8(step + field::RouteCommand_action) as i32) == 2 {
                    reverse = 1;
                    if !(self.i8(actor2 + field::Placement_routeLength) != 0) {
                        direction = self.i8(actor2 + field::Placement_direction) as i32;
                    } else {
                        direction = self.u8(actor2 + field::Placement_startDirection) as i32
                    }
                    break 'cycle9;
                }
                i = i.wrapping_add(1);
            }
            if reverse != 0 {
                self.recordRouteMarker(editor, layer, z, x2, -1, -1, 1);
            } else if direction >= 0 {
                self.recordRouteMarker(editor, layer, z, x2, (direction + 2) % 4, -1, 1);
            }
            tile2 = (self.i32(data::mapData) + field::MapData_tiles)
                + ((x2 as u32).wrapping_add(
                    (self
                        .u32(self.i32(data::mapData) + field::MapData_layerSize)
                        .wrapping_mul(layer as u32) as u32)
                        .wrapping_add(
                            ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                                as u32,
                        ),
                ) as i32)
                    * 44;
            level2 = (self.i16(
                (self.i32(data::tileHeights) + (self.u8(tile2 + field::MapTile_model) as i32) * 8)
                    + field::TileHeight_height,
            ) as i32)
                / 100;
            i = 0;
            'cycle10: while i < (self.i8(actor2 + field::Placement_routeLength) as i32) {
                step = (actor2 + field::Placement_route) + i * 4;
                if (i == self.i32(editor + field::MapEditor_routeStep))
                    && !(self.i32(editor + field::MapEditor_extendingRoute) != 0)
                {
                    selected = 1;
                } else {
                    selected = 0
                }
                if (self.i8(step + field::RouteCommand_action) as i32) == 1 {
                    look = step;
                    number = i + 1;
                    'cycle11: while number < (self.i8(actor2 + field::Placement_routeLength) as i32)
                    {
                        look = (actor2 + field::Placement_route) + number * 4;
                        if (self.i8(look + field::RouteCommand_action) as i32) == 1 {
                            next = self.i8(look + field::RouteCommand_direction) as i32;
                            break 'cycle11;
                        }
                        if (self.i8(look + field::RouteCommand_action) as i32) == 2 {
                            break 'cycle11;
                        }
                        number = number.wrapping_add(1);
                    }
                    direction = self.i8(step + field::RouteCommand_direction) as i32;
                    if direction == 0 {
                        z = z.wrapping_sub(1);
                    } else if direction == 1 {
                        x2 = x2.wrapping_sub(1);
                    } else if direction == 2 {
                        z = z.wrapping_add(1);
                    } else if direction == 3 {
                        x2 = x2.wrapping_add(1);
                    }
                    layer = self.findRouteLayer(layer, z, x2, level2);
                    tile2 = (self.i32(data::mapData) + field::MapData_tiles)
                        + ((x2 as u32).wrapping_add(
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
                    if level2 != (self.i8(tile2 + field::MapTile_height) as i32) {
                        if level2 < (self.i8(tile2 + field::MapTile_height) as i32) {
                            slope = 1;
                        } else {
                            slope = -1
                        }
                    }
                    level2 = (self.i16(
                        (self.i32(data::tileHeights)
                            + (self.u8(tile2 + field::MapTile_model) as i32) * 8)
                            + field::TileHeight_height,
                    ) as i32)
                        / 100;
                    if (self.i8(look + field::RouteCommand_action) as i32) == 2 {
                        i = i.wrapping_add(1);
                        continue 'cycle10;
                    }
                    if selected == 1 {
                        cursorLayer = layer;
                        cursorZ = z;
                        cursorX = x2;
                        cursorDir = direction;
                        cursorNext = next;
                        haveCursor = 1;
                    }
                    if number < (self.i8(actor2 + field::Placement_routeLength) as i32) {
                        self.recordRouteMarker(editor, layer, z, x2, direction, next, 0);
                    } else {
                        self.recordRouteMarker(editor, layer, z, x2, direction, -1, 0);
                        if selected == 1 {
                            cursorNext = -1;
                        }
                    }
                } else if (self.i8(step + field::RouteCommand_action) as i32) == 2 {
                    if direction >= 0 {
                        if !(self.i8(step + field::RouteCommand_direction) != 0) {
                            self.recordRouteMarker(editor, layer, z, x2, direction, -1, 8 | 64);
                        } else if (self.i8(step + field::RouteCommand_direction) as i32) == 1 {
                            self.recordRouteMarker(editor, layer, z, x2, direction, -1, 8 | 16);
                        } else {
                            self.recordRouteMarker(editor, layer, z, x2, direction, -1, 8 | 32);
                        }
                        direction = if (direction + 2) < 0 {
                            (direction + 2) + 4
                        } else if (direction + 2) > 3 {
                            (direction + 2) - 4
                        } else {
                            direction + 2
                        };
                    } else if !(self.i8(step + field::RouteCommand_direction) != 0) {
                        self.recordRouteMarker(
                            editor,
                            layer,
                            z,
                            x2,
                            -1,
                            if (self.i32(editor + field::MapEditor_routeFacing) + 2) < 0 {
                                (self.i32(editor + field::MapEditor_routeFacing) + 2) + 4
                            } else if (self.i32(editor + field::MapEditor_routeFacing) + 2) > 3 {
                                (self.i32(editor + field::MapEditor_routeFacing) + 2) - 4
                            } else {
                                self.i32(editor + field::MapEditor_routeFacing) + 2
                            },
                            8 | 64,
                        );
                    } else if (self.i8(step + field::RouteCommand_direction) as i32) == 1 {
                        self.recordRouteMarker(
                            editor,
                            layer,
                            z,
                            x2,
                            -1,
                            if (self.i32(editor + field::MapEditor_routeFacing) + 2) < 0 {
                                (self.i32(editor + field::MapEditor_routeFacing) + 2) + 4
                            } else if (self.i32(editor + field::MapEditor_routeFacing) + 2) > 3 {
                                (self.i32(editor + field::MapEditor_routeFacing) + 2) - 4
                            } else {
                                self.i32(editor + field::MapEditor_routeFacing) + 2
                            },
                            8 | 16,
                        );
                    } else {
                        self.recordRouteMarker(
                            editor,
                            layer,
                            z,
                            x2,
                            -1,
                            if (self.i32(editor + field::MapEditor_routeFacing) + 2) < 0 {
                                (self.i32(editor + field::MapEditor_routeFacing) + 2) + 4
                            } else if (self.i32(editor + field::MapEditor_routeFacing) + 2) > 3 {
                                (self.i32(editor + field::MapEditor_routeFacing) + 2) - 4
                            } else {
                                self.i32(editor + field::MapEditor_routeFacing) + 2
                            },
                            8 | 32,
                        );
                    }
                } else if (self.i8(step + field::RouteCommand_action) as i32) == 7 {
                    if direction < 0 {
                        i = i.wrapping_add(1);
                        continue 'cycle10;
                    }
                    if look != 0 {
                        number = i + 1;
                        'cycle12: while number
                            < (self.i8(actor2 + field::Placement_routeLength) as i32)
                        {
                            if (self.i8(((actor2 + field::Placement_route) + number * 4)
                                + field::RouteCommand_action)
                                as i32)
                                == 2
                            {
                                self.recordRouteMarker(editor, layer, z, x2, direction, -1, 0);
                                break 'cycle12;
                            }
                            if (self.i8(((actor2 + field::Placement_route) + number * 4)
                                + field::RouteCommand_action)
                                as i32)
                                == 1
                            {
                                break 'cycle12;
                            }
                            number = number.wrapping_add(1);
                        }
                    }
                    direction = if (self.i8(step + field::RouteCommand_direction) as i32) == 1 {
                        if (direction - 1) < 0 {
                            (direction - 1) + 4
                        } else if (direction - 1) > 3 {
                            (direction - 1) - 4
                        } else {
                            direction - 1
                        }
                    } else if (direction + 1) < 0 {
                        (direction + 1) + 4
                    } else if (direction + 1) > 3 {
                        (direction + 1) - 4
                    } else {
                        direction + 1
                    };
                } else {
                    self.recordRouteMarker(editor, layer, z, x2, -1, -1, 4);
                }
                i = i.wrapping_add(1);
            }
            if self.i32(editor + field::MapEditor_extendingRoute) == 1 {
                self.recordRouteMarker(
                    editor,
                    layer,
                    z,
                    x2,
                    self.i32(editor + field::MapEditor_routeFacing),
                    -1,
                    2,
                );
            }
            if haveCursor != 0 {
                self.recordRouteMarker(
                    editor,
                    cursorLayer,
                    cursorZ,
                    cursorX,
                    cursorDir,
                    cursorNext,
                    2,
                );
            }
            self.resolveRouteMarkers(editor);
            i = 0;
            'cycle13: while i < self.i32(editor + field::MapEditor_markerCount) {
                m = (editor + field::MapEditor_markers) + i * 18;
                if (self.u8(((self.i32(data::mapData) + field::MapData_tiles)
                    + ((self.i8(m + field::RouteMarker_x) as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(self.i8(m + field::RouteMarker_layer) as u32)
                            as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * (self.i8(m + field::RouteMarker_z) as i32))
                                    as u32,
                            ),
                    ) as i32)
                        * 44)
                    + field::MapTile_type) as i32)
                    == 0
                {
                    slope2 = self.i8((self.i32(data::tileHeights)
                        + (self.u8(((self.i32(data::mapData) + field::MapData_tiles)
                            + ((self.i8(m + field::RouteMarker_x) as u32).wrapping_add(
                                (self
                                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                                    .wrapping_mul(
                                        ((self.i8(m + field::RouteMarker_layer) as i32) - 1) as u32,
                                    ) as u32)
                                    .wrapping_add(
                                        ((self.u8(self.i32(data::mapData) + field::MapData_width)
                                            as i32)
                                            * (self.i8(m + field::RouteMarker_z) as i32))
                                            as u32,
                                    ),
                            ) as i32)
                                * 44)
                            + field::MapTile_model) as i32)
                            * 8)
                        + field::TileHeight_slope) as i32;
                } else {
                    slope2 = self.i8((self.i32(data::tileHeights)
                        + (self.u8(((self.i32(data::mapData) + field::MapData_tiles)
                            + ((self.i8(m + field::RouteMarker_x) as u32).wrapping_add(
                                (self
                                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                                    .wrapping_mul(self.i8(m + field::RouteMarker_layer) as u32)
                                    as u32)
                                    .wrapping_add(
                                        ((self.u8(self.i32(data::mapData) + field::MapData_width)
                                            as i32)
                                            * (self.i8(m + field::RouteMarker_z) as i32))
                                            as u32,
                                    ),
                            ) as i32)
                                * 44)
                            + field::MapTile_model) as i32)
                            * 8)
                        + field::TileHeight_slope) as i32
                }
                if (self.i8(m + field::RouteMarker_sprite) as i32) >= 0 {
                    self.drawRouteMarker(
                        self.i8(m + field::RouteMarker_layer) as i32,
                        self.i8(m + field::RouteMarker_z) as i32,
                        self.i8(m + field::RouteMarker_x) as i32,
                        self.i8(m + field::RouteMarker_sprite) as i32,
                        self.i8(m + field::RouteMarker_rotation) as i32,
                        9.0f32,
                        slope2,
                    );
                }
                if (self.i8(m + field::RouteMarker_overlay) as i32) > 0 {
                    if (self.i32(editor + field::MapEditor_routeReverse) != 0)
                        && ((self.i8(m + field::RouteMarker_overlay) as i32) == 20)
                    {
                        self.drawRouteMarker(
                            self.i8(m + field::RouteMarker_layer) as i32,
                            self.i8(m + field::RouteMarker_z) as i32,
                            self.i8(m + field::RouteMarker_x) as i32,
                            self.i8(m + field::RouteMarker_overlay) as i32,
                            if ((self.i8(m + field::RouteMarker_overlayRotation) as i32) + 2) < 0 {
                                ((self.i8(m + field::RouteMarker_overlayRotation) as i32) + 2) + 4
                            } else if ((self.i8(m + field::RouteMarker_overlayRotation) as i32) + 2)
                                > 3
                            {
                                ((self.i8(m + field::RouteMarker_overlayRotation) as i32) + 2) - 4
                            } else {
                                (self.i8(m + field::RouteMarker_overlayRotation) as i32) + 2
                            },
                            9.0f32,
                            slope2,
                        );
                    } else {
                        self.drawRouteMarker(
                            self.i8(m + field::RouteMarker_layer) as i32,
                            self.i8(m + field::RouteMarker_z) as i32,
                            self.i8(m + field::RouteMarker_x) as i32,
                            self.i8(m + field::RouteMarker_overlay) as i32,
                            self.i8(m + field::RouteMarker_overlayRotation) as i32,
                            9.0f32,
                            slope2,
                        );
                    }
                }
                if self.i8((m + field::RouteMarker_actions) + 0) != 0 {
                    self.drawRouteMarker(
                        self.i8(m + field::RouteMarker_layer) as i32,
                        self.i8(m + field::RouteMarker_z) as i32,
                        self.i8(m + field::RouteMarker_x) as i32,
                        (self.i8((m + field::RouteMarker_actions) + 0) as i32) + 16,
                        0,
                        9.0f32,
                        slope2,
                    );
                }
                if self.i8((m + field::RouteMarker_actions) + 1) != 0 {
                    self.drawRouteMarker(
                        self.i8(m + field::RouteMarker_layer) as i32,
                        self.i8(m + field::RouteMarker_z) as i32,
                        self.i8(m + field::RouteMarker_x) as i32,
                        (self.i8((m + field::RouteMarker_actions) + 1) as i32) + 16,
                        1,
                        9.0f32,
                        slope2,
                    );
                }
                if self.i8((m + field::RouteMarker_actions) + 2) != 0 {
                    self.drawRouteMarker(
                        self.i8(m + field::RouteMarker_layer) as i32,
                        self.i8(m + field::RouteMarker_z) as i32,
                        self.i8(m + field::RouteMarker_x) as i32,
                        (self.i8((m + field::RouteMarker_actions) + 2) as i32) + 16,
                        2,
                        9.0f32,
                        slope2,
                    );
                }
                if self.i8((m + field::RouteMarker_actions) + 3) != 0 {
                    self.drawRouteMarker(
                        self.i8(m + field::RouteMarker_layer) as i32,
                        self.i8(m + field::RouteMarker_z) as i32,
                        self.i8(m + field::RouteMarker_x) as i32,
                        (self.i8((m + field::RouteMarker_actions) + 3) as i32) + 16,
                        3,
                        9.0f32,
                        slope2,
                    );
                }
                i = i.wrapping_add(1);
            }
            if self.i32(editor + field::MapEditor_actionMenu) != 0 {
                self.drawSpriteList(data::patrolSprites + 912, 0, 9, 242);
                self.bindTexture(243);
                sprite = data::patrolSprites + 1344;
                self.drawSprite(
                    self.i32(sprite + field::Sprite_x) as i16,
                    (self.i32(sprite + field::Sprite_y)
                        + (self.i32(editor + field::MapEditor_routeAction) * 24))
                        as i16,
                    0,
                    self.i32(sprite + field::Sprite_width) as i16,
                    self.i32(sprite + field::Sprite_height) as i16,
                    self.f32(sprite + field::Sprite_u) as u16,
                    self.f32(sprite + field::Sprite_v) as u16,
                    self.f32(sprite + field::Sprite_du) as u16,
                    self.f32(sprite + field::Sprite_dv) as u16,
                    self.u32(sprite + field::Sprite_color),
                );
                id2 = self.i32(
                    data::specialCharacters
                        + ((self.u8(actor2 + field::Placement_active) as i32) - 1) * 4,
                );
                if (id2 == 84) || (id2 == 134) {
                    sprite = data::patrolSprites + 1392;
                    self.drawSprite(
                        self.i32(sprite + field::Sprite_x) as i16,
                        self.i32(sprite + field::Sprite_y) as i16,
                        0,
                        self.i32(sprite + field::Sprite_width) as i16,
                        self.i32(sprite + field::Sprite_height) as i16,
                        self.f32(sprite + field::Sprite_u) as u16,
                        self.f32(sprite + field::Sprite_v) as u16,
                        self.f32(sprite + field::Sprite_du) as u16,
                        self.f32(sprite + field::Sprite_dv) as u16,
                        self.u32(sprite + field::Sprite_color),
                    );
                    sprite = data::patrolSprites + 1440;
                    self.drawSprite(
                        self.i32(sprite + field::Sprite_x) as i16,
                        self.i32(sprite + field::Sprite_y) as i16,
                        0,
                        self.i32(sprite + field::Sprite_width) as i16,
                        self.i32(sprite + field::Sprite_height) as i16,
                        self.f32(sprite + field::Sprite_u) as u16,
                        self.f32(sprite + field::Sprite_v) as u16,
                        self.f32(sprite + field::Sprite_du) as u16,
                        self.f32(sprite + field::Sprite_dv) as u16,
                        0x80ffffff,
                    );
                    sprite = data::patrolSprites + 1488;
                    self.drawSprite(
                        self.i32(sprite + field::Sprite_x) as i16,
                        self.i32(sprite + field::Sprite_y) as i16,
                        0,
                        self.i32(sprite + field::Sprite_width) as i16,
                        self.i32(sprite + field::Sprite_height) as i16,
                        self.f32(sprite + field::Sprite_u) as u16,
                        self.f32(sprite + field::Sprite_v) as u16,
                        self.f32(sprite + field::Sprite_du) as u16,
                        self.f32(sprite + field::Sprite_dv) as u16,
                        self.u32(sprite + field::Sprite_color),
                    );
                    sprite = data::patrolSprites + 1536;
                    self.drawSprite(
                        self.i32(sprite + field::Sprite_x) as i16,
                        self.i32(sprite + field::Sprite_y) as i16,
                        0,
                        self.i32(sprite + field::Sprite_width) as i16,
                        self.i32(sprite + field::Sprite_height) as i16,
                        self.f32(sprite + field::Sprite_u) as u16,
                        self.f32(sprite + field::Sprite_v) as u16,
                        self.f32(sprite + field::Sprite_du) as u16,
                        self.f32(sprite + field::Sprite_dv) as u16,
                        0x80ffffff,
                    );
                } else if (id2 == 85) || (id2 == 135) {
                    sprite = data::patrolSprites + 1392;
                    self.drawSprite(
                        self.i32(sprite + field::Sprite_x) as i16,
                        self.i32(sprite + field::Sprite_y) as i16,
                        0,
                        self.i32(sprite + field::Sprite_width) as i16,
                        self.i32(sprite + field::Sprite_height) as i16,
                        self.f32(sprite + field::Sprite_u) as u16,
                        self.f32(sprite + field::Sprite_v) as u16,
                        self.f32(sprite + field::Sprite_du) as u16,
                        self.f32(sprite + field::Sprite_dv) as u16,
                        self.u32(sprite + field::Sprite_color),
                    );
                    sprite = data::patrolSprites + 1440;
                    self.drawSprite(
                        self.i32(sprite + field::Sprite_x) as i16,
                        self.i32(sprite + field::Sprite_y) as i16,
                        0,
                        self.i32(sprite + field::Sprite_width) as i16,
                        self.i32(sprite + field::Sprite_height) as i16,
                        self.f32(sprite + field::Sprite_u) as u16,
                        self.f32(sprite + field::Sprite_v) as u16,
                        self.f32(sprite + field::Sprite_du) as u16,
                        self.f32(sprite + field::Sprite_dv) as u16,
                        0x80ffffff,
                    );
                    sprite = data::patrolSprites + 1488;
                    self.drawSprite(
                        self.i32(sprite + field::Sprite_x) as i16,
                        self.i32(sprite + field::Sprite_y) as i16,
                        0,
                        self.i32(sprite + field::Sprite_width) as i16,
                        self.i32(sprite + field::Sprite_height) as i16,
                        self.f32(sprite + field::Sprite_u) as u16,
                        self.f32(sprite + field::Sprite_v) as u16,
                        self.f32(sprite + field::Sprite_du) as u16,
                        self.f32(sprite + field::Sprite_dv) as u16,
                        0x80ffffff,
                    );
                    sprite = data::patrolSprites + 1536;
                    self.drawSprite(
                        self.i32(sprite + field::Sprite_x) as i16,
                        self.i32(sprite + field::Sprite_y) as i16,
                        0,
                        self.i32(sprite + field::Sprite_width) as i16,
                        self.i32(sprite + field::Sprite_height) as i16,
                        self.f32(sprite + field::Sprite_u) as u16,
                        self.f32(sprite + field::Sprite_v) as u16,
                        self.f32(sprite + field::Sprite_du) as u16,
                        self.f32(sprite + field::Sprite_dv) as u16,
                        0x80ffffff,
                    );
                } else {
                    self.drawSpriteList(data::patrolSprites + 1392, 0, 4, 242);
                }
                self.bindTexture(242);
                sprite = data::patrolSprites + 1584;
                self.drawSprite(
                    (self.i32(sprite + field::Sprite_x)
                        + self.i32(
                            data::mapPointerX
                                + self.i32(editor + field::MapEditor_commandTimer) * 4,
                        )) as i16,
                    ((self.i32(sprite + field::Sprite_y)
                        + (self.i32(editor + field::MapEditor_routeAction) * 24))
                        + self.i32(
                            data::mapPointerY
                                + self.i32(editor + field::MapEditor_commandTimer) * 4,
                        )) as i16,
                    0,
                    self.i32(sprite + field::Sprite_width) as i16,
                    self.i32(sprite + field::Sprite_height) as i16,
                    self.f32(sprite + field::Sprite_u) as u16,
                    self.f32(sprite + field::Sprite_v) as u16,
                    self.f32(sprite + field::Sprite_du) as u16,
                    self.f32(sprite + field::Sprite_dv) as u16,
                    self.u32(sprite + field::Sprite_color),
                );
                if self.i32(editor + field::MapEditor_commandTimer) != 0 {
                    self.put_i32(
                        editor + field::MapEditor_commandTimer,
                        self.i32(editor + field::MapEditor_commandTimer)
                            .wrapping_sub(1),
                    );
                }
                sprite = data::patrolSprites + 1632;
                self.drawSprite(
                    self.i32(sprite + field::Sprite_x) as i16,
                    ((self.i32(sprite + field::Sprite_y) as f32)
                        - self.f32(editor + field::MapEditor_commandSlide))
                        as i16,
                    0,
                    self.i32(sprite + field::Sprite_width) as i16,
                    self.i32(sprite + field::Sprite_height) as i16,
                    self.f32(sprite + field::Sprite_u) as u16,
                    self.f32(sprite + field::Sprite_v) as u16,
                    self.f32(sprite + field::Sprite_du) as u16,
                    self.f32(sprite + field::Sprite_dv) as u16,
                    self.u32(sprite + field::Sprite_color),
                );
                sprite = data::patrolSprites + 1680;
                self.drawSprite(
                    self.i32(sprite + field::Sprite_x) as i16,
                    ((self.i32(sprite + field::Sprite_y) as f32)
                        + self.f32(editor + field::MapEditor_commandSlide))
                        as i16,
                    0,
                    self.i32(sprite + field::Sprite_width) as i16,
                    self.i32(sprite + field::Sprite_height) as i16,
                    self.f32(sprite + field::Sprite_u) as u16,
                    self.f32(sprite + field::Sprite_v) as u16,
                    self.f32(sprite + field::Sprite_du) as u16,
                    self.f32(sprite + field::Sprite_dv) as u16,
                    self.u32(sprite + field::Sprite_color),
                );
                self.put_f32(
                    editor + field::MapEditor_commandSlide,
                    if (self.f32(editor + field::MapEditor_commandSlide) + 0.25f32) < 0.0f32 {
                        4.0f32
                    } else if (self.f32(editor + field::MapEditor_commandSlide) + 0.25f32) > 4.0f32
                    {
                        0.0f32
                    } else {
                        self.f32(editor + field::MapEditor_commandSlide) + 0.25f32
                    },
                );
            }
        }
        if (placement >= 0)
            && ((self.i32(editor + field::MapEditor_editingRoute) != 0)
                || (self.i32(editor + field::MapEditor_hasPlacement) == 1))
        {
            id3 = self.i32(
                data::specialCharacters + (self.u8(actor2 + field::Placement_index) as i32) * 4,
            );
            self.sceGuDisable(0);
            self.sceGuDisable(1);
            self.setBlendMode(1);
            self.drawSpriteList(data::patrolSprites, 0, 1, 242);
            self.bindTexture((self.u8(actor2 + field::Placement_index) as i32) + 853);
            self.drawSprite(371, 16, 0, 64, 64, 0, 0, 64, 64, 0xffffffff);
            self.setFontColor(255, 0, 0, 0);
            if (id3 == -1)
                || ((self.i8(data::currentStage + field::MissionStage_gameMode) != 0)
                    && (id3 == -1))
            {
                self.drawCenteredLabel(398.0f32, 73.0f32, data::protagonistLabel);
                self.setFontColor(255, 238, 238, 238);
                self.drawCenteredLabel(397.0f32, 73.0f32, data::protagonistLabel);
            } else {
                self.drawCenteredLabel(398.0f32, 73.0f32, data::paletteCharacterLabels + id3 * 16);
                self.setFontColor(255, 238, 238, 238);
                self.drawCenteredLabel(397.0f32, 73.0f32, data::paletteCharacterLabels + id3 * 16);
            }
            if !(((self.u16(actor2 + field::Placement_flags) as i32) & 64) != 0) {
                self.drawSpriteList(data::patrolSprites, 1, 6, 242);
                number = 100 - (self.i8(actor2 + field::Placement_routeLength) as i32);
                self.put_i32(digits2 + 8, number / 100);
                self.put_i32(digits2 + 4, (number % 100) / 10);
                self.put_i32(digits2 + 0, (number % 100) % 10);
                self.drawSpriteAt(data::mapDigits + self.i32(digits2 + 8) * 48, 404, 8, 242);
                self.drawSpriteAt(data::mapDigits + self.i32(digits2 + 4) * 48, 412, 8, 242);
                self.drawSpriteAt(data::mapDigits + self.i32(digits2 + 0) * 48, 420, 8, 242);
            }
            first = self.i32(editor + field::MapEditor_routeStep) - 2;
            if (first + 5) > (self.i8(actor2 + field::Placement_routeLength) as i32) {
                first = (self.i8(actor2 + field::Placement_routeLength) as i32) - 5;
            }
            if first < 0 {
                first = 0;
            }
            self.bindTexture(243);
            if self.i32(editor + field::MapEditor_routeStep) >= 0 {
                sprite = data::patrolSprites + 288;
                self.drawSprite(
                    372,
                    (((self.i32(editor + field::MapEditor_routeStep) - first) * 24) + 80) as i16,
                    0,
                    self.i32(sprite + field::Sprite_width) as i16,
                    self.i32(sprite + field::Sprite_height) as i16,
                    self.f32(sprite + field::Sprite_u) as u16,
                    self.f32(sprite + field::Sprite_v) as u16,
                    self.f32(sprite + field::Sprite_du) as u16,
                    self.f32(sprite + field::Sprite_dv) as u16,
                    self.u32(sprite + field::Sprite_color),
                );
            }
            i = 0;
            'cycle14: while i < 5 {
                if (self.i8(actor2 + field::Placement_routeLength) as i32) <= (first + i) {
                    break 'cycle14;
                }
                step = (actor2 + field::Placement_route) + (first + i) * 4;
                number = first + i;
                if (first + i) > 100 {
                    self.bindTexture(245);
                } else {
                    self.bindTexture(244);
                }
                self.drawSprite(
                    372,
                    ((i * 24) + 80) as i16,
                    0,
                    24,
                    24,
                    ((number % 10) * 24) as u16,
                    (((number % 100) / 10) * 24) as u16,
                    24,
                    24,
                    0x80ffffff,
                );
                if (self.i8(step + field::RouteCommand_action) as i32) == 1 {
                    sprite = data::patrolSprites
                        + ((self.i8(step + field::RouteCommand_direction) as i32) + 7) * 48;
                } else if (self.i8(step + field::RouteCommand_action) as i32) == 2 {
                    sprite = data::patrolSprites
                        + ((self.i8(step + field::RouteCommand_direction) as i32) + 11) * 48;
                } else if (self.i8(step + field::RouteCommand_action) as i32) == 7 {
                    sprite = data::patrolSprites
                        + ((self.i8(step + field::RouteCommand_direction) as i32) + 35) * 48;
                } else {
                    sprite = data::patrolSprites
                        + ((self.i8(step + field::RouteCommand_action) as i32) + 11) * 48
                }
                self.bindTexture(243);
                self.drawSprite(
                    self.i32(sprite + field::Sprite_x) as i16,
                    ((i * 24) + 80) as i16,
                    0,
                    self.i32(sprite + field::Sprite_width) as i16,
                    self.i32(sprite + field::Sprite_height) as i16,
                    self.f32(sprite + field::Sprite_u) as u16,
                    self.f32(sprite + field::Sprite_v) as u16,
                    self.f32(sprite + field::Sprite_du) as u16,
                    self.f32(sprite + field::Sprite_dv) as u16,
                    self.u32(sprite + field::Sprite_color),
                );
                i = i.wrapping_add(1);
            }
            if !(((self.u16(actor2 + field::Placement_flags) as i32) & 64) != 0) {
                if !(self.i8(actor2 + field::Placement_routeLength) != 0) {
                    self.drawSpriteList(data::patrolSprites + 864, 0, 1, 242);
                } else {
                    fraction =
                        5.0f32 / ((self.i8(actor2 + field::Placement_routeLength) as i32) as f32);
                    if fraction > 1.0f32 {
                        fraction = 1.0f32;
                    }
                    height7 = 116.0f32 * fraction;
                    self.drawSprite(
                        431,
                        (82.0f32
                            + ((116.0f32
                                / ((self.i8(actor2 + field::Placement_routeLength) as i32)
                                    as f32))
                                * (first as f32))) as i16,
                        0,
                        2,
                        height7 as i16,
                        235,
                        0,
                        2,
                        16,
                        0xffffffff,
                    );
                }
            }
        }
        self.sceGuDisable(0);
        self.sceGuDisable(1);
        self.sceGuEnable(10);
        self.sceGuEnable(5);
        if self.i32(editor + field::MapEditor_hasItem) == 1 {
            self.drawSpriteList(data::patrolSprites, 0, 1, 242);
            slot = self.findMapItem(
                self.i32(editor + field::MapEditor_layer),
                self.i32(editor + field::MapEditor_z),
                self.i32(editor + field::MapEditor_x),
            );
            sprite2 = data::mapItemIcons
                + (self.u8(
                    ((self.i32(data::mapData) + field::MapData_items) + slot * 12)
                        + field::ItemPlacement_type,
                ) as i32)
                    * 48;
            self.bindTexture((self.i16(sprite2 + field::Sprite_texture) as i32) + 247);
            self.drawSprite(
                371,
                16,
                0,
                64,
                64,
                self.f32(sprite2 + field::Sprite_u) as u16,
                self.f32(sprite2 + field::Sprite_v) as u16,
                self.f32(sprite2 + field::Sprite_du) as u16,
                self.f32(sprite2 + field::Sprite_dv) as u16,
                self.u32(sprite2 + field::Sprite_color),
            );
            self.setFontColor(255, 0, 0, 0);
            self.drawCenteredLabel(
                398.0f32,
                73.0f32,
                data::mapItemLabels
                    + ((self.u8(
                        ((self.i32(data::mapData) + field::MapData_items) + slot * 12)
                            + field::ItemPlacement_type,
                    ) as i32)
                        - 1)
                        * 16,
            );
            self.setFontColor(255, 238, 238, 238);
            self.drawCenteredLabel(
                397.0f32,
                73.0f32,
                data::mapItemLabels
                    + ((self.u8(
                        ((self.i32(data::mapData) + field::MapData_items) + slot * 12)
                            + field::ItemPlacement_type,
                    ) as i32)
                        - 1)
                        * 16,
            );
        }
        self.bindTexture(242);
        self.sceGuDisable(0);
        self.setBlendMode(1);
        if self.i32(editor + field::MapEditor_category) == 3 {
            tab = 0;
        } else {
            tab = self.i32(editor + field::MapEditor_category) + 1
        }
        self.drawSpriteList(data::mapCategoryTabs + tab * 48, 0, 1, 242);
        self.drawSpriteList(
            self.i32(
                data::miniMapFrames
                    + self.i32(
                        data::mapFrameStyle
                            + (self.i8(data::currentStage + field::MissionStage_mapMode) as i32)
                                * 4,
                    ) * 4,
            ),
            0,
            9,
            242,
        );
        top2 = 8;
        left2 = 8;
        scaleX = 2.0f32;
        scaleZ = 2.0f32;
        if self.i32(editor + field::MapEditor_mapMode) != 1 {
            i = 0;
            'cycle15: while i < self.i32(data::placementCount) {
                actor3 = (self.i32(data::mapData) + field::MapData_placements) + i * 432;
                if ((self.i16(actor3 + field::Placement_slot) as i32) == -1)
                    || !(self.u8(actor3 + field::Placement_active) != 0)
                {
                    i = i.wrapping_add(1);
                    continue 'cycle15;
                }
                if (self.u8(actor3 + field::Placement_layer) as i32)
                    != self.i32(editor + field::MapEditor_layer)
                {
                    color2 = 0xff444444;
                } else if ((self.u16(actor3 + field::Placement_flags) as i32) & 1) != 0 {
                    if (self.u8(actor3 + field::Placement_active) as i32) == 1 {
                        color2 = 0xffff2424;
                    } else {
                        color2 = 0xffff6d24
                    }
                } else if ((self.u16(actor3 + field::Placement_flags) as i32) & 2) != 0 {
                    color2 = 0xffff24ff;
                } else if ((self.u16(actor3 + field::Placement_flags) as i32) & 16) != 0 {
                    color2 = 0xff24ff24;
                } else if ((self.u16(actor3 + field::Placement_flags) as i32) & 4) != 0 {
                    color2 = 0xff24ffff;
                } else if ((self.u16(actor3 + field::Placement_flags) as i32) & 8) != 0 {
                    color2 = 0xff2424ff;
                } else if ((self.u16(actor3 + field::Placement_flags) as i32) & 512) != 0 {
                    color2 = 0xff2491ff;
                } else {
                    color2 = 0xffff24ff
                }
                row = (top2 as i32)
                    + (((((self.u8(actor3 + field::Placement_x) as u32) as f32) * scaleX) as i16)
                        as i32);
                column = (left2 as i32)
                    + (((((self.u8(actor3 + field::Placement_z) as u32) as f32) * scaleZ) as i16)
                        as i32);
                self.drawRectangle(
                    column as i16,
                    row as i16,
                    1,
                    (column + 2) as i16,
                    (row + 2) as i16,
                    color2,
                );
                i = i.wrapping_add(1);
            }
            i = 0;
            'cycle16: while i < self.i32(data::itemPlacementCount) {
                item3 = (self.i32(data::mapData) + field::MapData_items) + i * 12;
                if ((self.i16(item3 + field::ItemPlacement_slot) as i32) == -1)
                    || !(self.u8(item3 + field::ItemPlacement_type) != 0)
                {
                    i = i.wrapping_add(1);
                    continue 'cycle16;
                }
                if (self.u8(item3 + field::ItemPlacement_layer) as i32)
                    != self.i32(editor + field::MapEditor_layer)
                {
                    color2 = 0xff444444;
                } else {
                    color2 = 0xffffff24
                }
                row = (top2 as i32)
                    + (((((self.u8(item3 + field::ItemPlacement_x) as u32) as f32) * scaleX) as i16)
                        as i32);
                column = (left2 as i32)
                    + (((((self.u8(item3 + field::ItemPlacement_z) as u32) as f32) * scaleZ) as i16)
                        as i32);
                self.drawRectangle(
                    column as i16,
                    row as i16,
                    1,
                    (column + 2) as i16,
                    (row + 2) as i16,
                    color2,
                );
                i = i.wrapping_add(1);
            }
        }
        color2 = ((0xff000000
            | (self
                .i32(editor + field::MapEditor_cursorBrightness)
                .wrapping_shl(16) as u32))
            | (self
                .i32(editor + field::MapEditor_cursorBrightness)
                .wrapping_shl(8) as u32))
            | (self.i32(editor + field::MapEditor_cursorBrightness) as u32);
        row = (top2 as i32)
            + ((((self.i32(editor + field::MapEditor_x) as f32) * scaleX) as i16) as i32);
        column = (left2 as i32)
            + ((((self.i32(editor + field::MapEditor_z) as f32) * scaleZ) as i16) as i32);
        self.drawRectangle(
            column as i16,
            row as i16,
            1,
            (column + 2) as i16,
            (row + 2) as i16,
            color2,
        );
        if self.i32(editor + field::MapEditor_cursorDimming) != 0 {
            {
                let place = editor + field::MapEditor_cursorBrightness;
                self.put_i32(place, self.i32(place) + 12);
            };
            if self.i32(editor + field::MapEditor_cursorBrightness) < 0 {
                self.put_i32(editor + field::MapEditor_cursorBrightness, 0);
                self.put_i32(
                    editor + field::MapEditor_cursorDimming,
                    1 - self.i32(editor + field::MapEditor_cursorDimming),
                );
            }
        } else {
            {
                let place = editor + field::MapEditor_cursorBrightness;
                self.put_i32(place, self.i32(place) + 12);
            };
            if self.i32(editor + field::MapEditor_cursorBrightness) > 255 {
                self.put_i32(editor + field::MapEditor_cursorBrightness, 255);
                self.put_i32(
                    editor + field::MapEditor_cursorDimming,
                    1 - self.i32(editor + field::MapEditor_cursorDimming),
                );
            }
        }
        style = self.i32(
            data::mapFrameStyle
                + (self.i8(data::currentStage + field::MissionStage_mapMode) as i32) * 4,
        );
        self.drawSpriteList(self.i32(data::mapLayerTabs + style * 4) + 192, 0, 1, 242);
        self.drawSpriteList(
            self.i32(data::mapLayerTabs + style * 4)
                + self.i32(editor + field::MapEditor_layer) * 48,
            0,
            1,
            242,
        );
        zTens = self.i32(editor + field::MapEditor_z) / 10;
        zOnes = self.i32(editor + field::MapEditor_z) % 10;
        xTens = (((self.u8(data::stageMap + field::MapData_width) as i32)
            - self.i32(editor + field::MapEditor_x))
            - 1)
            / 10;
        xOnes = (((self.u8(data::stageMap + field::MapData_width) as i32)
            - self.i32(editor + field::MapEditor_x))
            - 1)
            % 10;
        self.drawSpriteAt(
            data::mapDigits + zTens * 48,
            self.i32(data::mapCoordX + style * 4) as i16,
            self.i32(data::mapCoordY + style * 4) as i16,
            242,
        );
        self.drawSpriteAt(
            data::mapDigits + zOnes * 48,
            (self.i32(data::mapCoordX + style * 4) + 8) as i16,
            self.i32(data::mapCoordY + style * 4) as i16,
            242,
        );
        self.drawSpriteAt(
            data::mapDigits + 480,
            (self.i32(data::mapCoordX + style * 4) + 16) as i16,
            self.i32(data::mapCoordY + style * 4) as i16,
            242,
        );
        self.drawSpriteAt(
            data::mapDigits + xTens * 48,
            (self.i32(data::mapCoordX + style * 4) + 24) as i16,
            self.i32(data::mapCoordY + style * 4) as i16,
            242,
        );
        self.drawSpriteAt(
            data::mapDigits + xOnes * 48,
            (self.i32(data::mapCoordX + style * 4) + 32) as i16,
            self.i32(data::mapCoordY + style * 4) as i16,
            242,
        );
        self.drawHeightGauge(editor);
        if !(self.i32(editor + field::MapEditor_editingRoute) != 0) {
            self.drawMapPalette(editor + field::MapEditor_task);
        }
        self.sceGuDisable(0);
        if self.i32(editor + field::MapEditor_paletteOpen) != 0 {
            self.bindTexture(242);
            self.setBlendMode(1);
            sprite3 = data::paletteArrows;
            self.drawSprite(
                self.i32(sprite3 + field::Sprite_x) as i16,
                ((self.i32(sprite3 + field::Sprite_y) as f32)
                    - self.f32(editor + field::MapEditor_arrowSlide)) as i16,
                0,
                self.i32(sprite3 + field::Sprite_width) as i16,
                self.i32(sprite3 + field::Sprite_height) as i16,
                self.f32(sprite3 + field::Sprite_u) as u16,
                self.f32(sprite3 + field::Sprite_v) as u16,
                self.f32(sprite3 + field::Sprite_du) as u16,
                self.f32(sprite3 + field::Sprite_dv) as u16,
                self.u32(sprite3 + field::Sprite_color),
            );
            sprite3 = data::paletteArrows + 48;
            self.drawSprite(
                self.i32(sprite3 + field::Sprite_x) as i16,
                ((self.i32(sprite3 + field::Sprite_y) as f32)
                    + self.f32(editor + field::MapEditor_arrowSlide)) as i16,
                0,
                self.i32(sprite3 + field::Sprite_width) as i16,
                self.i32(sprite3 + field::Sprite_height) as i16,
                self.f32(sprite3 + field::Sprite_u) as u16,
                self.f32(sprite3 + field::Sprite_v) as u16,
                self.f32(sprite3 + field::Sprite_du) as u16,
                self.f32(sprite3 + field::Sprite_dv) as u16,
                self.u32(sprite3 + field::Sprite_color),
            );
            sprite3 = data::paletteArrows + 96;
            self.drawSprite(
                ((self.i32(sprite3 + field::Sprite_x) as f32)
                    - self.f32(editor + field::MapEditor_arrowSlide)) as i16,
                self.i32(sprite3 + field::Sprite_y) as i16,
                0,
                self.i32(sprite3 + field::Sprite_width) as i16,
                self.i32(sprite3 + field::Sprite_height) as i16,
                self.f32(sprite3 + field::Sprite_u) as u16,
                self.f32(sprite3 + field::Sprite_v) as u16,
                self.f32(sprite3 + field::Sprite_du) as u16,
                self.f32(sprite3 + field::Sprite_dv) as u16,
                self.u32(sprite3 + field::Sprite_color),
            );
            sprite3 = data::paletteArrows + 144;
            self.drawSprite(
                ((self.i32(sprite3 + field::Sprite_x) as f32)
                    + self.f32(editor + field::MapEditor_arrowSlide)) as i16,
                self.i32(sprite3 + field::Sprite_y) as i16,
                0,
                self.i32(sprite3 + field::Sprite_width) as i16,
                self.i32(sprite3 + field::Sprite_height) as i16,
                self.f32(sprite3 + field::Sprite_u) as u16,
                self.f32(sprite3 + field::Sprite_v) as u16,
                self.f32(sprite3 + field::Sprite_du) as u16,
                self.f32(sprite3 + field::Sprite_dv) as u16,
                self.u32(sprite3 + field::Sprite_color),
            );
            self.put_f32(
                editor + field::MapEditor_arrowSlide,
                if (self.f32(editor + field::MapEditor_arrowSlide) + 0.25f32) < 0.0f32 {
                    4.0f32
                } else if (self.f32(editor + field::MapEditor_arrowSlide) + 0.25f32) > 4.0f32 {
                    0.0f32
                } else {
                    self.f32(editor + field::MapEditor_arrowSlide) + 0.25f32
                },
            );
        }
        if (self.i32(editor + field::MapEditor_category) == 3)
            || (self.i32(editor + field::MapEditor_category) == 0)
        {
            if self.i32(editor + field::MapEditor_category) == 3 {
                tile3 = self.i32(data::tileInfo)
                    + ((self.i8((data::stageMap + field::MapData_tileStarts)
                        + self.i32(editor + field::MapEditor_layer) * 1)
                        as i32)
                        + self.i32(self.i32(editor + field::MapEditor_selected)))
                        * 16;
                if ((self.u32(tile3 + field::TileInfo_flags) & 0x40000000) != 0)
                    && ((self.u32(tile3 + field::TileInfo_flags) & 0x20000000) != 0)
                {
                } else if (self.u32(tile3 + field::TileInfo_flags) & 0x40000000) != 0 {
                    self.drawSpriteList(data::paletteArrows + 192, 0, 2, 242);
                    self.drawSpriteList(data::paletteArrows + 384, 0, 1, 242);
                } else if (self.u32(tile3 + field::TileInfo_flags) & 0x20000000) != 0 {
                    self.drawSpriteList(data::paletteArrows + 192, 0, 2, 242);
                    self.drawSpriteList(data::paletteArrows + 336, 0, 1, 242);
                } else {
                    self.drawSpriteList(data::paletteArrows + 192, 0, 3, 242);
                }
            } else {
                self.drawSpriteList(data::paletteArrows + 192, 0, 3, 242);
            }
        }
        remaining = -1;
        if self.i32(editor + field::MapEditor_category) != 3 {
            if self.i32(editor + field::MapEditor_category) == 0 {
                remaining = 256 - self.i32(self.i32(data::mapData) + field::MapData_activeObjects);
            } else if self.i32(editor + field::MapEditor_category) == 1 {
                remaining = self.i32(data::placementCount)
                    - self.i32(self.i32(data::mapData) + field::MapData_activePlacements);
            } else if self.i32(editor + field::MapEditor_category) == 2 {
                remaining = self.i32(data::itemPlacementCount)
                    - self.i32(self.i32(data::mapData) + field::MapData_itemCount);
            }
        }
        if remaining >= 0 {
            self.drawSpriteList(data::mapToolLabel, 0, 1, 242);
            self.put_i32(digits3 + 8, remaining / 100);
            self.put_i32(digits3 + 4, (remaining % 100) / 10);
            self.put_i32(digits3 + 0, (remaining % 100) % 10);
            self.drawSpriteAt(data::mapDigits + self.i32(digits3 + 8) * 48, 264, 24, 242);
            self.drawSpriteAt(data::mapDigits + self.i32(digits3 + 4) * 48, 272, 24, 242);
            self.drawSpriteAt(data::mapDigits + self.i32(digits3 + 0) * 48, 280, 24, 242);
        }
        if self.i32(data::mapError) != -1 {
            self.drawSpriteList(
                data::placementErrors + self.i32(data::mapError) * 48,
                0,
                1,
                246,
            );
            self.put_i32(
                data::mapErrorTimer,
                self.i32(data::mapErrorTimer).wrapping_sub(1),
            );
            if self.i32(data::mapErrorTimer) < 0 {
                self.put_i32(data::mapError, -1);
                self.put_i32(data::mapErrorTimer, 30);
            }
        }
        if (self.i32(editor + field::MapEditor_menuOpen) == 1)
            && (self.i32(editor + field::MapEditor_step) == 1)
        {
            self.drawSpriteList(data::mapMenuSprites, 0, 2, 242);
            sprite4 = data::mapMenuSprites + 528;
            self.drawSprite(
                self.i32(sprite4 + field::Sprite_x) as i16,
                (self.i32(sprite4 + field::Sprite_y)
                    + (self.i32(editor + field::MapEditor_command) * 24)) as i16,
                0,
                self.i32(sprite4 + field::Sprite_width) as i16,
                self.i32(sprite4 + field::Sprite_height) as i16,
                self.f32(sprite4 + field::Sprite_u) as u16,
                self.f32(sprite4 + field::Sprite_v) as u16,
                self.f32(sprite4 + field::Sprite_du) as u16,
                self.f32(sprite4 + field::Sprite_dv) as u16,
                self.u32(sprite4 + field::Sprite_color),
            );
            if self.i8(data::currentStage + field::MissionStage_gameMode) != 0 {
                self.drawSpriteList(data::mapMenuSprites, 2, 3, 242);
                sprite4 = data::mapMenuSprites + 144;
                self.drawSprite(
                    self.i32(sprite4 + field::Sprite_x) as i16,
                    self.i32(sprite4 + field::Sprite_y) as i16,
                    0,
                    self.i32(sprite4 + field::Sprite_width) as i16,
                    self.i32(sprite4 + field::Sprite_height) as i16,
                    self.f32(sprite4 + field::Sprite_u) as u16,
                    self.f32(sprite4 + field::Sprite_v) as u16,
                    self.f32(sprite4 + field::Sprite_du) as u16,
                    self.f32(sprite4 + field::Sprite_dv) as u16,
                    0x40ffffff,
                );
                self.drawSpriteList(data::mapMenuSprites, 4, 9, 242);
            } else {
                self.drawSpriteList(data::mapMenuSprites, 2, 9, 242);
            }
            sprite4 = data::mapMenuSprites + 432;
            self.drawSprite(
                self.i32(sprite4 + field::Sprite_x) as i16,
                ((self.i32(sprite4 + field::Sprite_y) as f32)
                    - self.f32(editor + field::MapEditor_commandSlide)) as i16,
                0,
                self.i32(sprite4 + field::Sprite_width) as i16,
                self.i32(sprite4 + field::Sprite_height) as i16,
                self.f32(sprite4 + field::Sprite_u) as u16,
                self.f32(sprite4 + field::Sprite_v) as u16,
                self.f32(sprite4 + field::Sprite_du) as u16,
                self.f32(sprite4 + field::Sprite_dv) as u16,
                self.u32(sprite4 + field::Sprite_color),
            );
            sprite4 = data::mapMenuSprites + 480;
            self.drawSprite(
                self.i32(sprite4 + field::Sprite_x) as i16,
                ((self.i32(sprite4 + field::Sprite_y) as f32)
                    + self.f32(editor + field::MapEditor_commandSlide)) as i16,
                0,
                self.i32(sprite4 + field::Sprite_width) as i16,
                self.i32(sprite4 + field::Sprite_height) as i16,
                self.f32(sprite4 + field::Sprite_u) as u16,
                self.f32(sprite4 + field::Sprite_v) as u16,
                self.f32(sprite4 + field::Sprite_du) as u16,
                self.f32(sprite4 + field::Sprite_dv) as u16,
                self.u32(sprite4 + field::Sprite_color),
            );
            if !(self.i32(editor + field::MapEditor_prompt) != 0) {
                self.put_f32(
                    editor + field::MapEditor_commandSlide,
                    if (self.f32(editor + field::MapEditor_commandSlide) + 0.25f32) < 0.0f32 {
                        4.0f32
                    } else if (self.f32(editor + field::MapEditor_commandSlide) + 0.25f32) > 4.0f32
                    {
                        0.0f32
                    } else {
                        self.f32(editor + field::MapEditor_commandSlide) + 0.25f32
                    },
                );
            }
            sprite4 = data::mapMenuSprites + 576;
            self.drawSprite(
                (self.i32(sprite4 + field::Sprite_x)
                    + self.i32(
                        data::mapPointerX + self.i32(editor + field::MapEditor_commandTimer) * 4,
                    )) as i16,
                ((self.i32(sprite4 + field::Sprite_y)
                    + (self.i32(editor + field::MapEditor_command) * 24))
                    + self.i32(
                        data::mapPointerY + self.i32(editor + field::MapEditor_commandTimer) * 4,
                    )) as i16,
                0,
                self.i32(sprite4 + field::Sprite_width) as i16,
                self.i32(sprite4 + field::Sprite_height) as i16,
                self.f32(sprite4 + field::Sprite_u) as u16,
                self.f32(sprite4 + field::Sprite_v) as u16,
                self.f32(sprite4 + field::Sprite_du) as u16,
                self.f32(sprite4 + field::Sprite_dv) as u16,
                self.u32(sprite4 + field::Sprite_color),
            );
            if self.i32(editor + field::MapEditor_commandTimer) != 0 {
                self.put_i32(
                    editor + field::MapEditor_commandTimer,
                    self.i32(editor + field::MapEditor_commandTimer)
                        .wrapping_sub(1),
                );
            }
        }
        if !(self.i32(editor + field::MapEditor_prompt) != 0) {
            self.drawSpriteList(data::mapControlHints, 0, 1, 242);
            if (self.i32(editor + field::MapEditor_step) != 2)
                && ((self.i32(editor + field::MapEditor_step) as u32) < 17)
            {
                if !(self.i32(editor + field::MapEditor_editingRoute) != 0)
                    && !(self.i32(editor + field::MapEditor_paletteOpen) != 0)
                {
                    self.drawSpriteList(data::mapControlHints + 48, 0, 1, 242);
                } else if (self.i32(editor + field::MapEditor_editingRoute) != 0)
                    && (self.i32(editor + field::MapEditor_actionMenu) != 1)
                {
                    self.drawSpriteList(data::mapControlHints + 4608, 0, 1, 242);
                }
                if self.i32(editor + field::MapEditor_menuOpen) == 1 {
                    self.drawSpriteList(data::mapControlHints, 94, 96, 242);
                } else if self.i32(editor + field::MapEditor_category) == 3 {
                    tile4 = (self.i32(data::mapData) + field::MapData_tiles)
                        + ((self.i32(editor + field::MapEditor_x) as u32).wrapping_add(
                            (self
                                .u32(self.i32(data::mapData) + field::MapData_layerSize)
                                .wrapping_mul(self.i32(editor + field::MapEditor_layer) as u32)
                                as u32)
                                .wrapping_add(
                                    ((self.u8(self.i32(data::mapData) + field::MapData_width)
                                        as i32)
                                        * self.i32(editor + field::MapEditor_z))
                                        as u32,
                                ),
                        ) as i32)
                            * 44;
                    if (self.u8(tile4 + field::MapTile_type) as i32)
                        == ((self.i8((data::stageMap + field::MapData_tileStarts)
                            + self.i32(editor + field::MapEditor_layer) * 1)
                            as i32)
                            + self.i32(self.i32(editor + field::MapEditor_selected)))
                    {
                        self.drawSpriteList(data::mapControlHints, 10, 20, 242);
                    } else {
                        self.drawSpriteList(data::mapControlHints, 2, 10, 242);
                    }
                } else if self.i32(editor + field::MapEditor_category) == 0 {
                    if self.findMapObject(
                        self.i32(editor + field::MapEditor_layer),
                        self.i32(editor + field::MapEditor_z),
                        self.i32(editor + field::MapEditor_x),
                    ) >= 0
                    {
                        self.drawSpriteList(data::mapControlHints, 28, 34, 242);
                    } else {
                        self.drawSpriteList(data::mapControlHints, 20, 28, 242);
                    }
                } else if self.i32(editor + field::MapEditor_category) == 2 {
                    if self.hasItemPlacement(
                        self.i32(editor + field::MapEditor_layer),
                        self.i32(editor + field::MapEditor_z),
                        self.i32(editor + field::MapEditor_x),
                    ) > 0
                    {
                        self.drawSpriteList(data::mapControlHints, 40, 48, 242);
                    } else {
                        self.drawSpriteList(data::mapControlHints, 34, 40, 242);
                    }
                } else if self.i32(editor + field::MapEditor_category) == 1 {
                    if !(self.i32(editor + field::MapEditor_editingRoute) != 0) {
                        if self.i32(editor + field::MapEditor_hasPlacement) == 1 {
                            self.drawSpriteList(data::mapControlHints, 56, 66, 242);
                        } else {
                            self.drawSpriteList(data::mapControlHints, 48, 56, 242);
                        }
                    } else if self.i32(editor + field::MapEditor_reservedD0) != 0 {
                        self.drawSpriteList(data::mapControlHints, 74, 76, 242);
                    } else if self.i32(editor + field::MapEditor_actionMenu) == 1 {
                        self.drawSpriteList(data::mapControlHints, 88, 94, 242);
                    } else if !(self.i32(editor + field::MapEditor_routeMode) != 0) {
                        self.drawSpriteList(data::mapControlHints, 66, 74, 242);
                    } else if self.i32(editor + field::MapEditor_routeMode) == 1 {
                        self.drawSpriteList(data::mapControlHints, 76, 84, 242);
                    } else {
                        self.drawSpriteList(data::mapControlHints, 84, 88, 242);
                    }
                }
            }
        }
        if (self.i32(editor + field::MapEditor_prompt) != 0)
            && ((self.i32(editor + field::MapEditor_step) as u32) < 20)
        {
            self.bindTexture(250);
            self.setBlendMode(1);
            self.drawSprite(0, 0, 0, 480, 272, 216, 8, 32, 32, 0xffffffff);
            self.drawSprite(112, 240, 0, 32, 32, 0, 0, 32, 32, 0xffffffff);
            self.drawSprite(272, 240, 0, 32, 32, 32, 0, 32, 32, 0xffffffff);
            self.drawSprite(144, 248, 0, 64, 16, 64, 32, 64, 16, 0xffffffff);
            self.drawSprite(304, 248, 0, 64, 16, 64, 48, 64, 16, 0xffffffff);
            if self.i32(editor + field::MapEditor_prompt) == 1 {
                self.drawSprite(112, 70, 0, 256, 24, 0, 72, 256, 24, 0xffffffff);
            } else {
                self.drawSprite(112, 70, 0, 256, 24, 0, 100, 256, 24, 0xffffffff);
            }
            self.drawSprite(192, 132, 0, 96, 96, 160, 0, 48, 48, 0xffffffff);
            self.drawSprite(
                208,
                (152 + (self.i32(editor + field::MapEditor_answer) * 32)) as i16,
                0,
                64,
                24,
                0,
                32,
                64,
                24,
                0xffffffff,
            );
            self.drawSprite(208, 152, 0, 64, 24, 128, 48, 64, 24, 0xffffffff);
            self.drawSprite(208, 184, 0, 64, 24, 192, 48, 64, 24, 0xffffffff);
            self.drawSprite(
                224,
                (136.0f32 - self.f32(editor + field::MapEditor_answerSlide)) as i16,
                0,
                32,
                16,
                64,
                0,
                32,
                16,
                0xffffffff,
            );
            self.drawSprite(
                224,
                (208.0f32 + self.f32(editor + field::MapEditor_answerSlide)) as i16,
                0,
                32,
                16,
                64,
                16,
                32,
                16,
                0xffffffff,
            );
            self.put_f32(
                editor + field::MapEditor_answerSlide,
                if (self.f32(editor + field::MapEditor_answerSlide) + 0.25f32) < 0.0f32 {
                    4.0f32
                } else if (self.f32(editor + field::MapEditor_answerSlide) + 0.25f32) > 4.0f32 {
                    0.0f32
                } else {
                    self.f32(editor + field::MapEditor_answerSlide) + 0.25f32
                },
            );
            x3 = 272;
            y3 = 128 + (self.i32(editor + field::MapEditor_answer) * 32);
            x3 = x3
                + self.i32(data::mapPointerX + self.i32(editor + field::MapEditor_answerTimer) * 4);
            y3 = y3
                + self.i32(data::mapPointerY + self.i32(editor + field::MapEditor_answerTimer) * 4);
            self.drawSprite(x3 as i16, y3 as i16, 0, 28, 48, 128, 0, 32, 48, 0xffffffff);
            if self.i32(editor + field::MapEditor_answerTimer) != 0 {
                self.put_i32(
                    editor + field::MapEditor_answerTimer,
                    self.i32(editor + field::MapEditor_answerTimer)
                        .wrapping_sub(1),
                );
            }
        }
        tile5 = (self.i32(data::mapData) + field::MapData_tiles)
            + ((self.i32(editor + field::MapEditor_x) as u32).wrapping_add(
                (self
                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                    .wrapping_mul(self.i32(editor + field::MapEditor_layer) as u32)
                    as u32)
                    .wrapping_add(
                        ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                            * self.i32(editor + field::MapEditor_z)) as u32,
                    ),
            ) as i32)
                * 44;
    }
}
