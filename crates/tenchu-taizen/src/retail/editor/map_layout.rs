use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initStageMap(&self, staticMap: u8, flags: i32, mode: i32, distance: f32) -> i32 {
        let result: i32 = self.layoutMap(staticMap, 0, mode, distance, 1);
        self.initMapLighting(staticMap);
        self.setupMapDrawing();
        self.invalidateMapChunks();
        self.invalidateExtraChunks();
        self.invalidateMapObjects();
        result
    }
    pub(crate) fn layoutMap(
        &self,
        staticMap: u8,
        flags: i32,
        mode: i32,
        distance: f32,
        extra: i32,
    ) -> i32 {
        let locals = self.locals(32);
        let mut layer: i32 = 0;
        let mut height: i32 = 0;
        let mut tile: i32 = 0;
        let mut z: i32 = 0;
        let mut x: i32 = 0;
        let position = locals.at(0);
        let mut edge: i32 = 0;
        let mut corner: i32 = 0;
        let light = locals.at(16);
        self.clearMapLists(1);
        self.put_u8(
            self.i32(data::mapData) + field::MapData_staticMap,
            staticMap,
        );
        if (self.u8(self.i32(data::mapData) + field::MapData_staticMap) as i32) == 1 {
            self.hideTileHighlight();
        }
        self.put_u8(self.i32(data::mapData) + field::MapData_highlightLayer, 0);
        self.put_u8(self.i32(data::mapData) + field::MapData_highlightZ, 0);
        self.put_u8(self.i32(data::mapData) + field::MapData_highlightX, 0);
        self.put_u8(
            self.i32(data::mapData) + field::MapData_hasExtraLayer,
            extra as u8,
        );
        self.put_f32(
            self.i32(data::mapData) + field::MapData_drawDistance,
            distance,
        );
        self.put_u8(
            self.i32(data::mapData) + field::MapData_mapFlags,
            flags as u8,
        );
        height = self.i32(data::mapData) + field::MapData_layerHeights;
        self.put_f32(position + 0, 0.0f32);
        self.put_f32(position + 4, 0.0f32);
        self.put_f32(position + 8, 0.0f32);
        layer = 0;
        'cycle1: while layer < (self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) {
            self.put_f32(position + 4, 0.0f32);
            tile = (self.i32(data::mapData) + field::MapData_tiles)
                + (self
                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                    .wrapping_mul(layer as u32) as i32)
                    * 44;
            z = 0;
            'cycle2: while z < (self.u8(self.i32(data::mapData) + field::MapData_depth) as i32) {
                self.put_f32(position + 8, -200.0f32 * (z as f32));
                x = 0;
                'cycle3: while x < (self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                {
                    self.put_f32(position + 0, 200.0f32 * (x as f32));
                    self.makeTranslation(tile + field::MapTile_translation, position);
                    {
                        let prior_value = tile;
                        tile = prior_value.wrapping_add(44);
                    };
                    x = x.wrapping_add(1);
                }
                z = z.wrapping_add(1);
            }
            {
                layer = layer.wrapping_add(1);
                {
                    let prior_value = height;
                    height = prior_value.wrapping_add(2);
                }
            };
        }
        edge = self.i32(self.i32(data::mapBorderTypes + mode * 4) + 0);
        corner = self.i32(self.i32(data::mapBorderTypes + mode * 4) + 4);
        self.layMapBorder(edge, corner);
        self.memset(light, 0, 16);
        self.put_f32(light + 0, 1.0f32);
        self.put_f32(light + 4, 0.0f32);
        self.put_f32(light + 8, 0.0f32);
        self.put_f32(light + 12, 1.0f32);
        self.setMapLightDirection(light);
        self.setMapLightColor(128, 128, 128);
        self.setMapLightScale(0.25f32);
        1
    }
    pub(crate) fn layMapBorder(&self, edge: i32, corner: i32) {
        let locals = self.locals(32);
        let mut tile: i32 = 0;
        let mut z: i32 = 0;
        let mut x: i32 = 0;
        let mut index: i32 = 0;
        let variant = locals.at(0);
        let position = locals.at(16);
        self.put_f32(position + 0, -200.0f32);
        self.put_f32(position + 4, 0.0f32);
        self.put_f32(position + 8, 200.0f32);
        index = 0;
        x = 0;
        z = 0;
        'cycle1: while z < ((self.u8(self.i32(data::mapData) + field::MapData_depth) as i32) + 1) {
            tile = ((self.i32(data::mapData) + field::MapData_extraTiles) + {
                let prior_value = index;
                index = prior_value.wrapping_add(1);
                prior_value
            } * 52)
                + field::ExtraTile_tile;
            self.put_f32(position + 0, 200.0f32 * ((x - 1) as f32));
            self.put_f32(position + 8, -200.0f32 * ((z - 1) as f32));
            self.makeTranslation(tile + field::MapTile_translation, position);
            self.put_i8(variant, 0);
            if z == 0 {
                self.setTileType(tile, variant, corner, 1);
            } else {
                self.setTileType(tile, variant, edge, 1);
            }
            z = z.wrapping_add(1);
        }
        x = 0;
        'cycle2: while x < ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) + 1) {
            tile = ((self.i32(data::mapData) + field::MapData_extraTiles) + {
                let prior_value = index;
                index = prior_value.wrapping_add(1);
                prior_value
            } * 52)
                + field::ExtraTile_tile;
            self.put_f32(position + 0, 200.0f32 * ((x - 1) as f32));
            self.put_f32(position + 8, -200.0f32 * ((z - 1) as f32));
            self.makeTranslation(tile + field::MapTile_translation, position);
            self.put_i8(variant, 0);
            if x == 0 {
                self.setTileType(tile, variant, corner, 0);
            } else {
                self.setTileType(tile, variant, edge, 0);
            }
            x = x.wrapping_add(1);
        }
        'cycle3: while z > 0 {
            tile = ((self.i32(data::mapData) + field::MapData_extraTiles) + {
                let prior_value = index;
                index = prior_value.wrapping_add(1);
                prior_value
            } * 52)
                + field::ExtraTile_tile;
            self.put_f32(position + 0, 200.0f32 * ((x - 1) as f32));
            self.put_f32(position + 8, -200.0f32 * ((z - 1) as f32));
            self.makeTranslation(tile + field::MapTile_translation, position);
            self.put_i8(variant, 0);
            if z == ((self.u8(self.i32(data::mapData) + field::MapData_depth) as i32) + 1) {
                self.setTileType(tile, variant, corner, 3);
            } else {
                self.setTileType(tile, variant, edge, 3);
            }
            z = z.wrapping_sub(1);
        }
        'cycle4: while x > 0 {
            tile = ((self.i32(data::mapData) + field::MapData_extraTiles) + {
                let prior_value = index;
                index = prior_value.wrapping_add(1);
                prior_value
            } * 52)
                + field::ExtraTile_tile;
            self.put_f32(position + 0, 200.0f32 * ((x - 1) as f32));
            self.put_f32(position + 8, -200.0f32 * ((z - 1) as f32));
            self.makeTranslation(tile + field::MapTile_translation, position);
            self.put_i8(variant, 0);
            if x == ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) + 1) {
                self.setTileType(tile, variant, corner, 2);
            } else {
                self.setTileType(tile, variant, edge, 2);
            }
            x = x.wrapping_sub(1);
        }
    }
}
