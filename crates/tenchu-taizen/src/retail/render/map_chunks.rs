use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn buildExtraList(&self, buffer: i32, index: i32) {
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        let mut tile: i32 = 0;
        let mut shared: i32 = 0;
        let mut size: u32 = 0;
        let mut words: u32 = 0;
        let mut patch: i32 = 0;
        let mut target: u32 = 0;
        let chunk: i32 = (self.i32(data::mapData) + field::MapData_extraChunks) + index * 48;
        let old: i32 = self.i32((data::extraLists + buffer * 400) + index * 4);
        let work: i32 = data::mapListWork;
        let jump: i32 = 0;
        if (self.u8(self.i32(data::mapData) + field::MapData_staticMap) as i32) == 1 {
            shared = self.i32((data::extraLists + ((buffer + 1) & 1) * 400) + index * 4);
            if shared != 0 {
                self.put_i32((data::extraLists + buffer * 400) + index * 4, shared);
                self.put_i32(
                    (chunk + field::ExtraChunk_commands) + buffer * 4,
                    self.i32((chunk + field::ExtraChunk_commands) + ((buffer + 1) & 1) * 4),
                );
                return;
            }
        } else if old != 0 {
            self.gameFree(old);
        }
        tile = (self.i32(data::mapData) + field::MapData_extraTiles)
            + (self.u8(chunk + field::ExtraChunk_first) as i32) * 52;
        count = self.u8(chunk + field::ExtraChunk_count) as i32;
        self.put_i32(chunk + field::ExtraChunk_vertices, 0);
        self.resetListState();
        self.beginCommandList(work, 768, 3);
        self.geRotation(0);
        self.appendTranslation((tile + field::ExtraTile_tile) + field::MapTile_translation);
        i = self.u8(chunk + field::ExtraChunk_first) as i32;
        'cycle1: while i < ((self.u8(chunk + field::ExtraChunk_first) as i32) + count) {
            tile = (self.i32(data::mapData) + field::MapData_extraTiles) + i * 52;
            self.geWorldZ(
                self.u32(((tile + field::ExtraTile_tile) + field::MapTile_translation) + 12),
            );
            self.geWorldX(
                self.u32(((tile + field::ExtraTile_tile) + field::MapTile_translation) + 4),
            );
            self.geTileRotation(
                self.i8((tile + field::ExtraTile_tile) + field::MapTile_rotation) as i32,
            );
            {
                let place = chunk + field::ExtraChunk_vertices;
                self.put_i32(
                    place,
                    self.i32(place) + self.drawTileFaces(tile + field::ExtraTile_tile),
                );
            };
            i = i.wrapping_add(1);
        }
        'cycle2: loop {
            self.put_i32(
                (chunk + field::ExtraChunk_commands) + buffer * 4,
                self.reserveCommands(2),
            );
            self.put_u32(
                self.i32((chunk + field::ExtraChunk_commands) + buffer * 4) + 0,
                0xb000000,
            );
            self.put_u32(
                self.i32((chunk + field::ExtraChunk_commands) + buffer * 4) + 4,
                0,
            );
            size = self.finishCommandList(3, 0);
            words = size;
            self.put_i32(
                (data::extraLists + buffer * 400) + index * 4,
                self.gameAlloc((size as u32).wrapping_mul(4) as i32, 2),
            );
            self.memcpy(
                self.i32((data::extraLists + buffer * 400) + index * 4),
                work,
                (words as u32).wrapping_mul(4),
            );
            self.put_i32(
                (chunk + field::ExtraChunk_commands) + buffer * 4,
                ((self.i32((chunk + field::ExtraChunk_commands) + buffer * 4) as u32)
                    .wrapping_sub(work as u32) as u32)
                    .wrapping_add(self.i32((data::extraLists + buffer * 400) + index * 4) as u32)
                    as i32,
            );
            if jump != 0 {
                patch = ((jump as u32).wrapping_sub(work as u32) as u32)
                    .wrapping_add(self.i32((data::extraLists + buffer * 400) + index * 4) as u32)
                    as i32;
                target = ((self.u32(jump + 0) & 0xff0000) as u32).wrapping_shl(8)
                    | (self.u32(jump + 4) & 0xffffff);
                target = (((target as u32).wrapping_sub(work as u32) as u32)
                    .wrapping_add(self.i32((data::extraLists + buffer * 400) + index * 4) as u32)
                    as i32) as u32;
                self.put_u32(
                    patch + 0,
                    ((target & 0xff000000) as u32).wrapping_shr(8) | 0x10000000,
                );
                self.put_u32(patch + 4, (target & 0xffffff) | 0x9000000);
            }
            if !(0 != 0) {
                break 'cycle2;
            }
        }
    }
    pub(crate) fn buildChunkList(&self, buffer: i32, index: i32) {
        let mut z: i32 = 0;
        let mut x: i32 = 0;
        let mut tile: i32 = 0;
        let mut shared: i32 = 0;
        let mut size: u32 = 0;
        let mut words: u32 = 0;
        let mut patch: i32 = 0;
        let mut target: u32 = 0;
        let chunk: i32 = (self.i32(data::mapData) + field::MapData_chunks) + index * 48;
        let old: i32 = self.i32((data::chunkLists + buffer * 1024) + index * 4);
        let work: i32 = data::mapListWork;
        let jump: i32 = 0;
        let mut highlighted: i32 = 0;
        if (self.u8(self.i32(data::mapData) + field::MapData_staticMap) as i32) == 1 {
            shared = self.i32((data::chunkLists + ((buffer + 1) & 1) * 1024) + index * 4);
            if shared != 0 {
                self.put_i32((data::chunkLists + buffer * 1024) + index * 4, shared);
                self.put_i32(
                    (chunk + field::MapChunk_commands) + buffer * 4,
                    self.i32((chunk + field::MapChunk_commands) + ((buffer + 1) & 1) * 4),
                );
                return;
            }
        } else if old != 0 {
            self.gameFree(old);
        }
        tile = (self.i32(data::mapData) + field::MapData_tiles)
            + ((self.i8(chunk + field::MapChunk_x) as u32).wrapping_add(
                (self
                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                    .wrapping_mul(self.i8(chunk + field::MapChunk_layer) as u32)
                    as u32)
                    .wrapping_add(
                        ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                            * (self.i8(chunk + field::MapChunk_z) as i32))
                            as u32,
                    ),
            ) as i32)
                * 44;
        self.put_i32(chunk + field::MapChunk_vertices, 0);
        self.resetListState();
        self.beginCommandList(work, 960, 3);
        self.geRotation(0);
        self.appendTranslation(tile + field::MapTile_translation);
        z = self.i8(chunk + field::MapChunk_z) as i32;
        'cycle1: while z < ((self.i8(chunk + field::MapChunk_z) as i32) + 4) {
            tile = (self.i32(data::mapData) + field::MapData_tiles)
                + ((self.i8(chunk + field::MapChunk_x) as u32).wrapping_add(
                    (self
                        .u32(self.i32(data::mapData) + field::MapData_layerSize)
                        .wrapping_mul(self.i8(chunk + field::MapChunk_layer) as u32)
                        as u32)
                        .wrapping_add(
                            ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                                as u32,
                        ),
                ) as i32)
                    * 44;
            self.geWorldZ(self.u32((tile + field::MapTile_translation) + 12));
            x = self.i8(chunk + field::MapChunk_x) as i32;
            'cycle2: while x < ((self.i8(chunk + field::MapChunk_x) as i32) + 4) {
                self.geWorldX(self.u32((tile + field::MapTile_translation) + 4));
                self.geTileRotation(self.i8(tile + field::MapTile_rotation) as i32);
                if ((((self.u8(self.i32(data::mapData) + field::MapData_highlight) as i32) != 0)
                    && (x
                        == (self.u8(self.i32(data::mapData) + field::MapData_highlightX) as i32)))
                    && ((self.i8(chunk + field::MapChunk_layer) as i32)
                        == (self.u8(self.i32(data::mapData) + field::MapData_highlightLayer)
                            as i32)))
                    && (z == (self.u8(self.i32(data::mapData) + field::MapData_highlightZ) as i32))
                {
                    highlighted = 1;
                    self.geMaterialAmbient(
                        self.u32(self.i32(data::mapData) + field::MapData_highlightColor),
                    );
                }
                {
                    let place = chunk + field::MapChunk_vertices;
                    self.put_i32(place, self.i32(place) + self.drawTileFaces(tile));
                };
                if highlighted != 0 {
                    self.geMaterialAmbient(0xfffffff);
                    highlighted = 0;
                }
                {
                    x = x.wrapping_add(1);
                    {
                        let prior_value = tile;
                        tile = prior_value.wrapping_add(44);
                    }
                };
            }
            z = z.wrapping_add(1);
        }
        'cycle3: loop {
            self.put_i32(
                (chunk + field::MapChunk_commands) + buffer * 4,
                self.reserveCommands(2),
            );
            self.put_u32(
                self.i32((chunk + field::MapChunk_commands) + buffer * 4) + 0,
                0xb000000,
            );
            self.put_u32(
                self.i32((chunk + field::MapChunk_commands) + buffer * 4) + 4,
                0,
            );
            size = self.finishCommandList(3, 0);
            words = size;
            self.put_i32(
                (data::chunkLists + buffer * 1024) + index * 4,
                self.gameAlloc((size as u32).wrapping_mul(4) as i32, 1),
            );
            self.memcpy(
                self.i32((data::chunkLists + buffer * 1024) + index * 4),
                work,
                (words as u32).wrapping_mul(4),
            );
            self.put_i32(
                (chunk + field::MapChunk_commands) + buffer * 4,
                ((self.i32((chunk + field::MapChunk_commands) + buffer * 4) as u32)
                    .wrapping_sub(work as u32) as u32)
                    .wrapping_add(self.i32((data::chunkLists + buffer * 1024) + index * 4) as u32)
                    as i32,
            );
            if jump != 0 {
                patch = ((jump as u32).wrapping_sub(work as u32) as u32)
                    .wrapping_add(self.i32((data::chunkLists + buffer * 1024) + index * 4) as u32)
                    as i32;
                target = ((self.u32(jump + 0) & 0xff0000) as u32).wrapping_shl(8)
                    | (self.u32(jump + 4) & 0xffffff);
                target = (((target as u32).wrapping_sub(work as u32) as u32)
                    .wrapping_add(self.i32((data::chunkLists + buffer * 1024) + index * 4) as u32)
                    as i32) as u32;
                self.put_u32(
                    patch + 0,
                    ((target & 0xff000000) as u32).wrapping_shr(8) | 0x10000000,
                );
                self.put_u32(patch + 4, (target & 0xffffff) | 0x9000000);
            }
            if !(0 != 0) {
                break 'cycle3;
            }
        }
    }
    pub(crate) fn buildDetailList(&self, buffer: i32, index: i32, detail: i32) {
        let locals = self.locals(16);
        let mut z: i32 = 0;
        let mut x: i32 = 0;
        let mut side: i32 = 0;
        let mut tile: i32 = 0;
        let mut chunk: i32 = 0;
        let mut old: i32 = 0;
        let mut work: i32 = 0;
        let mut jump: i32 = 0;
        let mut highlighted: i32 = 0;
        let mut rotation: i8 = 0;
        let height = locals.at(0);
        let mut shared: i32 = 0;
        let mut size: u32 = 0;
        let mut words: u32 = 0;
        let mut patch: i32 = 0;
        let mut target: u32 = 0;
        chunk = (self.i32(data::mapData) + field::MapData_chunks) + index * 48;
        old = self.i32((data::detailLists + buffer * 512) + detail * 4);
        work = data::mapListWork;
        jump = 0;
        highlighted = 0;
        if (self.u8(self.i32(data::mapData) + field::MapData_staticMap) as i32) == 1 {
            shared = self.i32((data::detailLists + ((buffer + 1) & 1) * 512) + detail * 4);
            if shared != 0 {
                self.put_i32((data::detailLists + buffer * 512) + detail * 4, shared);
                self.put_i32(
                    (chunk + field::MapChunk_detail) + buffer * 4,
                    self.i32((chunk + field::MapChunk_detail) + ((buffer + 1) & 1) * 4),
                );
                return;
            }
        } else if old != 0 {
            self.gameFree(old);
        }
        if (self.i8(chunk + field::MapChunk_layer) as i32) != 1 {
            return;
        }
        tile = (self.i32(data::mapData) + field::MapData_tiles)
            + ((self.i8(chunk + field::MapChunk_x) as u32).wrapping_add(
                (self
                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                    .wrapping_mul(self.i8(chunk + field::MapChunk_layer) as u32)
                    as u32)
                    .wrapping_add(
                        ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                            * (self.i8(chunk + field::MapChunk_z) as i32))
                            as u32,
                    ),
            ) as i32)
                * 44;
        self.resetListState();
        self.beginCommandList(work, 896, 3);
        self.geRotation(0);
        self.appendTranslation(tile + field::MapTile_translation);
        z = self.i8(chunk + field::MapChunk_z) as i32;
        'cycle1: while z < ((self.i8(chunk + field::MapChunk_z) as i32) + 4) {
            tile = (self.i32(data::mapData) + field::MapData_tiles)
                + ((self.i8(chunk + field::MapChunk_x) as u32).wrapping_add(
                    (self
                        .u32(self.i32(data::mapData) + field::MapData_layerSize)
                        .wrapping_mul(self.i8(chunk + field::MapChunk_layer) as u32)
                        as u32)
                        .wrapping_add(
                            ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                                as u32,
                        ),
                ) as i32)
                    * 44;
            self.geWorldZ(self.u32((tile + field::MapTile_translation) + 12));
            x = self.i8(chunk + field::MapChunk_x) as i32;
            'cycle2: while x < ((self.i8(chunk + field::MapChunk_x) as i32) + 4) {
                self.geWorldX(self.u32((tile + field::MapTile_translation) + 4));
                if ((((self.u8(self.i32(data::mapData) + field::MapData_highlight) as i32) != 0)
                    && (x
                        == (self.u8(self.i32(data::mapData) + field::MapData_highlightX) as i32)))
                    && ((self.i8(chunk + field::MapChunk_layer) as i32)
                        == (self.u8(self.i32(data::mapData) + field::MapData_highlightLayer)
                            as i32)))
                    && (z == (self.u8(self.i32(data::mapData) + field::MapData_highlightZ) as i32))
                {
                    highlighted = 1;
                    self.geMaterialAmbient(
                        self.u32(self.i32(data::mapData) + field::MapData_highlightColor),
                    );
                }
                rotation = 2;
                self.put_f32(
                    height,
                    2.5f32 + (100.0f32 * ((self.i8(tile + field::MapTile_height) as i32) as f32)),
                );
                self.geWorldY(height);
                side = 0;
                'cycle3: while side < 4 {
                    if (self.u8((tile + field::MapTile_edgeTexture) + side) as i32) != 0 {
                        if side == 3 {
                            self.geTileRotation((rotation as i32) + 1);
                        } else {
                            self.geTileRotation(rotation as i32);
                        }
                        {
                            let place = chunk + field::MapChunk_vertices;
                            self.put_i32(place, self.i32(place) + self.drawTileEdge(tile, side, 0));
                        };
                    }
                    rotation = (((rotation as i32) + 1) % 4) as i8;
                    side = side.wrapping_add(1);
                }
                self.put_f32(height, 0.0f32);
                if highlighted != 0 {
                    self.geMaterialAmbient(0xffffffff);
                    highlighted = 0;
                }
                {
                    x = x.wrapping_add(1);
                    {
                        let prior_value = tile;
                        tile = prior_value.wrapping_add(44);
                    }
                };
            }
            z = z.wrapping_add(1);
        }
        'cycle4: loop {
            self.put_i32(
                (chunk + field::MapChunk_detail) + buffer * 4,
                self.reserveCommands(2),
            );
            self.put_u32(
                self.i32((chunk + field::MapChunk_detail) + buffer * 4) + 0,
                0xb000000,
            );
            self.put_u32(
                self.i32((chunk + field::MapChunk_detail) + buffer * 4) + 4,
                0,
            );
            size = self.finishCommandList(3, 0);
            words = size;
            self.put_i32(
                (data::detailLists + buffer * 512) + detail * 4,
                self.gameAlloc((size as u32).wrapping_mul(4) as i32, 2),
            );
            self.memcpy(
                self.i32((data::detailLists + buffer * 512) + detail * 4),
                work,
                (words as u32).wrapping_mul(4),
            );
            self.put_i32(
                (chunk + field::MapChunk_detail) + buffer * 4,
                ((self.i32((chunk + field::MapChunk_detail) + buffer * 4) as u32)
                    .wrapping_sub(work as u32) as u32)
                    .wrapping_add(self.i32((data::detailLists + buffer * 512) + detail * 4) as u32)
                    as i32,
            );
            if jump != 0 {
                patch = ((jump as u32).wrapping_sub(work as u32) as u32)
                    .wrapping_add(self.i32((data::detailLists + buffer * 512) + detail * 4) as u32)
                    as i32;
                target = ((self.u32(jump + 0) & 0xff0000) as u32).wrapping_shl(8)
                    | (self.u32(jump + 4) & 0xffffff);
                target = (((target as u32).wrapping_sub(work as u32) as u32)
                    .wrapping_add(self.i32((data::detailLists + buffer * 512) + detail * 4) as u32)
                    as i32) as u32;
                self.put_u32(
                    patch + 0,
                    ((target & 0xff000000) as u32).wrapping_shr(8) | 0x10000000,
                );
                self.put_u32(patch + 4, (target & 0xffffff) | 0x9000000);
            }
            if !(0 != 0) {
                break 'cycle4;
            }
        }
    }
}
