use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn placeTileObject(
        &self,
        layer: i32,
        z: i32,
        x: i32,
        type_: u32,
        flags: u8,
        rotation: i8,
    ) -> i32 {
        let locals = self.locals(16);
        let mut slot: i16 = 0;
        let indices = locals.at(0);
        let mut i: i32 = 0;
        let mut result: i32 = 0;
        let mut object: i32 = 0;
        slot = self.tileIndex(layer, z, x) as i16;
        if !(self.freeObjectSlots(
            indices,
            if type_
                <= (self.i8((self.i32(data::mapData) + 278200) + field::MapData_lastGroundedObject)
                    as u32)
            {
                1
            } else {
                2
            },
            (type_
                <= (self.i8((self.i32(data::mapData) + 278200) + field::MapData_lastGroundedObject)
                    as u32)) as i32,
        ) != 0)
        {
            self.put_i32(data::mapError, 7);
            self.put_i32(data::mapErrorTimer, 30);
            return 64;
        }
        if type_
            <= (self.i8((self.i32(data::mapData) + 278200) + field::MapData_lastGroundedObject)
                as u32)
        {
            1
        } else {
            2
        };
        if (if type_
            <= (self.i8((self.i32(data::mapData) + 278200) + field::MapData_lastGroundedObject)
                as u32)
        {
            1
        } else {
            2
        }) == 1
        {
            result = self.checkObjectTile(layer, z, x, type_, rotation);
            if result != 2 {
                if result == 1 {
                    self.put_i32(data::mapError, 0);
                    self.put_i32(data::mapErrorTimer, 30);
                } else if result == 64 {
                    self.put_i32(data::mapError, 1);
                    self.put_i32(data::mapErrorTimer, 30);
                } else if result == 32 {
                    self.put_i32(data::mapError, 11);
                    self.put_i32(data::mapErrorTimer, 30);
                }
                return result;
            }
        }
        i = 0;
        'cycle1: while i
            < (if type_
                <= (self.i8((self.i32(data::mapData) + 278200) + field::MapData_lastGroundedObject)
                    as u32)
            {
                1
            } else {
                2
            })
        {
            object = (self.i32(data::mapData) + field::MapData_objects)
                + self.i32(indices + i * 4) * 112;
            self.put_u16(object + field::MapObject_type, type_ as u16);
            self.put_u8(object + field::MapObject_flags, flags);
            self.put_i8(object + field::MapObject_rotation, rotation);
            self.put_u8(object + field::MapObject_part, i as u8);
            self.put_u8(
                object + field::MapObject_parts,
                (if type_
                    <= (self
                        .i8((self.i32(data::mapData) + 278200) + field::MapData_lastGroundedObject)
                        as u32)
                {
                    1
                } else {
                    2
                }) as u8,
            );
            self.put_i32(
                object + field::MapObject_nextPart,
                if i == ((if type_
                    <= (self
                        .i8((self.i32(data::mapData) + 278200) + field::MapData_lastGroundedObject)
                        as u32)
                {
                    1
                } else {
                    2
                }) - 1)
                {
                    0
                } else {
                    (self.i32(data::mapData) + field::MapData_objects)
                        + self.i32(indices + (i + 1) * 4) * 112
                },
            );
            self.put_i32(object + field::MapObject_matrix, 0);
            self.put_i16(object + field::MapObject_tile, slot);
            self.put_u8(object + field::MapObject_layer, layer as u8);
            self.put_u8(object + field::MapObject_z, z as u8);
            self.put_u8(object + field::MapObject_x, x as u8);
            if (self.u32(
                (self.i32(data::objectInfo) + (type_ as i32) * 48) + field::MapObjectInfo_flags,
            ) & 16)
                != 0
            {
                self.indexMapObject(object);
            }
            if (self.u32(
                (self.i32(data::objectInfo) + (type_ as i32) * 48) + field::MapObjectInfo_flags,
            ) & 271)
                != 0
            {
                {
                    let place = self.i32(data::mapData) + field::MapData_reserved43EA4;
                    self.put_i32(place, self.i32(place).wrapping_add(1));
                };
            }
            if (self
                .i8((self.i32(data::objectInfo) + (type_ as i32) * 48) + field::MapObjectInfo_parts)
                as i32)
                == 1
            {
                {
                    let place = self.i32(data::mapData) + field::MapData_singleObjects;
                    self.put_i32(place, self.i32(place).wrapping_add(1));
                };
            }
            if type_
                <= (self.i8((self.i32(data::mapData) + 278200) + field::MapData_lastGroundedObject)
                    as u32)
            {
                {
                    let place = self.i32(data::mapData) + field::MapData_activeObjects;
                    self.put_i32(place, self.i32(place).wrapping_add(1));
                };
                if !(self
                    .u8((self.i32(data::objectInfo) + (type_ as i32) * 48)
                        + field::MapObjectInfo_part)
                    != 0)
                {
                    if (self.u32(
                        (self.i32(data::objectInfo) + (type_ as i32) * 48)
                            + field::MapObjectInfo_flags,
                    ) & 0x80000000)
                        != 0
                    {
                        {
                            let place = self.i32(data::mapData) + field::MapData_extraCount;
                            self.put_i32(place, self.i32(place).wrapping_add(1));
                        };
                    }
                } else {
                    {
                        let place = self.i32(data::mapData) + field::MapData_objectCount;
                        self.put_i32(
                            place,
                            self.i32(place)
                                + (self.i8((self.i32(data::objectInfo) + (type_ as i32) * 48)
                                    + field::MapObjectInfo_parts)
                                    as i32),
                        );
                    };
                }
            }
            if (self.u32(
                (self.i32(data::objectInfo) + (type_ as i32) * 48) + field::MapObjectInfo_flags,
            ) & 0x40000000)
                != 0
            {
                self.put_i8(
                    ((self.i32(data::mapData) + field::MapData_tiles)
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
                            * 44)
                        + field::MapTile_miniMapDirty,
                    1,
                );
            }
            i = i.wrapping_add(1);
        }
        self.invalidateObject(self.i32(indices + 0));
        2
    }
    pub(crate) fn placeSingleObject(
        &self,
        layer: i32,
        z: i32,
        x: i32,
        type_: u32,
        flags: u8,
        rotation: i32,
    ) -> i32 {
        let locals = self.locals(16);
        let mut slot: i16 = 0;
        let indices = locals.at(0);
        let mut object: i32 = 0;
        slot = self.tileIndex(layer, z, x) as i16;
        if !(self.freeObjectSlots(
            indices,
            1,
            (type_
                <= (self.i8((self.i32(data::mapData) + 278200) + field::MapData_lastGroundedObject)
                    as u32)) as i32,
        ) != 0)
        {
            return 0;
        }
        if type_
            <= (self.i8((self.i32(data::mapData) + 278200) + field::MapData_lastGroundedObject)
                as u32)
        {
            1
        } else {
            2
        };
        object = (self.i32(data::mapData) + field::MapData_objects) + self.i32(indices + 0) * 112;
        self.put_u16(object + field::MapObject_type, type_ as u16);
        self.put_u8(object + field::MapObject_flags, flags);
        self.put_i8(object + field::MapObject_rotation, rotation as i8);
        self.put_u8(object + field::MapObject_part, 0);
        self.put_u8(object + field::MapObject_parts, 1);
        self.put_i32(object + field::MapObject_nextPart, 0);
        self.put_i32(object + field::MapObject_matrix, 0);
        self.put_i16(object + field::MapObject_tile, slot);
        self.put_u8(object + field::MapObject_layer, layer as u8);
        self.put_u8(object + field::MapObject_z, z as u8);
        self.put_u8(object + field::MapObject_x, x as u8);
        if type_
            <= (self.i8((self.i32(data::mapData) + 278200) + field::MapData_lastGroundedObject)
                as u32)
        {
            {
                let place = self.i32(data::mapData) + field::MapData_activeObjects;
                self.put_i32(place, self.i32(place).wrapping_add(1));
            };
            if (self.u32(
                (self.i32(data::objectInfo)
                    + (self.u16(object + field::MapObject_type) as i32) * 48)
                    + field::MapObjectInfo_flags,
            ) & 0x80000000)
                != 0
            {
                {
                    let place = self.i32(data::mapData) + field::MapData_extraCount;
                    self.put_i32(place, self.i32(place).wrapping_add(1));
                };
            }
        }
        self.invalidateObject(self.i32(indices + 0));
        2
    }
}
