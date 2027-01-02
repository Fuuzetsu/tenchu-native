use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateTileEdges(&self, layer: i32, z: i32, x: i32) {
        let mut other: i32 = 0;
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
            self.joinTileEdges(tile, other, 0, 2);
            self.invalidateMapTile(layer, z - 1, x);
        } else {
            self.put_u8((tile + field::MapTile_edgeTexture) + 0, 0);
        }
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
            self.joinTileEdges(tile, other, 2, 0);
            self.invalidateMapTile(layer, z + 1, x);
        } else {
            self.put_u8((tile + field::MapTile_edgeTexture) + 2, 0);
        }
        if x > 0 {
            other = (self.i32(data::mapData) + field::MapData_tiles)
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
            self.joinTileEdges(tile, other, 3, 1);
            self.invalidateMapTile(layer, z, x - 1);
        } else {
            self.put_u8((tile + field::MapTile_edgeTexture) + 3, 0);
        }
        if x < ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) - 1) {
            other = (self.i32(data::mapData) + field::MapData_tiles)
                + (((x + 1) as u32).wrapping_add(
                    (self
                        .u32(self.i32(data::mapData) + field::MapData_layerSize)
                        .wrapping_mul(layer as u32) as u32)
                        .wrapping_add(
                            ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                                as u32,
                        ),
                ) as i32)
                    * 44;
            self.joinTileEdges(tile, other, 1, 3);
            self.invalidateMapTile(layer, z, x - 1);
        } else {
            self.put_u8((tile + field::MapTile_edgeTexture) + 1, 0);
        }
        self.updateDiagonalEdges(layer, z, x);
        self.invalidateMapTile(layer, z, x);
    }
    pub(crate) fn joinTileEdges(&self, tile: i32, other: i32, side: i8, opposite: i8) {
        let first: i32 =
            self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16;
        let second: i32 =
            self.i32(data::tileInfo) + (self.u8(other + field::MapTile_type) as i32) * 16;
        if !(self.i8(first + field::TileInfo_edgeTexture) != 0)
            || !(self.i8(second + field::TileInfo_edgeTexture) != 0)
        {
            'cycle1: loop {
                self.put_u8((tile + field::MapTile_edgeTexture) + (side as i32) * 1, 0);
                self.put_u8(
                    (other + field::MapTile_edgeTexture) + (opposite as i32) * 1,
                    0,
                );
                self.put_u8((other + field::MapTile_edgeType) + (opposite as i32) * 1, 0);
                return;
                if !(0 != 0) {
                    break 'cycle1;
                }
            }
        }
        if (self.i8((tile + field::MapTile_textureOffset) + 5) as i32) > 3 {
            'cycle2: loop {
                self.put_u8((tile + field::MapTile_edgeTexture) + (side as i32) * 1, 0);
                self.put_u8(
                    (other + field::MapTile_edgeTexture) + (opposite as i32) * 1,
                    0,
                );
                self.put_u8((other + field::MapTile_edgeType) + (opposite as i32) * 1, 0);
                return;
                if !(0 != 0) {
                    break 'cycle2;
                }
            }
        }
        if (self.i8(tile + field::MapTile_height) as i32)
            != (self.i8(other + field::MapTile_height) as i32)
        {
            'cycle3: loop {
                self.put_u8((tile + field::MapTile_edgeTexture) + (side as i32) * 1, 0);
                self.put_u8(
                    (other + field::MapTile_edgeTexture) + (opposite as i32) * 1,
                    0,
                );
                self.put_u8((other + field::MapTile_edgeType) + (opposite as i32) * 1, 0);
                return;
                if !(0 != 0) {
                    break 'cycle3;
                }
            }
        }
        if (self.u8(tile + field::MapTile_type) as i32)
            == (self.u8(other + field::MapTile_type) as i32)
        {
            'cycle4: loop {
                self.put_u8((tile + field::MapTile_edgeTexture) + (side as i32) * 1, 0);
                self.put_u8(
                    (other + field::MapTile_edgeTexture) + (opposite as i32) * 1,
                    0,
                );
                self.put_u8((other + field::MapTile_edgeType) + (opposite as i32) * 1, 0);
                return;
                if !(0 != 0) {
                    break 'cycle4;
                }
            }
        }
        if ((side as i32) == 2) || ((side as i32) == 1) {
            self.put_u8((tile + field::MapTile_edgeTexture) + (side as i32) * 1, 0);
            self.put_u8(
                (other + field::MapTile_edgeTexture) + (opposite as i32) * 1,
                self.i8(first + field::TileInfo_edgeTexture) as u8,
            );
            self.put_u8((other + field::MapTile_edgeType) + (opposite as i32) * 1, 0);
        } else {
            self.put_u8(
                (tile + field::MapTile_edgeTexture) + (side as i32) * 1,
                self.i8(second + field::TileInfo_edgeTexture) as u8,
            );
            if !(self.u8((other + field::MapTile_edgeType) + (opposite as i32) * 1) != 0) {
                self.put_u8(
                    (other + field::MapTile_edgeTexture) + (opposite as i32) * 1,
                    0,
                );
                self.put_u8((other + field::MapTile_edgeType) + (opposite as i32) * 1, 0);
            }
        }
    }
    pub(crate) fn updateDiagonalEdges(&self, layer: i32, z: i32, x: i32) {
        let mut edge: i32 = 0;
        let mut other: i32 = 0;
        let mut diagonal: i32 = 0;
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
        if ((z >= 0) && (x >= 0))
            && (self.i8((self.i32(data::tileInfo)
                + (self.u8(tile + field::MapTile_type) as i32) * 16)
                + field::TileInfo_edgeTexture)
                != 0)
        {
            other = (self.i32(data::mapData) + field::MapData_tiles)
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
            edge = self.u8((other + field::MapTile_edgeTexture) + 0) as i32;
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
            self.put_u8((tile + field::MapTile_edgeType) + 0, 0);
            if (((edge != 0) && (self.u8((other + field::MapTile_edgeTexture) + 3) != 0))
                && (edge == (self.u8((other + field::MapTile_edgeTexture) + 3) as i32)))
                && !(self.u8((tile + field::MapTile_edgeTexture) + 0) != 0)
            {
                diagonal = (self.i32(data::mapData) + field::MapData_tiles)
                    + (((x - 1) as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(layer as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * (z - 1)) as u32,
                            ),
                    ) as i32)
                        * 44;
                info = self.i32(data::tileInfo)
                    + (self.u8(diagonal + field::MapTile_type) as i32) * 16;
                self.put_u8(
                    (tile + field::MapTile_edgeTexture) + 0,
                    self.i8(info + field::TileInfo_cornerTexture) as u8,
                );
                self.put_u8((tile + field::MapTile_edgeType) + 0, 1);
            }
        }
        if (x < ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) - 1))
            && (z < ((self.u8(self.i32(data::mapData) + field::MapData_depth) as i32) - 1))
        {
            other = (self.i32(data::mapData) + field::MapData_tiles)
                + (((x + 1) as u32).wrapping_add(
                    (self
                        .u32(self.i32(data::mapData) + field::MapData_layerSize)
                        .wrapping_mul(layer as u32) as u32)
                        .wrapping_add(
                            ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                                as u32,
                        ),
                ) as i32)
                    * 44;
            edge = self.u8((other + field::MapTile_edgeTexture) + 3) as i32;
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
            if ((edge != 0) && (self.u8((other + field::MapTile_edgeTexture) + 0) != 0))
                && (edge == (self.u8((other + field::MapTile_edgeTexture) + 0) as i32))
            {
                other = (self.i32(data::mapData) + field::MapData_tiles)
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
                if ((self.u8((other + field::MapTile_edgeType) + 0) as i32) == 1)
                    || (!(self.u8((other + field::MapTile_edgeTexture) + 0) != 0)
                        && (self.i8((self.i32(data::tileInfo)
                            + (self.u8(other + field::MapTile_type) as i32) * 16)
                            + field::TileInfo_edgeTexture)
                            != 0))
                {
                    self.invalidateMapTile(layer, z + 1, x + 1);
                    info = self.i32(data::tileInfo)
                        + (self.u8(((self.i32(data::mapData) + field::MapData_tiles)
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
                            + field::MapTile_type) as i32)
                            * 16;
                    self.put_u8(
                        (other + field::MapTile_edgeTexture) + 0,
                        self.i8(info + field::TileInfo_cornerTexture) as u8,
                    );
                    self.put_u8((other + field::MapTile_edgeType) + 0, 1);
                } else {
                    self.put_u8((other + field::MapTile_edgeType) + 0, 0);
                }
            } else {
                other = (self.i32(data::mapData) + field::MapData_tiles)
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
                if self.u8((other + field::MapTile_edgeType) + 0) != 0 {
                    self.invalidateMapTile(layer, z + 1, x + 1);
                    self.put_u8((other + field::MapTile_edgeTexture) + 0, 0);
                    self.put_u8((other + field::MapTile_edgeType) + 0, 0);
                }
            }
        }
    }
}
