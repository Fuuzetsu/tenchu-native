use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateTileTextures(&self, layer: i32, z: i32, x: i32) {
        let mut base: i32 = 0;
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
        let info: i32 =
            self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16;
        self.memset(tile + field::MapTile_textureOffset, 0, 6);
        if (self.u32(info + field::TileInfo_flags) & 0x40000000) != 0 {
            base = ((x % 2) + ((z % 2) * 2)) + 2;
            self.put_i8(
                (tile + field::MapTile_textureOffset) + 5,
                (if base < 0 {
                    base + 4
                } else if base > 3 {
                    base - 4
                } else {
                    base
                }) as i8,
            );
        }
        if (self.u32(info + field::TileInfo_flags) & 0x20000000) != 0 {
            base = (z % 4) + (x % 4);
            base = if (base + (self.i8(tile + field::MapTile_rotation) as i32)) < 0 {
                (base + (self.i8(tile + field::MapTile_rotation) as i32)) + 4
            } else if (base + (self.i8(tile + field::MapTile_rotation) as i32)) > 3 {
                (base + (self.i8(tile + field::MapTile_rotation) as i32)) - 4
            } else {
                base + (self.i8(tile + field::MapTile_rotation) as i32)
            };
            if layer > 0 {
                self.put_i8(
                    (tile + field::MapTile_textureOffset) + 0,
                    (if (base - 4) < -0 {
                        (base - 4) + 4
                    } else if (base - 4) > (3 - 0) {
                        (base - 4) - 4
                    } else {
                        base - 4
                    }) as i8,
                );
                self.put_i8(
                    (tile + field::MapTile_textureOffset) + 1,
                    (if (base - 4) < -1 {
                        (base - 4) + 4
                    } else if (base - 4) > (3 - 1) {
                        (base - 4) - 4
                    } else {
                        base - 4
                    }) as i8,
                );
                self.put_i8(
                    (tile + field::MapTile_textureOffset) + 2,
                    (if (base - 4) < -2 {
                        (base - 4) + 4
                    } else if (base - 4) > (3 - 2) {
                        (base - 4) - 4
                    } else {
                        base - 4
                    }) as i8,
                );
                self.put_i8(
                    (tile + field::MapTile_textureOffset) + 3,
                    (if (base - 4) < -3 {
                        (base - 4) + 4
                    } else if (base - 4) > (3 - 3) {
                        (base - 4) - 4
                    } else {
                        base - 4
                    }) as i8,
                );
            } else {
                self.put_i8(
                    (tile + field::MapTile_textureOffset) + 0,
                    (if (base - 4) < -0 {
                        (base - 4) + 4
                    } else if (base - 4) > (3 - 0) {
                        (base - 4) - 4
                    } else {
                        base - 4
                    }) as i8,
                );
                self.put_i8(
                    (tile + field::MapTile_textureOffset) + 1,
                    (if (base - 4) < -1 {
                        (base - 4) + 4
                    } else if (base - 4) > (3 - 1) {
                        (base - 4) - 4
                    } else {
                        base - 4
                    }) as i8,
                );
                self.put_i8(
                    (tile + field::MapTile_textureOffset) + 2,
                    (if (base - 4) < -2 {
                        (base - 4) + 4
                    } else if (base - 4) > (3 - 2) {
                        (base - 4) - 4
                    } else {
                        base - 4
                    }) as i8,
                );
                self.put_i8(
                    (tile + field::MapTile_textureOffset) + 3,
                    (if (base - 4) < -3 {
                        (base - 4) + 4
                    } else if (base - 4) > (3 - 3) {
                        (base - 4) - 4
                    } else {
                        base - 4
                    }) as i8,
                );
            }
        }
    }
    pub(crate) fn classifyTileCorner(&self, layer: i32, z: i32, x: i32, height: i32) -> i32 {
        let mut neighbor: i32 = 0;
        let mut westHigh: i32 = 0;
        let mut northHigh: i32 = 0;
        let mut north: i32 = 0;
        let mut west: i32 = 0;
        if ((x - 1) >= 0) && (z >= 0) {
            neighbor = (self.i32(data::mapData) + field::MapData_tiles)
                + (((x - 1) as u32).wrapping_add(
                    (self
                        .u32(self.i32(data::mapData) + field::MapData_layerSize)
                        .wrapping_mul(layer as u32) as u32)
                        .wrapping_add(
                            ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                                as u32,
                        ),
                ) as i32)
                    * 44;
            if (self.i8(neighbor + field::MapTile_height) as i32) > height {
                west = 3;
                westHigh = 1;
            }
            if (self.i8(neighbor + field::MapTile_height) as i32) == height {
                if (self.i8(neighbor + field::MapTile_corner) as i32) > 0 {
                    if (((self.i8(neighbor + field::MapTile_corner) as i32) == 1)
                        || ((self.i8(neighbor + field::MapTile_corner) as i32) == 4))
                        || ((self.i8(neighbor + field::MapTile_corner) as i32) == 6)
                    {
                        north = 4;
                    }
                } else {
                    north = 0
                }
            }
        }
        if (x >= 0) && ((z - 1) >= 0) {
            neighbor = (self.i32(data::mapData) + field::MapData_tiles)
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
            if (self.i8(neighbor + field::MapTile_height) as i32) > height {
                if !(north != 0) {
                    north = 1;
                }
                northHigh = 1;
            }
            if ((self.i8(neighbor + field::MapTile_height) as i32) == height)
                && ((self.i8(neighbor + field::MapTile_corner) as i32) > 0)
            {
                if (((self.i8(neighbor + field::MapTile_corner) as i32) == 3)
                    || ((self.i8(neighbor + field::MapTile_corner) as i32) == 5))
                    || ((self.i8(neighbor + field::MapTile_corner) as i32) == 6)
                {
                    west = 5;
                }
            }
        }
        if (north > 0) && (west > 0) {
            if (north == 4) && (west == 5) {
                north = 2;
            } else if (westHigh != 0) || (northHigh != 0) {
                north = 6;
            } else {
                north = 2
            }
        } else if ((north == 4) && !(northHigh != 0)) || ((west == 5) && !(westHigh != 0)) {
            north = 0;
        } else if west > 0 {
            north = west;
        }
        north
    }
    pub(crate) fn setCornerTexture(&self, tile: i32, info: i32, corner: i32) {
        if (self.u32(info + field::TileInfo_flags) & 0x40000000) != 0 {
            self.put_i8(
                (tile + field::MapTile_textureOffset) + 5,
                (((self.i8((tile + field::MapTile_textureOffset) + 5) as i32) % 4) + (corner * 4))
                    as i8,
            );
        } else if (self.u32(info + field::TileInfo_flags) & 32) != 0 {
            self.put_i8((tile + field::MapTile_textureOffset) + 5, corner as i8);
        } else {
            match corner {
                0 => {
                    self.put_i8((tile + field::MapTile_textureOffset) + 5, 0);
                }
                1 => {
                    self.put_i8(
                        (tile + field::MapTile_textureOffset) + 5,
                        (corner + ((self.i8(tile + field::MapTile_rotation) as i32) * 4)) as i8,
                    );
                }
                2 => {
                    self.put_i8(
                        (tile + field::MapTile_textureOffset) + 5,
                        (corner + ((self.i8(tile + field::MapTile_rotation) as i32) * 4)) as i8,
                    );
                }
                3 => {
                    self.put_i8(
                        (tile + field::MapTile_textureOffset) + 5,
                        (corner + ((self.i8(tile + field::MapTile_rotation) as i32) * 4)) as i8,
                    );
                }
                4 => {
                    self.put_i8(
                        (tile + field::MapTile_textureOffset) + 5,
                        (corner + ((self.i8(tile + field::MapTile_rotation) as i32) * 4)) as i8,
                    );
                }
                5 => {
                    self.put_i8(
                        (tile + field::MapTile_textureOffset) + 5,
                        (((self.i8(tile + field::MapTile_rotation) as i32) * 4) + 8) as i8,
                    );
                    if (self.i8((tile + field::MapTile_textureOffset) + 5) as i32) >= 17 {
                        self.put_i8((tile + field::MapTile_textureOffset) + 5, 4);
                    }
                }
                6 => {
                    self.put_i8(
                        (tile + field::MapTile_textureOffset) + 5,
                        ((self.i8(tile + field::MapTile_rotation) as i32) + 17) as i8,
                    );
                }
                _ => {}
            }
        }
        self.put_i8(tile + field::MapTile_corner, corner as i8);
    }
    pub(crate) fn updateTileCorners(&self, layer: i32, z: i32, x: i32) {
        let mut tile: i32 = 0;
        let mut info: i32 = 0;
        let mut height: i32 = 0;
        let mut corner: i32 = 0;
        let mut level: i32 = 0;
        if layer != 1 {
            return;
        }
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
        height = self.i8(tile + field::MapTile_height) as i32;
        level = (height + 1) / 2;
        if level >= 3 {
            level = 2;
        }
        self.put_i8(tile + field::MapTile_corner, 0);
        if (self.u32(info + field::TileInfo_flags) & 0x80000000) != 0 {
            corner = self.classifyTileCorner(layer, z, x, height);
            self.setCornerTexture(tile, info, corner);
        }
        'cycle1: loop {
            if ((x + 1) < (self.u8(self.i32(data::mapData) + field::MapData_width) as i32))
                && (z < (self.u8(self.i32(data::mapData) + field::MapData_depth) as i32))
            {
                tile = (self.i32(data::mapData) + field::MapData_tiles)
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
                info = self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16;
                if (self.u32(info + field::TileInfo_flags) & 0x80000000) != 0 {
                    corner = self.classifyTileCorner(
                        layer,
                        z,
                        x + 1,
                        self.i8(tile + field::MapTile_height) as i32,
                    );
                    self.setCornerTexture(tile, info, corner);
                    self.invalidateMapTile(layer, z, x + 1);
                }
            }
            if !(0 != 0) {
                break 'cycle1;
            }
        }
        'cycle2: loop {
            if (x < (self.u8(self.i32(data::mapData) + field::MapData_width) as i32))
                && ((z + 1) < (self.u8(self.i32(data::mapData) + field::MapData_depth) as i32))
            {
                tile = (self.i32(data::mapData) + field::MapData_tiles)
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
                info = self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16;
                if (self.u32(info + field::TileInfo_flags) & 0x80000000) != 0 {
                    corner = self.classifyTileCorner(
                        layer,
                        z + 1,
                        x,
                        self.i8(tile + field::MapTile_height) as i32,
                    );
                    self.setCornerTexture(tile, info, corner);
                    self.invalidateMapTile(layer, z + 1, x);
                }
            }
            if !(0 != 0) {
                break 'cycle2;
            }
        }
        'cycle3: loop {
            if ((x + 1) < (self.u8(self.i32(data::mapData) + field::MapData_width) as i32))
                && ((z + 1) < (self.u8(self.i32(data::mapData) + field::MapData_depth) as i32))
            {
                tile = (self.i32(data::mapData) + field::MapData_tiles)
                    + (((x + 1) as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(layer as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * (z + 1)) as u32,
                            ),
                    ) as i32)
                        * 44;
                info = self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16;
                if (self.u32(info + field::TileInfo_flags) & 0x80000000) != 0 {
                    corner = self.classifyTileCorner(
                        layer,
                        z + 1,
                        x + 1,
                        self.i8(tile + field::MapTile_height) as i32,
                    );
                    self.setCornerTexture(tile, info, corner);
                    self.invalidateMapTile(layer, z + 1, x + 1);
                }
            }
            if !(0 != 0) {
                break 'cycle3;
            }
        }
    }
}
