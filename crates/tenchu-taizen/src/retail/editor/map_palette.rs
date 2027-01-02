use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawMapPalette(&self, task: i32) {
        let locals = self.locals(400);
        let model = locals.at(0);
        let rotation = locals.at(64);
        let offset = locals.at(128);
        let scale = locals.at(192);
        let origin = locals.at(256);
        let mut screen: i32 = 0;
        let mut preview: i32 = 0;
        let mut layout: i32 = 0;
        let mut sprite: i32 = 0;
        let mut x: i32 = 0;
        let mut face: i32 = 0;
        let mut index: i32 = 0;
        let mut count: i32 = 0;
        let mut slide: i32 = 0;
        let mut batch: i32 = 0;
        let mut editor: i32 = 0;
        let mut i: i32 = 0;
        let mut placed: i32 = 0;
        let eye = locals.at(272);
        let center = locals.at(288);
        let up = locals.at(304);
        let mut variants: i32 = 0;
        let mut shape: i32 = 0;
        let mut info: i32 = 0;
        let mut vertices: i32 = 0;
        let digits = locals.at(320);
        let eye2 = locals.at(336);
        let center2 = locals.at(352);
        let up2 = locals.at(368);
        let mut remaining: i32 = 0;
        let mut info2: i32 = 0;
        let mut vertices2: i32 = 0;
        let mut label: i32 = 0;
        let mut label2: i32 = 0;
        let mut id: i32 = 0;
        let mut used: i32 = 0;
        let mut remaining2: i32 = 0;
        let digits2 = locals.at(384);
        editor = task;
        self.clearBytes(origin, 16);
        self.sceGuDepthMask(0);
        self.sceGuEnable(1);
        self.sceGuDisable(0);
        self.sceGuDepthFunc(1);
        self.setBlendMode(5);
        self.sceGuDisable(10);
        screen = self.screenVertices();
        self.put_u32((screen + 0) + field::ScreenVertex_color, 0xffffff);
        self.put_i16((screen + 0) + field::ScreenVertex_x, 0);
        self.put_i16((screen + 0) + field::ScreenVertex_y, 88);
        self.put_u16((screen + 0) + field::ScreenVertex_depth, 0xffff);
        self.put_u32((screen + 12) + field::ScreenVertex_color, 0xffffff);
        self.put_i16((screen + 12) + field::ScreenVertex_x, 480);
        self.put_i16((screen + 12) + field::ScreenVertex_y, 272);
        self.put_u16((screen + 12) + field::ScreenVertex_depth, 0xffff);
        self.drawScreenRects(2);
        self.sceGuDepthFunc(5);
        self.setBlendMode(1);
        if self.i32(editor + field::MapEditor_paletteOpen) != 0 {
            self.memset(eye, 0, 12);
            self.put_f32(eye + 0, 0.0f32);
            self.put_f32(eye + 4, 1000.0f32);
            self.put_f32(eye + 8, 1800.0f32);
            self.memset(center, 0, 12);
            self.put_f32(center + 0, 0.0f32);
            self.memset(up, 0, 12);
            self.put_f32(up + 0, 0.0f32);
            self.put_f32(up + 4, 1.0f32);
            self.put_f32(up + 8, 0.0f32);
            self.gumMatrixMode(1);
            self.gumLoadIdentity();
            self.gumLookAt(eye, center, up);
            self.gumUpdateMatrix();
            self.sceGuDisable(5);
            self.sceGuFrontFace(1);
            self.rotateMatrixY(
                rotation,
                data::identityMatrix,
                3.1415927410125732f32 / 4.0f32,
            );
            self.defaultMatrix(scale);
            self.defaultMatrix(offset);
            index = self.i32(self.i32(editor + field::MapEditor_selected)) + 1;
            count = self.i8((data::stageMap + field::MapData_selectionLimits)
                + (if self.i32(editor + field::MapEditor_category) == 3 {
                    self.i32(editor + field::MapEditor_category)
                        + self.i32(editor + field::MapEditor_layer)
                } else {
                    self.i32(editor + field::MapEditor_category)
                }) * 1) as i32;
            {
                i = 0;
                x = 108;
            };
            'cycle1: while i < 7 {
                if i >= count {
                    break 'cycle1;
                }
                if index > count {
                    index = 0;
                    {
                        {
                            i = i.wrapping_add(1);
                            x = x + 48;
                        };
                        {
                            let prior_value = index;
                            index = prior_value.wrapping_add(1);
                        }
                    };
                    continue 'cycle1;
                }
                if i > self.i32(editor + field::MapEditor_visibleChoices) {
                    {
                        {
                            i = i.wrapping_add(1);
                            x = x + 48;
                        };
                        {
                            let prior_value = index;
                            index = prior_value.wrapping_add(1);
                        }
                    };
                    continue 'cycle1;
                }
                if i >= self.i32(editor + field::MapEditor_visibleChoices) {
                    slide = self.i32(editor + field::MapEditor_choiceSlide);
                } else {
                    slide = 0
                }
                if (self.i32(editor + field::MapEditor_category) == 3)
                    && ((self.u32(
                        (self.i32(data::tileInfo)
                            + ((self.i8((data::stageMap + field::MapData_tileStarts)
                                + self.i32(editor + field::MapEditor_layer) * 1)
                                as i32)
                                + index)
                                * 16)
                            + field::TileInfo_flags,
                    ) & 16)
                        != 0)
                {
                    sprite = data::paletteFrames + i * 48;
                    self.setDepthMode(0, 0);
                    self.bindTexture((self.i16(sprite + field::Sprite_texture) as i32) + 242);
                    self.setBlendMode((self.i16(sprite + field::Sprite_blend) as i32) + 1);
                    self.drawSprite(
                        (self.i32(sprite + field::Sprite_x) - slide) as i16,
                        self.i32(sprite + field::Sprite_y) as i16,
                        0,
                        self.i32(sprite + field::Sprite_width) as i16,
                        self.i32(sprite + field::Sprite_height) as i16,
                        self.f32(sprite + field::Sprite_u) as u16,
                        self.f32(sprite + field::Sprite_v) as u16,
                        self.f32(sprite + field::Sprite_du) as u16,
                        self.f32(sprite + field::Sprite_dv) as u16,
                        0xffff0000,
                    );
                } else {
                    sprite = data::paletteFrames + i * 48;
                    self.setDepthMode(0, 0);
                    self.bindTexture((self.i16(sprite + field::Sprite_texture) as i32) + 242);
                    self.setBlendMode((self.i16(sprite + field::Sprite_blend) as i32) + 1);
                    self.drawSprite(
                        (self.i32(sprite + field::Sprite_x) - slide) as i16,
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
                }
                if i >= self.i32(editor + field::MapEditor_visibleChoices) {
                    {
                        {
                            i = i.wrapping_add(1);
                            x = x + 48;
                        };
                        {
                            let prior_value = index;
                            index = prior_value.wrapping_add(1);
                        }
                    };
                    continue 'cycle1;
                }
                if (self.i32(editor + field::MapEditor_category) == 3)
                    || (self.i32(editor + field::MapEditor_category) == 0)
                {
                    if self.i32(editor + field::MapEditor_category) == 3 {
                        placed = self.u8(((self.i32(data::mapData) + field::MapData_tiles)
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
                                * 44)
                            + field::MapTile_type) as i32;
                        if placed
                            == ((self.i8((data::stageMap + field::MapData_tileStarts)
                                + self.i32(editor + field::MapEditor_layer) * 1)
                                as i32)
                                + index)
                        {
                            self.put_i32(
                                data::paletteBlinkTimer,
                                self.i32(data::paletteBlinkTimer).wrapping_sub(1),
                            );
                            if self.i32(data::paletteBlinkTimer) < 0 {
                                self.put_i32(data::paletteBlinkTimer, 15);
                                self.put_i32(
                                    data::showMatchingChoice,
                                    1 - self.i32(data::showMatchingChoice),
                                );
                            }
                            if !(self.i32(data::showMatchingChoice) != 0) {
                                {
                                    {
                                        i = i.wrapping_add(1);
                                        x = x + 48;
                                    };
                                    {
                                        let prior_value = index;
                                        index = prior_value.wrapping_add(1);
                                    }
                                };
                                continue 'cycle1;
                            }
                        }
                    } else {
                        placed = self.findTileObjectRoot(
                            self.i32(editor + field::MapEditor_layer),
                            self.i32(editor + field::MapEditor_z),
                            self.i32(editor + field::MapEditor_x),
                        );
                        if placed != -1 {
                            placed = self.u16(
                                ((self.i32(data::mapData) + field::MapData_objects) + placed * 112)
                                    + field::MapObject_type,
                            ) as i32;
                        }
                        if placed == index {
                            self.put_i32(
                                data::paletteBlinkTimer,
                                self.i32(data::paletteBlinkTimer).wrapping_sub(1),
                            );
                            if self.i32(data::paletteBlinkTimer) < 0 {
                                self.put_i32(data::paletteBlinkTimer, 15);
                                self.put_i32(
                                    data::showMatchingChoice,
                                    1 - self.i32(data::showMatchingChoice),
                                );
                            }
                            if !(self.i32(data::showMatchingChoice) != 0) {
                                {
                                    {
                                        i = i.wrapping_add(1);
                                        x = x + 48;
                                    };
                                    {
                                        let prior_value = index;
                                        index = prior_value.wrapping_add(1);
                                    }
                                };
                                continue 'cycle1;
                            }
                        }
                    }
                    self.sceGuEnable(0);
                    self.sceGuDisable(4);
                    self.sceGuEnable(1);
                    self.sceGuDepthMask(0);
                    self.sceGuViewport(1932 + (i * 48), 2140, 480, 272);
                    if self.i32(editor + field::MapEditor_category) == 3 {
                        variants = self.i8((self.i32(data::tileInfo)
                            + ((self.i8((data::stageMap + field::MapData_tileStarts)
                                + self.i32(editor + field::MapEditor_layer) * 1)
                                as i32)
                                + index)
                                * 16)
                            + field::TileInfo_variants) as i32;
                        shape = self.u8((self.i32(data::tileInfo)
                            + ((self.i8((data::stageMap + field::MapData_tileStarts)
                                + self.i32(editor + field::MapEditor_layer) * 1)
                                as i32)
                                + index)
                                * 16)
                            + field::TileInfo_shape) as i32;
                        if (variants != 1) && (shape == 10) {
                            preview = self.i32(data::terrainModels)
                                + (self.u8(self.i32(data::tileVariants)
                                    + ((self.u8((self.i32(data::tileInfo)
                                        + ((self.i8((data::stageMap + field::MapData_tileStarts)
                                            + self.i32(editor + field::MapEditor_layer) * 1)
                                            as i32)
                                            + index)
                                            * 16)
                                        + field::TileInfo_firstModel)
                                        as i32)
                                        + (variants - 1))
                                        * 1) as i32)
                                    * 12;
                        } else {
                            preview = self.i32(data::terrainModels)
                                + (self.u8(self.i32(data::tileVariants)
                                    + (self.u8((self.i32(data::tileInfo)
                                        + ((self.i8((data::stageMap + field::MapData_tileStarts)
                                            + self.i32(editor + field::MapEditor_layer) * 1)
                                            as i32)
                                            + index)
                                            * 16)
                                        + field::TileInfo_firstModel)
                                        as i32)
                                        * 1) as i32)
                                    * 12
                        }
                    } else {
                        preview = self.i32(data::tileModels) + index * 12
                    }
                    batch = self.i32(preview + field::TileModel_batches);
                    if self.i32(editor + field::MapEditor_category) == 3 {
                        layout = self.i32(
                            data::tileThumbnails
                                + (self.i8(data::currentStage + field::MissionStage_mapMode)
                                    as i32)
                                    * 4,
                        );
                        layout = layout
                            + ((self.i8((data::stageMap + field::MapData_tileStarts)
                                + self.i32(editor + field::MapEditor_layer) * 1)
                                as i32)
                                + index)
                                * 32;
                    } else {
                        layout = self.i32(
                            data::objectThumbnails
                                + (self.i8(data::currentStage + field::MissionStage_mapMode)
                                    as i32)
                                    * 4,
                        );
                        layout = layout + index * 32;
                    }
                    self.defaultMatrix(scale);
                    self.defaultMatrix(offset);
                    self.put_f32(
                        ((scale + field::Matrix_column) + 0) + field::Vec4_x,
                        self.f32((layout + field::PreviewLayout_scale) + field::Vec4_x),
                    );
                    self.put_f32(
                        ((scale + field::Matrix_column) + 16) + field::Vec4_y,
                        self.f32((layout + field::PreviewLayout_scale) + field::Vec4_y),
                    );
                    self.put_f32(
                        ((scale + field::Matrix_column) + 32) + field::Vec4_z,
                        self.f32((layout + field::PreviewLayout_scale) + field::Vec4_z),
                    );
                    if self.i32(editor + field::MapEditor_category) == 0 {
                        info = self.i32(data::objectInfo) + index * 48;
                        self.put_f32(
                            ((offset + field::Matrix_column) + 48) + field::Vec4_x,
                            -((self.f32(info + field::MapObjectInfo_maxX)
                                + self.f32(info + field::MapObjectInfo_minX))
                                / 2.0f32),
                        );
                        self.put_f32(
                            ((offset + field::Matrix_column) + 48) + field::Vec4_y,
                            0.0f32,
                        );
                        self.put_f32(
                            ((offset + field::Matrix_column) + 48) + field::Vec4_z,
                            (self.f32(info + field::MapObjectInfo_maxZ)
                                + self.f32(info + field::MapObjectInfo_minZ))
                                / 2.0f32,
                        );
                        self.put_f32(
                            ((offset + field::Matrix_column) + 48) + field::Vec4_w,
                            1.0f32,
                        );
                        self.multiplyMatrices(scale, offset, scale);
                        self.multiplyMatrices(model, scale, rotation);
                        self.multiplyMatrices(model, model, offset);
                        self.translateMatrix(offset, layout + field::PreviewLayout_offset);
                        self.multiplyMatrices(model, offset, model);
                    } else {
                        self.put_f32(
                            ((offset + field::Matrix_column) + 48) + field::Vec4_x,
                            self.f32((layout + field::PreviewLayout_offset) + field::Vec4_x),
                        );
                        self.put_f32(
                            ((offset + field::Matrix_column) + 48) + field::Vec4_y,
                            self.f32((layout + field::PreviewLayout_offset) + field::Vec4_y),
                        );
                        self.put_f32(
                            ((offset + field::Matrix_column) + 48) + field::Vec4_z,
                            self.f32((layout + field::PreviewLayout_offset) + field::Vec4_z),
                        );
                        self.multiplyMatrices(model, scale, rotation);
                        self.multiplyMatrices(model, model, offset);
                    }
                    self.sceGuSetMatrix(2, model);
                    face = 0;
                    'cycle2: while face < 6 {
                        if self.u16(batch + field::DrawBatch_count) != 0 {
                            self.bindTexture(
                                (self.u8(batch + field::DrawBatch_texture) as i32) + 587,
                            );
                            vertices = self.i32(batch + field::DrawBatch_data);
                            vertices = vertices + 16;
                            if self.u8(batch + field::DrawBatch_groupSize) != 0 {
                                self.sceGuDrawArrayN(
                                    4,
                                    449,
                                    self.u8(batch + field::DrawBatch_groupSize) as i32,
                                    self.u16(batch + field::DrawBatch_count) as i32,
                                    0,
                                    vertices,
                                );
                            } else {
                                self.sceGuDrawArray(
                                    3,
                                    449,
                                    self.u16(batch + field::DrawBatch_count) as i32,
                                    0,
                                    vertices,
                                );
                            }
                        }
                        {
                            face = face.wrapping_add(1);
                            {
                                let prior_value = batch;
                                batch = prior_value.wrapping_add(8);
                            }
                        };
                    }
                    if self.i32(editor + field::MapEditor_category) == 3 {
                        if (self.u32(
                            (self.i32(data::tileInfo)
                                + ((self.i8((data::stageMap + field::MapData_tileStarts)
                                    + self.i32(editor + field::MapEditor_layer) * 1)
                                    as i32)
                                    + index)
                                    * 16)
                                + field::TileInfo_flags,
                        ) & 0x10000000)
                            != 0
                        {
                            self.drawWaterPreview();
                        }
                        if (self.u32(
                            (self.i32(data::tileInfo)
                                + ((self.i8((data::stageMap + field::MapData_tileStarts)
                                    + self.i32(editor + field::MapEditor_layer) * 1)
                                    as i32)
                                    + index)
                                    * 16)
                                + field::TileInfo_flags,
                        ) & 16)
                            != 0
                        {
                            self.drawDoor(
                                self.i8((self.i32(data::tileInfo)
                                    + ((self.i8((data::stageMap + field::MapData_tileStarts)
                                        + self.i32(editor + field::MapEditor_layer) * 1)
                                        as i32)
                                        + index)
                                        * 16)
                                    + field::TileInfo_doorType)
                                    as i32,
                                45,
                                scale,
                                offset,
                            );
                        }
                        if (self.i8((self.i32(data::tileInfo)
                            + ((self.i8((data::stageMap + field::MapData_tileStarts)
                                + self.i32(editor + field::MapEditor_layer) * 1)
                                as i32)
                                + index)
                                * 16)
                            + field::TileInfo_faceMode) as i32)
                            == 1
                        {
                            self.drawPitfall(self.i8((self.i32(data::tileInfo)
                                + ((self.i8((data::stageMap + field::MapData_tileStarts)
                                    + self.i32(editor + field::MapEditor_layer) * 1)
                                    as i32)
                                    + index)
                                    * 16)
                                + field::TileInfo_doorType)
                                as i32);
                        }
                    }
                } else if self.i32(editor + field::MapEditor_category) == 1 {
                    placed = self.findPlacement(
                        self.i32(editor + field::MapEditor_layer),
                        self.i32(editor + field::MapEditor_z),
                        self.i32(editor + field::MapEditor_x),
                    );
                    if placed != -1 {
                        placed = self.u8(((self.i32(data::mapData) + field::MapData_placements)
                            + placed * 432)
                            + field::Placement_active) as i32;
                    }
                    if placed == index {
                        self.put_i32(
                            data::paletteBlinkTimer,
                            self.i32(data::paletteBlinkTimer).wrapping_sub(1),
                        );
                        if self.i32(data::paletteBlinkTimer) < 0 {
                            self.put_i32(data::paletteBlinkTimer, 15);
                            self.put_i32(
                                data::showMatchingChoice,
                                1 - self.i32(data::showMatchingChoice),
                            );
                        }
                        if !(self.i32(data::showMatchingChoice) != 0) {
                            {
                                {
                                    i = i.wrapping_add(1);
                                    x = x + 48;
                                };
                                {
                                    let prior_value = index;
                                    index = prior_value.wrapping_add(1);
                                }
                            };
                            continue 'cycle1;
                        }
                    }
                    self.bindTexture(852 + index);
                    self.drawSprite(
                        (108 + (i * 48)) as i16,
                        200,
                        0,
                        32,
                        32,
                        0,
                        0,
                        64,
                        64,
                        0xffffffff,
                    );
                } else if self.i32(editor + field::MapEditor_category) == 2 {
                    placed = self.findMapItem(
                        self.i32(editor + field::MapEditor_layer),
                        self.i32(editor + field::MapEditor_z),
                        self.i32(editor + field::MapEditor_x),
                    );
                    if placed != -1 {
                        placed = self.u8(((self.i32(data::mapData) + field::MapData_items)
                            + placed * 12)
                            + field::ItemPlacement_type) as i32;
                    }
                    if placed == index {
                        self.put_i32(
                            data::paletteBlinkTimer,
                            self.i32(data::paletteBlinkTimer).wrapping_sub(1),
                        );
                        if self.i32(data::paletteBlinkTimer) < 0 {
                            self.put_i32(data::paletteBlinkTimer, 15);
                            self.put_i32(
                                data::showMatchingChoice,
                                1 - self.i32(data::showMatchingChoice),
                            );
                        }
                        if !(self.i32(data::showMatchingChoice) != 0) {
                            {
                                {
                                    i = i.wrapping_add(1);
                                    x = x + 48;
                                };
                                {
                                    let prior_value = index;
                                    index = prior_value.wrapping_add(1);
                                }
                            };
                            continue 'cycle1;
                        }
                    }
                    self.drawSpriteAt(
                        data::mapItemIcons + index * 48,
                        (108 + (i * 48)) as i16,
                        200,
                        247,
                    );
                }
                {
                    {
                        i = i.wrapping_add(1);
                        x = x + 48;
                    };
                    {
                        let prior_value = index;
                        index = prior_value.wrapping_add(1);
                    }
                };
            }
        }
        if self.i32(editor + field::MapEditor_visibleChoices) > 0 {
            {
                let place = editor + field::MapEditor_choiceSlide;
                self.put_i32(place, self.i32(place) - 30);
            };
            if self.i32(editor + field::MapEditor_choiceSlide) < 0 {
                self.put_i32(editor + field::MapEditor_choiceSlide, 48);
                self.put_i32(
                    editor + field::MapEditor_visibleChoices,
                    self.i32(editor + field::MapEditor_visibleChoices)
                        .wrapping_add(1),
                );
                if self.i32(editor + field::MapEditor_visibleChoices) >= 7 {
                    self.put_i32(editor + field::MapEditor_visibleChoices, 7);
                }
            }
        }
        if !(self.i32(editor + field::MapEditor_paletteOpen) != 0) {
            self.put_i32(editor + field::MapEditor_visibleChoices, 0);
        }
        self.sceGuViewport(2048, 2048, 480, 272);
        if !(self.i8((data::stageMap + field::MapData_selectionLimits)
            + (if self.i32(editor + field::MapEditor_category) == 3 {
                self.i32(editor + field::MapEditor_category)
                    + self.i32(editor + field::MapEditor_layer)
            } else {
                self.i32(editor + field::MapEditor_category)
            }) * 1)
            != 0)
        {
            return;
        }
        if (self.i32(editor + field::MapEditor_category) == 3)
            && ((self.u32(
                (self.i32(data::tileInfo)
                    + ((self.i8((data::stageMap + field::MapData_tileStarts)
                        + self.i32(editor + field::MapEditor_layer) * 1)
                        as i32)
                        + self.i32(self.i32(editor + field::MapEditor_selected)))
                        * 16)
                    + field::TileInfo_flags,
            ) & 16)
                != 0)
        {
            sprite = data::editorFrameSprites + 336;
            self.setDepthMode(0, 0);
            self.bindTexture((self.i16(sprite + field::Sprite_texture) as i32) + 242);
            self.setBlendMode((self.i16(sprite + field::Sprite_blend) as i32) + 1);
            i = 0;
            'cycle3: while i < 9 {
                sprite = data::paletteFrames + (i + 7) * 48;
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
                    0xffff0000,
                );
                i = i.wrapping_add(1);
            }
        } else {
            self.drawSpriteList(data::paletteFrames + 336, 0, 9, 242);
        }
        if (self.i32(editor + field::MapEditor_category) == 3)
            || (self.i32(editor + field::MapEditor_category) == 0)
        {
            self.memset(eye2, 0, 12);
            self.put_f32(eye2 + 0, 0.0f32);
            self.put_f32(eye2 + 4, 700.0f32);
            self.put_f32(eye2 + 8, 1400.0f32);
            self.memset(center2, 0, 12);
            self.put_f32(center2 + 0, 0.0f32);
            self.memset(up2, 0, 12);
            self.put_f32(up2 + 0, 0.0f32);
            self.put_f32(up2 + 4, 1.0f32);
            self.put_f32(up2 + 8, 0.0f32);
            self.sceGuDisable(5);
            self.sceGuEnable(0);
            self.sceGuDisable(4);
            self.sceGuEnable(1);
            self.sceGuDepthMask(0);
            self.gumMatrixMode(1);
            self.gumLoadIdentity();
            self.gumLookAt(eye2, center2, up2);
            self.gumUpdateMatrix();
            self.sceGuViewport(1860, 2138, 480, 272);
            if self.i32(editor + field::MapEditor_category) == 3 {
                preview = self.i32(data::terrainModels)
                    + (self.u8(self.i32(data::tileVariants)
                        + (self.i32(editor + field::MapEditor_variant)
                            + (self.u8((self.i32(data::tileInfo)
                                + ((self.i8((data::stageMap + field::MapData_tileStarts)
                                    + self.i32(editor + field::MapEditor_layer) * 1)
                                    as i32)
                                    + self.i32(self.i32(editor + field::MapEditor_selected)))
                                    * 16)
                                + field::TileInfo_firstModel)
                                as i32))
                            * 1) as i32)
                        * 12;
            } else {
                preview = self.i32(data::tileModels)
                    + self.i32(self.i32(editor + field::MapEditor_selected)) * 12
            }
            batch = self.i32(preview + field::TileModel_batches);
            if self.i32(editor + field::MapEditor_category) == 3 {
                layout = self.i32(
                    data::tilePreviews
                        + (self.i8(data::currentStage + field::MissionStage_mapMode) as i32) * 4,
                );
                layout = layout
                    + (self.u8(self.i32(data::tileVariants)
                        + (self.i32(editor + field::MapEditor_variant)
                            + (self.u8((self.i32(data::tileInfo)
                                + ((self.i8((data::stageMap + field::MapData_tileStarts)
                                    + self.i32(editor + field::MapEditor_layer) * 1)
                                    as i32)
                                    + self.i32(self.i32(editor + field::MapEditor_selected)))
                                    * 16)
                                + field::TileInfo_firstModel)
                                as i32))
                            * 1) as i32)
                        * 32;
            } else {
                layout = self.i32(
                    data::objectPreviews
                        + (self.i8(data::currentStage + field::MissionStage_mapMode) as i32) * 4,
                );
                layout = layout + self.i32(self.i32(editor + field::MapEditor_selected)) * 32;
            }
            self.rotateMatrixY(
                rotation,
                data::identityMatrix,
                0.01745329238474369f32
                    * ((self.i32(editor + field::MapEditor_rotation) * 90) as f32),
            );
            self.rotateMatrixY(
                rotation,
                rotation,
                0.01745329238474369f32
                    * ((-90 - self.i32(editor + field::MapEditor_cameraAngle)) as f32),
            );
            self.defaultMatrix(scale);
            self.defaultMatrix(offset);
            self.put_f32(
                ((scale + field::Matrix_column) + 0) + field::Vec4_x,
                self.f32((layout + field::PreviewLayout_scale) + field::Vec4_x),
            );
            self.put_f32(
                ((scale + field::Matrix_column) + 16) + field::Vec4_y,
                self.f32((layout + field::PreviewLayout_scale) + field::Vec4_y),
            );
            self.put_f32(
                ((scale + field::Matrix_column) + 32) + field::Vec4_z,
                self.f32((layout + field::PreviewLayout_scale) + field::Vec4_z),
            );
            if self.i32(editor + field::MapEditor_category) == 0 {
                info2 = self.i32(data::objectInfo)
                    + self.i32(self.i32(editor + field::MapEditor_selected)) * 48;
                self.put_f32(
                    ((offset + field::Matrix_column) + 48) + field::Vec4_x,
                    -((self.f32(info2 + field::MapObjectInfo_maxX)
                        + self.f32(info2 + field::MapObjectInfo_minX))
                        / 2.0f32),
                );
                self.put_f32(
                    ((offset + field::Matrix_column) + 48) + field::Vec4_y,
                    0.0f32,
                );
                self.put_f32(
                    ((offset + field::Matrix_column) + 48) + field::Vec4_z,
                    (self.f32(info2 + field::MapObjectInfo_maxZ)
                        + self.f32(info2 + field::MapObjectInfo_minZ))
                        / 2.0f32,
                );
                self.put_f32(
                    ((offset + field::Matrix_column) + 48) + field::Vec4_w,
                    1.0f32,
                );
                self.multiplyMatrices(scale, offset, scale);
                self.multiplyMatrices(model, scale, rotation);
                self.multiplyMatrices(model, model, offset);
                self.translateMatrix(offset, layout + field::PreviewLayout_offset);
                self.multiplyMatrices(model, offset, model);
            } else {
                self.put_f32(
                    ((offset + field::Matrix_column) + 48) + field::Vec4_x,
                    self.f32((layout + field::PreviewLayout_offset) + field::Vec4_x),
                );
                self.put_f32(
                    ((offset + field::Matrix_column) + 48) + field::Vec4_y,
                    self.f32((layout + field::PreviewLayout_offset) + field::Vec4_y),
                );
                self.put_f32(
                    ((offset + field::Matrix_column) + 48) + field::Vec4_z,
                    self.f32((layout + field::PreviewLayout_offset) + field::Vec4_z),
                );
                self.multiplyMatrices(model, scale, rotation);
                self.multiplyMatrices(model, model, offset);
            }
            self.sceGuSetMatrix(2, model);
            i = 0;
            'cycle4: while i < 6 {
                if self.u16(batch + field::DrawBatch_count) != 0 {
                    self.bindTexture((self.u8(batch + field::DrawBatch_texture) as i32) + 587);
                    vertices2 = self.i32(batch + field::DrawBatch_data);
                    vertices2 = vertices2 + 16;
                    if self.u8(batch + field::DrawBatch_groupSize) != 0 {
                        self.sceGuDrawArrayN(
                            4,
                            449,
                            self.u8(batch + field::DrawBatch_groupSize) as i32,
                            self.u16(batch + field::DrawBatch_count) as i32,
                            0,
                            vertices2,
                        );
                    } else {
                        self.sceGuDrawArray(
                            3,
                            449,
                            self.u16(batch + field::DrawBatch_count) as i32,
                            0,
                            vertices2,
                        );
                    }
                }
                {
                    i = i.wrapping_add(1);
                    {
                        let prior_value = batch;
                        batch = prior_value.wrapping_add(8);
                    }
                };
            }
            if self.i32(editor + field::MapEditor_category) == 3 {
                if (self.u32(
                    (self.i32(data::tileInfo)
                        + ((self.i8((data::stageMap + field::MapData_tileStarts)
                            + self.i32(editor + field::MapEditor_layer) * 1)
                            as i32)
                            + self.i32(self.i32(editor + field::MapEditor_selected)))
                            * 16)
                        + field::TileInfo_flags,
                ) & 0x10000000)
                    != 0
                {
                    self.drawWaterPreview();
                }
                if (self.u32(
                    (self.i32(data::tileInfo)
                        + ((self.i8((data::stageMap + field::MapData_tileStarts)
                            + self.i32(editor + field::MapEditor_layer) * 1)
                            as i32)
                            + self.i32(self.i32(editor + field::MapEditor_selected)))
                            * 16)
                        + field::TileInfo_flags,
                ) & 16)
                    != 0
                {
                    self.drawDoor(
                        self.i8((self.i32(data::tileInfo)
                            + ((self.i8((data::stageMap + field::MapData_tileStarts)
                                + self.i32(editor + field::MapEditor_layer) * 1)
                                as i32)
                                + self.i32(self.i32(editor + field::MapEditor_selected)))
                                * 16)
                            + field::TileInfo_doorType) as i32,
                        ((self.i32(editor + field::MapEditor_rotation) - 1) * 90)
                            - self.i32(editor + field::MapEditor_cameraAngle),
                        scale,
                        offset,
                    );
                }
                if (self.i8((self.i32(data::tileInfo)
                    + ((self.i8((data::stageMap + field::MapData_tileStarts)
                        + self.i32(editor + field::MapEditor_layer) * 1)
                        as i32)
                        + self.i32(self.i32(editor + field::MapEditor_selected)))
                        * 16)
                    + field::TileInfo_faceMode) as i32)
                    == 1
                {
                    self.drawPitfall(self.i8((self.i32(data::tileInfo)
                        + ((self.i8((data::stageMap + field::MapData_tileStarts)
                            + self.i32(editor + field::MapEditor_layer) * 1)
                            as i32)
                            + self.i32(self.i32(editor + field::MapEditor_selected)))
                            * 16)
                        + field::TileInfo_doorType) as i32);
                }
            }
            remaining = -1000;
            if self.i32(editor + field::MapEditor_category) == 3 {
                if (self.u32(
                    (self.i32(data::tileInfo)
                        + ((self.i8((data::stageMap + field::MapData_tileStarts)
                            + self.i32(editor + field::MapEditor_layer) * 1)
                            as i32)
                            + self.i32(self.i32(editor + field::MapEditor_selected)))
                            * 16)
                        + field::TileInfo_flags,
                ) & 16)
                    != 0
                {
                    remaining = self.availableDoorSlots();
                }
                if (self.i8((self.i32(data::tileInfo)
                    + ((self.i8((data::stageMap + field::MapData_tileStarts)
                        + self.i32(editor + field::MapEditor_layer) * 1)
                        as i32)
                        + self.i32(self.i32(editor + field::MapEditor_selected)))
                        * 16)
                    + field::TileInfo_faceMode) as i32)
                    == 1
                {
                    remaining = self.availablePitfallSlots();
                }
            } else if self.i32(editor + field::MapEditor_category) == 0 {
                if (self.u32(
                    (self.i32(data::objectInfo)
                        + self.i32(self.i32(editor + field::MapEditor_selected)) * 48)
                        + field::MapObjectInfo_flags,
                ) & 16)
                    != 0
                {
                    remaining =
                        40 - self.i32(self.i32(data::mapData) + field::MapData_indexedObjectCount);
                }
                if (self.u32(
                    (self.i32(data::objectInfo)
                        + self.i32(self.i32(editor + field::MapEditor_selected)) * 48)
                        + field::MapObjectInfo_flags,
                ) & 271)
                    != 0
                {
                    remaining =
                        64 - self.i32(self.i32(data::mapData) + field::MapData_reserved43EA4);
                }
                if (((self.i8((self.i32(data::objectInfo)
                    + self.i32(self.i32(editor + field::MapEditor_selected)) * 48)
                    + field::MapObjectInfo_parts) as i32)
                    == 1)
                    && (self.i32(data::mapObjectLimit) > 0))
                    && (self.i32(data::mapObjectLimit) < 256)
                {
                    remaining = self.i32(data::mapObjectLimit)
                        - self.i32(self.i32(data::mapData) + field::MapData_singleObjects);
                }
            }
            if remaining >= 0 {
                self.drawSpriteList(data::remainingFrame, 0, 2, 242);
                self.put_i32(digits + 8, remaining / 100);
                self.put_i32(digits + 4, (remaining % 100) / 10);
                self.put_i32(digits + 0, (remaining % 100) % 10);
                self.drawSpriteAt(data::mapDigits + self.i32(digits + 8) * 48, 0, 152, 242);
                self.drawSpriteAt(data::mapDigits + self.i32(digits + 4) * 48, 8, 152, 242);
                self.drawSpriteAt(data::mapDigits + self.i32(digits + 0) * 48, 16, 152, 242);
            }
            self.sceGuDisable(10);
            self.setBlendMode(1);
            if self.i32(editor + field::MapEditor_category) == 3 {
                label = self.i32(
                    data::tileLabels
                        + (self.i8(data::currentStage + field::MissionStage_mapMode) as i32) * 4,
                );
                label = label
                    + ((self.i8((data::stageMap + field::MapData_tileStarts)
                        + self.i32(editor + field::MapEditor_layer) * 1)
                        as i32)
                        + self.i32(self.i32(editor + field::MapEditor_selected)))
                        * 16;
                self.drawOutlinedLabel(51.0f32, 212.0f32, label);
            } else {
                label2 = self.i32(
                    data::objectLabels
                        + (self.i8(data::currentStage + field::MissionStage_mapMode) as i32) * 4,
                );
                label2 = label2 + self.i32(self.i32(editor + field::MapEditor_selected)) * 16;
                self.drawOutlinedLabel(51.0f32, 212.0f32, label2);
            }
        } else if self.i32(editor + field::MapEditor_category) == 1 {
            id = self.i32(
                data::specialCharacters
                    + (self.i32(self.i32(editor + field::MapEditor_selected)) - 1) * 4,
            );
            self.bindTexture(852 + self.i32(self.i32(editor + field::MapEditor_selected)));
            self.drawSprite(20, 160, 0, 64, 64, 0, 0, 64, 64, 0xffffffff);
            if (self.i32(self.i32(editor + field::MapEditor_selected)) == 1)
                || ((self.i8(data::currentStage + field::MissionStage_gameMode) != 0)
                    && (self.i32(self.i32(editor + field::MapEditor_selected)) == 2))
            {
                self.drawOutlinedLabel(52.0f32, 212.0f32, data::protagonistLabel);
            } else {
                self.drawOutlinedLabel(52.0f32, 212.0f32, data::paletteCharacterLabels + id * 16);
            }
        } else if self.i32(editor + field::MapEditor_category) == 2 {
            sprite =
                data::mapItemIcons + self.i32(self.i32(editor + field::MapEditor_selected)) * 48;
            self.bindTexture((self.i16(sprite + field::Sprite_texture) as i32) + 247);
            self.drawSprite(
                20,
                160,
                0,
                (self.i32(sprite + field::Sprite_width) * 2) as i16,
                (self.i32(sprite + field::Sprite_height) * 2) as i16,
                self.f32(sprite + field::Sprite_u) as u16,
                self.f32(sprite + field::Sprite_v) as u16,
                self.f32(sprite + field::Sprite_du) as u16,
                self.f32(sprite + field::Sprite_dv) as u16,
                self.u32(sprite + field::Sprite_color),
            );
            self.drawOutlinedLabel(
                52.0f32,
                212.0f32,
                data::mapItemLabels
                    + (self.i32(self.i32(editor + field::MapEditor_selected)) - 1) * 16,
            );
            used = self.i32(
                (self.i32(data::mapData) + field::MapData_itemTotals)
                    + self.i32(self.i32(editor + field::MapEditor_selected)) * 4,
            );
            remaining2 = self.i32(
                data::mapItemLimits + self.i32(self.i32(editor + field::MapEditor_selected)) * 4,
            ) - used;
            self.drawSpriteList(data::remainingFrame, 0, 2, 242);
            self.put_i32(digits2 + 8, remaining2 / 100);
            self.put_i32(digits2 + 4, (remaining2 % 100) / 10);
            self.put_i32(digits2 + 0, (remaining2 % 100) % 10);
            self.drawSpriteAt(data::mapDigits + self.i32(digits2 + 8) * 48, 0, 152, 242);
            self.drawSpriteAt(data::mapDigits + self.i32(digits2 + 4) * 48, 8, 152, 242);
            self.drawSpriteAt(data::mapDigits + self.i32(digits2 + 0) * 48, 16, 152, 242);
        }
        self.sceGuDepthFunc(5);
        self.sceGuViewport(2048, 2048, 480, 272);
        self.sceGuSetMatrix(1, data::viewMatrix);
    }
}
