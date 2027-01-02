use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn insideMapRadius(&self, center: i32) -> i32 {
        let remaining: f32 = self.remaining_radius(center);
        (remaining > 0.0f32) as i32
    }
    pub(crate) fn extraInRange(&self, chunk: i32) -> i32 {
        self.insideMapRadius(chunk + field::ExtraChunk_center)
    }
    pub(crate) fn extraOnLayer(&self, chunk: i32) -> i32 {
        if !(self.u8(self.i32(data::mapData) + field::MapData_staticMap) != 0)
            && ((self.u16(data::stageState) as i32) != 14)
        {
            if ((self.u8(self.i32(data::mapData) + field::MapData_displayLayer) as i32) == 0)
                && ((self.i8(chunk + field::ExtraChunk_layer) as i32) != 0)
            {
                return 0;
            }
        }
        self.insideMapRadius(chunk + field::ExtraChunk_center)
    }
    pub(crate) fn chunkInRange(&self, chunk: i32) -> i32 {
        self.insideMapRadius(chunk + field::MapChunk_center)
    }
    pub(crate) fn chunkOnLayer(&self, chunk: i32) -> i32 {
        if !(self.u8(self.i32(data::mapData) + field::MapData_staticMap) != 0)
            && ((self.u16(data::stageState) as i32) != 14)
        {
            if (self.u8(self.i32(data::mapData) + field::MapData_displayLayer) as i32) == 0 {
                if (self.i8(chunk + field::MapChunk_layer) as i32) != 0 {
                    return 0;
                }
            } else if (self.u8(self.i32(data::mapData) + field::MapData_displayLayer) as i32) == 1 {
                if (self.i8(chunk + field::MapChunk_layer) as i32) > 1 {
                    return 0;
                }
            } else if (self.u8(self.i32(data::mapData) + field::MapData_displayLayer) as i32) == 2 {
                if (self.i8(chunk + field::MapChunk_layer) as i32) > 2 {
                    return 0;
                }
            }
        }
        self.insideMapRadius(chunk + field::MapChunk_center)
    }
    pub(crate) fn detailInRange(&self, chunk: i32) -> i32 {
        self.insideMapRadius(chunk + field::MapChunk_center)
    }
    pub(crate) fn detailOnLayer(&self, chunk: i32) -> i32 {
        if !(self.u8(self.i32(data::mapData) + field::MapData_staticMap) != 0)
            && ((self.u16(data::stageState) as i32) != 14)
        {
            if (self.u8(self.i32(data::mapData) + field::MapData_displayLayer) as i32) == 0 {
                if (self.i8(chunk + field::MapChunk_layer) as i32) != 0 {
                    return 0;
                }
            } else if (self.u8(self.i32(data::mapData) + field::MapData_displayLayer) as i32) == 1 {
                if (self.i8(chunk + field::MapChunk_layer) as i32) != 1 {
                    return 0;
                }
            } else if (self.u8(self.i32(data::mapData) + field::MapData_displayLayer) as i32) == 2 {
                if (self.i8(chunk + field::MapChunk_layer) as i32) != 2 {
                    return 0;
                }
            }
        }
        self.insideMapRadius(chunk + field::MapChunk_center)
    }
    pub(crate) fn objectInRange(&self, object: i32) -> i32 {
        self.insideMapRadius(object + field::MapObject_center)
    }
    pub(crate) fn objectOnLayer(&self, object: i32) -> i32 {
        if !(self.u8(self.i32(data::mapData) + field::MapData_staticMap) != 0)
            && ((self.u16(data::stageState) as i32) != 14)
        {
            if (self.u8(self.i32(data::mapData) + field::MapData_displayLayer) as i32) == 0 {
                if (self.u8(object + field::MapObject_layer) as i32) != 0 {
                    return 0;
                }
            } else if (self.u8(self.i32(data::mapData) + field::MapData_displayLayer) as i32) == 1 {
                if (self.u8(object + field::MapObject_layer) as i32) > 1 {
                    return 0;
                }
            } else if (self.u8(self.i32(data::mapData) + field::MapData_displayLayer) as i32) == 2 {
                if (self.u8(object + field::MapObject_layer) as i32) > 2 {
                    return 0;
                }
            }
        }
        self.insideMapRadius(object + field::MapObject_center)
    }
    pub(crate) fn endExtraChunks(&self, buffer: i32) {
        let end: i32 = self.i32(data::chunkEnds + buffer * 4);
        self.put_u32(end, 0xb000000);
    }
    pub(crate) fn endMapChunks(&self, buffer: i32) {
        let end: i32 = self.i32(data::chunkEnds + buffer * 4);
        self.put_u32(end, 0xb000000);
    }
    pub(crate) fn endMapDetails(&self, buffer: i32) {
        let end: i32 = self.i32(data::chunkEnds + buffer * 4);
        self.put_u32(end, 0xb000000);
    }
    pub(crate) fn prepareMapView(&self, radius: f32) {
        let locals = self.locals(16);
        let center = locals.at(0);
        let mut view: i32 = 0;
        let origin: i32 = self.i32(data::mapView) + field::ActorView_eye;
        self.storeVector(center, origin);
        self.put_f32(
            center + field::Vec4_x,
            self.f32((self.i32(data::mapView) + field::ActorView_eye) + field::Vec4_x),
        );
        self.put_f32(
            center + field::Vec4_y,
            self.f32((self.i32(data::mapView) + field::ActorView_eye) + field::Vec4_z),
        );
        self.put_f32(center + field::Vec4_w, radius);
        {
            let place = center + field::Vec4_w;
            self.put_f32(place, self.f32(place) * self.f32(center + field::Vec4_w));
        };
        view = center;
        self.map_sphere.set(self.vec4(view));
    }
    pub(crate) fn callMapStart(&self, buffer: i32) {
        let mut list: i32 = 0;
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        let mut chunk: i32 = 0;
        let mut test: i32 = 0;
        let mut vertices: i32 = 0;
        if self.i32(data::mapData) == 0 {
            return;
        }
        chunk = self.i32(data::mapData) + field::MapData_chunks;
        if !(self.u8(self.i32(data::mapData) + field::MapData_staticMap) != 0)
            && ((self.u16(data::stageState) as i32) != 14)
        {
            test = self.i32(data::chunkTests + 4);
        } else {
            test = self.i32(data::chunkTests)
        }
        self.prepareMapView(846.0f32 + self.f32(data::mapDrawDistance));
        count = 0;
        i = 0;
        'cycle1: while i < self.i32(data::mapChunkCount) {
            list = self.i32((data::chunkLists + buffer * 1024) + i * 4);
            if (list != 0) && (self.dispatch(test, &[chunk as i32]) != 0) {
                list = (((list as u32) & 0xfffffff) | 0x40000000) as i32;
                self.sceGuCallList(list as u32);
                vertices = self.i32(chunk + field::MapChunk_vertices);
                {
                    let place = data::mapVertexCount;
                    self.put_i32(place, self.i32(place) + vertices);
                };
                count = count.wrapping_add(1);
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = chunk;
                    chunk = prior_value.wrapping_add(48);
                }
            };
        }
        self.put_i32(data::visibleChunks, count);
    }
    pub(crate) fn callMapDetails(&self, buffer: i32) {
        let mut list: i32 = 0;
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        let mut test: i32 = 0;
        let mut vertices: i32 = 0;
        let mut chunk: i32 = (self.i32(data::mapData) + field::MapData_chunks)
            + self.i32(data::firstDetailChunk) * 48;
        if self.i32(data::mapData) == 0 {
            return;
        }
        if !(self.u8(self.i32(data::mapData) + field::MapData_staticMap) != 0)
            && ((self.u16(data::stageState) as i32) != 14)
        {
            test = self.i32(data::detailTests + 4);
        } else {
            test = self.i32(data::detailTests)
        }
        self.prepareMapView(846.0f32 + self.f32(data::mapDrawDistance));
        count = 0;
        i = 0;
        'cycle1: while i < self.i32(data::detailChunkCount) {
            list = self.i32((data::detailLists + buffer * 512) + i * 4);
            if (list != 0) && (self.dispatch(test, &[chunk as i32]) != 0) {
                list = (((list as u32) & 0xfffffff) | 0x40000000) as i32;
                self.sceGuCallList(list as u32);
                vertices = self.i32(chunk + field::MapChunk_vertices);
                {
                    let place = data::mapVertexCount;
                    self.put_i32(place, self.i32(place) + vertices);
                };
                count = count.wrapping_add(1);
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = chunk;
                    chunk = prior_value.wrapping_add(48);
                }
            };
        }
        self.put_i32(data::visibleDetails, count);
    }
    pub(crate) fn callExtraMap(&self, buffer: i32) {
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        let mut list: i32 = 0;
        let mut test: i32 = 0;
        let mut vertices: i32 = 0;
        let mut chunk: i32 = self.i32(data::mapData) + field::MapData_extraChunks;
        if self.i32(data::mapData) == 0 {
            return;
        }
        if !(self.u8(self.i32(data::mapData) + field::MapData_staticMap) != 0)
            && ((self.u16(data::stageState) as i32) != 14)
        {
            test = self.i32(data::extraTests + 4);
        } else {
            test = self.i32(data::extraTests)
        }
        self.prepareMapView(846.0f32 + self.f32(data::mapDrawDistance));
        count = 0;
        i = 0;
        'cycle1: while i < self.i32(data::extraChunkCount) {
            list = self.i32((data::extraLists + buffer * 400) + i * 4);
            if ((list != 0) && (self.u32(list) != 0xb000000))
                && (self.dispatch(test, &[chunk as i32]) != 0)
            {
                list = (((list as u32) & 0xfffffff) | 0x40000000) as i32;
                self.sceGuCallList(list as u32);
                vertices = self.i32(chunk + field::ExtraChunk_vertices);
                {
                    let place = data::mapVertexCount;
                    self.put_i32(place, self.i32(place) + vertices);
                };
                count = count.wrapping_add(1);
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = chunk;
                    chunk = prior_value.wrapping_add(48);
                }
            };
        }
        self.put_i32(data::visibleExtras, count);
    }
    pub(crate) fn linkVisibleObjects(&self, buffer: i32) {
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        let mut object: i32 = 0;
        let mut list: i32 = 0;
        let mut test: i32 = 0;
        let mut start: i32 = 0;
        let mut tail: i32 = self.i32(data::objectListStart + buffer * 4);
        if !(self.u8(self.i32(data::mapData) + field::MapData_staticMap) != 0)
            && ((self.u16(data::stageState) as i32) != 14)
        {
            test = self.i32(data::objectTests + 4);
        } else {
            test = self.i32(data::objectTests)
        }
        self.prepareMapView(282.0f32 + self.f32(data::mapDrawDistance));
        count = 0;
        start = tail;
        start = start + 8;
        self.beginCommandList(
            start,
            2048 - (((start - self.i32(data::mapEndLists + buffer * 4)) / 4) / 4),
            3,
        );
        i = 0;
        'cycle1: while i < 256 {
            object = self.i32((data::objectsByTexture + buffer * 1024) + i * 4);
            if object == 0 {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            'cycle2: while object != 0 {
                list = self.i32(
                    (data::objectTransformLists + buffer * 1664)
                        + (self.u16(object + field::MapObject_index) as i32) * 4,
                );
                if ((list != 0) && ((self.u16(object + field::MapObject_type) as i32) != 0))
                    && (self.dispatch(test, &[object as i32]) != 0)
                {
                    self.put_u32(
                        tail + 0,
                        (((list as u32) & 0xff000000) as u32).wrapping_shr(8) | 0x10000000,
                    );
                    self.put_u32(tail + 4, ((list as u32) & 0xffffff) | 0x8000000);
                    tail = self.i32((object + field::MapObject_tail) + buffer * 4);
                    count = count.wrapping_add(1);
                }
                object = self.i32((object + field::MapObject_nextTexture) + buffer * 4);
            }
            i = i.wrapping_add(1);
        }
        self.put_u32(tail, 0xb000000);
        self.finishCommandList(3, 1);
        self.put_i32(data::visibleObjects, count);
    }
}
