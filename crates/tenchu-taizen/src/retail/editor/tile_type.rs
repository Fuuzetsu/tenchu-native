use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn wrapVariant(&self, tile: i32, info: i32) {
        if (self.i8(tile + field::MapTile_variant) as i32)
            >= (self.i8(info + field::TileInfo_variants) as i32)
        {
            self.put_i8(tile + field::MapTile_variant, 0);
        }
        if (self.i8(tile + field::MapTile_variant) as i32) < 0 {
            self.put_i8(
                tile + field::MapTile_variant,
                ((self.i8(info + field::TileInfo_variants) as i32) - 1) as i8,
            );
        }
    }
    pub(crate) fn setTileType(&self, tile: i32, variant: i32, type_: i32, rotation: i8) -> i32 {
        let info: i32 = self.i32(data::tileInfo) + type_ * 16;
        if (self.u8(tile + field::MapTile_type) as i32) != type_ {
            self.put_i8(tile + field::MapTile_rotation, rotation);
        }
        if ((((self.i8(variant) as i32) & 192) == 64) || (((self.i8(variant) as i32) & 192) == 128))
            && ((self.u8(tile + field::MapTile_type) as i32) == type_)
        {
            if ((self.i8(variant) as i32) & 128) != 0 {
                self.put_i8(
                    tile + field::MapTile_variant,
                    self.i8(tile + field::MapTile_variant).wrapping_add(1),
                );
            }
            if ((self.i8(variant) as i32) & 64) != 0 {
                self.put_i8(
                    tile + field::MapTile_variant,
                    self.i8(tile + field::MapTile_variant).wrapping_sub(1),
                );
            }
            self.wrapVariant(tile, info);
            self.put_u8(
                tile + field::MapTile_model,
                self.u8((self.i32(data::tileVariants)
                    + (self.u8(info + field::TileInfo_firstModel) as i32) * 1)
                    + (self.i8(tile + field::MapTile_variant) as i32) * 1),
            );
            self.put_i8(variant, self.i8(tile + field::MapTile_variant));
        } else {
            self.put_u8(tile + field::MapTile_type, type_ as u8);
            self.put_i8(
                tile + field::MapTile_variant,
                ((self.i8(variant) as i32) & 63) as i8,
            );
            if ((self.i8(variant) as i32) & 192) == 192 {
                self.put_i8(
                    tile + field::MapTile_variant,
                    self.i8(tile + field::MapTile_variant).wrapping_sub(1),
                );
                self.wrapVariant(tile, info);
            }
            self.put_u8(
                tile + field::MapTile_model,
                self.u8((self.i32(data::tileVariants)
                    + (self.u8(info + field::TileInfo_firstModel) as i32) * 1)
                    + (self.i8(tile + field::MapTile_variant) as i32) * 1),
            );
            self.put_i8(variant, self.i8(tile + field::MapTile_variant));
        }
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
        self.put_u8((tile + field::MapTile_edgeTexture) + 0, 0);
        self.put_u8((tile + field::MapTile_edgeTexture) + 1, 0);
        self.put_u8((tile + field::MapTile_edgeTexture) + 2, 0);
        self.put_u8((tile + field::MapTile_edgeTexture) + 3, 0);
        self.put_u8((tile + field::MapTile_edgeType) + 0, 0);
        self.put_u8((tile + field::MapTile_edgeType) + 1, 0);
        self.put_u8((tile + field::MapTile_edgeType) + 2, 0);
        self.put_u8((tile + field::MapTile_edgeType) + 3, 0);
        self.put_i8(tile + field::MapTile_miniMapDirty, 1);
        1
    }
    pub(crate) fn fillMapLayer(&self, layer: i8, unused: i32, type_: i32) {
        let locals = self.locals(16);
        let mut depth: i32 = 0;
        let mut tile: i32 = 0;
        let mut z: i32 = 0;
        let mut x: i32 = 0;
        let variant = locals.at(0);
        let mut width: i32 = 0;
        depth = self.u8(self.i32(data::mapData) + field::MapData_depth) as i32;
        width = self.u8(self.i32(data::mapData) + field::MapData_width) as i32;
        tile = (self.i32(data::mapData) + field::MapData_tiles)
            + (self
                .u32(self.i32(data::mapData) + field::MapData_layerSize)
                .wrapping_mul(layer as u32) as i32)
                * 44;
        z = 0;
        'cycle1: while z < depth {
            x = 0;
            'cycle2: while x < width {
                self.put_i8(variant, 0);
                self.setTileType(
                    (self.i32(data::mapData) + field::MapData_tiles)
                        + self.tileIndex(layer as i32, z, x) * 44,
                    variant,
                    type_,
                    0,
                );
                self.updateTileFaces(layer as i32, z, x);
                self.updateTileTextures(layer as i32, z, x);
                self.updateTileEdges(layer as i32, z, x);
                self.invalidateMapTile(layer as i32, z, x);
                {
                    let prior_value = tile;
                    tile = prior_value.wrapping_add(44);
                };
                x = x.wrapping_add(1);
            }
            z = z.wrapping_add(1);
        }
    }
}
