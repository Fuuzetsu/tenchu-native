use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initMapData(&self) -> i32 {
        let mut dimensions: i32 = 0;
        let mode: i32 = self.i8(data::currentStage + field::MissionStage_mapMode) as i32;
        self.put_i32(data::mapData, data::stageMap);
        self.resetMapData();
        dimensions = self.i32(data::mapDimensions + mode * 4);
        self.put_u8(
            self.i32(data::mapData) + field::MapData_width,
            self.u8(dimensions + field::MapDimensions_width),
        );
        self.put_u8(
            self.i32(data::mapData) + field::MapData_depth,
            self.u8(dimensions + field::MapDimensions_depth),
        );
        self.put_u8(
            self.i32(data::mapData) + field::MapData_layers,
            self.i8(dimensions + field::MapDimensions_layers) as u8,
        );
        self.put_u8(
            self.i32(data::mapData) + field::MapData_chunksWide,
            (self.u8(self.i32(data::mapData) + field::MapData_width) as u32).wrapping_shr(2) as u8,
        );
        self.put_u8(
            self.i32(data::mapData) + field::MapData_chunksDeep,
            (self.u8(self.i32(data::mapData) + field::MapData_depth) as u32).wrapping_shr(2) as u8,
        );
        self.put_u8(
            self.i32(data::mapData) + field::MapData_chunkLayers,
            self.u8(self.i32(data::mapData) + field::MapData_layers),
        );
        self.put_u32(
            self.i32(data::mapData) + field::MapData_layerSize,
            ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                * (self.u8(self.i32(data::mapData) + field::MapData_depth) as i32))
                as u32,
        );
        self.put_u8(self.i32(data::mapData) + field::MapData_displayLayer, 1);
        if ((self.u8(self.i32(data::mapData) + field::MapData_depth) as i32)
            * ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                * (self.u8(self.i32(data::mapData) + field::MapData_layers) as i32)))
            > 4096
        {
            return -1;
        }
        self.put_i16(
            (self.i32(data::mapData) + field::MapData_layerHeights) + 0,
            0,
        );
        self.put_i16(
            (self.i32(data::mapData) + field::MapData_layerHeights) + 2,
            0,
        );
        self.put_i16(
            (self.i32(data::mapData) + field::MapData_layerHeights) + 4,
            600,
        );
        self.put_i16(
            (self.i32(data::mapData) + field::MapData_layerHeights) + 6,
            1000,
        );
        self.put_i32(data::tileInfo, self.i32(data::mapTileInfo + mode * 4));
        self.put_i32(data::tileHeights, self.i32(data::mapTileHeights + mode * 4));
        self.put_i32(
            data::tileVariants,
            self.i32(data::mapTileVariants + mode * 4),
        );
        self.put_i32(data::objectInfo, self.i32(data::mapObjectInfo + mode * 4));
        self.put_i32(data::edgeModels, self.i32(data::mapEdgeModels + mode * 4));
        self.put_i32(
            data::extraTileRanges,
            self.i32(data::mapExtraRanges + mode * 4),
        );
        self.put_i8(
            (self.i32(data::mapData) + 278200) + field::MapData_lastGroundedObject,
            self.i32(self.i32(data::mapGroundedObjects + mode * 4) + 0) as i8,
        );
        self.put_i8(
            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
            16,
        );
        self.put_u8(
            (self.i32(data::mapData) + 278200) + field::MapData_itemTypes,
            23,
        );
        self.put_i8(
            ((self.i32(data::mapData) + 278200) + field::MapData_tileCounts) + 0,
            self.i32(self.i32(data::mapTileCounts + mode * 4) + 0) as i8,
        );
        self.put_i8(
            ((self.i32(data::mapData) + 278200) + field::MapData_tileCounts) + 1,
            self.i32(self.i32(data::mapTileCounts + mode * 4) + 4) as i8,
        );
        self.put_i8(
            ((self.i32(data::mapData) + 278200) + field::MapData_tileCounts) + 2,
            self.i32(self.i32(data::mapTileCounts + mode * 4) + 8) as i8,
        );
        self.put_i8(
            ((self.i32(data::mapData) + 278200) + field::MapData_tileCounts) + 3,
            self.i32(self.i32(data::mapTileCounts + mode * 4) + 12) as i8,
        );
        self.put_i8(self.i32(data::mapData) + field::MapData_reserved43EBF, 0);
        self.put_i8((self.i32(data::mapData) + field::MapData_tileStarts) + 0, 0);
        self.put_i8(
            (self.i32(data::mapData) + field::MapData_tileStarts) + 1,
            ((self.i8((self.i32(data::mapData) + field::MapData_tileStarts) + 0) as i32)
                + self.i32(self.i32(data::mapTileCounts + mode * 4) + 0)) as i8,
        );
        self.put_i8(
            (self.i32(data::mapData) + field::MapData_tileStarts) + 2,
            ((self.i8((self.i32(data::mapData) + field::MapData_tileStarts) + 1) as i32)
                + self.i32(self.i32(data::mapTileCounts + mode * 4) + 4)) as i8,
        );
        self.put_i8(
            (self.i32(data::mapData) + field::MapData_tileStarts) + 3,
            ((self.i8((self.i32(data::mapData) + field::MapData_tileStarts) + 2) as i32)
                + self.i32(self.i32(data::mapTileCounts + mode * 4) + 8)) as i8,
        );
        self.put_i8(
            (self.i32(data::mapData) + field::MapData_defaultTiles) + 0,
            self.i32(self.i32(data::mapDefaultTiles + mode * 4) + 0) as i8,
        );
        self.put_i8(
            (self.i32(data::mapData) + field::MapData_defaultTiles) + 1,
            self.i32(self.i32(data::mapDefaultTiles + mode * 4) + 4) as i8,
        );
        self.put_i8(
            (self.i32(data::mapData) + field::MapData_defaultTiles) + 2,
            self.i32(self.i32(data::mapDefaultTiles + mode * 4) + 8) as i8,
        );
        self.put_i8(
            (self.i32(data::mapData) + field::MapData_defaultTiles) + 3,
            self.i32(self.i32(data::mapDefaultTiles + mode * 4) + 12) as i8,
        );
        1
    }
    pub(crate) fn resetMapData(&self) -> i32 {
        let mut i: i32 = 0;
        'cycle1: while i < 4096 {
            self.put_u8(
                ((self.i32(data::mapData) + field::MapData_tiles) + i * 44) + field::MapTile_type,
                0,
            );
            self.put_i8(
                ((self.i32(data::mapData) + field::MapData_tiles) + i * 44)
                    + field::MapTile_variant,
                0,
            );
            self.put_i8(
                ((self.i32(data::mapData) + field::MapData_tiles) + i * 44)
                    + field::MapTile_objectIndex,
                0,
            );
            self.put_i8(
                (((self.i32(data::mapData) + field::MapData_tiles) + i * 44)
                    + field::MapTile_textureOffset)
                    + 0,
                0,
            );
            self.put_i8(
                (((self.i32(data::mapData) + field::MapData_tiles) + i * 44)
                    + field::MapTile_textureOffset)
                    + 1,
                0,
            );
            self.put_i8(
                (((self.i32(data::mapData) + field::MapData_tiles) + i * 44)
                    + field::MapTile_textureOffset)
                    + 2,
                0,
            );
            self.put_i8(
                (((self.i32(data::mapData) + field::MapData_tiles) + i * 44)
                    + field::MapTile_textureOffset)
                    + 3,
                0,
            );
            self.put_i8(
                (((self.i32(data::mapData) + field::MapData_tiles) + i * 44)
                    + field::MapTile_textureOffset)
                    + 4,
                0,
            );
            self.put_i8(
                (((self.i32(data::mapData) + field::MapData_tiles) + i * 44)
                    + field::MapTile_textureOffset)
                    + 5,
                0,
            );
            self.put_i8(
                ((self.i32(data::mapData) + field::MapData_tiles) + i * 44) + field::MapTile_corner,
                0,
            );
            self.put_u8(
                (((self.i32(data::mapData) + field::MapData_tiles) + i * 44)
                    + field::MapTile_edgeTexture)
                    + 0,
                0,
            );
            self.put_u8(
                (((self.i32(data::mapData) + field::MapData_tiles) + i * 44)
                    + field::MapTile_edgeType)
                    + 0,
                0,
            );
            self.put_i8(
                ((self.i32(data::mapData) + field::MapData_tiles) + i * 44)
                    + field::MapTile_miniMapDirty,
                1,
            );
            self.put_u8(
                ((self.i32(data::mapData) + field::MapData_tiles) + i * 44)
                    + field::MapTile_joinedSides,
                0,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < 392 {
            self.put_u8(
                (((self.i32(data::mapData) + field::MapData_extraTiles) + i * 52)
                    + field::ExtraTile_tile)
                    + field::MapTile_type,
                0,
            );
            self.put_i8(
                (((self.i32(data::mapData) + field::MapData_extraTiles) + i * 52)
                    + field::ExtraTile_tile)
                    + field::MapTile_variant,
                0,
            );
            self.put_i8(
                ((((self.i32(data::mapData) + field::MapData_extraTiles) + i * 52)
                    + field::ExtraTile_tile)
                    + field::MapTile_textureOffset)
                    + 0,
                0,
            );
            self.put_i8(
                ((((self.i32(data::mapData) + field::MapData_extraTiles) + i * 52)
                    + field::ExtraTile_tile)
                    + field::MapTile_textureOffset)
                    + 1,
                0,
            );
            self.put_i8(
                ((((self.i32(data::mapData) + field::MapData_extraTiles) + i * 52)
                    + field::ExtraTile_tile)
                    + field::MapTile_textureOffset)
                    + 2,
                0,
            );
            self.put_i8(
                ((((self.i32(data::mapData) + field::MapData_extraTiles) + i * 52)
                    + field::ExtraTile_tile)
                    + field::MapTile_textureOffset)
                    + 3,
                0,
            );
            self.put_i8(
                ((((self.i32(data::mapData) + field::MapData_extraTiles) + i * 52)
                    + field::ExtraTile_tile)
                    + field::MapTile_textureOffset)
                    + 4,
                0,
            );
            self.put_i8(
                ((((self.i32(data::mapData) + field::MapData_extraTiles) + i * 52)
                    + field::ExtraTile_tile)
                    + field::MapTile_textureOffset)
                    + 5,
                0,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle3: while i < 416 {
            self.put_u16(
                ((self.i32(data::mapData) + field::MapData_objects) + i * 112)
                    + field::MapObject_type,
                0,
            );
            self.put_i16(
                ((self.i32(data::mapData) + field::MapData_objects) + i * 112)
                    + field::MapObject_tile,
                -1,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle4: while i < 30 {
            self.put_u8(
                ((self.i32(data::mapData) + field::MapData_placements) + i * 432)
                    + field::Placement_active,
                0,
            );
            self.put_i8(
                ((self.i32(data::mapData) + field::MapData_placements) + i * 432)
                    + field::Placement_linkedPlacement,
                -1,
            );
            self.put_i8(
                ((self.i32(data::mapData) + field::MapData_placements) + i * 432)
                    + field::Placement_linkFlags,
                0,
            );
            self.put_u16(
                ((self.i32(data::mapData) + field::MapData_placements) + i * 432)
                    + field::Placement_flags,
                0,
            );
            self.put_i16(
                ((self.i32(data::mapData) + field::MapData_placements) + i * 432)
                    + field::Placement_slot,
                -1,
            );
            self.put_i8(
                ((self.i32(data::mapData) + field::MapData_placements) + i * 432)
                    + field::Placement_routeLength,
                0,
            );
            self.memset(
                ((self.i32(data::mapData) + field::MapData_placements) + i * 432)
                    + field::Placement_route,
                0,
                400,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle5: while i < 40 {
            self.put_u8(
                ((self.i32(data::mapData) + field::MapData_items) + i * 12)
                    + field::ItemPlacement_type,
                0,
            );
            self.put_i16(
                ((self.i32(data::mapData) + field::MapData_items) + i * 12)
                    + field::ItemPlacement_slot,
                -1,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle6: while i < 40 {
            self.put_i32(
                (self.i32(data::mapData) + field::MapData_indexedObjects) + i * 4,
                0,
            );
            i = i.wrapping_add(1);
        }
        if (self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) == 1 {
            self.fillMapLayer(
                0,
                0,
                self.i8((self.i32(data::mapData) + field::MapData_defaultTiles) + 1) as i32,
            );
        } else {
            self.fillMapLayer(0, 0, 0);
            self.fillMapLayer(
                1,
                0,
                self.i8((self.i32(data::mapData) + field::MapData_defaultTiles) + 1) as i32,
            );
            if (self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) > 2 {
                self.fillMapLayer(2, 0, 0);
            }
            if (self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) > 3 {
                self.fillMapLayer(3, 0, 0);
            }
        }
        self.put_i32(self.i32(data::mapData) + field::MapData_activeObjects, 0);
        self.put_i32(self.i32(data::mapData) + field::MapData_activePlacements, 0);
        self.put_i32(
            (self.i32(data::mapData) + field::MapData_reserved43D88) + 0,
            0,
        );
        self.put_i32(
            (self.i32(data::mapData) + field::MapData_reserved43D88) + 4,
            0,
        );
        self.put_i32(
            (self.i32(data::mapData) + field::MapData_reserved43D88) + 8,
            0,
        );
        self.put_i32(
            (self.i32(data::mapData) + field::MapData_reserved43D88) + 12,
            0,
        );
        self.put_i32(self.i32(data::mapData) + field::MapData_itemCount, 0);
        i = 0;
        'cycle7: while i < 24 {
            self.put_i32(
                (self.i32(data::mapData) + field::MapData_itemTotals) + i * 4,
                0,
            );
            i = i.wrapping_add(1);
        }
        self.put_i32(
            self.i32(data::mapData) + field::MapData_indexedObjectCount,
            0,
        );
        self.put_i32(self.i32(data::mapData) + field::MapData_reserved43EA4, 0);
        self.put_i32(self.i32(data::mapData) + field::MapData_singleObjects, 0);
        self.put_i32(self.i32(data::mapData) + field::MapData_extraCount, 0);
        self.put_i32(self.i32(data::mapData) + field::MapData_doorBlocks, 0);
        self.put_i32(self.i32(data::mapData) + field::MapData_objectCount, 0);
        self.put_i32((self.i32(data::mapData) + field::MapData_reserved34) + 0, 0);
        self.put_i32((self.i32(data::mapData) + field::MapData_reserved34) + 4, 0);
        1
    }
}
