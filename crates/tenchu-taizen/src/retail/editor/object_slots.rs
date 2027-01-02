use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn exposedTileType(&self, layer: i32, z: i32, x: i32) -> i32 {
        let mut upper: i32 = 0;
        let mut info: i32 = 0;
        let mut tile: i32 = (self.i32(data::mapData) + field::MapData_tiles)
            + ((x as u32).wrapping_add(
                (self
                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                    .wrapping_mul(layer as u32) as u32)
                    .wrapping_add(
                        ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                            as u32,
                    ),
            ) as i32)
                * 44;
        let type_: i32 = self.u8(tile + field::MapTile_type) as i32;
        if layer == 1 {
            tile = (self.i32(data::mapData) + field::MapData_tiles)
                + ((x as u32).wrapping_add(
                    (self
                        .u32(self.i32(data::mapData) + field::MapData_layerSize)
                        .wrapping_mul(layer as u32) as u32)
                        .wrapping_add(
                            ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                                as u32,
                        ),
                ) as i32)
                    * 44;
            if self.u8(tile + field::MapTile_type) != 0 {
                upper = (self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul((layer + 1) as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44;
                if ((self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) > 2)
                    && (self.u8(upper + field::MapTile_type) != 0)
                {
                    info = self.i32(data::tileInfo)
                        + (self.u8(upper + field::MapTile_type) as i32) * 16;
                    if ((((self.u8(info + field::TileInfo_shape) as i32) != 32)
                        && ((self.u8(info + field::TileInfo_shape) as i32) != 36))
                        && ((self.u8(info + field::TileInfo_shape) as i32) != 37))
                        && ((self.u8(info + field::TileInfo_shape) as i32) != 38)
                    {
                        return -1;
                    }
                }
            }
        }
        type_
    }
    pub(crate) fn setTileObjectMatrix(
        &self,
        layer: i32,
        z: i32,
        x: i32,
        part: u32,
        matrix: i32,
    ) -> i32 {
        let mut object: i32 = 0;
        let slot: i16 = self.tileIndex(layer, z, x) as i16;
        let mut i: i32 = 0;
        'cycle1: while i < 416 {
            object = (self.i32(data::mapData) + field::MapData_objects) + i * 112;
            if ((slot as i32) == (self.i16(object + field::MapObject_tile) as i32))
                && (part == (self.u8(object + field::MapObject_part) as u32))
            {
                self.put_i32(object + field::MapObject_matrix, matrix);
                return 1;
            }
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn freeObjectSlots(&self, indices: i32, count: i32, grounded: i32) -> i32 {
        let mut i: i32 = 0;
        let mut end: i32 = 0;
        let mut first: i32 = 0;
        let mut object: i32 = 0;
        let mut found: i32 = 0;
        if grounded != 0 {
            first = 0;
            end = 256;
        } else {
            first = 257;
            end = 416;
        }
        i = first;
        'cycle1: while i < end {
            object = (self.i32(data::mapData) + field::MapData_objects) + i * 112;
            if !(self.u16(object + field::MapObject_type) != 0) {
                self.put_i32(
                    indices + {
                        let prior_value = found;
                        found = prior_value.wrapping_add(1);
                        prior_value
                    } * 4,
                    i,
                );
                if count == found {
                    return 1;
                }
            }
            i = i.wrapping_add(1);
        }
        (count == found) as i32
    }
    pub(crate) fn decrementObjectCounts(&self, type_: i32) {
        if type_
            <= (self.i8((self.i32(data::mapData) + 278200) + field::MapData_lastGroundedObject)
                as i32)
        {
            {
                let place = self.i32(data::mapData) + field::MapData_activeObjects;
                self.put_i32(place, self.i32(place).wrapping_sub(1));
            };
            if !(self.u8((self.i32(data::objectInfo) + type_ * 48) + field::MapObjectInfo_part)
                != 0)
            {
                if (self
                    .u32((self.i32(data::objectInfo) + type_ * 48) + field::MapObjectInfo_flags)
                    & 0x80000000)
                    != 0
                {
                    {
                        let place = self.i32(data::mapData) + field::MapData_extraCount;
                        self.put_i32(place, self.i32(place).wrapping_sub(1));
                    };
                }
            } else {
                {
                    let place = self.i32(data::mapData) + field::MapData_objectCount;
                    self.put_i32(
                        place,
                        self.i32(place)
                            - (self.i8((self.i32(data::objectInfo) + type_ * 48)
                                + field::MapObjectInfo_parts)
                                as i32),
                    );
                };
            }
        }
    }
    pub(crate) fn removeObjects(&self, layer: i32, z: i32, x: i32, limit: i32) {
        let mut object: i32 = 0;
        let mut type_: i32 = 0;
        let slot: i16 = self.tileIndex(layer, z, x) as i16;
        let mut i: i32 = 0;
        'cycle1: while i < limit {
            object = (self.i32(data::mapData) + field::MapData_objects) + i * 112;
            if (slot as i32) == (self.i16(object + field::MapObject_tile) as i32) {
                type_ = self.u16(object + field::MapObject_type) as i32;
                if (self
                    .u32((self.i32(data::objectInfo) + type_ * 48) + field::MapObjectInfo_flags)
                    & 0x40000000)
                    != 0
                {
                    self.put_i8(
                        ((self.i32(data::mapData) + field::MapData_tiles)
                            + ((x as u32).wrapping_add(
                                (self
                                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                                    .wrapping_mul(layer as u32)
                                    as u32)
                                    .wrapping_add(
                                        ((self.u8(self.i32(data::mapData) + field::MapData_width)
                                            as i32)
                                            * z) as u32,
                                    ),
                            ) as i32)
                                * 44)
                            + field::MapTile_miniMapDirty,
                        1,
                    );
                }
                if (self
                    .u32((self.i32(data::objectInfo) + type_ * 48) + field::MapObjectInfo_flags)
                    & 16)
                    != 0
                {
                    self.unindexMapObject(object);
                }
                if (self
                    .u32((self.i32(data::objectInfo) + type_ * 48) + field::MapObjectInfo_flags)
                    & 271)
                    != 0
                {
                    {
                        let place = self.i32(data::mapData) + field::MapData_reserved43EA4;
                        self.put_i32(place, self.i32(place).wrapping_sub(1));
                    };
                }
                if (self.i8((self.i32(data::objectInfo) + type_ * 48) + field::MapObjectInfo_parts)
                    as i32)
                    == 1
                {
                    {
                        let place = self.i32(data::mapData) + field::MapData_singleObjects;
                        self.put_i32(place, self.i32(place).wrapping_sub(1));
                    };
                }
                self.put_u16(object + field::MapObject_type, 0);
                self.put_i16(object + field::MapObject_tile, -1);
                self.put_i8(object + field::MapObject_translucent, 0);
                self.put_i32(object + field::MapObject_matrix, 0);
                if !(self.u8(object + field::MapObject_part) != 0) {
                    self.invalidateObject(i);
                }
                self.decrementObjectCounts(type_);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn removeGroundObjects(&self, layer: i32, z: i32, x: i32) {
        self.removeObjects(layer, z, x, 256);
    }
    pub(crate) fn removeTileObjects(&self, layer: i32, z: i32, x: i32) {
        self.removeObjects(layer, z, x, 416);
    }
    pub(crate) fn removeMapObject(&self, object: i32) {
        let type_: i32 = self.u16(object + field::MapObject_type) as i32;
        if (self.u32((self.i32(data::objectInfo) + type_ * 48) + field::MapObjectInfo_flags) & 16)
            != 0
        {
            self.unindexMapObject(object);
        }
        self.put_u16(object + field::MapObject_type, 0);
        self.put_i16(object + field::MapObject_tile, -1);
        self.put_i8(object + field::MapObject_translucent, 0);
        if !(self.u8(object + field::MapObject_part) != 0) {
            self.invalidateObjectParts(object);
        }
        if (self.u32((self.i32(data::objectInfo) + type_ * 48) + field::MapObjectInfo_flags) & 271)
            != 0
        {
            {
                let place = self.i32(data::mapData) + field::MapData_reserved43EA4;
                self.put_i32(place, self.i32(place).wrapping_sub(1));
            };
        }
        if (self.i8((self.i32(data::objectInfo) + type_ * 48) + field::MapObjectInfo_parts) as i32)
            == 1
        {
            {
                let place = self.i32(data::mapData) + field::MapData_singleObjects;
                self.put_i32(place, self.i32(place).wrapping_sub(1));
            };
        }
        self.decrementObjectCounts(type_);
    }
}
