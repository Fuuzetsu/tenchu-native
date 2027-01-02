use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn changeTile(
        &self,
        mut layer: i32,
        z: i32,
        x: i32,
        type_: i32,
        variant: i32,
        rotation: i8,
    ) -> i32 {
        let locals = self.locals(16);
        let mut tile: i32 = 0;
        let mut result: i32 = 0;
        let adjacent = locals.at(0);
        let mut above: i32 = 0;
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
        if {
            result = self.checkTileChange(layer, z, x, type_, self.i8(variant));
            result
        } != 2
        {
            if (result & 1) != 0 {
                return result & !0x3c00;
            }
            if (result & 8) != 0 {
                return result & !0x3000;
            }
            if (result & 32) != 0 {
                return result & !0x3000;
            }
            if (result & 64) != 0 {
                return result & !0x3000;
            }
            if (result & 4096) != 0 {
                self.put_i8(adjacent, self.exposedTileType(layer, z, x) as i8);
                if (self.i8(adjacent) as i32) == -1 {
                    self.put_i32(data::mapError, 10);
                    self.put_i32(data::mapErrorTimer, 30);
                    return 1;
                }
                self.put_i8(adjacent, 0);
                self.changeTile(layer, z, x, 0, adjacent, 0);
                layer = layer.wrapping_sub(1);
                tile = (self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(layer as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44;
                result = result | 2;
            }
            if (result & 8192) != 0 {
                above = (self.i32(data::mapData) + field::MapData_tiles)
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
                if self.u8(above + field::MapTile_type) != 0 {
                    self.put_i32(data::mapError, 9);
                    self.put_i32(data::mapErrorTimer, 30);
                    return 1;
                }
                self.put_i8(adjacent, 0);
                self.changeTile(
                    layer + 1,
                    z,
                    x,
                    self.i8(
                        (self.i32(data::mapData) + field::MapData_defaultTiles) + (layer + 1) * 1
                    ) as i32,
                    adjacent,
                    0,
                );
                result = result | 2;
            }
            if (result & 1024) != 0 {
                self.put_i8(adjacent, 0);
                self.changeTile(layer - 1, z, x, 0, adjacent, 0);
            }
            if (result & 2048) != 0 {
                self.put_i8(variant, 6);
            }
            result = result & !0x3800;
        }
        self.setTileType(tile, variant, type_, rotation);
        self.updateTileFaces(layer, z, x);
        self.updateTileTextures(layer, z, x);
        self.updateTileCorners(layer, z, x);
        self.updateTileEdges(layer, z, x);
        self.invalidateMapTile(layer, z, x);
        self.rotateTileObject(layer, z, x, rotation);
        result
    }
}
