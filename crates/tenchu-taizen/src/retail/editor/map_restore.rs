use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initNetworkMap(&self) -> i32 {
        let mut layers: i32 = 0;
        let mut depth: i32 = 0;
        let mut i: i32 = 0;
        let mut z: i32 = 0;
        let mut x: i32 = 0;
        let mut width: i32 = 0;
        let mut count: i32 = 0;
        let mut extras: i32 = 0;
        let mut tile: i32 = 0;
        let mut info: i32 = 0;
        let mut object: i32 = 0;
        let mut height: i32 = 0;
        let mut placement: i32 = 0;
        let mut item: i32 = 0;
        self.put_i32(
            data::placementCount,
            if self.i8(data::currentStage + field::MissionStage_gameMode) != 0 {
                10
            } else {
                20
            },
        );
        self.put_i32(data::itemPlacementCount, 30);
        self.put_i32(
            data::mapObjectLimit,
            self.i32(
                data::mapObjectLimits
                    + (self.i8(data::currentStage + field::MissionStage_mapMode) as i32) * 4,
            ),
        );
        width = self.u8(data::stageMap + field::MapData_width) as i32;
        depth = self.u8(data::stageMap + field::MapData_depth) as i32;
        layers = self.u8(self.i32(data::mapData) + field::MapData_layers) as i32;
        {
            i = 0;
            count = 0;
        };
        'cycle1: while i < layers {
            z = 0;
            'cycle2: while z < depth {
                x = 0;
                'cycle3: while x < width {
                    tile = (self.i32(data::mapData) + field::MapData_tiles)
                        + ((x as u32).wrapping_add(
                            (self
                                .u32(self.i32(data::mapData) + field::MapData_layerSize)
                                .wrapping_mul(i as u32) as u32)
                                .wrapping_add(
                                    ((self.u8(self.i32(data::mapData) + field::MapData_width)
                                        as i32)
                                        * z) as u32,
                                ),
                        ) as i32)
                            * 44;
                    info = self.i32(data::tileInfo)
                        + (self.u8(tile + field::MapTile_type) as i32) * 16;
                    self.put_u8(
                        tile + field::MapTile_model,
                        self.u8((self.i32(data::tileVariants)
                            + (self.u8(info + field::TileInfo_firstModel) as i32) * 1)
                            + (self.i8(tile + field::MapTile_variant) as i32) * 1),
                    );
                    self.put_i8(
                        tile + field::MapTile_height,
                        self.i8((self.i32(data::tileHeights)
                            + (self.u8(tile + field::MapTile_model) as i32) * 8)
                            + field::TileHeight_level),
                    );
                    self.put_i8(tile + field::MapTile_visibleFaces, 63);
                    self.put_i8((tile + field::MapTile_side) + 0, 0);
                    self.put_i8((tile + field::MapTile_side) + 1, 0);
                    self.put_i8((tile + field::MapTile_side) + 2, 0);
                    self.put_i8((tile + field::MapTile_side) + 3, 0);
                    self.put_u8(tile + field::MapTile_joinedSides, 0);
                    self.put_i8(tile + field::MapTile_miniMapDirty, 1);
                    self.updateTileFaces(i, z, x);
                    self.updateTileTextures(i, z, x);
                    self.updateTileCorners(i, z, x);
                    self.updateTileEdges(i, z, x);
                    if (self.u32(info + field::TileInfo_flags) & 16) != 0 {
                        count = count + 2;
                    }
                    x = x.wrapping_add(1);
                }
                z = z.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        self.put_i32(self.i32(data::mapData) + field::MapData_doorBlocks, count);
        i = 0;
        'cycle4: while i < 416 {
            object = (self.i32(data::mapData) + field::MapData_objects) + i * 112;
            if self.u16(object + field::MapObject_type) != 0 {
                self.put_i16(
                    object + field::MapObject_tile,
                    (self.u8(object + field::MapObject_x) as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(self.u8(object + field::MapObject_layer) as u32)
                            as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * (self.u8(object + field::MapObject_z) as i32))
                                    as u32,
                            ),
                    ) as i16,
                );
                self.put_u8(object + field::MapObject_flags, 0);
            } else {
                self.put_i16(object + field::MapObject_tile, -1);
            }
            self.put_i8(object + field::MapObject_translucent, 0);
            self.put_u8(object + field::MapObject_part, 0);
            self.put_u8(
                object + field::MapObject_parts,
                (if (self.u16(object + field::MapObject_type) as i32)
                    <= (self
                        .i8((self.i32(data::mapData) + 278200) + field::MapData_lastGroundedObject)
                        as i32)
                {
                    1
                } else {
                    2
                }) as u8,
            );
            self.put_i32(object + field::MapObject_nextPart, 0);
            self.put_i32(object + field::MapObject_matrix, 0);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle5: while i < 30 {
            placement = (self.i32(data::mapData) + field::MapData_placements) + i * 432;
            if self.u8(placement + field::Placement_active) != 0 {
                tile = (self.i32(data::mapData) + field::MapData_tiles)
                    + ((self.u8(placement + field::Placement_x) as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(self.u8(placement + field::Placement_layer) as u32)
                            as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * (self.u8(placement + field::Placement_z) as i32))
                                    as u32,
                            ),
                    ) as i32)
                        * 44;
                height =
                    self.i32(data::tileHeights) + (self.u8(tile + field::MapTile_model) as i32) * 8;
                self.put_i16(
                    placement + field::Placement_slot,
                    (self.u8(placement + field::Placement_x) as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(self.u8(placement + field::Placement_layer) as u32)
                            as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * (self.u8(placement + field::Placement_z) as i32))
                                    as u32,
                            ),
                    ) as i16,
                );
                self.put_f32(
                    (placement + field::Placement_position) + field::Vec4_x,
                    ((self.u8(placement + field::Placement_x) as u32) as f32) * 200.0f32,
                );
                self.put_f32(
                    (placement + field::Placement_position) + field::Vec4_z,
                    -(((self.u8(placement + field::Placement_z) as u32) as f32) * -200.0f32),
                );
                self.put_f32(
                    (placement + field::Placement_position) + field::Vec4_y,
                    ((self.i16(
                        (data::stageMap + field::MapData_layerHeights)
                            + (self.u8(placement + field::Placement_layer) as i32) * 2,
                    ) as i32)
                        + (self.i16(height + field::TileHeight_height) as i32))
                        as f32,
                );
            } else {
                self.put_i16(placement + field::Placement_slot, -1);
            }
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle6: while i < 40 {
            item = (self.i32(data::mapData) + field::MapData_items) + i * 12;
            if item != 0 {
                self.put_i16(
                    item + field::ItemPlacement_slot,
                    (self.u8(item + field::ItemPlacement_x) as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(self.u8(item + field::ItemPlacement_layer) as u32)
                            as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * (self.u8(item + field::ItemPlacement_z) as i32))
                                    as u32,
                            ),
                    ) as i16,
                );
                self.put_u16(
                    item + field::ItemPlacement_item,
                    self.i16(
                        data::mapItemIds + (self.u8(item + field::ItemPlacement_type) as i32) * 2,
                    ) as u16,
                );
            } else {
                self.put_i16(item + field::ItemPlacement_slot, -1);
            }
            i = i.wrapping_add(1);
        }
        self.put_i32(
            self.i32(data::mapData) + field::MapData_indexedObjectCount,
            0,
        );
        self.put_i32(self.i32(data::mapData) + field::MapData_reserved43EA4, 0);
        self.put_i32(self.i32(data::mapData) + field::MapData_singleObjects, 0);
        self.put_i32(self.i32(data::mapData) + field::MapData_objectCount, 0);
        {
            {
                i = 0;
                count = 0;
            };
            extras = 0;
        };
        'cycle7: while i < 256 {
            object = (self.i32(data::mapData) + field::MapData_objects) + i * 112;
            if ((self.i16(object + field::MapObject_tile) as i32) != -1)
                && (self.u16(object + field::MapObject_type) != 0)
            {
                count = count.wrapping_add(1);
                if !(self.u8((self.i32(data::objectInfo)
                    + (self.u16(object + field::MapObject_type) as i32) * 48)
                    + field::MapObjectInfo_part)
                    != 0)
                {
                    if (self.u32(
                        (self.i32(data::objectInfo)
                            + (self.u16(object + field::MapObject_type) as i32) * 48)
                            + field::MapObjectInfo_flags,
                    ) & 0x80000000)
                        != 0
                    {
                        extras = extras.wrapping_add(1);
                    }
                } else {
                    {
                        let place = self.i32(data::mapData) + field::MapData_objectCount;
                        self.put_i32(
                            place,
                            self.i32(place)
                                + (self.i8((self.i32(data::objectInfo)
                                    + (self.u16(object + field::MapObject_type) as i32) * 48)
                                    + field::MapObjectInfo_parts)
                                    as i32),
                        );
                    };
                }
                if (self.u32(
                    (self.i32(data::objectInfo)
                        + (self.u16(object + field::MapObject_type) as i32) * 48)
                        + field::MapObjectInfo_flags,
                ) & 16)
                    != 0
                {
                    tile = (self.i32(data::mapData) + field::MapData_tiles)
                        + ((self.u8(object + field::MapObject_x) as u32).wrapping_add(
                            (self
                                .u32(self.i32(data::mapData) + field::MapData_layerSize)
                                .wrapping_mul(self.u8(object + field::MapObject_layer) as u32)
                                as u32)
                                .wrapping_add(
                                    ((self.u8(self.i32(data::mapData) + field::MapData_width)
                                        as i32)
                                        * (self.u8(object + field::MapObject_z) as i32))
                                        as u32,
                                ),
                        ) as i32)
                            * 44;
                    self.put_i32(
                        (self.i32(data::mapData) + field::MapData_indexedObjects)
                            + (self.i8(tile + field::MapTile_objectIndex) as i32) * 4,
                        object,
                    );
                    {
                        let place = self.i32(data::mapData) + field::MapData_indexedObjectCount;
                        self.put_i32(place, self.i32(place).wrapping_add(1));
                    };
                }
                if (self.u32(
                    (self.i32(data::objectInfo)
                        + (self.u16(object + field::MapObject_type) as i32) * 48)
                        + field::MapObjectInfo_flags,
                ) & 271)
                    != 0
                {
                    {
                        let place = self.i32(data::mapData) + field::MapData_reserved43EA4;
                        self.put_i32(place, self.i32(place).wrapping_add(1));
                    };
                }
                if (self.i8((self.i32(data::objectInfo)
                    + (self.u16(object + field::MapObject_type) as i32) * 48)
                    + field::MapObjectInfo_parts) as i32)
                    == 1
                {
                    {
                        let place = self.i32(data::mapData) + field::MapData_singleObjects;
                        self.put_i32(place, self.i32(place).wrapping_add(1));
                    };
                }
                self.invalidateObject(i);
            }
            i = i.wrapping_add(1);
        }
        self.put_i32(
            self.i32(data::mapData) + field::MapData_activeObjects,
            count,
        );
        self.put_i32(self.i32(data::mapData) + field::MapData_extraCount, extras);
        {
            i = 0;
            count = 0;
        };
        'cycle8: while i < self.i32(data::placementCount) {
            placement = (self.i32(data::mapData) + field::MapData_placements) + i * 432;
            if self.u8(placement + field::Placement_active) != 0 {
                count = count.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        self.put_i32(
            self.i32(data::mapData) + field::MapData_activePlacements,
            count,
        );
        i = 0;
        'cycle9: while i < 24 {
            self.put_i32(
                (self.i32(data::mapData) + field::MapData_itemTotals) + i * 4,
                0,
            );
            i = i.wrapping_add(1);
        }
        {
            i = 0;
            count = 0;
        };
        'cycle10: while i < 40 {
            item = (self.i32(data::mapData) + field::MapData_items) + i * 12;
            if self.u8(item + field::ItemPlacement_type) != 0 {
                count = count.wrapping_add(1);
                {
                    let place = (self.i32(data::mapData) + field::MapData_itemTotals)
                        + (self.u8(item + field::ItemPlacement_type) as i32) * 4;
                    self.put_i32(
                        place,
                        self.i32(place) + (self.u8(item + field::ItemPlacement_count) as i32),
                    );
                };
            }
            i = i.wrapping_add(1);
        }
        self.put_i32(self.i32(data::mapData) + field::MapData_itemCount, count);
        1
    }
}
