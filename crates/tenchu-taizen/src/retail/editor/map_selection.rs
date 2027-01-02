use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn applyMapSelection(&self, editor: i32, action: i32) -> i32 {
        let mut type_: i32 = 0;
        let mut info: i32 = 0;
        let mut id: i32 = 0;
        let mut flags: u16 = 0;
        let mut result: i32 = 0;
        if self.i32(editor + field::MapEditor_category) == 3 {
            type_ = (self.i8((data::stageMap + field::MapData_tileStarts)
                + self.i32(editor + field::MapEditor_layer) * 1) as i32)
                + self.i32(self.i32(editor + field::MapEditor_selected));
            info = self.i32(data::tileInfo) + type_ * 16;
            if ((self.i8(data::currentStage + field::MissionStage_mapMode) as i32) == 6)
                && (self.i32(editor + field::MapEditor_layer) == 0)
            {
                return 0;
            }
            if (self.u32(info + field::TileInfo_flags) & 16) != 0 {
                if !(self.canAddDoor() != 0) {
                    self.put_i32(data::mapError, 7);
                    self.put_i32(data::mapErrorTimer, 30);
                    return 0;
                }
            }
            if (self.i8(info + field::TileInfo_faceMode) as i32) == 1 {
                if !(self.canAddPitfall() != 0) {
                    self.put_i32(data::mapError, 7);
                    self.put_i32(data::mapErrorTimer, 30);
                    return 0;
                }
            }
            if action == 1 {
                {
                    let place = editor + field::MapEditor_variant;
                    self.put_i32(place, self.i32(place) | 128);
                };
            }
            if action == 2 {
                {
                    let place = editor + field::MapEditor_variant;
                    self.put_i32(place, self.i32(place) | 64);
                };
            }
            if action == 3 {
                {
                    let place = editor + field::MapEditor_variant;
                    self.put_i32(place, self.i32(place) | 192);
                };
            }
            if (self.i32(editor + field::MapEditor_layer) <= 0)
                || ((self.u32(info + field::TileInfo_flags) & 0x10000003) != 0)
            {
                result = self.changeTile(
                    self.i32(editor + field::MapEditor_layer),
                    self.i32(editor + field::MapEditor_z),
                    self.i32(editor + field::MapEditor_x),
                    type_,
                    editor + field::MapEditor_variant,
                    0,
                );
            } else if ((((self.u8(info + field::TileInfo_shape) as i32) == 3)
                || ((self.u8(info + field::TileInfo_shape) as i32) == 4))
                || ((self.u8(info + field::TileInfo_shape) as i32) == 23))
                || ((self.u8(info + field::TileInfo_shape) as i32) == 24)
            {
                result = self.changeTile(
                    self.i32(editor + field::MapEditor_layer),
                    self.i32(editor + field::MapEditor_z),
                    self.i32(editor + field::MapEditor_x),
                    type_,
                    editor + field::MapEditor_variant,
                    0,
                );
            } else {
                result = self.changeTile(
                    self.i32(editor + field::MapEditor_layer),
                    self.i32(editor + field::MapEditor_z),
                    self.i32(editor + field::MapEditor_x),
                    type_,
                    editor + field::MapEditor_variant,
                    self.i32(editor + field::MapEditor_rotation) as i8,
                )
            }
            {
                let place = editor + field::MapEditor_variant;
                self.put_i32(place, self.i32(place) & !192);
            };
            if (result & 1054) != 0 {
                self.removeDoor(
                    self.i32(editor + field::MapEditor_layer),
                    self.i32(editor + field::MapEditor_z),
                    self.i32(editor + field::MapEditor_x),
                );
                if (self.i32(editor + field::MapEditor_layer) <= 1)
                    && ((self.u8((self.i32(data::tileInfo) + type_ * 16) + field::TileInfo_shape)
                        as i32)
                        != 29)
                {
                    self.removeWaterTile(
                        0,
                        self.i32(editor + field::MapEditor_z) as u32,
                        self.i32(editor + field::MapEditor_x) as u32,
                    );
                }
                self.removePitfall(
                    self.i32(editor + field::MapEditor_layer),
                    self.i32(editor + field::MapEditor_z),
                    self.i32(editor + field::MapEditor_x),
                );
                if (self.u32(info + field::TileInfo_flags) & 16) != 0 {
                    self.addDoor(
                        self.i32(editor + field::MapEditor_layer) as u32,
                        self.i32(editor + field::MapEditor_z) as u32,
                        self.i32(editor + field::MapEditor_x) as u32,
                        self.i32(editor + field::MapEditor_rotation) as u8,
                        self.i8(info + field::TileInfo_doorType) as i32,
                    );
                }
                if (self.u32(info + field::TileInfo_flags) & 0x10000000) != 0 {
                    self.addWaterTile(
                        0,
                        self.i32(editor + field::MapEditor_z) as u32,
                        self.i32(editor + field::MapEditor_x) as u32,
                        0,
                    );
                }
                if (self.i8(info + field::TileInfo_faceMode) as i32) == 1 {
                    self.addPitfall(
                        self.i32(editor + field::MapEditor_layer) as u32,
                        self.i32(editor + field::MapEditor_z) as u32,
                        self.i32(editor + field::MapEditor_x) as u32,
                        self.i32(editor + field::MapEditor_rotation) as u8,
                        self.i8(info + field::TileInfo_doorType) as i32,
                    );
                }
            }
        } else if self.i32(editor + field::MapEditor_category) == 0 {
            if action <= 1 {
                result = self.placeTileObject(
                    self.i32(editor + field::MapEditor_layer),
                    self.i32(editor + field::MapEditor_z),
                    self.i32(editor + field::MapEditor_x),
                    self.i32(self.i32(editor + field::MapEditor_selected)) as u32,
                    0,
                    self.i32(editor + field::MapEditor_rotation) as i8,
                );
            }
        } else if self.i32(editor + field::MapEditor_category) == 1 {
            id = self.i32(
                data::specialCharacters
                    + (self.i32(self.i32(editor + field::MapEditor_selected)) - 1) * 4,
            );
            if ((self.i32(self.i32(editor + field::MapEditor_selected)) == 1)
                || ((self.i8(data::currentStage + field::MissionStage_gameMode) != 0)
                    && (self.i32(self.i32(editor + field::MapEditor_selected)) == 2)))
                && !(self.i8(data::currentStage + field::MissionStage_character) != 0)
            {
                flags = 225;
            } else if (id >= 0) && (id <= 35) {
                flags = 225;
            } else if (id == 55) || (id == 56) {
                flags = 480;
            } else if (id >= 36) && (id <= 60) {
                if id == 40 {
                    flags = 226;
                } else {
                    flags = 162
                }
                if (((((id == 38) || (id == 41)) || (id == 42)) || (id == 52)) || (id == 55))
                    || (id == 56)
                {
                    flags = ((flags as i32) | 64) as u16;
                }
            } else if (id >= 61) && (id <= 90) {
                flags = 4;
            } else if (id >= 91) && (id <= 95) {
                flags = 16;
            } else if (id >= 96) && (id <= 140) {
                match self.i8(data::currentStage + field::MissionStage_missionType) as i32 {
                    7 => flags = 232,
                    1 | 2 => flags = 168,
                    _ => flags = 40,
                }
                if (self.i8(data::currentStage + field::MissionStage_storyMission) as i32) == 13 {
                    flags = 168;
                }
            } else if (id >= 141) && (id <= 145) {
                flags = 736;
            }
            if action >= 2 {
                result = self.changePlacement(
                    self.i32(editor + field::MapEditor_layer),
                    self.i32(editor + field::MapEditor_z),
                    self.i32(editor + field::MapEditor_x),
                    self.i32(self.i32(editor + field::MapEditor_selected)) as u32,
                    flags,
                );
                if result == 1 {
                    result = 2;
                } else {
                    result = 1
                }
            } else {
                result = self.addPlacement(
                    self.i32(editor + field::MapEditor_layer),
                    self.i32(editor + field::MapEditor_z),
                    self.i32(editor + field::MapEditor_x),
                    self.i32(self.i32(editor + field::MapEditor_selected)) as u32,
                    self.i32(editor + field::MapEditor_direction) as i8,
                    flags,
                )
            }
            self.put_i32(
                editor + field::MapEditor_hasPlacement,
                (self.placementAt(
                    self.i32(editor + field::MapEditor_layer),
                    self.i32(editor + field::MapEditor_z),
                    self.i32(editor + field::MapEditor_x),
                ) > 0) as i32,
            );
        } else if self.i32(editor + field::MapEditor_category) == 2 {
            if action >= 2 {
                result = self.decrementMapItem(
                    self.i32(editor + field::MapEditor_layer),
                    self.i32(editor + field::MapEditor_z),
                    self.i32(editor + field::MapEditor_x),
                    self.i32(self.i32(editor + field::MapEditor_selected)) as u32,
                );
            } else {
                result = self.addMapItem(
                    self.i32(editor + field::MapEditor_layer),
                    self.i32(editor + field::MapEditor_z),
                    self.i32(editor + field::MapEditor_x),
                    self.i32(self.i32(editor + field::MapEditor_selected)) as u32,
                    self.i16(
                        data::mapItemIds
                            + self.i32(self.i32(editor + field::MapEditor_selected)) * 2,
                    ) as i32,
                )
            }
        }
        result
    }
    pub(crate) fn eraseMapSelection(&self, editor: i32) {
        let mut type_: i32 = 0;
        let mut info: i32 = 0;
        let mut deleted: i32 = 0;
        let mut tile: i32 = 0;
        if self.i32(editor + field::MapEditor_category) == 3 {
            type_ = self.u8(((self.i32(data::mapData) + field::MapData_tiles)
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
                    * 44)
                + field::MapTile_type) as i32;
            info = self.i32(data::tileInfo) + type_ * 16;
            if ((self.i8(data::currentStage + field::MissionStage_mapMode) as i32) == 6)
                && (self.i32(editor + field::MapEditor_layer) == 0)
            {
                return;
            }
            type_ = self.deleteTile(
                self.i32(editor + field::MapEditor_layer),
                self.i32(editor + field::MapEditor_z),
                self.i32(editor + field::MapEditor_x),
            );
            if (type_ >= 0) && (self.i8(info + field::TileInfo_doorType) != 0) {
                info = self.i32(data::tileInfo) + type_ * 16;
                if (self.u32(info + field::TileInfo_flags) & 16) != 0 {
                    self.removeDoor(
                        self.i32(editor + field::MapEditor_layer),
                        self.i32(editor + field::MapEditor_z),
                        self.i32(editor + field::MapEditor_x),
                    );
                }
                if (self.i8(info + field::TileInfo_faceMode) as i32) == 1 {
                    self.removePitfall(
                        self.i32(editor + field::MapEditor_layer),
                        self.i32(editor + field::MapEditor_z),
                        self.i32(editor + field::MapEditor_x),
                    );
                }
            }
            if type_ != 0 {
                deleted = self.i32(data::tileInfo) + type_ * 16;
                if (self.u32(deleted + field::TileInfo_flags) & 0x10000000) != 0 {
                    self.removeWaterTile(
                        0,
                        self.i32(editor + field::MapEditor_z) as u32,
                        self.i32(editor + field::MapEditor_x) as u32,
                    );
                }
            }
        } else if self.i32(editor + field::MapEditor_category) == 0 {
            if self.i32(editor + field::MapEditor_objectSelected) == 1 {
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
                self.removeMapObject(self.i32(
                    (self.i32(data::mapData) + field::MapData_indexedObjects)
                        + (self.i8(tile + field::MapTile_objectIndex) as i32) * 4,
                ));
                self.put_i32(editor + field::MapEditor_objectSelected, 0);
                self.put_i32(editor + field::MapEditor_object, -1);
            } else {
                self.removeGroundObjects(
                    self.i32(editor + field::MapEditor_layer),
                    self.i32(editor + field::MapEditor_z),
                    self.i32(editor + field::MapEditor_x),
                );
            }
        } else if self.i32(editor + field::MapEditor_category) == 1 {
            self.removePlacement(
                self.i32(editor + field::MapEditor_layer),
                self.i32(editor + field::MapEditor_z),
                self.i32(editor + field::MapEditor_x),
            );
        } else if self.i32(editor + field::MapEditor_category) == 2 {
            self.removeMapItem(
                self.i32(editor + field::MapEditor_layer),
                self.i32(editor + field::MapEditor_z),
                self.i32(editor + field::MapEditor_x),
            );
        }
    }
}
