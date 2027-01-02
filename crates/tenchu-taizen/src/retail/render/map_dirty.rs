use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn invalidateExtraChunks(&self) {
        let mut chunk: i32 = self.i32(data::mapData) + field::MapData_extraChunks;
        let mut i: i32 = 0;
        'cycle1: while i < self.i32(data::extraChunkCount) {
            self.put_u8(chunk + field::ExtraChunk_dirty, 3);
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = chunk;
                    chunk = prior_value.wrapping_add(48);
                }
            };
        }
    }
    pub(crate) fn updateExtraLists(&self, buffer: i32) {
        let mask: i32 = (1 as i32).wrapping_shl(buffer as u32);
        let mut chunk: i32 = self.i32(data::mapData) + field::MapData_extraChunks;
        let mut i: i32 = 0;
        'cycle1: while i < self.i32(data::extraChunkCount) {
            if (mask & (self.u8(chunk + field::ExtraChunk_dirty) as i32)) != 0 {
                self.buildExtraList(buffer, i);
                {
                    let place = chunk + field::ExtraChunk_dirty;
                    self.put_u8(
                        place,
                        ((self.u8(place) as i32) & (((!mask) as u8) as i32)) as u8,
                    );
                };
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = chunk;
                    chunk = prior_value.wrapping_add(48);
                }
            };
        }
    }
    pub(crate) fn invalidateMapChunks(&self) {
        let mut chunk: i32 = self.i32(data::mapData) + field::MapData_chunks;
        let mut i: i32 = 0;
        'cycle1: while i < self.i32(data::mapChunkCount) {
            self.put_u8(chunk + field::MapChunk_dirty, 3);
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = chunk;
                    chunk = prior_value.wrapping_add(48);
                }
            };
        }
    }
    pub(crate) fn invalidateMapTile(&self, layer: i32, mut z: i32, mut x: i32) {
        let mut index: i32 = 0;
        let mut chunk: i32 = 0;
        x = x / 4;
        z = z / 4;
        index = (self.u8(self.i32(data::mapData) + field::MapData_chunksWide) as i32)
            * (z + (layer * (self.u8(self.i32(data::mapData) + field::MapData_chunksDeep) as i32)));
        chunk = (self.i32(data::mapData) + field::MapData_chunks) + (index + x) * 48;
        self.put_u8(chunk + field::MapChunk_dirty, 3);
    }
    pub(crate) fn updateChunkLists(&self, buffer: i32) {
        let mut i: i32 = 0;
        let mut detail: i32 = 0;
        let mask: i32 = (1 as i32).wrapping_shl(buffer as u32);
        let mut chunk: i32 = self.i32(data::mapData) + field::MapData_chunks;
        if self.u8(self.i32(data::mapData) + field::MapData_highlight) != 0 {
            self.invalidateMapTile(
                self.u8(self.i32(data::mapData) + field::MapData_highlightLayer) as i32,
                self.u8(self.i32(data::mapData) + field::MapData_highlightZ) as i32,
                self.u8(self.i32(data::mapData) + field::MapData_highlightX) as i32,
            );
        }
        i = 0;
        detail = 0;
        'cycle1: while i < self.i32(data::mapChunkCount) {
            if (mask & (self.u8(chunk + field::MapChunk_dirty) as i32)) != 0 {
                self.buildChunkList(buffer, i);
                if (self.i8(chunk + field::MapChunk_layer) as i32) == 1 {
                    self.buildDetailList(buffer, i, detail);
                }
                {
                    let place = chunk + field::MapChunk_dirty;
                    self.put_u8(
                        place,
                        ((self.u8(place) as i32) & (((!mask) as u8) as i32)) as u8,
                    );
                };
            }
            if (self.i8(chunk + field::MapChunk_layer) as i32) == 1 {
                detail = detail.wrapping_add(1);
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = chunk;
                    chunk = prior_value.wrapping_add(48);
                }
            };
        }
    }
    pub(crate) fn invalidateMapObjects(&self) {
        let mut object: i32 = self.i32(data::mapData) + field::MapData_objects;
        let mut i: i32 = 0;
        'cycle1: while i < 416 {
            self.put_u8(object + field::MapObject_dirty, 15);
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = object;
                    object = prior_value.wrapping_add(112);
                }
            };
        }
    }
    pub(crate) fn invalidateObjectTransforms(&self, index: i32) {
        let mut object: i32 = (self.i32(data::mapData) + field::MapData_objects) + index * 112;
        let count: i32 = self.u8(object + field::MapObject_parts) as i32;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            self.put_u8(object + field::MapObject_dirty, 12);
            object = self.i32(object + field::MapObject_nextPart);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn invalidateObject(&self, index: i32) {
        let mut object: i32 = (self.i32(data::mapData) + field::MapData_objects) + index * 112;
        let count: i32 = self.u8(object + field::MapObject_parts) as i32;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            self.put_u8(object + field::MapObject_dirty, 15);
            object = self.i32(object + field::MapObject_nextPart);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn invalidateObjectParts(&self, mut object: i32) {
        let count: i32 = self.u8(object + field::MapObject_parts) as i32;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            self.put_u8(object + field::MapObject_dirty, 15);
            object = self.i32(object + field::MapObject_nextPart);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn updateObjectLists(&self, buffer: i32) {
        let transform: i32 = (1 as i32).wrapping_shl((buffer + 2) as u32);
        let mask: i32 = (1 as i32).wrapping_shl(buffer as u32);
        let mut object: i32 = self.i32(data::mapData) + field::MapData_objects;
        let mut i: i32 = 0;
        'cycle1: while i < 416 {
            if (mask & (self.u8(object + field::MapObject_dirty) as i32)) != 0 {
                self.buildObjectList(buffer, i);
                {
                    let place = object + field::MapObject_dirty;
                    self.put_u8(
                        place,
                        ((self.u8(place) as i32) & (((!mask) as u8) as i32)) as u8,
                    );
                };
            }
            if (transform & (self.u8(object + field::MapObject_dirty) as i32)) != 0 {
                self.buildObjectTransform(buffer, i);
                {
                    let place = object + field::MapObject_dirty;
                    self.put_u8(
                        place,
                        ((self.u8(place) as i32) & (((!transform) as u8) as i32)) as u8,
                    );
                };
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = object;
                    object = prior_value.wrapping_add(112);
                }
            };
        }
    }
    pub(crate) fn moveTileHighlight(&self, layer: i32, z: i32, x: i32) {
        if self.i32(data::mapData) != 0 {
            self.invalidateMapTile(
                self.u8(self.i32(data::mapData) + field::MapData_highlightLayer) as i32,
                self.u8(self.i32(data::mapData) + field::MapData_highlightZ) as i32,
                self.u8(self.i32(data::mapData) + field::MapData_highlightX) as i32,
            );
            self.put_u8(
                self.i32(data::mapData) + field::MapData_highlightLayer,
                layer as u8,
            );
            self.put_u8(self.i32(data::mapData) + field::MapData_highlightZ, z as u8);
            self.put_u8(self.i32(data::mapData) + field::MapData_highlightX, x as u8);
        }
    }
    pub(crate) fn showTileHighlight(&self) {
        if self.i32(data::mapData) != 0 {
            self.put_u8(self.i32(data::mapData) + field::MapData_highlight, 1);
        }
    }
    pub(crate) fn hideTileHighlight(&self) {
        if self.i32(data::mapData) != 0 {
            self.put_u8(self.i32(data::mapData) + field::MapData_highlight, 0);
            self.invalidateMapTile(
                self.u8(self.i32(data::mapData) + field::MapData_highlightLayer) as i32,
                self.u8(self.i32(data::mapData) + field::MapData_highlightZ) as i32,
                self.u8(self.i32(data::mapData) + field::MapData_highlightX) as i32,
            );
        }
    }
}
