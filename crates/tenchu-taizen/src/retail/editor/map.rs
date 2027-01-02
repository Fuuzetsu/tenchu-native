use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn hasExtraMap(&self) -> i32 {
        if !(self.i32(data::mapData) != 0) {
            return 0;
        }
        self.u8(self.i32(data::mapData) + field::MapData_hasExtraLayer) as i32
    }
    pub(crate) fn setMapDrawing(&self, enabled: u8) {
        self.put_u8(
            self.i32(data::mapData) + field::MapData_hasExtraLayer,
            enabled,
        );
    }
    pub(crate) fn normalizeRotation(&self, mut rotation: i32) -> i32 {
        if rotation > 0 {
            'cycle1: while rotation >= 4 {
                rotation = rotation - 4;
            }
        } else {
            'cycle2: while rotation < 0 {
                rotation = rotation + 4;
            }
        }
        rotation
    }
    pub(crate) fn rotateMapTile(&self, layer: i32, z: i32, x: i32, turns: i32) {
        let tile: i32 =
            (self.i32(data::mapData) + field::MapData_tiles) + self.tileIndex(layer, z, x) * 44;
        let info: i32 =
            self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16;
        if ((((self.u8(info + field::TileInfo_shape) as i32) == 3)
            || ((self.u8(info + field::TileInfo_shape) as i32) == 4))
            || ((self.u8(info + field::TileInfo_shape) as i32) == 23))
            || ((self.u8(info + field::TileInfo_shape) as i32) == 24)
        {
            return;
        }
        self.put_i8(
            tile + field::MapTile_rotation,
            self.normalizeRotation((self.i8(tile + field::MapTile_rotation) as i32) + turns) as i8,
        );
        self.updateTileFaces(layer, z, x);
        self.updateTileTextures(layer, z, x);
        self.updateTileCorners(layer, z, x);
        self.updateTileEdges(layer, z, x);
        self.invalidateMapTile(layer, z, x);
    }
    pub(crate) fn rotateMapObjects(&self, layer: i32, z: i32, x: i32, turns: i32) {
        let mut object: i32 = 0;
        let slot: i16 = self.tileIndex(layer, z, x) as i16;
        let mut i: i32 = 0;
        'cycle1: while i < 416 {
            object = (self.i32(data::mapData) + field::MapData_objects) + i * 112;
            if ((slot as i32) == (self.i16(object + field::MapObject_tile) as i32))
                && !((self.u32(
                    (self.i32(data::objectInfo)
                        + (self.u16(object + field::MapObject_type) as i32) * 48)
                        + field::MapObjectInfo_flags,
                ) & 16)
                    != 0)
            {
                self.put_i8(
                    object + field::MapObject_rotation,
                    self.normalizeRotation(
                        (self.i8(object + field::MapObject_rotation) as i32) + turns,
                    ) as i8,
                );
                if !(self.u8(object + field::MapObject_part) != 0) {
                    self.invalidateObject(i);
                }
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn rotatePlacement(&self, layer: i32, z: i32, x: i32, turns: i32) -> i32 {
        let mut placement: i32 = 0;
        let slot: i16 = self.tileIndex(layer, z, x) as i16;
        let mut i: i32 = 0;
        'cycle1: while i < self.i32(data::placementCount) {
            placement = (self.i32(data::mapData) + field::MapData_placements) + i * 432;
            if (slot as i32) == (self.i16(placement + field::Placement_slot) as i32) {
                self.put_i8(
                    placement + field::Placement_direction,
                    self.normalizeRotation(
                        (self.i8(placement + field::Placement_direction) as i32) + turns,
                    ) as i8,
                );
                return self.i8(placement + field::Placement_direction) as i32;
            }
            i = i.wrapping_add(1);
        }
        -1
    }
    pub(crate) fn findMapObject(&self, layer: i32, z: i32, x: i32) -> i32 {
        let mut object: i32 = 0;
        let slot: i16 = self.tileIndex(layer, z, x) as i16;
        let mut i: i32 = 0;
        'cycle1: while i < 256 {
            object = (self.i32(data::mapData) + field::MapData_objects) + i * 112;
            if ((slot as i32) == (self.i16(object + field::MapObject_tile) as i32))
                && (self.u16(object + field::MapObject_type) != 0)
            {
                return i;
            }
            i = i.wrapping_add(1);
        }
        -1
    }
    pub(crate) fn hasItemPlacement(&self, layer: i32, z: i32, x: i32) -> i32 {
        let mut item: i32 = 0;
        let slot: i16 = self.tileIndex(layer, z, x) as i16;
        let mut i: i32 = 0;
        'cycle1: while i < self.i32(data::itemPlacementCount) {
            item = (self.i32(data::mapData) + field::MapData_items) + i * 12;
            if ((slot as i32) == (self.i16(item + field::ItemPlacement_slot) as i32))
                && (self.u8(item + field::ItemPlacement_type) != 0)
            {
                return 1;
            }
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn routeUsesTile(&self, layer: i32, z: i32, x: i32) -> i32 {
        let locals = self.locals(48);
        let mut placement: i32 = 0;
        let mut slot: i16 = 0;
        let mut i: i32 = 0;
        let mut step: i32 = 0;
        let routeX = locals.at(0);
        let routeLayer = locals.at(16);
        let routeZ = locals.at(32);
        slot = self.tileIndex(layer, z, x) as i16;
        i = 0;
        'cycle1: while i < self.i32(data::placementCount) {
            placement = (self.i32(data::mapData) + field::MapData_placements) + i * 432;
            if self.u8(placement + field::Placement_active) != 0 {
                self.put_i32(routeX, self.u8(placement + field::Placement_x) as i32);
                self.put_i32(routeZ, self.u8(placement + field::Placement_z) as i32);
                self.put_i32(
                    routeLayer,
                    self.u8(placement + field::Placement_layer) as i32,
                );
                step = 0;
                'cycle2: while step < (self.i8(placement + field::Placement_routeLength) as i32) {
                    step = self.nextRouteMove(i, step, routeLayer, routeZ, routeX);
                    if step == -1 {
                        break 'cycle2;
                    }
                    if (slot as u32)
                        == (self.i32(routeX) as u32).wrapping_add(
                            (self
                                .u32(self.i32(data::mapData) + field::MapData_layerSize)
                                .wrapping_mul(self.i32(routeLayer) as u32)
                                as u32)
                                .wrapping_add(
                                    ((self.u8(self.i32(data::mapData) + field::MapData_width)
                                        as i32)
                                        * self.i32(routeZ))
                                        as u32,
                                ),
                        )
                    {
                        return 1;
                    }
                    step = step.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn canAppendRoute(&self, index: i32, last: i32, action: i32, direction: i32) -> i32 {
        let locals = self.locals(48);
        let layer = locals.at(0);
        let z = locals.at(16);
        let x = locals.at(32);
        let mut from: i32 = 0;
        let mut to: i32 = 0;
        let mut info: i32 = 0;
        let mut below: i32 = 0;
        let mut toHeight: i32 = 0;
        let mut fromHeight: i32 = 0;
        let mut oldLayer: i32 = 0;
        let mut height: i32 = 0;
        let mut object: i32 = 0;
        let mut terrain: i32 = 0;
        if action != 1 {
            return 1;
        }
        self.getRoutePosition(index, last, layer, z, x);
        from = (self.i32(data::mapData) + field::MapData_tiles)
            + ((self.i32(x) as u32).wrapping_add(
                (self
                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                    .wrapping_mul(self.i32(layer) as u32) as u32)
                    .wrapping_add(
                        ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                            * self.i32(z)) as u32,
                    ),
            ) as i32)
                * 44;
        oldLayer = self.i32(layer);
        height = (self.i16(
            (self.i32(data::tileHeights)
                + (self.u8(((self.i32(data::mapData) + field::MapData_tiles)
                    + ((self.i32(x) as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(self.i32(layer) as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * self.i32(z)) as u32,
                            ),
                    ) as i32)
                        * 44)
                    + field::MapTile_model) as i32)
                    * 8)
                + field::TileHeight_height,
        ) as i32)
            / 100;
        if action == 1 {
            if direction == 0 {
                self.put_i32(z, self.i32(z).wrapping_sub(1));
            } else if direction == 1 {
                self.put_i32(x, self.i32(x).wrapping_sub(1));
            } else if direction == 2 {
                self.put_i32(z, self.i32(z).wrapping_add(1));
            } else if direction == 3 {
                self.put_i32(x, self.i32(x).wrapping_add(1));
            }
            if self.i32(z) < 0 {
                self.put_i32(z, 0);
                return 0;
            }
            if self.i32(z) >= (self.u8(self.i32(data::mapData) + field::MapData_depth) as i32) {
                self.put_i32(
                    z,
                    self.u8(self.i32(data::mapData) + field::MapData_depth) as i32,
                );
                return 0;
            }
            if self.i32(x) < 0 {
                self.put_i32(x, 0);
                return 0;
            }
            if self.i32(x) >= (self.u8(self.i32(data::mapData) + field::MapData_width) as i32) {
                self.put_i32(
                    x,
                    self.u8(self.i32(data::mapData) + field::MapData_width) as i32,
                );
                return 0;
            }
            if from
                == ((self.i32(data::mapData) + field::MapData_tiles)
                    + ((self.i32(x) as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(self.i32(layer) as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * self.i32(z)) as u32,
                            ),
                    ) as i32)
                        * 44)
            {
                'cycle1: loop {
                    self.put_i32(data::mapError, 5);
                    self.put_i32(data::mapErrorTimer, 30);
                    return 0;
                    if !(0 != 0) {
                        break 'cycle1;
                    }
                }
            }
            self.put_i32(
                layer,
                self.findRouteLayer(self.i32(layer), self.i32(z), self.i32(x), height),
            );
        }
        to = (self.i32(data::mapData) + field::MapData_tiles)
            + ((self.i32(x) as u32).wrapping_add(
                (self
                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                    .wrapping_mul(self.i32(layer) as u32) as u32)
                    .wrapping_add(
                        ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                            * self.i32(z)) as u32,
                    ),
            ) as i32)
                * 44;
        info = self.i32(data::tileInfo) + (self.u8(to + field::MapTile_type) as i32) * 16;
        if self.i8(((self.i32(data::mapData) + field::MapData_tiles)
            + ((self.i32(x) as u32).wrapping_add(
                (self
                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                    .wrapping_mul(self.i32(layer) as u32) as u32)
                    .wrapping_add(
                        ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                            * self.i32(z)) as u32,
                    ),
            ) as i32)
                * 44)
            + field::MapTile_objectIndex)
            != 0
        {
            'cycle2: loop {
                self.put_i32(data::mapError, 5);
                self.put_i32(data::mapErrorTimer, 30);
                return 0;
                if !(0 != 0) {
                    break 'cycle2;
                }
            }
        }
        if !(self.u8(to + field::MapTile_type) != 0) && (self.i32(layer) != 2) {
            if self.i32(layer) != 3 {
                return 0;
            }
        } else {
            terrain = self
                .u16(data::routeTerrain + (self.u8(info + field::TileInfo_shape) as i32) * 2)
                as i32;
            if terrain == 1 {
                'cycle3: loop {
                    self.put_i32(data::mapError, 0);
                    self.put_i32(data::mapErrorTimer, 30);
                    return 0;
                    if !(0 != 0) {
                        break 'cycle3;
                    }
                }
            }
            if terrain == 512 {
                if self.i32(layer) == 1 {
                    'cycle4: loop {
                        self.put_i32(data::mapError, 0);
                        self.put_i32(data::mapErrorTimer, 30);
                        return 0;
                        if !(0 != 0) {
                            break 'cycle4;
                        }
                    }
                }
            } else {
                if (self.i32(layer) > 0)
                    && ((self.u8((self.i32(data::tileInfo)
                        + (self.u8(((self.i32(data::mapData) + field::MapData_tiles)
                            + ((self.i32(x) as u32).wrapping_add(
                                (self
                                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                                    .wrapping_mul((self.i32(layer) - 1) as u32)
                                    as u32)
                                    .wrapping_add(
                                        ((self.u8(self.i32(data::mapData) + field::MapData_width)
                                            as i32)
                                            * self.i32(z))
                                            as u32,
                                    ),
                            ) as i32)
                                * 44)
                            + field::MapTile_type) as i32)
                            * 16)
                        + field::TileInfo_shape) as i32)
                        == 21)
                {
                    'cycle5: loop {
                        self.put_i32(data::mapError, 0);
                        self.put_i32(data::mapErrorTimer, 30);
                        return 0;
                        if !(0 != 0) {
                            break 'cycle5;
                        }
                    }
                }
                if (self.u8(info + field::TileInfo_shape) as i32) == 32 {
                    below = (self.i32(data::mapData) + field::MapData_tiles)
                        + ((self.i32(x) as u32).wrapping_add(
                            (self
                                .u32(self.i32(data::mapData) + field::MapData_layerSize)
                                .wrapping_mul((self.i32(layer) - 1) as u32)
                                as u32)
                                .wrapping_add(
                                    ((self.u8(self.i32(data::mapData) + field::MapData_width)
                                        as i32)
                                        * self.i32(z)) as u32,
                                ),
                        ) as i32)
                            * 44;
                    if !(((((((((((self.u8((self.i32(data::tileInfo)
                        + (self.u8(below + field::MapTile_type) as i32) * 16)
                        + field::TileInfo_shape)
                        as i32)
                        == 10)
                        && ((self.i8(below + field::MapTile_height) as i32) == 6))
                        || ((self.u8((self.i32(data::tileInfo)
                            + (self.u8(below + field::MapTile_type) as i32) * 16)
                            + field::TileInfo_shape) as i32)
                            == 19))
                        || ((self.u8((self.i32(data::tileInfo)
                            + (self.u8(below + field::MapTile_type) as i32) * 16)
                            + field::TileInfo_shape) as i32)
                            == 20))
                        || ((self.u8((self.i32(data::tileInfo)
                            + (self.u8(below + field::MapTile_type) as i32) * 16)
                            + field::TileInfo_shape) as i32)
                            == 26))
                        || ((self.u8((self.i32(data::tileInfo)
                            + (self.u8(below + field::MapTile_type) as i32) * 16)
                            + field::TileInfo_shape) as i32)
                            == 27))
                        || ((self.u8((self.i32(data::tileInfo)
                            + (self.u8(below + field::MapTile_type) as i32) * 16)
                            + field::TileInfo_shape) as i32)
                            == 28))
                        || ((self.u8((self.i32(data::tileInfo)
                            + (self.u8(below + field::MapTile_type) as i32) * 16)
                            + field::TileInfo_shape) as i32)
                            == 29))
                        || (((self.u8((self.i32(data::tileInfo)
                            + (self.u8(below + field::MapTile_type) as i32) * 16)
                            + field::TileInfo_shape) as i32)
                            == 23)
                            && ((self.i8(below + field::MapTile_height) as i32) == 6)))
                        || (((self.u8((self.i32(data::tileInfo)
                            + (self.u8(below + field::MapTile_type) as i32) * 16)
                            + field::TileInfo_shape) as i32)
                            == 24)
                            && ((self.i8(below + field::MapTile_height) as i32) == 6)))
                    {
                        'cycle6: loop {
                            self.put_i32(data::mapError, 0);
                            self.put_i32(data::mapErrorTimer, 30);
                            return 0;
                            if !(0 != 0) {
                                break 'cycle6;
                            }
                        }
                    }
                }
            }
        }
        object = self.findMapObject(self.i32(layer), self.i32(z), self.i32(x));
        if (object >= 0)
            && !((self.u32(
                (self.i32(data::objectInfo)
                    + (self.u16(
                        ((self.i32(data::mapData) + field::MapData_objects) + object * 112)
                            + field::MapObject_type,
                    ) as i32)
                        * 48)
                    + field::MapObjectInfo_flags,
            ) & 0x8000000)
                != 0)
        {
            'cycle7: loop {
                self.put_i32(data::mapError, 5);
                self.put_i32(data::mapErrorTimer, 30);
                return 0;
                if !(0 != 0) {
                    break 'cycle7;
                }
            }
        }
        if !(self.u8(from + field::MapTile_type) != 0) {
            if (self.i32(layer) == 2)
                && (((((self.u8(info + field::TileInfo_shape) as i32) >= 33) as i32)
                    & (((self.u8(info + field::TileInfo_shape) as i32) < 36) as i32))
                    != 0)
            {
                'cycle8: loop {
                    self.put_i32(data::mapError, 6);
                    self.put_i32(data::mapErrorTimer, 30);
                    return 0;
                    if !(0 != 0) {
                        break 'cycle8;
                    }
                }
            }
        } else {
            toHeight =
                self.i32(data::tileHeights) + (self.u8(to + field::MapTile_model) as i32) * 8;
            fromHeight =
                self.i32(data::tileHeights) + (self.u8(from + field::MapTile_model) as i32) * 8;
            if self.i32(layer) == 1 {
                if (oldLayer != 2)
                    && ((((self.i16(fromHeight + field::TileHeight_height) as i32) / 100)
                        - ((self.i16(toHeight + field::TileHeight_height) as i32) / 100))
                        < -3)
                {
                    'cycle9: loop {
                        self.put_i32(data::mapError, 6);
                        self.put_i32(data::mapErrorTimer, 30);
                        return 0;
                        if !(0 != 0) {
                            break 'cycle9;
                        }
                    }
                }
            } else if ((self.u8(info + field::TileInfo_shape) as i32) != 32)
                && (((self.i8(from + field::MapTile_height) as i32)
                    - (self.i8(to + field::MapTile_height) as i32))
                    < -3)
            {
                'cycle10: loop {
                    self.put_i32(data::mapError, 6);
                    self.put_i32(data::mapErrorTimer, 30);
                    return 0;
                    if !(0 != 0) {
                        break 'cycle10;
                    }
                }
            }
        }
        1
    }
    pub(crate) fn checkObjectTile(
        &self,
        layer: i32,
        z: i32,
        x: i32,
        type_: u32,
        rotation: i8,
    ) -> i32 {
        let mut shape: i32 = 0;
        let mut tile: i32 = 0;
        let mut terrain: i32 = 0;
        let mut cell: i32 = 0;
        let mut depth: i32 = 0;
        let mut midX: i32 = 0;
        let mut midZ: i32 = 0;
        let mut top: i32 = 0;
        let mut row: i32 = 0;
        let mut col: i32 = 0;
        let mut height: i32 = 0;
        let mut width: i32 = 0;
        let mut left: i32 = 0;
        let mut surface: i32 = 0;
        let info: i32 = self.i32(data::objectInfo) + (type_ as i32) * 48;
        if self.findMapObject(layer, z, x) >= 0 {
            return 64;
        }
        if self.placementAt(layer, z, x) > 0 {
            return 64;
        }
        if self.hasItemPlacement(layer, z, x) > 0 {
            return 64;
        }
        if (self.routeUsesTile(layer, z, x) > 0)
            && ((self.u32(info + field::MapObjectInfo_flags) & 0x80000000) != 0)
        {
            return 32;
        }
        if self.i8(((self.i32(data::mapData) + field::MapData_tiles)
            + ((x as u32).wrapping_add(
                (self
                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                    .wrapping_mul(layer as u32) as u32)
                    .wrapping_add(
                        ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                            as u32,
                    ),
            ) as i32)
                * 44)
            + field::MapTile_objectIndex)
            != 0
        {
            return 64;
        }
        if ((self.u32(info + field::MapObjectInfo_flags) & 271) != 0)
            && (self.i32(self.i32(data::mapData) + field::MapData_reserved43EA4) >= 64)
        {
            self.put_i32(data::mapError, 7);
            self.put_i32(data::mapErrorTimer, 30);
            return 128;
        }
        if ((self.i8(info + field::MapObjectInfo_parts) as i32) == 1)
            && (self.i32(self.i32(data::mapData) + field::MapData_singleObjects)
                >= self.i32(data::mapObjectLimit))
        {
            self.put_i32(data::mapError, 7);
            self.put_i32(data::mapErrorTimer, 30);
            return 128;
        }
        if (self.u32(info + field::MapObjectInfo_flags) & 16) != 0 {
            if self.i32(self.i32(data::mapData) + field::MapData_indexedObjectCount) >= 40 {
                self.put_i32(data::mapError, 7);
                self.put_i32(data::mapErrorTimer, 30);
                return 128;
            }
            if layer != 1 {
                return 1;
            }
            cell = (self.i32(data::mapData) + field::MapData_tiles)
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
            if !(self.u8(cell + field::MapTile_type) != 0) {
                return 1;
            }
            height = self.i8(cell + field::MapTile_height) as i32;
            width = self.f32((info + 8) + field::MapObjectInfo_width) as i32;
            depth = self.f32((info + 8) + field::MapObjectInfo_depth) as i32;
            midX = if (width % 2) == 1 {
                width / 2
            } else {
                (width / 2) - 1
            };
            midZ = depth / 2;
            if (rotation as i32) == 0 {
                left = x - midX;
                top = z - midZ;
            } else if (rotation as i32) == 1 {
                left = if (depth % 2) == 1 {
                    x - midZ
                } else {
                    x - ((depth - midZ) - 1)
                };
                top = z - midX;
                row = width;
                width = depth;
                depth = row;
            } else if (rotation as i32) == 2 {
                left = if (width % 2) == 1 {
                    x - midX
                } else {
                    x - ((width - midX) - 1)
                };
                top = if (depth % 2) == 1 {
                    z - midZ
                } else {
                    z - ((depth - midZ) - 1)
                };
            } else if (rotation as i32) == 3 {
                left = x - midZ;
                top = if (width % 2) == 1 {
                    z - midX
                } else {
                    z - ((width - midX) - 1)
                };
                row = width;
                width = depth;
                depth = row;
            }
            if (left < 0) || (top < 0) {
                return 1;
            }
            if ((left + width) > (self.u8(self.i32(data::mapData) + field::MapData_width) as i32))
                || ((top + depth)
                    > (self.u8(self.i32(data::mapData) + field::MapData_depth) as i32))
            {
                return 1;
            }
            row = top;
            'cycle1: while row < (top + depth) {
                col = left;
                'cycle2: while col < (left + width) {
                    cell = (self.i32(data::mapData) + field::MapData_tiles)
                        + ((col as u32).wrapping_add(
                            (self
                                .u32(self.i32(data::mapData) + field::MapData_layerSize)
                                .wrapping_mul(layer as u32) as u32)
                                .wrapping_add(
                                    ((self.u8(self.i32(data::mapData) + field::MapData_width)
                                        as i32)
                                        * row) as u32,
                                ),
                        ) as i32)
                            * 44;
                    if (!(self.u8(cell + field::MapTile_type) != 0)
                        || (height != (self.i8(cell + field::MapTile_height) as i32)))
                        || (self.i8(cell + field::MapTile_objectIndex) != 0)
                    {
                        return 1;
                    }
                    if self.findMapObject(layer, row, col) >= 0 {
                        return 64;
                    }
                    if self.placementAt(layer, row, col) > 0 {
                        return 64;
                    }
                    if self.hasItemPlacement(layer, row, col) > 0 {
                        return 64;
                    }
                    if self.routeUsesTile(layer, row, col) > 0 {
                        return 32;
                    }
                    surface = self.i32(data::tileInfo)
                        + (self.u8(cell + field::MapTile_type) as i32) * 16;
                    shape = self.u8(surface + field::TileInfo_shape) as i32;
                    terrain = self.u16(data::footprintTerrain + shape * 2) as i32;
                    if terrain == 1 {
                        return 1;
                    }
                    col = col.wrapping_add(1);
                }
                row = row.wrapping_add(1);
            }
            return 2;
        }
        cell = (self.i32(data::mapData) + field::MapData_tiles)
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
        tile = self.u8(cell + field::MapTile_type) as i32;
        shape = self.u8((self.i32(data::tileInfo) + tile * 16) + field::TileInfo_shape) as i32;
        terrain = self.u16(data::objectTerrain + shape * 2) as i32;
        if layer == 2 {
            if (tile != 0) && (terrain == 1) {
                return terrain;
            }
            if !(tile != 0) || (terrain != 1) {
                tile = self.u8(((self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul((layer - 1) as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44)
                    + field::MapTile_type) as i32;
                shape =
                    self.u8((self.i32(data::tileInfo) + tile * 16) + field::TileInfo_shape) as i32;
                terrain = self.u16(data::placementTerrain + shape * 2) as i32;
                if !(tile != 0) || (terrain == 1) {
                    return 1;
                }
                if (((self.i8(((self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul((layer - 1) as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44)
                    + field::MapTile_height) as i32)
                    != 6)
                    && (terrain != 256))
                    && (terrain != 512)
                {
                    return 1;
                }
            }
        }
        if layer == 3 {
            if !(tile != 0) {
                return 1;
            }
            if (tile != 0) && (terrain == 1) {
                return terrain;
            }
        } else if (layer == 1) && (shape == 10) {
            if ((self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) >= 3)
                && ((self.i8(((self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(layer as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44)
                    + field::MapTile_height) as i32)
                    == 6)
            {
                return 1;
            }
        } else {
            if !(tile != 0) && (layer == 1) {
                return 1;
            }
            if terrain == 1 {
                return terrain;
            }
            if (terrain == 512) && (layer == 1) {
                return 1;
            }
        }
        2
    }
    pub(crate) fn checkTileChange(
        &self,
        mut base: i32,
        z: i32,
        x: i32,
        type_: i32,
        variant: i8,
    ) -> i32 {
        let mut shape: i32 = 0;
        let mut rule: i32 = 0;
        let mut cell: i32 = 0;
        let mut below: i32 = 0;
        let mut surface: i32 = 0;
        let mut flags: i32 = 0;
        let mut layer: i32 = base;
        if !(type_ != 0) {
            return 2;
        }
        surface = self.i32(data::tileInfo) + type_ * 16;
        shape = self.u8(surface + field::TileInfo_shape) as i32;
        if base > 0 {
            if (self.u32(surface + field::TileInfo_flags) & 1) != 0 {
                flags = 4096;
                base = base.wrapping_sub(1);
                if self.placementAt(base, z, x) > 0 {
                    rule = 1;
                    'cycle1: loop {
                        self.put_i32(data::mapError, 13);
                        self.put_i32(data::mapErrorTimer, 30);
                        if !(0 != 0) {
                            break 'cycle1;
                        }
                    }
                    return rule;
                }
                if self.hasItemPlacement(base, z, x) > 0 {
                    rule = 1;
                    'cycle2: loop {
                        self.put_i32(data::mapError, 13);
                        self.put_i32(data::mapErrorTimer, 30);
                        if !(0 != 0) {
                            break 'cycle2;
                        }
                    }
                    return rule;
                }
                if self.routeUsesTile(base, z, x) > 0 {
                    rule = 32;
                    'cycle3: loop {
                        self.put_i32(data::mapError, 13);
                        self.put_i32(data::mapErrorTimer, 30);
                        if !(0 != 0) {
                            break 'cycle3;
                        }
                    }
                    return rule;
                }
            } else {
                cell = (self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul((base - 1) as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44;
                surface =
                    self.i32(data::tileInfo) + (self.u8(cell + field::MapTile_type) as i32) * 16;
                below = self.u8(surface + field::TileInfo_shape) as i32;
                if base == 1 {
                    cell = (self.i32(data::mapData) + field::MapData_tiles)
                        + ((x as u32).wrapping_add(
                            (self
                                .u32(self.i32(data::mapData) + field::MapData_layerSize)
                                .wrapping_mul(base as u32) as u32)
                                .wrapping_add(
                                    ((self.u8(self.i32(data::mapData) + field::MapData_width)
                                        as i32)
                                        * z) as u32,
                                ),
                        ) as i32)
                            * 44;
                    rule = self.u16((data::stackedTileRules + below * 78) + shape * 2) as i32;
                    if rule == 1 {
                        'cycle4: loop {
                            self.put_i32(data::mapError, 0);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle4;
                            }
                        }
                        return rule;
                    }
                    if rule == 1024 {
                        flags = flags | 1024;
                    }
                    if (below == 10)
                        && (self.u8(((self.i32(data::mapData) + field::MapData_tiles)
                            + ((x as u32).wrapping_add(
                                (self
                                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                                    .wrapping_mul((base + 1) as u32)
                                    as u32)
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
                        flags = flags | 2048;
                    }
                } else if base == 2 {
                    rule = self.u16((data::stackedTileRules + below * 78) + shape * 2) as i32;
                    if rule == 1 {
                        'cycle5: loop {
                            self.put_i32(data::mapError, 0);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle5;
                            }
                        }
                        return rule;
                    }
                    if (((((below == 10)
                        && ((self.i8(cell + field::MapTile_height) as i32) != 6))
                        && (shape != 32))
                        && (shape != 36))
                        && (shape != 37))
                        && (shape != 38)
                    {
                        'cycle6: loop {
                            self.put_i32(data::mapError, 0);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle6;
                            }
                        }
                        return 1;
                    }
                    if (self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) > 3 {
                        if self.placementAt(layer + 1, z, x) > 0 {
                            rule = 1;
                            'cycle7: loop {
                                self.put_i32(data::mapError, 12);
                                self.put_i32(data::mapErrorTimer, 30);
                                if !(0 != 0) {
                                    break 'cycle7;
                                }
                            }
                            return rule;
                        }
                        if self.routeUsesTile(layer + 1, z, x) > 0 {
                            rule = 32;
                            'cycle8: loop {
                                self.put_i32(data::mapError, 12);
                                self.put_i32(data::mapErrorTimer, 30);
                                if !(0 != 0) {
                                    break 'cycle8;
                                }
                            }
                            return rule;
                        }
                    }
                }
            }
        } else {
            cell = (self.i32(data::mapData) + field::MapData_tiles)
                + ((x as u32).wrapping_add(
                    (self
                        .u32(self.i32(data::mapData) + field::MapData_layerSize)
                        .wrapping_mul(base as u32) as u32)
                        .wrapping_add(
                            ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                                as u32,
                        ),
                ) as i32)
                    * 44;
            surface = self.i32(data::tileInfo) + (self.u8(cell + field::MapTile_type) as i32) * 16;
            if (self.u32(surface + field::TileInfo_flags) & 1) != 0 {
                flags = 8192;
            }
            if self.routeUsesTile(base + 1, z, x) > 0 {
                rule = 32;
                'cycle9: loop {
                    self.put_i32(data::mapError, 9);
                    self.put_i32(data::mapErrorTimer, 30);
                    if !(0 != 0) {
                        break 'cycle9;
                    }
                }
                return rule;
            }
        }
        if ((self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) >= 3) && (layer == 1)
        {
            cell = (self.i32(data::mapData) + field::MapData_tiles)
                + ((x as u32).wrapping_add(
                    (self
                        .u32(self.i32(data::mapData) + field::MapData_layerSize)
                        .wrapping_mul((layer + 1) as u32) as u32)
                        .wrapping_add(
                            ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                                as u32,
                        ),
                ) as i32)
                    * 44;
            surface = self.i32(data::tileInfo) + (self.u8(cell + field::MapTile_type) as i32) * 16;
            if ((((((((((self.u8(cell + field::MapTile_type) != 0)
                && ((self.u8(surface + field::TileInfo_shape) as i32) != 32))
                && ((self.u8(surface + field::TileInfo_shape) as i32) != 36))
                && ((self.u8(surface + field::TileInfo_shape) as i32) != 37))
                && ((self.u8(surface + field::TileInfo_shape) as i32) != 38))
                && (shape != 19))
                && (shape != 20))
                && (shape != 26))
                && (shape != 27))
                && (shape != 28))
                && (shape != 29)
            {
                if shape == 10 {
                    cell = (self.i32(data::mapData) + field::MapData_tiles)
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
                    if (self.u8(cell + field::MapTile_type) as i32) == type_ {
                        if !(((((variant as i32) & 192) == 128)
                            && ((self.i8(cell + field::MapTile_variant) as i32) == 4))
                            || (((((variant as i32) & 192) == 64)
                                || (((variant as i32) & 192) == 192))
                                && ((self.i8(cell + field::MapTile_variant) as i32) == 0)))
                        {
                            'cycle10: loop {
                                self.put_i32(data::mapError, 10);
                                self.put_i32(data::mapErrorTimer, 30);
                                if !(0 != 0) {
                                    break 'cycle10;
                                }
                            }
                            return 1;
                        }
                    } else if (((variant as i32) & 192) == 192) || (((variant as i32) & 63) != 5) {
                        'cycle11: loop {
                            self.put_i32(data::mapError, 10);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle11;
                            }
                        }
                        return 1;
                    }
                } else {
                    'cycle12: loop {
                        self.put_i32(data::mapError, 10);
                        self.put_i32(data::mapErrorTimer, 30);
                        if !(0 != 0) {
                            break 'cycle12;
                        }
                    }
                    return 1;
                }
            }
            if self.findMapObject(layer + 1, z, x) >= 0 {
                rule = if type_ == 0 { 8 } else { 1 };
                'cycle13: loop {
                    self.put_i32(data::mapError, 10);
                    self.put_i32(data::mapErrorTimer, 30);
                    if !(0 != 0) {
                        break 'cycle13;
                    }
                }
                return rule;
            }
            if self.placementAt(layer + 1, z, x) > 0 {
                rule = if type_ == 0 { 64 } else { 1 };
                'cycle14: loop {
                    self.put_i32(data::mapError, 10);
                    self.put_i32(data::mapErrorTimer, 30);
                    if !(0 != 0) {
                        break 'cycle14;
                    }
                }
                return rule;
            }
            if self.hasItemPlacement(layer + 1, z, x) > 0 {
                rule = if type_ == 0 { 64 } else { 1 };
                'cycle15: loop {
                    self.put_i32(data::mapError, 10);
                    self.put_i32(data::mapErrorTimer, 30);
                    if !(0 != 0) {
                        break 'cycle15;
                    }
                }
                return rule;
            }
            if self.routeUsesTile(layer + 1, z, x) > 0 {
                if !(type_ != 0) {
                    return 32;
                }
                rule = 32;
                'cycle16: loop {
                    self.put_i32(data::mapError, 10);
                    self.put_i32(data::mapErrorTimer, 30);
                    if !(0 != 0) {
                        break 'cycle16;
                    }
                }
                return rule;
            }
        }
        if !(base != 0) || (flags == 4096) {
            if z > 0 {
                cell = (self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(base as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * (z - 1)) as u32,
                            ),
                    ) as i32)
                        * 44;
                if self.u8(cell + field::MapTile_type) != 0 {
                    surface = self.i32(data::tileInfo)
                        + (self.u8(cell + field::MapTile_type) as i32) * 16;
                    rule = self.u16(
                        (data::adjacentTileRules
                            + (self.u8(surface + field::TileInfo_shape) as i32) * 20)
                            + shape * 2,
                    ) as i32;
                    if rule == 1 {
                        'cycle17: loop {
                            self.put_i32(data::mapError, 0);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle17;
                            }
                        }
                        return rule;
                    }
                }
            }
            if z < ((self.u8(self.i32(data::mapData) + field::MapData_depth) as i32) - 1) {
                cell = (self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(base as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * (z + 1)) as u32,
                            ),
                    ) as i32)
                        * 44;
                if self.u8(cell + field::MapTile_type) != 0 {
                    surface = self.i32(data::tileInfo)
                        + (self.u8(cell + field::MapTile_type) as i32) * 16;
                    rule = self.u16(
                        (data::adjacentTileRules
                            + (self.u8(surface + field::TileInfo_shape) as i32) * 20)
                            + shape * 2,
                    ) as i32;
                    if rule == 1 {
                        'cycle18: loop {
                            self.put_i32(data::mapError, 0);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle18;
                            }
                        }
                        return rule;
                    }
                }
            }
            if x > 0 {
                cell = (self.i32(data::mapData) + field::MapData_tiles)
                    + (((x - 1) as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(base as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44;
                if self.u8(cell + field::MapTile_type) != 0 {
                    surface = self.i32(data::tileInfo)
                        + (self.u8(cell + field::MapTile_type) as i32) * 16;
                    rule = self.u16(
                        (data::adjacentTileRules
                            + (self.u8(surface + field::TileInfo_shape) as i32) * 20)
                            + shape * 2,
                    ) as i32;
                    if rule == 1 {
                        'cycle19: loop {
                            self.put_i32(data::mapError, 0);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle19;
                            }
                        }
                        return rule;
                    }
                }
            }
            if x < ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) - 1) {
                cell = (self.i32(data::mapData) + field::MapData_tiles)
                    + (((x + 1) as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(base as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44;
                if self.u8(cell + field::MapTile_type) != 0 {
                    surface = self.i32(data::tileInfo)
                        + (self.u8(cell + field::MapTile_type) as i32) * 16;
                    rule = self.u16(
                        (data::adjacentTileRules
                            + (self.u8(surface + field::TileInfo_shape) as i32) * 20)
                            + shape * 2,
                    ) as i32;
                    if rule == 1 {
                        'cycle20: loop {
                            self.put_i32(data::mapError, 0);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle20;
                            }
                        }
                        return rule;
                    }
                }
            }
        }
        if (flags & 1024) != 0 {
            if self.routeUsesTile(layer, z, x) > 0 {
                rule = 32;
                'cycle21: loop {
                    self.put_i32(data::mapError, 11);
                    self.put_i32(data::mapErrorTimer, 30);
                    if !(0 != 0) {
                        break 'cycle21;
                    }
                }
                return rule;
            }
            layer = layer.wrapping_sub(1);
        }
        if shape != 32 {
            if self.i8(((self.i32(data::mapData) + field::MapData_tiles)
                + ((x as u32).wrapping_add(
                    (self
                        .u32(self.i32(data::mapData) + field::MapData_layerSize)
                        .wrapping_mul(layer as u32) as u32)
                        .wrapping_add(
                            ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                                as u32,
                        ),
                ) as i32)
                    * 44)
                + field::MapTile_objectIndex)
                != 0
            {
                flags = flags | 64;
                'cycle22: loop {
                    self.put_i32(data::mapError, 0);
                    self.put_i32(data::mapErrorTimer, 30);
                    if !(0 != 0) {
                        break 'cycle22;
                    }
                }
            }
            if self.findMapObject(layer, z, x) >= 0 {
                rule = if type_ == 0 { 8 } else { 1 };
                'cycle23: loop {
                    self.put_i32(data::mapError, 0);
                    self.put_i32(data::mapErrorTimer, 30);
                    if !(0 != 0) {
                        break 'cycle23;
                    }
                }
                return flags | rule;
            }
            if self.placementAt(layer, z, x) > 0 {
                rule = if type_ == 0 { 64 } else { 1 };
                if (layer == 0) && (base == 1) {
                    'cycle24: loop {
                        self.put_i32(data::mapError, 13);
                        self.put_i32(data::mapErrorTimer, 30);
                        if !(0 != 0) {
                            break 'cycle24;
                        }
                    }
                } else {
                    'cycle25: loop {
                        self.put_i32(data::mapError, 0);
                        self.put_i32(data::mapErrorTimer, 30);
                        if !(0 != 0) {
                            break 'cycle25;
                        }
                    }
                }
                return rule;
            }
            if self.hasItemPlacement(layer, z, x) > 0 {
                rule = if type_ == 0 { 64 } else { 1 };
                if (layer == 0) && (base == 1) {
                    'cycle26: loop {
                        self.put_i32(data::mapError, 13);
                        self.put_i32(data::mapErrorTimer, 30);
                        if !(0 != 0) {
                            break 'cycle26;
                        }
                    }
                } else {
                    'cycle27: loop {
                        self.put_i32(data::mapError, 0);
                        self.put_i32(data::mapErrorTimer, 30);
                        if !(0 != 0) {
                            break 'cycle27;
                        }
                    }
                }
                return rule;
            }
            if self.routeUsesTile(layer, z, x) > 0 {
                if !(type_ != 0) {
                    'cycle28: loop {
                        self.put_i32(data::mapError, 11);
                        self.put_i32(data::mapErrorTimer, 30);
                        if !(0 != 0) {
                            break 'cycle28;
                        }
                    }
                    return 32;
                }
                rule = 32;
                if (layer == 0) && (base == 1) {
                    'cycle29: loop {
                        self.put_i32(data::mapError, 13);
                        self.put_i32(data::mapErrorTimer, 30);
                        if !(0 != 0) {
                            break 'cycle29;
                        }
                    }
                } else {
                    'cycle30: loop {
                        self.put_i32(data::mapError, 11);
                        self.put_i32(data::mapErrorTimer, 30);
                        if !(0 != 0) {
                            break 'cycle30;
                        }
                    }
                }
                return rule;
            }
        }
        if flags != 0 {
            return flags;
        }
        2
    }
    pub(crate) fn deleteTile(&self, mut layer: i32, z: i32, x: i32) -> i32 {
        let locals = self.locals(16);
        let mut removed: i32 = 0;
        let mut tile: i32 = 0;
        let mut info: i32 = 0;
        let mut originalLayer: i32 = 0;
        let mut type_: i32 = 0;
        let variant = locals.at(0);
        let mut upper: i32 = 0;
        self.put_i8(variant, 0);
        originalLayer = layer;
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
        info = self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16;
        removed = self.u8(tile + field::MapTile_type) as i32;
        if (((self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) >= 4)
            && (layer == 2))
            && (self.u8(((self.i32(data::mapData) + field::MapData_tiles)
                + ((x as u32).wrapping_add(
                    (self
                        .u32(self.i32(data::mapData) + field::MapData_layerSize)
                        .wrapping_mul((layer + 1) as u32) as u32)
                        .wrapping_add(
                            ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                                as u32,
                        ),
                ) as i32)
                    * 44)
                + field::MapTile_type)
                != 0)
        {
            layer = layer.wrapping_add(1);
        } else if (layer == 1)
            && !(self.u8(((self.i32(data::mapData) + field::MapData_tiles)
                + ((x as u32).wrapping_add(
                    (self
                        .u32(self.i32(data::mapData) + field::MapData_layerSize)
                        .wrapping_mul(layer as u32) as u32)
                        .wrapping_add(
                            ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                                as u32,
                        ),
                ) as i32)
                    * 44)
                + field::MapTile_type)
                != 0)
        {
            layer = layer.wrapping_sub(1);
        } else if ((self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) >= 3)
            && (((self.i8(tile + field::MapTile_height) as i32) == 6)
                || ((self.u8(info + field::TileInfo_shape) as i32) == 29))
        {
            layer = layer.wrapping_add(1);
        }
        if (self.u8(info + field::TileInfo_shape) as i32) != 32 {
            if self.i8(tile + field::MapTile_objectIndex) != 0 {
                if (originalLayer == 1) && (layer == 2) {
                    'cycle1: loop {
                        self.put_i32(data::mapError, 10);
                        self.put_i32(data::mapErrorTimer, 30);
                        if !(0 != 0) {
                            break 'cycle1;
                        }
                    }
                } else {
                    'cycle2: loop {
                        self.put_i32(data::mapError, 8);
                        self.put_i32(data::mapErrorTimer, 30);
                        if !(0 != 0) {
                            break 'cycle2;
                        }
                    }
                }
                return -1;
            }
            if self.findMapObject(layer, z, x) >= 0 {
                if (originalLayer == 1) && (layer == 2) {
                    'cycle3: loop {
                        self.put_i32(data::mapError, 10);
                        self.put_i32(data::mapErrorTimer, 30);
                        if !(0 != 0) {
                            break 'cycle3;
                        }
                    }
                } else {
                    'cycle4: loop {
                        self.put_i32(data::mapError, 8);
                        self.put_i32(data::mapErrorTimer, 30);
                        if !(0 != 0) {
                            break 'cycle4;
                        }
                    }
                }
                return -1;
            }
            if self.placementAt(layer, z, x) > 0 {
                'cycle5: loop {
                    if (originalLayer == 1) && (layer == 2) {
                        'cycle6: loop {
                            self.put_i32(data::mapError, 10);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle6;
                            }
                        }
                    } else if (originalLayer == 0) && (layer == 0) {
                        'cycle7: loop {
                            self.put_i32(data::mapError, 8);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle7;
                            }
                        }
                    } else if (originalLayer != 0) && (layer != 0) {
                        'cycle8: loop {
                            self.put_i32(data::mapError, 8);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle8;
                            }
                        }
                    } else {
                        'cycle9: loop {
                            self.put_i32(data::mapError, 13);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle9;
                            }
                        }
                    }
                    return -1;
                    if !(0 != 0) {
                        break 'cycle5;
                    }
                }
            }
            if self.hasItemPlacement(layer, z, x) > 0 {
                'cycle10: loop {
                    if (originalLayer == 1) && (layer == 2) {
                        'cycle11: loop {
                            self.put_i32(data::mapError, 10);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle11;
                            }
                        }
                    } else if (originalLayer == 0) && (layer == 0) {
                        'cycle12: loop {
                            self.put_i32(data::mapError, 8);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle12;
                            }
                        }
                    } else if (originalLayer != 0) && (layer != 0) {
                        'cycle13: loop {
                            self.put_i32(data::mapError, 8);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle13;
                            }
                        }
                    } else {
                        'cycle14: loop {
                            self.put_i32(data::mapError, 13);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle14;
                            }
                        }
                    }
                    return -1;
                    if !(0 != 0) {
                        break 'cycle10;
                    }
                }
            }
            if self.routeUsesTile(layer, z, x) > 0 {
                'cycle15: loop {
                    if (originalLayer == 1) && (layer == 2) {
                        'cycle16: loop {
                            self.put_i32(data::mapError, 10);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle16;
                            }
                        }
                    } else if (originalLayer == 0) && (layer == 0) {
                        'cycle17: loop {
                            self.put_i32(data::mapError, 11);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle17;
                            }
                        }
                    } else if (originalLayer != 0) && (layer != 0) {
                        'cycle18: loop {
                            self.put_i32(data::mapError, 11);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle18;
                            }
                        }
                    } else {
                        'cycle19: loop {
                            self.put_i32(data::mapError, 13);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle19;
                            }
                        }
                    }
                    return -1;
                    if !(0 != 0) {
                        break 'cycle15;
                    }
                }
            }
        }
        info = self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16;
        if ((originalLayer == 2) && ((self.u8(info + field::TileInfo_shape) as i32) >= 33))
            && ((self.u8(info + field::TileInfo_shape) as i32) <= 35)
        {
            if self.placementAt(originalLayer + 1, z, x) > 0 {
                'cycle20: loop {
                    self.put_i32(data::mapError, 12);
                    self.put_i32(data::mapErrorTimer, 30);
                    if !(0 != 0) {
                        break 'cycle20;
                    }
                }
                return -1;
            }
            if self.routeUsesTile(originalLayer + 1, z, x) > 0 {
                'cycle21: loop {
                    self.put_i32(data::mapError, 12);
                    self.put_i32(data::mapErrorTimer, 30);
                    if !(0 != 0) {
                        break 'cycle21;
                    }
                }
                return -1;
            }
        }
        if (originalLayer == 1) && !(self.u8(tile + field::MapTile_type) != 0) {
            if self.placementAt(originalLayer + 1, z, x) > 0 {
                'cycle22: loop {
                    self.put_i32(data::mapError, 10);
                    self.put_i32(data::mapErrorTimer, 30);
                    if !(0 != 0) {
                        break 'cycle22;
                    }
                }
                return -1;
            }
            if self.routeUsesTile(originalLayer + 1, z, x) > 0 {
                'cycle23: loop {
                    self.put_i32(data::mapError, 10);
                    self.put_i32(data::mapErrorTimer, 30);
                    if !(0 != 0) {
                        break 'cycle23;
                    }
                }
                return -1;
            }
        }
        if (self.u8(info + field::TileInfo_shape) as i32) != 32 {
            if self.i8(tile + field::MapTile_objectIndex) != 0 {
                'cycle24: loop {
                    self.put_i32(data::mapError, 8);
                    self.put_i32(data::mapErrorTimer, 30);
                    if !(0 != 0) {
                        break 'cycle24;
                    }
                }
                return -1;
            }
            if self.findMapObject(originalLayer, z, x) >= 0 {
                'cycle25: loop {
                    self.put_i32(data::mapError, 8);
                    self.put_i32(data::mapErrorTimer, 30);
                    if !(0 != 0) {
                        break 'cycle25;
                    }
                }
                return -1;
            }
            if self.placementAt(originalLayer, z, x) > 0 {
                'cycle26: loop {
                    self.put_i32(data::mapError, 8);
                    self.put_i32(data::mapErrorTimer, 30);
                    if !(0 != 0) {
                        break 'cycle26;
                    }
                }
                return -1;
            }
            if self.hasItemPlacement(originalLayer, z, x) > 0 {
                'cycle27: loop {
                    self.put_i32(data::mapError, 8);
                    self.put_i32(data::mapErrorTimer, 30);
                    if !(0 != 0) {
                        break 'cycle27;
                    }
                }
                return -1;
            }
            if self.routeUsesTile(originalLayer, z, x) > 0 {
                'cycle28: loop {
                    self.put_i32(data::mapError, 11);
                    self.put_i32(data::mapErrorTimer, 30);
                    if !(0 != 0) {
                        break 'cycle28;
                    }
                }
                return -1;
            }
        }
        if originalLayer == 1 {
            tile = (self.i32(data::mapData) + field::MapData_tiles)
                + ((x as u32).wrapping_add(
                    (self
                        .u32(self.i32(data::mapData) + field::MapData_layerSize)
                        .wrapping_mul(originalLayer as u32) as u32)
                        .wrapping_add(
                            ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                                as u32,
                        ),
                ) as i32)
                    * 44;
            if !(self.u8(tile + field::MapTile_type) != 0) {
                tile = (self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul((originalLayer - 1) as u32)
                            as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44;
                removed = self.u8(tile + field::MapTile_type) as i32;
                type_ = self.i8((self.i32(data::mapData) + field::MapData_defaultTiles)
                    + (originalLayer - 1) * 1) as i32;
                self.changeTile(originalLayer - 1, z, x, type_, variant, 0);
                self.changeTile(
                    originalLayer,
                    z,
                    x,
                    self.i8((self.i32(data::mapData) + field::MapData_defaultTiles) + originalLayer)
                        as i32,
                    variant,
                    0,
                );
            } else {
                tile = (self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul((originalLayer + 1) as u32)
                            as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44;
                if ((self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) > 2)
                    && (self.u8(tile + field::MapTile_type) != 0)
                {
                    upper = self.i32(data::tileInfo)
                        + (self.u8(tile + field::MapTile_type) as i32) * 16;
                    if ((((self.u8(upper + field::TileInfo_shape) as i32) == 32)
                        || ((self.u8(upper + field::TileInfo_shape) as i32) == 36))
                        || ((self.u8(upper + field::TileInfo_shape) as i32) == 37))
                        || ((self.u8(upper + field::TileInfo_shape) as i32) == 38)
                    {
                        type_ = self
                            .i8((self.i32(data::mapData) + field::MapData_defaultTiles)
                                + originalLayer) as i32;
                        if (self.u8((self.i32(data::tileInfo)
                            + (self.u8(((self.i32(data::mapData) + field::MapData_tiles)
                                + ((x as u32).wrapping_add(
                                    (self
                                        .u32(self.i32(data::mapData) + field::MapData_layerSize)
                                        .wrapping_mul(originalLayer as u32)
                                        as u32)
                                        .wrapping_add(
                                            ((self
                                                .u8(self.i32(data::mapData) + field::MapData_width)
                                                as i32)
                                                * z)
                                                as u32,
                                        ),
                                ) as i32)
                                    * 44)
                                + field::MapTile_type) as i32)
                                * 16)
                            + field::TileInfo_shape) as i32)
                            == 29
                        {
                            self.changeTile(originalLayer, z, x, 0, variant, 0);
                        } else {
                            self.changeTile(originalLayer, z, x, type_, variant, 0);
                        }
                    } else {
                        'cycle29: loop {
                            self.put_i32(data::mapError, 10);
                            self.put_i32(data::mapErrorTimer, 30);
                            if !(0 != 0) {
                                break 'cycle29;
                            }
                        }
                        return -1;
                    }
                } else {
                    tile = (self.i32(data::mapData) + field::MapData_tiles)
                        + ((x as u32).wrapping_add(
                            (self
                                .u32(self.i32(data::mapData) + field::MapData_layerSize)
                                .wrapping_mul((originalLayer - 1) as u32)
                                as u32)
                                .wrapping_add(
                                    ((self.u8(self.i32(data::mapData) + field::MapData_width)
                                        as i32)
                                        * z) as u32,
                                ),
                        ) as i32)
                            * 44;
                    info = self.i32(data::tileInfo)
                        + (self.u8(tile + field::MapTile_type) as i32) * 16;
                    if (self.u32(info + field::TileInfo_flags) & 1) != 0 {
                        self.changeTile(originalLayer, z, x, 0, variant, 0);
                    } else {
                        self.changeTile(
                            originalLayer,
                            z,
                            x,
                            self.i8((self.i32(data::mapData) + field::MapData_defaultTiles)
                                + originalLayer) as i32,
                            variant,
                            0,
                        );
                    }
                }
            }
        } else if originalLayer == 0 {
            if (self.u32(
                (self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16)
                    + field::TileInfo_flags,
            ) & 1)
                != 0
            {
                type_ = self.u8(((self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul((originalLayer + 1) as u32)
                            as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44)
                    + field::MapTile_type) as i32;
                if type_ != 0 {
                    'cycle30: loop {
                        self.put_i32(data::mapError, 9);
                        self.put_i32(data::mapErrorTimer, 30);
                        if !(0 != 0) {
                            break 'cycle30;
                        }
                    }
                    return -1;
                }
                type_ = self.i8((self.i32(data::mapData) + field::MapData_defaultTiles)
                    + (originalLayer + 1) * 1) as i32;
                self.changeTile(originalLayer + 1, z, x, type_, variant, 0);
            }
            self.changeTile(
                originalLayer,
                z,
                x,
                self.i8((self.i32(data::mapData) + field::MapData_defaultTiles) + originalLayer)
                    as i32,
                variant,
                0,
            );
        } else {
            self.changeTile(
                originalLayer,
                z,
                x,
                self.i8((self.i32(data::mapData) + field::MapData_defaultTiles) + originalLayer)
                    as i32,
                variant,
                0,
            );
        }
        removed
    }
    pub(crate) fn checkPlacementTile(&self, layer: i32, z: i32, x: i32, type_: i32) -> i32 {
        let mut tile: i32 = 0;
        let mut shape: i32 = 0;
        let mut terrain: i32 = 0;
        let mut placed: i32 = 0;
        if self.findMapObject(layer, z, x) >= 0 {
            return 64;
        }
        placed = self.placementAt(layer, z, x);
        if placed != 0 {
            if placed == type_ {
                return 0x8000;
            }
            return 64;
        }
        if self.hasItemPlacement(layer, z, x) > 0 {
            return 64;
        }
        self.routeUsesTile(layer, z, x);
        if self.i8(((self.i32(data::mapData) + field::MapData_tiles)
            + ((x as u32).wrapping_add(
                (self
                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                    .wrapping_mul(layer as u32) as u32)
                    .wrapping_add(
                        ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                            as u32,
                    ),
            ) as i32)
                * 44)
            + field::MapTile_objectIndex)
            != 0
        {
            return 64;
        }
        tile = self.u8(((self.i32(data::mapData) + field::MapData_tiles)
            + ((x as u32).wrapping_add(
                (self
                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                    .wrapping_mul(layer as u32) as u32)
                    .wrapping_add(
                        ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                            as u32,
                    ),
            ) as i32)
                * 44)
            + field::MapTile_type) as i32;
        shape = self.u8((self.i32(data::tileInfo) + tile * 16) + field::TileInfo_shape) as i32;
        terrain = self.u16(data::placementTerrain + shape * 2) as i32;
        if layer == 2 {
            if (tile != 0) && (terrain == 1) {
                return terrain;
            }
            if (!(tile != 0) || (terrain != 1)) && ((shape < 36) || (shape > 38)) {
                tile = self.u8(((self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul((layer - 1) as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44)
                    + field::MapTile_type) as i32;
                shape =
                    self.u8((self.i32(data::tileInfo) + tile * 16) + field::TileInfo_shape) as i32;
                terrain = self.u16(data::placementTerrain + shape * 2) as i32;
                if !(tile != 0) {
                    return 1;
                }
                if terrain == 1 {
                    return 1;
                }
                if (((self.i8(((self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul((layer - 1) as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44)
                    + field::MapTile_height) as i32)
                    != 6)
                    && (terrain != 256))
                    && (terrain != 512)
                {
                    return 1;
                }
            }
        }
        if layer == 3 {
            if !(tile != 0) {
                tile = self.u8(((self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul((layer - 1) as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44)
                    + field::MapTile_type) as i32;
                shape =
                    self.u8((self.i32(data::tileInfo) + tile * 16) + field::TileInfo_shape) as i32;
                if (shape < 32) || (shape >= 36) {
                    return 1;
                }
            }
            if (tile != 0) && (terrain == 1) {
                return terrain;
            }
        } else if (layer == 1) && (shape == 10) {
            if ((self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) >= 3)
                && ((self.i8(((self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(layer as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44)
                    + field::MapTile_height) as i32)
                    == 6)
            {
                return 1;
            }
        } else {
            if !(tile != 0) && ((layer as u32) < 2) {
                return 1;
            }
            if terrain == 1 {
                return terrain;
            }
            if (terrain == 512) && (layer == 1) {
                return 1;
            }
        }
        2
    }
    pub(crate) fn placementAt(&self, layer: i32, z: i32, x: i32) -> i32 {
        let mut placement: i32 = 0;
        let slot: i16 = self.tileIndex(layer, z, x) as i16;
        let mut i: i32 = 0;
        'cycle1: while i < self.i32(data::placementCount) {
            placement = (self.i32(data::mapData) + field::MapData_placements) + i * 432;
            if (self.u8(placement + field::Placement_active) != 0)
                && ((slot as i32) == (self.i16(placement + field::Placement_slot) as i32))
            {
                return self.u8(placement + field::Placement_active) as i32;
            }
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn checkItemTile(&self, layer: i32, z: i32, x: i32, type_: i32) -> i32 {
        let mut tile: i32 = 0;
        let mut shape: i32 = 0;
        let mut terrain: i32 = 0;
        if self.findMapObject(layer, z, x) >= 0 {
            return 64;
        }
        if self.placementAt(layer, z, x) > 0 {
            return 64;
        }
        if self.hasItemPlacement(layer, z, x) > 0 {
            return 64;
        }
        self.routeUsesTile(layer, z, x);
        if self.i8(((self.i32(data::mapData) + field::MapData_tiles)
            + ((x as u32).wrapping_add(
                (self
                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                    .wrapping_mul(layer as u32) as u32)
                    .wrapping_add(
                        ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                            as u32,
                    ),
            ) as i32)
                * 44)
            + field::MapTile_objectIndex)
            != 0
        {
            return 64;
        }
        tile = self.u8(((self.i32(data::mapData) + field::MapData_tiles)
            + ((x as u32).wrapping_add(
                (self
                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                    .wrapping_mul(layer as u32) as u32)
                    .wrapping_add(
                        ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                            as u32,
                    ),
            ) as i32)
                * 44)
            + field::MapTile_type) as i32;
        shape = self.u8((self.i32(data::tileInfo) + tile * 16) + field::TileInfo_shape) as i32;
        terrain = self.u16(data::itemTerrain + shape * 2) as i32;
        if layer == 2 {
            if (tile != 0) && (terrain == 1) {
                return terrain;
            }
            if !(tile != 0) || (terrain != 1) {
                tile = self.u8(((self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul((layer - 1) as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44)
                    + field::MapTile_type) as i32;
                shape =
                    self.u8((self.i32(data::tileInfo) + tile * 16) + field::TileInfo_shape) as i32;
                terrain = self.u16(data::itemTerrain + shape * 2) as i32;
                if !(tile != 0) {
                    return 1;
                }
                if terrain == 1 {
                    return 1;
                }
                if (((self.i8(((self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul((layer - 1) as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44)
                    + field::MapTile_height) as i32)
                    != 6)
                    && (terrain != 256))
                    && (terrain != 512)
                {
                    return 1;
                }
            }
        }
        if layer == 3 {
            if !(tile != 0) {
                tile = self.u8(((self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul((layer - 1) as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44)
                    + field::MapTile_type) as i32;
                return 1;
            }
            if (tile != 0) && (terrain == 1) {
                return terrain;
            }
        } else if (layer == 1) && (shape == 10) {
            if ((self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) >= 3)
                && ((self.i8(((self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(layer as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44)
                    + field::MapTile_height) as i32)
                    == 6)
            {
                return 1;
            }
        } else {
            if !(tile != 0) && ((layer as u32) < 2) {
                return 1;
            }
            if terrain == 1 {
                return terrain;
            }
            if (terrain == 512) && (layer == 1) {
                return 1;
            }
        }
        2
    }
    pub(crate) fn rotateTileObject(&self, layer: i32, z: i32, x: i32, rotation: i8) {
        let mut object: i32 = 0;
        let slot: i16 = self.tileIndex(layer, z, x) as i16;
        let mut i: i32 = 0;
        'cycle1: while i < 416 {
            object = (self.i32(data::mapData) + field::MapData_objects) + i * 112;
            if ((slot as i32) == (self.i16(object + field::MapObject_tile) as i32))
                && !(self.u8(object + field::MapObject_part) != 0)
            {
                self.put_i8(
                    object + field::MapObject_rotation,
                    self.normalizeRotation(
                        (self.i8(object + field::MapObject_rotation) as i32) + (rotation as i32),
                    ) as i8,
                );
                self.invalidateObjectTransforms(i);
                self.invalidateObject(i);
                break 'cycle1;
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn findTileObjectRoot(&self, layer: i32, z: i32, x: i32) -> i32 {
        let mut object: i32 = 0;
        let slot: i16 = self.tileIndex(layer, z, x) as i16;
        let mut i: i32 = 0;
        'cycle1: while i < 416 {
            object = (self.i32(data::mapData) + field::MapData_objects) + i * 112;
            if ((slot as i32) == (self.i16(object + field::MapObject_tile) as i32))
                && !(self.u8(object + field::MapObject_part) != 0)
            {
                return i;
            }
            i = i.wrapping_add(1);
        }
        -1
    }
    pub(crate) fn addPlacement(
        &self,
        layer: i32,
        z: i32,
        x: i32,
        character: u32,
        direction: i8,
        mut flags: u16,
    ) -> i32 {
        let mut placement: i32 = 0;
        let mut result: i32 = 0;
        let mut partner: i32 = 0;
        let mut side: i8 = 0;
        let mut nextZ: u32 = 0;
        let mut nextX: u32 = 0;
        let mut tile: i32 = 0;
        let mut neighbor: i32 = 0;
        let mut level: i32 = 0;
        let mut nextLevel: i32 = 0;
        let mut height: i32 = 0;
        let slot: i16 = (x as u32).wrapping_add(
            (self
                .u32(self.i32(data::mapData) + field::MapData_layerSize)
                .wrapping_mul(layer as u32) as u32)
                .wrapping_add(
                    ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z) as u32,
                ),
        ) as i16;
        let mut index: i32 = -1;
        let mut i: i32 = 0;
        'cycle1: while i < self.i32(data::placementCount) {
            placement = (self.i32(data::mapData) + field::MapData_placements) + i * 432;
            if (slot as i32) == (self.i16(placement + field::Placement_slot) as i32) {
                if (((self.u16(placement + field::Placement_flags) as i32) & 128) != 0)
                    && ((self.u8(placement + field::Placement_active) as u32) != character)
                {
                    return 0;
                }
                if index != -1 {
                    break 'cycle1;
                }
            }
            if (((self.u16(placement + field::Placement_flags) as i32) & 1024) != 0)
                && (((flags as i32) & 1024) != 0)
            {
                return 0;
            }
            if ((((self.u16(placement + field::Placement_flags) as i32) & 32) != 0)
                && (((flags as i32) & 32) != 0))
                && ((self.u8(placement + field::Placement_active) as u32) == character)
            {
                index = i;
            }
            if (index == -1) && !(self.u8(placement + field::Placement_active) != 0) {
                index = i;
            }
            i = i.wrapping_add(1);
        }
        if (index == -1) || (index >= self.i32(data::placementCount)) {
            self.put_i32(data::mapError, 7);
            self.put_i32(data::mapErrorTimer, 30);
            return 64;
        }
        if {
            result = self.checkPlacementTile(layer, z, x, character as i32);
            result
        } != 2
        {
            if result == 1 {
                self.put_i32(data::mapError, 0);
                self.put_i32(data::mapErrorTimer, 30);
            }
            if result == 64 {
                self.put_i32(data::mapError, 2);
                self.put_i32(data::mapErrorTimer, 30);
            }
            return result;
        }
        placement = (self.i32(data::mapData) + field::MapData_placements) + index * 432;
        if ((flags as i32) & 0x8000) != 0 {
            {
                let place = placement + field::Placement_linkFlags;
                self.put_i8(place, ((self.i8(place) as i32) | 1) as i8);
            };
            self.put_i8(placement + field::Placement_linkedPlacement, -1);
            i = 0;
            'cycle2: while i < self.i32(data::placementCount) {
                if ((self.i16(
                    ((self.i32(data::mapData) + field::MapData_placements) + i * 432)
                        + field::Placement_slot,
                ) as i32)
                    != -1)
                    && (((self.i32(
                        data::specialCharacters
                            + (self.u8(((self.i32(data::mapData) + field::MapData_placements)
                                + i * 432)
                                + field::Placement_index) as i32)
                                * 4,
                    ) == 40)
                        || (self.i32(
                            data::specialCharacters
                                + (self.u8(((self.i32(data::mapData) + field::MapData_placements)
                                    + i * 432)
                                    + field::Placement_index)
                                    as i32)
                                    * 4,
                        ) == 55))
                        || (self.i32(
                            data::specialCharacters
                                + (self.u8(((self.i32(data::mapData) + field::MapData_placements)
                                    + i * 432)
                                    + field::Placement_index)
                                    as i32)
                                    * 4,
                        ) == 56))
                {
                    self.put_i8(placement + field::Placement_linkedPlacement, i as i8);
                    flags = ((flags as i32) & 0x7fff) as u16;
                    break 'cycle2;
                }
                i = i.wrapping_add(1);
            }
        }
        if ((self.i8(placement + field::Placement_linkFlags) as i32) & 1) != 0 {
            partner = (self.i32(data::mapData) + field::MapData_placements)
                + (self.i8(placement + field::Placement_linkedPlacement) as i32) * 432;
            side = self.normalizeRotation(direction as i32) as i8;
            result = 1;
            i = 0;
            'cycle3: while i < 4 {
                side = (if (side as i32) < 0 {
                    (side as i32) + 4
                } else if (side as i32) > 3 {
                    (side as i32) - 4
                } else {
                    side as i32
                }) as i8;
                nextX = x as u32;
                nextZ = z as u32;
                if (side as i32) == 0 {
                    nextZ = nextZ.wrapping_sub(1);
                }
                if (side as i32) == 1 {
                    nextX = nextX.wrapping_sub(1);
                }
                if (side as i32) == 2 {
                    nextZ = nextZ.wrapping_add(1);
                }
                if (side as i32) == 3 {
                    nextX = nextX.wrapping_add(1);
                }
                if (nextX < (self.u8(self.i32(data::mapData) + field::MapData_width) as u32))
                    && (nextZ < (self.u8(self.i32(data::mapData) + field::MapData_depth) as u32))
                {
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
                    neighbor = (self.i32(data::mapData) + field::MapData_tiles)
                        + ((nextX as u32).wrapping_add(
                            (self
                                .u32(self.i32(data::mapData) + field::MapData_layerSize)
                                .wrapping_mul(layer as u32) as u32)
                                .wrapping_add(
                                    (self.u8(self.i32(data::mapData) + field::MapData_width)
                                        as u32)
                                        .wrapping_mul(nextZ),
                                ),
                        ) as i32)
                            * 44;
                    level = self.i8(tile + field::MapTile_height) as i32;
                    nextLevel = self.i8(neighbor + field::MapTile_height) as i32;
                    if (self.u8((self.i32(data::tileInfo)
                        + (self.u8(tile + field::MapTile_type) as i32) * 16)
                        + field::TileInfo_shape) as i32)
                        == 19
                    {
                        level = 1;
                    }
                    if (self.u8((self.i32(data::tileInfo)
                        + (self.u8(neighbor + field::MapTile_type) as i32) * 16)
                        + field::TileInfo_shape) as i32)
                        == 19
                    {
                        nextLevel = 1;
                    }
                    if level == nextLevel {
                        result = self.addPlacement(
                            layer,
                            nextZ as i32,
                            nextX as i32,
                            self.u8(partner + field::Placement_active) as u32,
                            self.normalizeRotation((direction as i32) + 2) as i8,
                            self.u16(partner + field::Placement_flags),
                        );
                        if result == 2 {
                            self.put_i32(data::mapError, -1);
                            self.put_i32(data::mapErrorTimer, 30);
                            break 'cycle3;
                        }
                        if (nextZ == (self.u8(partner + field::Placement_z) as u32))
                            && (nextX == (self.u8(partner + field::Placement_x) as u32))
                        {
                            result = 2;
                            self.put_i32(data::mapError, -1);
                            self.put_i32(data::mapErrorTimer, 30);
                            break 'cycle3;
                        }
                    }
                }
                {
                    i = i.wrapping_add(1);
                    {
                        let prior_value = side;
                        side = prior_value.wrapping_add(1);
                    }
                };
            }
            if result != 2 {
                self.put_i32(data::mapError, 0);
                self.put_i32(data::mapErrorTimer, 30);
                return 1;
            }
        }
        tile = self.getStageTile(layer, z, x);
        height = self.i32(data::tileHeights) + (self.u8(tile + field::MapTile_model) as i32) * 8;
        if !(self.u8(placement + field::Placement_active) != 0) {
            self.put_i8(
                placement + field::Placement_direction,
                self.normalizeRotation(direction as i32) as i8,
            );
            {
                let place = self.i32(data::mapData) + field::MapData_activePlacements;
                self.put_i32(place, self.i32(place).wrapping_add(1));
            };
        }
        self.put_u8(placement + field::Placement_active, character as u8);
        self.put_u16(placement + field::Placement_flags, flags);
        self.put_i16(placement + field::Placement_slot, slot);
        self.put_u8(placement + field::Placement_layer, layer as u8);
        self.put_u8(placement + field::Placement_z, z as u8);
        self.put_u8(placement + field::Placement_x, x as u8);
        if !(((flags as i32) & 32) != 0) {
            self.put_i8(
                placement + field::Placement_direction,
                self.normalizeRotation(direction as i32) as i8,
            );
        }
        self.put_u8(
            placement + field::Placement_index,
            ((self.u8(placement + field::Placement_active) as i32) - 1) as u8,
        );
        self.put_f32(
            (placement + field::Placement_position) + field::Vec4_x,
            (x as f32) * 200.0f32,
        );
        self.put_f32(
            (placement + field::Placement_position) + field::Vec4_z,
            -((z as f32) * -200.0f32),
        );
        self.put_f32(
            (placement + field::Placement_position) + field::Vec4_y,
            ((self.i16((data::stageMap + field::MapData_layerHeights) + layer * 2) as i32)
                + (self.i16(height + field::TileHeight_height) as i32)) as f32,
        );
        self.put_i8(placement + field::Placement_routeLength, 0);
        2
    }
}
