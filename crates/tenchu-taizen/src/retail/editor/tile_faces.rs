use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateTileFaces(&self, layer: i32, z: i32, x: i32) {
        let mut oldFaces: i8 = 0;
        let mut oldSide: i8 = 0;
        let mut face: i8 = 0;
        let mut other: i32 = 0;
        let mut opposite: i8 = 0;
        let mut info: i32 = 0;
        let tile: i32 = (self.i32(data::mapData) + field::MapData_tiles)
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
        let saved: i8 = self.i8(tile + field::MapTile_visibleFaces);
        'cycle1: loop {
            face = self.localTileFace(
                0,
                self.i8(tile + field::MapTile_rotation),
                self.u32(
                    (self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16)
                        + field::TileInfo_flags,
                ),
            );
            if z > 0 {
                other = (self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(layer as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * (z - 1)) as u32,
                            ),
                    ) as i32)
                        * 44;
                opposite = self.localTileFace(
                    2,
                    self.i8(other + field::MapTile_rotation),
                    self.u32(
                        (self.i32(data::tileInfo)
                            + (self.u8(other + field::MapTile_type) as i32) * 16)
                            + field::TileInfo_flags,
                    ),
                );
                oldFaces = self.i8(other + field::MapTile_visibleFaces);
                oldSide = self.i8((other + field::MapTile_side) + (opposite as i32) * 1);
                self.joinTileFaces(tile, other, face, opposite);
                if ((oldFaces as i32) != (self.i8(other + field::MapTile_visibleFaces) as i32))
                    || ((oldSide as i32)
                        != (self.i8((other + field::MapTile_side) + (opposite as i32) * 1) as i32))
                {
                    self.invalidateMapTile(layer, z - 1, x);
                }
            } else {
                {
                    let place = tile + field::MapTile_visibleFaces;
                    self.put_i8(
                        place,
                        ((self.i8(place) as i32)
                            | (((1 as i32).wrapping_shl((face as i32) as u32) as i8) as i32))
                            as i8,
                    );
                };
            }
            if !(0 != 0) {
                break 'cycle1;
            }
        }
        'cycle2: loop {
            face = self.localTileFace(
                2,
                self.i8(tile + field::MapTile_rotation),
                self.u32(
                    (self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16)
                        + field::TileInfo_flags,
                ),
            );
            if z < ((self.u8(self.i32(data::mapData) + field::MapData_depth) as i32) - 1) {
                other = (self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(layer as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * (z + 1)) as u32,
                            ),
                    ) as i32)
                        * 44;
                opposite = self.localTileFace(
                    0,
                    self.i8(other + field::MapTile_rotation),
                    self.u32(
                        (self.i32(data::tileInfo)
                            + (self.u8(other + field::MapTile_type) as i32) * 16)
                            + field::TileInfo_flags,
                    ),
                );
                oldFaces = self.i8(other + field::MapTile_visibleFaces);
                oldSide = self.i8((other + field::MapTile_side) + (opposite as i32) * 1);
                self.joinTileFaces(tile, other, face, opposite);
                if ((oldFaces as i32) != (self.i8(other + field::MapTile_visibleFaces) as i32))
                    || ((oldSide as i32)
                        != (self.i8((other + field::MapTile_side) + (opposite as i32) * 1) as i32))
                {
                    self.invalidateMapTile(layer, z + 1, x);
                }
            } else {
                {
                    let place = tile + field::MapTile_visibleFaces;
                    self.put_i8(
                        place,
                        ((self.i8(place) as i32)
                            | (((1 as i32).wrapping_shl((face as i32) as u32) as i8) as i32))
                            as i8,
                    );
                };
            }
            if !(0 != 0) {
                break 'cycle2;
            }
        }
        'cycle3: loop {
            face = self.localTileFace(
                3,
                self.i8(tile + field::MapTile_rotation),
                self.u32(
                    (self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16)
                        + field::TileInfo_flags,
                ),
            );
            if x > 0 {
                other = (self.i32(data::mapData) + field::MapData_tiles)
                    + (((x - 1) as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(layer as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44;
                opposite = self.localTileFace(
                    1,
                    self.i8(other + field::MapTile_rotation),
                    self.u32(
                        (self.i32(data::tileInfo)
                            + (self.u8(other + field::MapTile_type) as i32) * 16)
                            + field::TileInfo_flags,
                    ),
                );
                oldFaces = self.i8(other + field::MapTile_visibleFaces);
                oldSide = self.i8((other + field::MapTile_side) + (opposite as i32) * 1);
                self.joinTileFaces(tile, other, face, opposite);
                if ((oldFaces as i32) != (self.i8(other + field::MapTile_visibleFaces) as i32))
                    || ((oldSide as i32)
                        != (self.i8((other + field::MapTile_side) + (opposite as i32) * 1) as i32))
                {
                    self.invalidateMapTile(layer, z, x - 1);
                }
            } else {
                {
                    let place = tile + field::MapTile_visibleFaces;
                    self.put_i8(
                        place,
                        ((self.i8(place) as i32)
                            | (((1 as i32).wrapping_shl((face as i32) as u32) as i8) as i32))
                            as i8,
                    );
                };
            }
            if !(0 != 0) {
                break 'cycle3;
            }
        }
        'cycle4: loop {
            face = self.localTileFace(
                1,
                self.i8(tile + field::MapTile_rotation),
                self.u32(
                    (self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16)
                        + field::TileInfo_flags,
                ),
            );
            if x < ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) - 1) {
                other = (self.i32(data::mapData) + field::MapData_tiles)
                    + (((x + 1) as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(layer as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44;
                opposite = self.localTileFace(
                    3,
                    self.i8(other + field::MapTile_rotation),
                    self.u32(
                        (self.i32(data::tileInfo)
                            + (self.u8(other + field::MapTile_type) as i32) * 16)
                            + field::TileInfo_flags,
                    ),
                );
                oldFaces = self.i8(other + field::MapTile_visibleFaces);
                oldSide = self.i8((other + field::MapTile_side) + (opposite as i32) * 1);
                self.joinTileFaces(tile, other, face, opposite);
                if ((oldFaces as i32) != (self.i8(other + field::MapTile_visibleFaces) as i32))
                    || ((oldSide as i32)
                        != (self.i8((other + field::MapTile_side) + (opposite as i32) * 1) as i32))
                {
                    self.invalidateMapTile(layer, z, x + 1);
                }
            } else {
                {
                    let place = tile + field::MapTile_visibleFaces;
                    self.put_i8(
                        place,
                        ((self.i8(place) as i32)
                            | (((1 as i32).wrapping_shl((face as i32) as u32) as i8) as i32))
                            as i8,
                    );
                };
            }
            if !(0 != 0) {
                break 'cycle4;
            }
        }
        info = self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16;
        if ((self.i8(info + field::TileInfo_faceMode) as i32) == 1)
            && ((self.i8(info + field::TileInfo_faceGroup) as i32) != 11)
        {
            self.put_i8(tile + field::MapTile_visibleFaces, 0);
        }
        if (saved as i32) != (self.i8(tile + field::MapTile_visibleFaces) as i32) {
            self.invalidateMapTile(layer, z, x);
        }
    }
    pub(crate) fn localTileFace(&self, mut side: i8, rotation: i8, flags: u32) -> i8 {
        side = ((side as i32) - (rotation as i32)) as i8;
        if (side as i32) < 0 {
            side = ((side as i32) + 4) as i8;
        }
        side
    }
    pub(crate) fn joinTileFaces(&self, tile: i32, other: i32, face: i8, opposite: i8) {
        let mut tileModel: i32 = 0;
        let mut otherModel: i32 = 0;
        let mut higher: i32 = 0;
        let mut first: i32 = 0;
        let mut second: i32 = 0;
        if (self.i8(tile + field::MapTile_height) as i32) < 0 {
            if (self.i8(other + field::MapTile_height) as i32) < 0 {
                if (self.i8(tile + field::MapTile_height) as i32)
                    < (self.i8(other + field::MapTile_height) as i32)
                {
                    self.put_i8(
                        (tile + field::MapTile_side) + (face as i32) * 1,
                        ((self.i8(other + field::MapTile_height) as i32)
                            - (self.i8(tile + field::MapTile_height) as i32))
                            as i8,
                    );
                    if (self.i8(other + field::MapTile_height) as i32) == -3 {
                        {
                            let place = (tile + field::MapTile_side) + (face as i32) * 1;
                            self.put_i8(place, self.i8(place).wrapping_sub(1));
                        };
                    }
                    if (self.i8(other + field::MapTile_height) as i32) == -1 {
                        {
                            let place = (tile + field::MapTile_side) + (face as i32) * 1;
                            self.put_i8(place, ((self.i8(place) as i32) - 2) as i8);
                        };
                    }
                    {
                        let place = other + field::MapTile_visibleFaces;
                        self.put_i8(
                            place,
                            ((self.i8(place) as i32)
                                & (((!(1 as i32).wrapping_shl((opposite as i32) as u32)) as i8)
                                    as i32)) as i8,
                        );
                    };
                    {
                        let place = tile + field::MapTile_visibleFaces;
                        self.put_i8(
                            place,
                            ((self.i8(place) as i32)
                                | (((1 as i32).wrapping_shl((face as i32) as u32) as i8) as i32))
                                as i8,
                        );
                    };
                    first = self.i32(data::tileInfo)
                        + (self.u8(tile + field::MapTile_type) as i32) * 16;
                    second = self.i32(data::tileInfo)
                        + (self.u8(other + field::MapTile_type) as i32) * 16;
                    if ((self.u32(second + field::TileInfo_flags) & 1) != 0)
                        && ((self.u32(first + field::TileInfo_flags) & 1) != 0)
                    {
                        {
                            let place = (tile + field::MapTile_side) + (face as i32) * 1;
                            self.put_i8(place, ((self.i8(place) as i32) | -128) as i8);
                        };
                    } else {
                        {
                            let place = (tile + field::MapTile_side) + (face as i32) * 1;
                            self.put_i8(place, ((self.i8(place) as i32) & 127) as i8);
                        };
                    }
                } else if (self.i8(tile + field::MapTile_height) as i32)
                    > (self.i8(other + field::MapTile_height) as i32)
                {
                    self.put_i8(
                        (other + field::MapTile_side) + (opposite as i32) * 1,
                        ((self.i8(tile + field::MapTile_height) as i32)
                            - (self.i8(other + field::MapTile_height) as i32))
                            as i8,
                    );
                    if (self.i8(tile + field::MapTile_height) as i32) == -3 {
                        {
                            let place = (other + field::MapTile_side) + (opposite as i32) * 1;
                            self.put_i8(place, self.i8(place).wrapping_sub(1));
                        };
                    }
                    if (self.i8(tile + field::MapTile_height) as i32) == -1 {
                        {
                            let place = (other + field::MapTile_side) + (opposite as i32) * 1;
                            self.put_i8(place, ((self.i8(place) as i32) - 2) as i8);
                        };
                    }
                    {
                        {
                            let place = tile + field::MapTile_visibleFaces;
                            self.put_i8(
                                place,
                                ((self.i8(place) as i32)
                                    & (((!(1 as i32).wrapping_shl((face as i32) as u32)) as i8)
                                        as i32)) as i8,
                            );
                        };
                        {
                            let place = other + field::MapTile_visibleFaces;
                            self.put_i8(
                                place,
                                ((self.i8(place) as i32)
                                    | (((1 as i32).wrapping_shl((opposite as i32) as u32) as i8)
                                        as i32)) as i8,
                            );
                        }
                    };
                    first = self.i32(data::tileInfo)
                        + (self.u8(tile + field::MapTile_type) as i32) * 16;
                    second = self.i32(data::tileInfo)
                        + (self.u8(other + field::MapTile_type) as i32) * 16;
                    if ((self.u32(first + field::TileInfo_flags) & 1) != 0)
                        && ((self.u32(second + field::TileInfo_flags) & 1) != 0)
                    {
                        {
                            let place = (other + field::MapTile_side) + (opposite as i32) * 1;
                            self.put_i8(place, ((self.i8(place) as i32) | -128) as i8);
                        };
                    } else {
                        {
                            let place = (other + field::MapTile_side) + (opposite as i32) * 1;
                            self.put_i8(place, ((self.i8(place) as i32) & 127) as i8);
                        };
                    }
                } else {
                    self.put_i8((tile + field::MapTile_side) + (face as i32) * 1, 0);
                    self.put_i8((other + field::MapTile_side) + (opposite as i32) * 1, 0);
                    {
                        let place = other + field::MapTile_visibleFaces;
                        self.put_i8(
                            place,
                            ((self.i8(place) as i32)
                                & (((!(1 as i32).wrapping_shl((opposite as i32) as u32)) as i8)
                                    as i32)) as i8,
                        );
                    };
                    {
                        let place = tile + field::MapTile_visibleFaces;
                        self.put_i8(
                            place,
                            ((self.i8(place) as i32)
                                & (((!(1 as i32).wrapping_shl((face as i32) as u32)) as i8) as i32))
                                as i8,
                        );
                    };
                    first = self.i32(data::tileInfo)
                        + (self.u8(tile + field::MapTile_type) as i32) * 16;
                    second = self.i32(data::tileInfo)
                        + (self.u8(other + field::MapTile_type) as i32) * 16;
                    if ((self.u32(first + field::TileInfo_flags) & 1) != 0)
                        && ((self.u32(second + field::TileInfo_flags) & 2) != 0)
                    {
                        {
                            let place = tile + field::MapTile_visibleFaces;
                            self.put_i8(
                                place,
                                ((self.i8(place) as i32)
                                    | (((1 as i32).wrapping_shl((face as i32) as u32) as i8)
                                        as i32)) as i8,
                            );
                        };
                        {
                            let place = (tile + field::MapTile_side) + (face as i32) * 1;
                            self.put_i8(place, ((self.i8(place) as i32) | 64) as i8);
                        };
                    } else if ((self.u32(first + field::TileInfo_flags) & 2) != 0)
                        && ((self.u32(second + field::TileInfo_flags) & 1) != 0)
                    {
                        {
                            let place = other + field::MapTile_visibleFaces;
                            self.put_i8(
                                place,
                                ((self.i8(place) as i32)
                                    | (((1 as i32).wrapping_shl((opposite as i32) as u32) as i8)
                                        as i32)) as i8,
                            );
                        };
                        {
                            let place = (other + field::MapTile_side) + (opposite as i32) * 1;
                            self.put_i8(place, ((self.i8(place) as i32) | 64) as i8);
                        };
                    }
                }
            } else {
                second =
                    self.i32(data::tileInfo) + (self.u8(other + field::MapTile_type) as i32) * 16;
                if (self.u32(second + field::TileInfo_flags) & 2) != 0 {
                    {
                        let place = other + field::MapTile_visibleFaces;
                        self.put_i8(
                            place,
                            ((self.i8(place) as i32)
                                & (((!(1 as i32).wrapping_shl((opposite as i32) as u32)) as i8)
                                    as i32)) as i8,
                        );
                    };
                } else {
                    {
                        let place = other + field::MapTile_visibleFaces;
                        self.put_i8(
                            place,
                            ((self.i8(place) as i32)
                                | (((1 as i32).wrapping_shl((opposite as i32) as u32) as i8)
                                    as i32)) as i8,
                        );
                    };
                }
            }
        } else {
            self.put_i8((tile + field::MapTile_side) + (face as i32) * 1, 0);
            self.put_i8((other + field::MapTile_side) + (opposite as i32) * 1, 0);
            if (self.i8(other + field::MapTile_height) as i32) < 0 {
                {
                    let place = other + field::MapTile_visibleFaces;
                    self.put_i8(
                        place,
                        ((self.i8(place) as i32)
                            | (((1 as i32).wrapping_shl((opposite as i32) as u32) as i8) as i32))
                            as i8,
                    );
                };
                self.put_i8((other + field::MapTile_side) + (opposite as i32) * 1, 0);
                first =
                    self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16;
                if (self.i8(first + field::TileInfo_upperBase) as i32) < 0 {
                    self.put_i8((tile + field::MapTile_side) + (face as i32) * 1, 0);
                    {
                        let place = tile + field::MapTile_visibleFaces;
                        self.put_i8(
                            place,
                            ((self.i8(place) as i32)
                                & (((!(1 as i32).wrapping_shl((face as i32) as u32)) as i8) as i32))
                                as i8,
                        );
                    };
                }
            } else if (self.i8(tile + field::MapTile_height) as i32)
                > (self.i8(other + field::MapTile_height) as i32)
            {
                first =
                    self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16;
                second =
                    self.i32(data::tileInfo) + (self.u8(other + field::MapTile_type) as i32) * 16;
                higher =
                    self.i32(data::tileHeights) + (self.u8(tile + field::MapTile_model) as i32) * 8;
                {
                    let place = tile + field::MapTile_visibleFaces;
                    self.put_i8(
                        place,
                        ((self.i8(place) as i32)
                            | (((1 as i32).wrapping_shl((face as i32) as u32) as i8) as i32))
                            as i8,
                    );
                };
                if ((self.u8(first + field::TileInfo_shape) as i32) == 29)
                    || ((self.u8(second + field::TileInfo_shape) as i32) == 29)
                {
                    {
                        let place = other + field::MapTile_visibleFaces;
                        self.put_i8(
                            place,
                            ((self.i8(place) as i32)
                                | (((1 as i32).wrapping_shl((opposite as i32) as u32) as i8)
                                    as i32)) as i8,
                        );
                    };
                } else if ((self.u8(first + field::TileInfo_shape) as i32) == 25)
                    || ((self.u8(second + field::TileInfo_shape) as i32) == 25)
                {
                    'cycle1: loop {
                        if ((self.u8(first + field::TileInfo_shape) as i32) == 25)
                            && ((self.u8(second + field::TileInfo_shape) as i32) == 25)
                        {
                            {
                                {
                                    let place = tile + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            & (((!(1 as i32).wrapping_shl((face as i32) as u32))
                                                as i8)
                                                as i32))
                                            as i8,
                                    );
                                };
                                {
                                    let place = other + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            & (((!(1 as i32).wrapping_shl((opposite as i32) as u32))
                                                as i8)
                                                as i32))
                                            as i8,
                                    );
                                }
                            };
                        } else if (self.u8(first + field::TileInfo_shape) as i32) == 25 {
                            {
                                {
                                    let place = tile + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            & (((!(1 as i32).wrapping_shl((face as i32) as u32))
                                                as i8)
                                                as i32))
                                            as i8,
                                    );
                                };
                                {
                                    let place = other + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            | (((1 as i32).wrapping_shl((opposite as i32) as u32)
                                                as i8)
                                                as i32))
                                            as i8,
                                    );
                                }
                            };
                        } else if (self.u8(second + field::TileInfo_shape) as i32) == 25 {
                            {
                                {
                                    let place = tile + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            | (((1 as i32).wrapping_shl((face as i32) as u32) as i8)
                                                as i32))
                                            as i8,
                                    );
                                };
                                {
                                    let place = other + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            & (((!(1 as i32).wrapping_shl((opposite as i32) as u32))
                                                as i8)
                                                as i32))
                                            as i8,
                                    );
                                }
                            };
                        }
                        if !(0 != 0) {
                            break 'cycle1;
                        }
                    }
                } else if ((self.u8(higher + field::TileHeight_solidSides) as i32)
                    & (1 as i32).wrapping_shl((face as i32) as u32))
                    != 0
                {
                    {
                        let place = other + field::MapTile_visibleFaces;
                        self.put_i8(
                            place,
                            ((self.i8(place) as i32)
                                & (((!(1 as i32).wrapping_shl((opposite as i32) as u32)) as i8)
                                    as i32)) as i8,
                        );
                    };
                } else {
                    {
                        let place = other + field::MapTile_visibleFaces;
                        self.put_i8(
                            place,
                            ((self.i8(place) as i32)
                                | (((1 as i32).wrapping_shl((opposite as i32) as u32) as i8)
                                    as i32)) as i8,
                        );
                    };
                }
            } else if (self.i8(tile + field::MapTile_height) as i32)
                < (self.i8(other + field::MapTile_height) as i32)
            {
                first =
                    self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16;
                second =
                    self.i32(data::tileInfo) + (self.u8(other + field::MapTile_type) as i32) * 16;
                higher = self.i32(data::tileHeights)
                    + (self.u8(other + field::MapTile_model) as i32) * 8;
                {
                    let place = other + field::MapTile_visibleFaces;
                    self.put_i8(
                        place,
                        ((self.i8(place) as i32)
                            | (((1 as i32).wrapping_shl((opposite as i32) as u32) as i8) as i32))
                            as i8,
                    );
                };
                if ((self.u8(first + field::TileInfo_shape) as i32) == 29)
                    || ((self.u8(second + field::TileInfo_shape) as i32) == 29)
                {
                    {
                        let place = tile + field::MapTile_visibleFaces;
                        self.put_i8(
                            place,
                            ((self.i8(place) as i32)
                                | (((1 as i32).wrapping_shl((opposite as i32) as u32) as i8)
                                    as i32)) as i8,
                        );
                    };
                } else if ((self.u8(first + field::TileInfo_shape) as i32) == 25)
                    || ((self.u8(second + field::TileInfo_shape) as i32) == 25)
                {
                    'cycle2: loop {
                        if ((self.u8(first + field::TileInfo_shape) as i32) == 25)
                            && ((self.u8(second + field::TileInfo_shape) as i32) == 25)
                        {
                            {
                                {
                                    let place = tile + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            & (((!(1 as i32).wrapping_shl((face as i32) as u32))
                                                as i8)
                                                as i32))
                                            as i8,
                                    );
                                };
                                {
                                    let place = other + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            & (((!(1 as i32).wrapping_shl((opposite as i32) as u32))
                                                as i8)
                                                as i32))
                                            as i8,
                                    );
                                }
                            };
                        } else if (self.u8(first + field::TileInfo_shape) as i32) == 25 {
                            {
                                {
                                    let place = tile + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            & (((!(1 as i32).wrapping_shl((face as i32) as u32))
                                                as i8)
                                                as i32))
                                            as i8,
                                    );
                                };
                                {
                                    let place = other + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            | (((1 as i32).wrapping_shl((opposite as i32) as u32)
                                                as i8)
                                                as i32))
                                            as i8,
                                    );
                                }
                            };
                        } else if (self.u8(second + field::TileInfo_shape) as i32) == 25 {
                            {
                                {
                                    let place = tile + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            | (((1 as i32).wrapping_shl((face as i32) as u32) as i8)
                                                as i32))
                                            as i8,
                                    );
                                };
                                {
                                    let place = other + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            & (((!(1 as i32).wrapping_shl((opposite as i32) as u32))
                                                as i8)
                                                as i32))
                                            as i8,
                                    );
                                }
                            };
                        }
                        if !(0 != 0) {
                            break 'cycle2;
                        }
                    }
                } else if ((self.u8(higher + field::TileHeight_solidSides) as i32)
                    & (1 as i32).wrapping_shl((opposite as i32) as u32))
                    != 0
                {
                    {
                        let place = tile + field::MapTile_visibleFaces;
                        self.put_i8(
                            place,
                            ((self.i8(place) as i32)
                                & (((!(1 as i32).wrapping_shl((face as i32) as u32)) as i8) as i32))
                                as i8,
                        );
                    };
                } else {
                    {
                        let place = tile + field::MapTile_visibleFaces;
                        self.put_i8(
                            place,
                            ((self.i8(place) as i32)
                                | (((1 as i32).wrapping_shl((face as i32) as u32) as i8) as i32))
                                as i8,
                        );
                    };
                }
            } else {
                first =
                    self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16;
                second =
                    self.i32(data::tileInfo) + (self.u8(other + field::MapTile_type) as i32) * 16;
                tileModel =
                    self.i32(data::tileHeights) + (self.u8(tile + field::MapTile_model) as i32) * 8;
                otherModel = self.i32(data::tileHeights)
                    + (self.u8(other + field::MapTile_model) as i32) * 8;
                if ((self.u8(tileModel + field::TileHeight_solidSides) as i32)
                    & (1 as i32).wrapping_shl((face as i32) as u32))
                    != 0
                {
                    if ((self.u8(otherModel + field::TileHeight_solidSides) as i32)
                        & (1 as i32).wrapping_shl((opposite as i32) as u32))
                        != 0
                    {
                        {
                            {
                                let place = tile + field::MapTile_visibleFaces;
                                self.put_i8(
                                    place,
                                    ((self.i8(place) as i32)
                                        & (((!(1 as i32).wrapping_shl((face as i32) as u32)) as i8)
                                            as i32)) as i8,
                                );
                            };
                            {
                                let place = other + field::MapTile_visibleFaces;
                                self.put_i8(
                                    place,
                                    ((self.i8(place) as i32)
                                        & (((!(1 as i32).wrapping_shl((opposite as i32) as u32))
                                            as i8)
                                            as i32)) as i8,
                                );
                            }
                        };
                    } else {
                        {
                            {
                                let place = tile + field::MapTile_visibleFaces;
                                self.put_i8(
                                    place,
                                    ((self.i8(place) as i32)
                                        | (((1 as i32).wrapping_shl((face as i32) as u32) as i8)
                                            as i32)) as i8,
                                );
                            };
                            {
                                let place = other + field::MapTile_visibleFaces;
                                self.put_i8(
                                    place,
                                    ((self.i8(place) as i32)
                                        & (((!(1 as i32).wrapping_shl((opposite as i32) as u32))
                                            as i8)
                                            as i32)) as i8,
                                );
                            }
                        };
                    }
                    if ((self.u8(first + field::TileInfo_shape) as i32) == 29)
                        || ((self.u8(second + field::TileInfo_shape) as i32) == 29)
                    {
                        {
                            {
                                let place = tile + field::MapTile_visibleFaces;
                                self.put_i8(
                                    place,
                                    ((self.i8(place) as i32)
                                        | (((1 as i32).wrapping_shl((face as i32) as u32) as i8)
                                            as i32)) as i8,
                                );
                            };
                            {
                                let place = other + field::MapTile_visibleFaces;
                                self.put_i8(
                                    place,
                                    ((self.i8(place) as i32)
                                        | (((1 as i32).wrapping_shl((opposite as i32) as u32) as i8)
                                            as i32)) as i8,
                                );
                            }
                        };
                    }
                    if ((self.u8(first + field::TileInfo_shape) as i32) == 25)
                        || ((self.u8(second + field::TileInfo_shape) as i32) == 25)
                    {
                        'cycle3: loop {
                            if ((self.u8(first + field::TileInfo_shape) as i32) == 25)
                                && ((self.u8(second + field::TileInfo_shape) as i32) == 25)
                            {
                                {
                                    {
                                        let place = tile + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                & (((!(1 as i32).wrapping_shl((face as i32) as u32))
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    };
                                    {
                                        let place = other + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                & (((!(1 as i32)
                                                    .wrapping_shl((opposite as i32) as u32))
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    }
                                };
                            } else if (self.u8(first + field::TileInfo_shape) as i32) == 25 {
                                {
                                    {
                                        let place = tile + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                & (((!(1 as i32).wrapping_shl((face as i32) as u32))
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    };
                                    {
                                        let place = other + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32)
                                                    .wrapping_shl((opposite as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    }
                                };
                            } else if (self.u8(second + field::TileInfo_shape) as i32) == 25 {
                                {
                                    {
                                        let place = tile + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32).wrapping_shl((face as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    };
                                    {
                                        let place = other + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                & (((!(1 as i32)
                                                    .wrapping_shl((opposite as i32) as u32))
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    }
                                };
                            }
                            if !(0 != 0) {
                                break 'cycle3;
                            }
                        }
                    }
                } else if ((self.u8(otherModel + field::TileHeight_solidSides) as i32)
                    & (1 as i32).wrapping_shl((opposite as i32) as u32))
                    != 0
                {
                    {
                        {
                            let place = tile + field::MapTile_visibleFaces;
                            self.put_i8(
                                place,
                                ((self.i8(place) as i32)
                                    & (((!(1 as i32).wrapping_shl((face as i32) as u32)) as i8)
                                        as i32)) as i8,
                            );
                        };
                        {
                            let place = other + field::MapTile_visibleFaces;
                            self.put_i8(
                                place,
                                ((self.i8(place) as i32)
                                    | (((1 as i32).wrapping_shl((opposite as i32) as u32) as i8)
                                        as i32)) as i8,
                            );
                        }
                    };
                    if ((self.u8(first + field::TileInfo_shape) as i32) == 29)
                        || ((self.u8(second + field::TileInfo_shape) as i32) == 29)
                    {
                        {
                            {
                                let place = tile + field::MapTile_visibleFaces;
                                self.put_i8(
                                    place,
                                    ((self.i8(place) as i32)
                                        | (((1 as i32).wrapping_shl((face as i32) as u32) as i8)
                                            as i32)) as i8,
                                );
                            };
                            {
                                let place = other + field::MapTile_visibleFaces;
                                self.put_i8(
                                    place,
                                    ((self.i8(place) as i32)
                                        | (((1 as i32).wrapping_shl((opposite as i32) as u32) as i8)
                                            as i32)) as i8,
                                );
                            }
                        };
                    }
                    if ((self.u8(first + field::TileInfo_shape) as i32) == 25)
                        || ((self.u8(second + field::TileInfo_shape) as i32) == 25)
                    {
                        'cycle4: loop {
                            if ((self.u8(first + field::TileInfo_shape) as i32) == 25)
                                && ((self.u8(second + field::TileInfo_shape) as i32) == 25)
                            {
                                {
                                    {
                                        let place = tile + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                & (((!(1 as i32).wrapping_shl((face as i32) as u32))
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    };
                                    {
                                        let place = other + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                & (((!(1 as i32)
                                                    .wrapping_shl((opposite as i32) as u32))
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    }
                                };
                            } else if (self.u8(first + field::TileInfo_shape) as i32) == 25 {
                                {
                                    {
                                        let place = tile + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                & (((!(1 as i32).wrapping_shl((face as i32) as u32))
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    };
                                    {
                                        let place = other + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32)
                                                    .wrapping_shl((opposite as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    }
                                };
                            } else if (self.u8(second + field::TileInfo_shape) as i32) == 25 {
                                {
                                    {
                                        let place = tile + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32).wrapping_shl((face as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    };
                                    {
                                        let place = other + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                & (((!(1 as i32)
                                                    .wrapping_shl((opposite as i32) as u32))
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    }
                                };
                            }
                            if !(0 != 0) {
                                break 'cycle4;
                            }
                        }
                    }
                } else {
                    first = self.i32(data::tileInfo)
                        + (self.u8(tile + field::MapTile_type) as i32) * 16;
                    second = self.i32(data::tileInfo)
                        + (self.u8(other + field::MapTile_type) as i32) * 16;
                    if (((self.i8(first + field::TileInfo_faceGroup) as i32) >= 13)
                        && ((self.i8(first + field::TileInfo_faceGroup) as i32) <= 15))
                        || (((self.i8(second + field::TileInfo_faceGroup) as i32) >= 13)
                            && ((self.i8(second + field::TileInfo_faceGroup) as i32) <= 15))
                    {
                        if (self.i8(first + field::TileInfo_faceGroup) as i32)
                            == (self.i8(second + field::TileInfo_faceGroup) as i32)
                        {
                            {
                                {
                                    let place = tile + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            & (((!(1 as i32).wrapping_shl((face as i32) as u32))
                                                as i8)
                                                as i32))
                                            as i8,
                                    );
                                };
                                {
                                    let place = other + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            & (((!(1 as i32).wrapping_shl((opposite as i32) as u32))
                                                as i8)
                                                as i32))
                                            as i8,
                                    );
                                }
                            };
                        } else if (self.i8(first + field::TileInfo_faceGroup) as i32) == 13 {
                            if (self.i8(second + field::TileInfo_faceGroup) as i32) == 14 {
                                {
                                    {
                                        let place = tile + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                & (((!(1 as i32).wrapping_shl((face as i32) as u32))
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    };
                                    {
                                        let place = other + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32)
                                                    .wrapping_shl((opposite as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    }
                                };
                            } else if (self.i8(second + field::TileInfo_faceGroup) as i32) == 15 {
                                {
                                    {
                                        let place = tile + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32).wrapping_shl((face as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    };
                                    {
                                        let place = other + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                & (((!(1 as i32)
                                                    .wrapping_shl((opposite as i32) as u32))
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    }
                                };
                            } else {
                                {
                                    {
                                        let place = tile + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32).wrapping_shl((face as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    };
                                    {
                                        let place = other + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32)
                                                    .wrapping_shl((opposite as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    }
                                };
                            }
                        } else if (self.i8(second + field::TileInfo_faceGroup) as i32) == 13 {
                            if (self.i8(first + field::TileInfo_faceGroup) as i32) == 14 {
                                {
                                    {
                                        let place = tile + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32).wrapping_shl((face as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    };
                                    {
                                        let place = other + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                & (((!(1 as i32)
                                                    .wrapping_shl((opposite as i32) as u32))
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    }
                                };
                            } else if (self.i8(first + field::TileInfo_faceGroup) as i32) == 15 {
                                {
                                    {
                                        let place = tile + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                & (((!(1 as i32).wrapping_shl((face as i32) as u32))
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    };
                                    {
                                        let place = other + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32)
                                                    .wrapping_shl((opposite as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    }
                                };
                            } else {
                                {
                                    {
                                        let place = tile + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32).wrapping_shl((face as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    };
                                    {
                                        let place = other + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32)
                                                    .wrapping_shl((opposite as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    }
                                };
                            }
                        } else if (self.i8(first + field::TileInfo_faceGroup) as i32) == 14 {
                            if (self.i8(first + field::TileInfo_faceGroup) as i32) == 15 {
                                {
                                    {
                                        let place = tile + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32).wrapping_shl((face as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    };
                                    {
                                        let place = other + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32)
                                                    .wrapping_shl((opposite as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    }
                                };
                            } else {
                                {
                                    {
                                        let place = tile + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32).wrapping_shl((face as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    };
                                    {
                                        let place = other + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                & (((!(1 as i32)
                                                    .wrapping_shl((opposite as i32) as u32))
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    }
                                };
                            }
                        } else if (self.i8(second + field::TileInfo_faceGroup) as i32) == 14 {
                            if (self.i8(second + field::TileInfo_faceGroup) as i32) == 15 {
                                {
                                    {
                                        let place = tile + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32).wrapping_shl((face as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    };
                                    {
                                        let place = other + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32)
                                                    .wrapping_shl((opposite as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    }
                                };
                            } else {
                                {
                                    {
                                        let place = tile + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                & (((!(1 as i32).wrapping_shl((face as i32) as u32))
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    };
                                    {
                                        let place = other + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32)
                                                    .wrapping_shl((opposite as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    }
                                };
                            }
                        } else {
                            {
                                {
                                    let place = tile + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            | (((1 as i32).wrapping_shl((face as i32) as u32) as i8)
                                                as i32))
                                            as i8,
                                    );
                                };
                                {
                                    let place = other + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            | (((1 as i32).wrapping_shl((opposite as i32) as u32)
                                                as i8)
                                                as i32))
                                            as i8,
                                    );
                                }
                            };
                        }
                    } else if (((((((self.i8(first + field::TileInfo_faceGroup) as i32) == 2)
                        || ((self.i8(first + field::TileInfo_faceGroup) as i32) == 6))
                        || ((self.i8(first + field::TileInfo_faceGroup) as i32) == 21))
                        || ((self.i8(first + field::TileInfo_faceGroup) as i32) == 25))
                        || ((self.i8(first + field::TileInfo_faceGroup) as i32) == 30))
                        || ((self.i8(first + field::TileInfo_faceGroup) as i32) == 34))
                        || ((self.i8(first + field::TileInfo_faceGroup) as i32) == 38)
                    {
                        {
                            {
                                let place = tile + field::MapTile_visibleFaces;
                                self.put_i8(
                                    place,
                                    ((self.i8(place) as i32)
                                        | (((1 as i32).wrapping_shl((face as i32) as u32) as i8)
                                            as i32)) as i8,
                                );
                            };
                            {
                                let place = other + field::MapTile_visibleFaces;
                                self.put_i8(
                                    place,
                                    ((self.i8(place) as i32)
                                        | (((1 as i32).wrapping_shl((opposite as i32) as u32) as i8)
                                            as i32)) as i8,
                                );
                            }
                        };
                    } else if ((self.i8(first + field::TileInfo_faceGroup) as i32) == 42)
                        && ((self.i8(second + field::TileInfo_faceGroup) as i32) == 42)
                    {
                        if (self.i8(tile + field::MapTile_variant) as i32)
                            > (self.i8(other + field::MapTile_variant) as i32)
                        {
                            {
                                {
                                    let place = tile + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            | (((1 as i32).wrapping_shl((face as i32) as u32) as i8)
                                                as i32))
                                            as i8,
                                    );
                                };
                                {
                                    let place = other + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            & (((!(1 as i32).wrapping_shl((opposite as i32) as u32))
                                                as i8)
                                                as i32))
                                            as i8,
                                    );
                                }
                            };
                        } else if (self.i8(tile + field::MapTile_variant) as i32)
                            < (self.i8(other + field::MapTile_variant) as i32)
                        {
                            {
                                {
                                    let place = tile + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            & (((!(1 as i32).wrapping_shl((face as i32) as u32))
                                                as i8)
                                                as i32))
                                            as i8,
                                    );
                                };
                                {
                                    let place = other + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            | (((1 as i32).wrapping_shl((opposite as i32) as u32)
                                                as i8)
                                                as i32))
                                            as i8,
                                    );
                                }
                            };
                        } else {
                            {
                                {
                                    let place = tile + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            & (((!(1 as i32).wrapping_shl((face as i32) as u32))
                                                as i8)
                                                as i32))
                                            as i8,
                                    );
                                };
                                {
                                    let place = other + field::MapTile_visibleFaces;
                                    self.put_i8(
                                        place,
                                        ((self.i8(place) as i32)
                                            & (((!(1 as i32).wrapping_shl((opposite as i32) as u32))
                                                as i8)
                                                as i32))
                                            as i8,
                                    );
                                }
                            };
                        }
                    } else if ((self.u8(first + field::TileInfo_shape) as i32) == 28)
                        || ((self.u8(second + field::TileInfo_shape) as i32) == 28)
                    {
                        {
                            {
                                let place = tile + field::MapTile_visibleFaces;
                                self.put_i8(
                                    place,
                                    ((self.i8(place) as i32)
                                        | (((1 as i32).wrapping_shl((face as i32) as u32) as i8)
                                            as i32)) as i8,
                                );
                            };
                            {
                                let place = other + field::MapTile_visibleFaces;
                                self.put_i8(
                                    place,
                                    ((self.i8(place) as i32)
                                        | (((1 as i32).wrapping_shl((opposite as i32) as u32) as i8)
                                            as i32)) as i8,
                                );
                            }
                        };
                    } else if ((self.u8(first + field::TileInfo_shape) as i32) == 25)
                        || ((self.u8(second + field::TileInfo_shape) as i32) == 25)
                    {
                        'cycle5: loop {
                            if ((self.u8(first + field::TileInfo_shape) as i32) == 25)
                                && ((self.u8(second + field::TileInfo_shape) as i32) == 25)
                            {
                                {
                                    {
                                        let place = tile + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                & (((!(1 as i32).wrapping_shl((face as i32) as u32))
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    };
                                    {
                                        let place = other + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                & (((!(1 as i32)
                                                    .wrapping_shl((opposite as i32) as u32))
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    }
                                };
                            } else if (self.u8(first + field::TileInfo_shape) as i32) == 25 {
                                {
                                    {
                                        let place = tile + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                & (((!(1 as i32).wrapping_shl((face as i32) as u32))
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    };
                                    {
                                        let place = other + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32)
                                                    .wrapping_shl((opposite as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    }
                                };
                            } else if (self.u8(second + field::TileInfo_shape) as i32) == 25 {
                                {
                                    {
                                        let place = tile + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                | (((1 as i32).wrapping_shl((face as i32) as u32)
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    };
                                    {
                                        let place = other + field::MapTile_visibleFaces;
                                        self.put_i8(
                                            place,
                                            ((self.i8(place) as i32)
                                                & (((!(1 as i32)
                                                    .wrapping_shl((opposite as i32) as u32))
                                                    as i8)
                                                    as i32))
                                                as i8,
                                        );
                                    }
                                };
                            }
                            if !(0 != 0) {
                                break 'cycle5;
                            }
                        }
                    } else if (self.i8(first + field::TileInfo_faceGroup) as i32)
                        == (self.i8(second + field::TileInfo_faceGroup) as i32)
                    {
                        {
                            {
                                let place = tile + field::MapTile_visibleFaces;
                                self.put_i8(
                                    place,
                                    ((self.i8(place) as i32)
                                        & (((!(1 as i32).wrapping_shl((face as i32) as u32)) as i8)
                                            as i32)) as i8,
                                );
                            };
                            {
                                let place = other + field::MapTile_visibleFaces;
                                self.put_i8(
                                    place,
                                    ((self.i8(place) as i32)
                                        & (((!(1 as i32).wrapping_shl((opposite as i32) as u32))
                                            as i8)
                                            as i32)) as i8,
                                );
                            }
                        };
                    } else if (self.i8(first + field::TileInfo_faceGroup) as i32)
                        < (self.i8(second + field::TileInfo_faceGroup) as i32)
                    {
                        {
                            {
                                let place = tile + field::MapTile_visibleFaces;
                                self.put_i8(
                                    place,
                                    ((self.i8(place) as i32)
                                        & (((!(1 as i32).wrapping_shl((face as i32) as u32)) as i8)
                                            as i32)) as i8,
                                );
                            };
                            {
                                let place = other + field::MapTile_visibleFaces;
                                self.put_i8(
                                    place,
                                    ((self.i8(place) as i32)
                                        | (((1 as i32).wrapping_shl((opposite as i32) as u32) as i8)
                                            as i32)) as i8,
                                );
                            }
                        };
                    } else {
                        {
                            {
                                let place = tile + field::MapTile_visibleFaces;
                                self.put_i8(
                                    place,
                                    ((self.i8(place) as i32)
                                        | (((1 as i32).wrapping_shl((face as i32) as u32) as i8)
                                            as i32)) as i8,
                                );
                            };
                            {
                                let place = other + field::MapTile_visibleFaces;
                                self.put_i8(
                                    place,
                                    ((self.i8(place) as i32)
                                        | (((1 as i32).wrapping_shl((opposite as i32) as u32) as i8)
                                            as i32)) as i8,
                                );
                            }
                        };
                    }
                }
            }
        }
        first = self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16;
        second = self.i32(data::tileInfo) + (self.u8(other + field::MapTile_type) as i32) * 16;
        {
            let place = tile + field::MapTile_joinedSides;
            self.put_u8(
                place,
                ((self.u8(place) as i32)
                    & (((!(1 as i32).wrapping_shl((face as i32) as u32)) as u8) as i32))
                    as u8,
            );
        };
        {
            let place = other + field::MapTile_joinedSides;
            self.put_u8(
                place,
                ((self.u8(place) as i32)
                    & (((!(1 as i32).wrapping_shl((opposite as i32) as u32)) as u8) as i32))
                    as u8,
            );
        };
        if (((self.u8(first + field::TileInfo_shape) as i32) == 19)
            || ((self.u8(first + field::TileInfo_shape) as i32) == 26))
            || ((self.u8(first + field::TileInfo_shape) as i32) == 27)
        {
            if (self.u8(second + field::TileInfo_shape) as i32) == 11 {
                if (self.i8(other + field::MapTile_height) as i32) > 1 {
                    {
                        let place = tile + field::MapTile_joinedSides;
                        self.put_u8(
                            place,
                            ((self.u8(place) as i32)
                                | (((1 as i32).wrapping_shl((face as i32) as u32) as u8) as i32))
                                as u8,
                        );
                    };
                }
            } else if ((((self.i8(other + field::MapTile_height) as i32) > 0)
                && ((self.u8(second + field::TileInfo_shape) as i32) <= 28))
                && ((self.u8(second + field::TileInfo_shape) as i32) != 25))
                && ((self.u8(second + field::TileInfo_shape) as i32) != 28)
            {
                {
                    let place = tile + field::MapTile_joinedSides;
                    self.put_u8(
                        place,
                        ((self.u8(place) as i32)
                            | (((1 as i32).wrapping_shl((face as i32) as u32) as u8) as i32))
                            as u8,
                    );
                };
            }
        }
        if (((self.u8(second + field::TileInfo_shape) as i32) == 19)
            || ((self.u8(second + field::TileInfo_shape) as i32) == 26))
            || ((self.u8(second + field::TileInfo_shape) as i32) == 27)
        {
            if (self.u8(first + field::TileInfo_shape) as i32) == 11 {
                if (self.i8(tile + field::MapTile_height) as i32) > 1 {
                    {
                        let place = other + field::MapTile_joinedSides;
                        self.put_u8(
                            place,
                            ((self.u8(place) as i32)
                                | (((1 as i32).wrapping_shl((opposite as i32) as u32) as u8)
                                    as i32)) as u8,
                        );
                    };
                }
            } else if ((((self.i8(tile + field::MapTile_height) as i32) > 0)
                && ((self.u8(first + field::TileInfo_shape) as i32) <= 28))
                && ((self.u8(first + field::TileInfo_shape) as i32) != 25))
                && ((self.u8(first + field::TileInfo_shape) as i32) != 28)
            {
                {
                    let place = other + field::MapTile_joinedSides;
                    self.put_u8(
                        place,
                        ((self.u8(place) as i32)
                            | (((1 as i32).wrapping_shl((opposite as i32) as u32) as u8) as i32))
                            as u8,
                    );
                };
            }
        } else if (!(self.u8(first + field::TileInfo_shape) != 0)
            && (self.u8(tile + field::MapTile_type) != 0))
            || ((self.u8(first + field::TileInfo_shape) as i32) == 1)
        {
            if (!(self.u8(second + field::TileInfo_shape) != 0)
                && (self.u8(other + field::MapTile_type) != 0))
                || ((self.u8(second + field::TileInfo_shape) as i32) == 1)
            {
                {
                    let place = tile + field::MapTile_joinedSides;
                    self.put_u8(
                        place,
                        ((self.u8(place) as i32)
                            | (((1 as i32).wrapping_shl((face as i32) as u32) as u8) as i32))
                            as u8,
                    );
                };
                {
                    let place = other + field::MapTile_joinedSides;
                    self.put_u8(
                        place,
                        ((self.u8(place) as i32)
                            | (((1 as i32).wrapping_shl((opposite as i32) as u32) as u8) as i32))
                            as u8,
                    );
                };
            }
        } else if (!(self.u8(first + field::TileInfo_shape) != 0)
            && (self.u8(tile + field::MapTile_type) != 0))
            || ((self.u8(second + field::TileInfo_shape) as i32) == 1)
        {
            if (!(self.u8(first + field::TileInfo_shape) != 0)
                && (self.u8(tile + field::MapTile_type) != 0))
                || ((self.u8(first + field::TileInfo_shape) as i32) == 1)
            {
                {
                    let place = tile + field::MapTile_joinedSides;
                    self.put_u8(
                        place,
                        ((self.u8(place) as i32)
                            | (((1 as i32).wrapping_shl((face as i32) as u32) as u8) as i32))
                            as u8,
                    );
                };
                {
                    let place = other + field::MapTile_joinedSides;
                    self.put_u8(
                        place,
                        ((self.u8(place) as i32)
                            | (((1 as i32).wrapping_shl((opposite as i32) as u32) as u8) as i32))
                            as u8,
                    );
                };
            }
        }
    }
}
