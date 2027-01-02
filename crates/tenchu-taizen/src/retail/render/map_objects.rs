use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn groupObject(&self, buffer: i32, object: i32) {
        let mut model: i32 = 0;
        let mut batch: i32 = 0;
        let mut face: i32 = 0;
        let mut texture: i32 = 0;
        let mut tail: i32 = 0;
        if !(self.u16(object + field::MapObject_type) != 0) {
            return;
        }
        model = self.i32(data::tileModels) + (self.u16(object + field::MapObject_type) as i32) * 12;
        batch = self.i32(model + field::TileModel_batches);
        face = 0;
        'cycle1: while face < 6 {
            if self.u16(batch + field::DrawBatch_count) != 0 {
                texture = self.u8(batch + field::DrawBatch_texture) as i32;
                tail = self.i32((data::objectsByTexture + buffer * 1024) + texture * 4);
                self.put_i32((object + field::MapObject_nextTexture) + buffer * 4, 0);
                if !(tail != 0) {
                    self.put_i32(
                        (data::objectsByTexture + buffer * 1024) + texture * 4,
                        object,
                    );
                } else {
                    'cycle2: while self.i32((tail + field::MapObject_nextTexture) + buffer * 4) != 0
                    {
                        tail = self.i32((tail + field::MapObject_nextTexture) + buffer * 4);
                    }
                    self.put_i32((object + field::MapObject_nextTexture) + buffer * 4, 0);
                    if tail != 0 {
                        self.put_i32((tail + field::MapObject_nextTexture) + buffer * 4, object);
                    }
                }
                break 'cycle1;
            }
            {
                face = face.wrapping_add(1);
                {
                    let prior_value = batch;
                    batch = prior_value.wrapping_add(8);
                }
            };
        }
        {
            {
                let prior_value = batch;
                batch = prior_value.wrapping_add(8);
            };
            {
                let prior_value = face;
                face = prior_value.wrapping_add(1);
            }
        };
        'cycle3: while face < 6 {
            {
                face = face.wrapping_add(1);
                {
                    let prior_value = batch;
                    batch = prior_value.wrapping_add(8);
                }
            };
        }
    }
    pub(crate) fn ungroupObject(&self, buffer: i32, object: i32) {
        let mut previous: i32 = 0;
        let mut current: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < 256 {
            current = self.i32((data::objectsByTexture + buffer * 1024) + i * 4);
            previous = 0;
            'cycle2: while current != 0 {
                if current == object {
                    if self.i32((data::objectsByTexture + buffer * 1024) + i * 4) == object {
                        self.put_i32(
                            (data::objectsByTexture + buffer * 1024) + i * 4,
                            self.i32((object + field::MapObject_nextTexture) + buffer * 4),
                        );
                    }
                    if previous != 0 {
                        self.put_i32(
                            (previous + field::MapObject_nextTexture) + buffer * 4,
                            self.i32((object + field::MapObject_nextTexture) + buffer * 4),
                        );
                    }
                    self.put_i32((object + field::MapObject_nextTexture) + buffer * 4, 0);
                    return;
                }
                previous = current;
                current = self.i32((current + field::MapObject_nextTexture) + buffer * 4);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn translateWorld(&self, origin: i32, translation: i32) {
        self.accumulateVector(origin, translation);
    }
    pub(crate) fn buildObjectTransform(&self, buffer: i32, index: i32) {
        let locals = self.locals(96);
        let mut object: i32 = 0;
        let mut model: i32 = 0;
        let mut old: i32 = 0;
        let mut work: i32 = 0;
        let mut size: u32 = 0;
        let mut capacity: u32 = 0;
        let mut link: i32 = 0;
        let offset = locals.at(0);
        let world = locals.at(16);
        let position = locals.at(80);
        let mut origin: i32 = 0;
        object = (self.i32(data::mapData) + field::MapData_objects) + index * 112;
        model = self.i32((data::objectLists + buffer * 1664) + index * 4);
        old = self.i32((data::objectTransformLists + buffer * 1664) + index * 4);
        work = data::mapListWork;
        if old != 0 {
            self.gameFree(old);
        }
        self.resetListState();
        self.beginCommandList(work, 128, 3);
        if self.i32(object + field::MapObject_matrix) != 0 {
            self.objectTranslation(offset, object);
            origin = (self.i32(object + field::MapObject_matrix) + field::Matrix_column) + 48;
            self.translateWorld(origin, offset);
            self.geWorldMatrix(self.i32(object + field::MapObject_matrix));
        } else {
            self.objectTranslation((world + field::Matrix_column) + 0, object);
            self.geRotation(self.i8(object + field::MapObject_rotation) as i32);
            self.geWorldTranslation(world + field::Matrix_bits);
        }
        link = self.reserveCommands(2);
        capacity = self.finishCommandList(3, 0);
        size = capacity;
        if (capacity & 15) != 0 {
            capacity = (capacity as u32).wrapping_add(15) & ((!15) as u32);
        }
        self.put_i32(
            (data::objectTransformLists + buffer * 1664) + index * 4,
            self.gameAlloc((size as u32).wrapping_mul(4) as i32, 2),
        );
        self.memcpy(
            self.i32((data::objectTransformLists + buffer * 1664) + index * 4),
            work,
            (size as u32).wrapping_mul(4),
        );
        link = ((link as u32).wrapping_sub(work as u32) as u32)
            .wrapping_add(self.i32((data::objectTransformLists + buffer * 1664) + index * 4) as u32)
            as i32;
        self.put_u32(
            link + 0,
            (((model as u32) & 0xff000000) as u32).wrapping_shr(8) | 0x10000000,
        );
        self.put_u32(link + 4, ((model as u32) & 0xffffff) | 0x8000000);
        self.objectTranslation(position, object);
        self.put_f32(position + field::Vec4_y, 0.0f32);
        {
            let place = position + field::Vec4_z;
            self.put_f32(place, self.f32(place) * -1.0f32);
        };
        self.put_f32(position + field::Vec4_w, 1.0f32);
        self.put_f32(
            (object + field::MapObject_center) + field::Vec4_x,
            self.f32(position + field::Vec4_x),
        );
        self.put_f32(
            (object + field::MapObject_center) + field::Vec4_y,
            self.f32(position + field::Vec4_z),
        );
    }
    pub(crate) fn drawObjectFaces(&self, object: i32) -> i32 {
        let mut model: i32 = 0;
        let mut batch: i32 = 0;
        let mut face: i32 = 0;
        let mut vertices: i32 = 0;
        if !(self.u16(object + field::MapObject_type) != 0) {
            return 0;
        }
        model = self.i32(data::tileModels) + (self.u16(object + field::MapObject_type) as i32) * 12;
        batch = self.i32(model + field::TileModel_batches);
        face = 0;
        'cycle1: while face < 6 {
            if self.u16(batch + field::DrawBatch_count) != 0 {
                self.geTileTexture((self.u8(batch + field::DrawBatch_texture) as i32) + 587);
                vertices = vertices
                    + self.geDrawTriangles(
                        self.i32(batch + field::DrawBatch_data),
                        self.u16(batch + field::DrawBatch_count),
                    );
            }
            {
                face = face.wrapping_add(1);
                {
                    let prior_value = batch;
                    batch = prior_value.wrapping_add(8);
                }
            };
        }
        vertices
    }
    pub(crate) fn buildObjectList(&self, buffer: i32, index: i32) {
        let mut size: u32 = 0;
        let mut capacity: u32 = 0;
        let mut tail: i32 = 0;
        let object: i32 = (self.i32(data::mapData) + field::MapData_objects) + index * 112;
        let old: i32 = self.i32((data::objectLists + buffer * 1664) + index * 4);
        let work: i32 = data::mapListWork;
        if old != 0 {
            self.ungroupObject(buffer, object);
            self.gameFree(old);
        }
        self.resetListState();
        self.beginCommandList(work, 384, 3);
        if self.i8(object + field::MapObject_translucent) != 0 {
            self.geMaterialAlpha(128);
            self.geDepthWrite(0);
        }
        self.put_i32(
            object + field::MapObject_vertices,
            self.drawObjectFaces(object),
        );
        if (self.i8(object + field::MapObject_translucent) as i32) != 0 {
            self.geMaterialAlpha(255);
            self.geDepthWrite(1);
        }
        tail = self.reserveCommands(2);
        self.put_u32(tail + 0, 0xb000000);
        self.put_u32(tail + 4, 0);
        capacity = self.finishCommandList(3, 0);
        size = capacity;
        if (capacity & 15) != 0 {
            capacity = (capacity as u32).wrapping_add(15) & ((!15) as u32);
        }
        self.put_i32(
            (data::objectLists + buffer * 1664) + index * 4,
            self.gameAlloc((capacity as u32).wrapping_mul(4) as i32, 2),
        );
        self.memcpy(
            self.i32((data::objectLists + buffer * 1664) + index * 4),
            work,
            (size as u32).wrapping_mul(4),
        );
        self.put_i32(
            (object + field::MapObject_tail) + buffer * 4,
            ((tail as u32).wrapping_sub(work as u32) as u32)
                .wrapping_add(self.i32((data::objectLists + buffer * 1664) + index * 4) as u32)
                as i32,
        );
        self.put_u16(object + field::MapObject_index, index as u16);
        self.groupObject(buffer, object);
    }
}
