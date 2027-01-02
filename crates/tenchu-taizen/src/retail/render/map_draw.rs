use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn releaseMapDrawing(&self) {
        self.resetMapCommands();
        self.freeMapLists(1);
        self.resetObjectGroups();
    }
    pub(crate) fn updateMapDrawing(&self, entry: i32) {
        if self.i32(data::mapData) != 0 {
            self.beginMapUpdate(0);
            self.updateChunkLists(self.i32(data::drawBuffer));
            self.endMapChunks(self.i32(data::drawBuffer));
            self.endMapDetails(self.i32(data::drawBuffer));
            self.updateExtraLists(self.i32(data::drawBuffer));
            self.endExtraChunks(self.i32(data::drawBuffer));
            self.updateObjectLists(self.i32(data::drawBuffer));
            self.linkVisibleObjects(self.i32(data::drawBuffer));
            self.endMapUpdate();
        }
    }
    pub(crate) fn setMapLightDirection(&self, direction: i32) {}
    pub(crate) fn setMapLightColor(&self, red: u32, green: u32, blue: u32) {
        self.put_f32(
            self.i32(data::mapData) + field::MapData_lightRed,
            red as f32,
        );
        self.put_f32(
            self.i32(data::mapData) + field::MapData_lightGreen,
            green as f32,
        );
        self.put_f32(
            self.i32(data::mapData) + field::MapData_lightBlue,
            blue as f32,
        );
    }
    pub(crate) fn setMapLightScale(&self, scale: f32) {
        self.put_f32(self.i32(data::mapData) + field::MapData_lightScale, scale);
    }
    pub(crate) fn objectTranslation(&self, position: i32, object: i32) {
        let mut base: i32 = 0;
        let cell: i32 = (self.i32(data::mapData) + field::MapData_tiles)
            + (self.i16(object + field::MapObject_tile) as i32) * 44;
        let tile: i32 =
            self.i32(data::tileHeights) + (self.u8(cell + field::MapTile_model) as i32) * 8;
        self.put_f32(position + field::Vec4_w, 0.0f32);
        self.put_f32(
            position + field::Vec4_x,
            200.0f32 * ((self.u8(object + field::MapObject_x) as i32) as f32),
        );
        self.put_f32(
            position + field::Vec4_z,
            -200.0f32 * ((self.u8(object + field::MapObject_z) as i32) as f32),
        );
        if (self.u16(object + field::MapObject_type) as i32)
            > (self.i8((self.i32(data::mapData) + 278200) + field::MapData_lastGroundedObject)
                as i32)
        {
            self.put_f32(position + field::Vec4_y, 0.0f32);
        } else {
            base = self.i16(
                (data::stageMap + field::MapData_layerHeights)
                    + (self.u8(object + field::MapObject_layer) as i32) * 2,
            ) as i32;
            self.put_f32(
                position + field::Vec4_y,
                5.0f32 + ((base + (self.i16(tile + field::TileHeight_height) as i32)) as f32),
            );
        }
    }
    pub(crate) fn resetObjectGroups(&self) {
        self.clearObjectGroups();
    }
    pub(crate) fn beginMapUpdate(&self, mode: i32) {}
    pub(crate) fn endMapUpdate(&self) {}
    pub(crate) fn drawTileFaces(&self, source: i32) -> i32 {
        let mut model: i32 = 0;
        let mut batch: i32 = 0;
        let mut face: i32 = 0;
        let mut visible: u8 = 0;
        let mut vertices: i32 = 0;
        let tile: i32 = source;
        if !(self.u8(tile + field::MapTile_model) != 0) {
            return 0;
        }
        model = self.i32(data::terrainModels) + (self.u8(tile + field::MapTile_model) as i32) * 12;
        batch = self.i32(model + field::TileModel_batches);
        visible = self.i8(tile + field::MapTile_visibleFaces) as u8;
        face = 0;
        'cycle1: while face < 6 {
            if ((self.u16(batch + field::DrawBatch_count) as i32) != 0)
                && (((visible as i32) & 1) != 0)
            {
                if (face == 5)
                    && ((self.u32(
                        (self.i32(data::tileInfo)
                            + (self.u8(tile + field::MapTile_type) as i32) * 16)
                            + field::TileInfo_flags,
                    ) & 0x40000000)
                        != 0)
                {
                    self.geTileRotation(0);
                }
                self.geTileTexture(
                    (587 + (self.u8(batch + field::DrawBatch_texture) as i32))
                        + (self.i8((tile + field::MapTile_textureOffset) + face) as i32),
                );
                if self.u8(batch + field::DrawBatch_groupSize) != 0 {
                    vertices = vertices
                        + self.geDrawGroups(
                            self.i32(batch + field::DrawBatch_data),
                            self.u16(batch + field::DrawBatch_count),
                            self.u8(batch + field::DrawBatch_groupSize) as u32,
                            20,
                        );
                } else if (((self.i8(tile + field::MapTile_height) as i32) < 0) && (face <= 3))
                    && ((self.i8((tile + field::MapTile_side) + face) as i32) != 0)
                {
                    if ((self.i8((tile + field::MapTile_side) + face) as i32) & 128) != 0 {
                        vertices = vertices
                            + self.geDrawTriangleRange(
                                self.i32(batch + field::DrawBatch_data),
                                (((self.i8((tile + field::MapTile_side) + face) as i32) & 63) * 6)
                                    as u16,
                                120,
                            );
                    } else if ((self.i8((tile + field::MapTile_side) + face) as i32) & 64) != 0 {
                        vertices = vertices
                            + self.geDrawTriangles(self.i32(batch + field::DrawBatch_data), 6);
                    } else {
                        vertices = vertices
                            + self.geDrawTriangles(
                                self.i32(batch + field::DrawBatch_data),
                                (((self.i8((tile + field::MapTile_side) + face) as i32) + 1) * 6)
                                    as u16,
                            )
                    }
                } else {
                    vertices = vertices
                        + self.geDrawTriangles(
                            self.i32(batch + field::DrawBatch_data),
                            self.u16(batch + field::DrawBatch_count),
                        )
                }
            }
            {
                {
                    face = face.wrapping_add(1);
                    {
                        let prior_value = batch;
                        batch = prior_value.wrapping_add(8);
                    }
                };
                visible = (visible as u8).wrapping_shr(1);
            };
        }
        vertices
    }
    pub(crate) fn drawTileEdge(&self, tile: i32, side: i32, mode: i32) -> i32 {
        let mut batch: i32 = 0;
        let mut texture: i32 = 0;
        let mut model: i32 = 0;
        let mut model2: i32 = 0;
        let mut vertices: i32 = 0;
        if !(self.u8(tile + field::MapTile_model) != 0) {
            return 0;
        }
        if mode == 0 {
            if self.u8((tile + field::MapTile_edgeType) + side) != 0 {
                model =
                    self.i32(data::terrainModels) + self.i32(self.i32(data::edgeModels) + 4) * 12;
                batch = self.i32(model + field::TileModel_batches) + 40;
            } else {
                model2 =
                    self.i32(data::terrainModels) + self.i32(self.i32(data::edgeModels) + 0) * 12;
                if side == 3 {
                    batch = self.i32(model2 + field::TileModel_batches) + 8;
                } else {
                    batch = self.i32(model2 + field::TileModel_batches) + 40
                }
            }
            texture = self.u8((tile + field::MapTile_edgeTexture) + side) as i32;
        }
        self.geTileTexture(texture + 587);
        vertices = vertices
            + self.geDrawTriangles(
                self.i32(batch + field::DrawBatch_data),
                self.u16(batch + field::DrawBatch_count),
            );
        vertices
    }
    pub(crate) fn resetMapCommands(&self) {
        let start0: i32 = self.i32(data::mapStartLists);
        let start1: i32 = self.i32(data::mapStartLists + 4);
        let detail0: i32 = self.i32(data::mapDetailLists);
        let detail1: i32 = self.i32(data::mapDetailLists + 4);
        let end0: i32 = self.i32(data::mapEndLists);
        let end1: i32 = self.i32(data::mapEndLists + 4);
        let extra0: i32 = self.i32(data::extraMapLists);
        let extra1: i32 = self.i32(data::extraMapLists + 4);
        self.clearObjectGroups();
        self.put_u32(start0, 0xb000000);
        self.put_u32(start1, 0xb000000);
        self.put_u32(detail0, 0xb000000);
        self.put_u32(detail1, 0xb000000);
        self.put_u32(extra0, 0xb000000);
        self.put_u32(extra1, 0xb000000);
        self.put_u32(end0, 0xb000000);
        self.put_u32(end1, 0xb000000);
    }
    pub(crate) fn clearObjectGroups(&self) {
        let mut i: i32 = 0;
        'cycle1: while i < 256 {
            self.put_i32(data::objectsByTexture + i * 4, 0);
            self.put_i32((data::objectsByTexture + 1024) + i * 4, 0);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn setTileHighlightColor(&self, color: u32) {
        if self.i32(data::mapData) != 0 {
            self.put_u32(
                self.i32(data::mapData) + field::MapData_highlightColor,
                color,
            );
        }
    }
}
