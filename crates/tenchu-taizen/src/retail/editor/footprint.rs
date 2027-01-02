use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn freeObjectIndex(&self) -> i32 {
        let mut i: i32 = 0;
        if self.i32(self.i32(data::mapData) + field::MapData_indexedObjectCount) >= 40 {
            return -1;
        }
        i = 1;
        'cycle1: while i <= 40 {
            if !(self.i32((self.i32(data::mapData) + field::MapData_indexedObjects) + i * 4) != 0) {
                return i;
            }
            i = i.wrapping_add(1);
        }
        -1
    }
    pub(crate) fn lookupObjectIndex(&self, object: i32) -> i32 {
        let mut i: i32 = 1;
        'cycle1: while i <= 40 {
            if self.i32((self.i32(data::mapData) + field::MapData_indexedObjects) + i * 4) == object
            {
                return i;
            }
            i = i.wrapping_add(1);
        }
        -1
    }
    pub(crate) fn indexMapObject(&self, object: i32) {
        let mut z: i32 = 0;
        let mut x: i32 = 0;
        let mut index: i32 = 0;
        let mut left: i32 = 0;
        let mut top: i32 = 0;
        let info: i32 =
            self.i32(data::objectInfo) + (self.u16(object + field::MapObject_type) as i32) * 48;
        let mut tile: i32 = (self.i32(data::mapData) + field::MapData_tiles)
            + ((self.u8(object + field::MapObject_x) as u32).wrapping_add(
                (self
                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                    .wrapping_mul(self.u8(object + field::MapObject_layer) as u32)
                    as u32)
                    .wrapping_add(
                        ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                            * (self.u8(object + field::MapObject_z) as i32))
                            as u32,
                    ),
            ) as i32)
                * 44;
        let mut width: i32 = self.f32((info + 8) + field::MapObjectInfo_width) as i32;
        let mut depth: i32 = self.f32((info + 8) + field::MapObjectInfo_depth) as i32;
        let midX: i32 = if (width % 2) == 1 {
            width / 2
        } else {
            (width / 2) - 1
        };
        let midZ: i32 = depth / 2;
        if (self.i8(object + field::MapObject_rotation) as i32) == 0 {
            left = (self.u8(object + field::MapObject_x) as i32) - midX;
            top = (self.u8(object + field::MapObject_z) as i32) - midZ;
        } else if (self.i8(object + field::MapObject_rotation) as i32) == 1 {
            left = if (depth % 2) == 1 {
                (self.u8(object + field::MapObject_x) as i32) - midZ
            } else {
                (self.u8(object + field::MapObject_x) as i32) - ((depth - midZ) - 1)
            };
            top = (self.u8(object + field::MapObject_z) as i32) - midX;
            z = width;
            width = depth;
            depth = z;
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
        } else if (self.i8(object + field::MapObject_rotation) as i32) == 3 {
            left = (self.u8(object + field::MapObject_x) as i32) - midZ;
            top = if (width % 2) == 1 {
                (self.u8(object + field::MapObject_z) as i32) - midX
            } else {
                (self.u8(object + field::MapObject_z) as i32) - ((width - midX) - 1)
            };
            z = width;
            width = depth;
            depth = z;
        }
        index = self.freeObjectIndex();
        self.put_i32(
            (self.i32(data::mapData) + field::MapData_indexedObjects) + index * 4,
            object,
        );
        {
            let place = self.i32(data::mapData) + field::MapData_indexedObjectCount;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
        z = top;
        'cycle1: while z < (top + depth) {
            x = left;
            'cycle2: while x < (left + width) {
                tile = (self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(self.u8(object + field::MapObject_layer) as u32)
                            as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44;
                self.put_i8(tile + field::MapTile_objectIndex, index as i8);
                self.put_i8(tile + field::MapTile_miniMapDirty, 1);
                x = x.wrapping_add(1);
            }
            z = z.wrapping_add(1);
        }
    }
    pub(crate) fn unindexMapObject(&self, object: i32) {
        let mut z: i32 = 0;
        let mut x: i32 = 0;
        let mut index: i32 = 0;
        let mut left: i32 = 0;
        let mut top: i32 = 0;
        let info: i32 =
            self.i32(data::objectInfo) + (self.u16(object + field::MapObject_type) as i32) * 48;
        let mut tile: i32 = (self.i32(data::mapData) + field::MapData_tiles)
            + ((self.u8(object + field::MapObject_x) as u32).wrapping_add(
                (self
                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                    .wrapping_mul(self.u8(object + field::MapObject_layer) as u32)
                    as u32)
                    .wrapping_add(
                        ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                            * (self.u8(object + field::MapObject_z) as i32))
                            as u32,
                    ),
            ) as i32)
                * 44;
        let mut width: i32 = self.f32((info + 8) + field::MapObjectInfo_width) as i32;
        let mut depth: i32 = self.f32((info + 8) + field::MapObjectInfo_depth) as i32;
        let midX: i32 = if (width % 2) == 1 {
            width / 2
        } else {
            (width / 2) - 1
        };
        let midZ: i32 = depth / 2;
        if (self.i8(object + field::MapObject_rotation) as i32) == 0 {
            left = (self.u8(object + field::MapObject_x) as i32) - midX;
            top = (self.u8(object + field::MapObject_z) as i32) - midZ;
        } else if (self.i8(object + field::MapObject_rotation) as i32) == 1 {
            left = if (depth % 2) == 1 {
                (self.u8(object + field::MapObject_x) as i32) - midZ
            } else {
                (self.u8(object + field::MapObject_x) as i32) - ((depth - midZ) - 1)
            };
            top = (self.u8(object + field::MapObject_z) as i32) - midX;
            z = width;
            width = depth;
            depth = z;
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
        } else if (self.i8(object + field::MapObject_rotation) as i32) == 3 {
            left = (self.u8(object + field::MapObject_x) as i32) - midZ;
            top = if (width % 2) == 1 {
                (self.u8(object + field::MapObject_z) as i32) - midX
            } else {
                (self.u8(object + field::MapObject_z) as i32) - ((width - midX) - 1)
            };
            z = width;
            width = depth;
            depth = z;
        }
        index = self.lookupObjectIndex(object);
        if index != -1 {
            self.put_i32(
                (self.i32(data::mapData) + field::MapData_indexedObjects) + index * 4,
                0,
            );
            {
                let place = self.i32(data::mapData) + field::MapData_indexedObjectCount;
                self.put_i32(place, self.i32(place).wrapping_sub(1));
            };
        }
        z = top;
        'cycle1: while z < (top + depth) {
            x = left;
            'cycle2: while x < (left + width) {
                tile = (self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(self.u8(object + field::MapObject_layer) as u32)
                            as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44;
                self.put_i8(tile + field::MapTile_objectIndex, 0);
                self.put_i8(tile + field::MapTile_miniMapDirty, 1);
                x = x.wrapping_add(1);
            }
            z = z.wrapping_add(1);
        }
    }
}
