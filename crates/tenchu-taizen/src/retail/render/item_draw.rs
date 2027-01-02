use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawSceneEffect(&self, model: i32, mode: i32) {
        let mut geometry: i32 = 0;
        let mut draw: i32 = 0;
        if !(self.i32(model + field::ItemModel_parent) != 0) {
            self.put_f32(
                model + field::ItemModel_distanceSquared,
                self.distanceSquaredXYZ(
                    self.currentMapView() + field::ActorView_eye,
                    model + field::ItemModel_position,
                ),
            );
        } else {
            self.put_f32(model + field::ItemModel_distanceSquared, 10000.0f32);
        }
        if !((self.u32(data::gameFlags) & 0x80000000) != 0) {
            draw = 1;
            if ((self.f32(model + field::ItemModel_distanceSquared)
                - self.f32(model + field::ItemModel_distanceBias)) as i32)
                >= 0x17d7840
            {
                draw = 0;
            }
            if !(draw != 0) {
                return;
            }
        }
        geometry = self.i32(model + field::ItemModel_geometry);
        if (self.u32(model + field::ItemModel_flags) & 3) != 0 {
            {
                let place = model + field::ItemModel_flags;
                self.put_u32(place, self.u32(place) & ((!1) as u32));
            };
        }
        self.drawItemGeometry(model, mode, geometry);
    }
    pub(crate) fn drawItemGeometry(&self, model: i32, mode: i32, geometry: i32) {
        let locals = self.locals(80);
        let world = locals.at(0);
        let mut out: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut batch: i32 = 0;
        let position = locals.at(64);
        let mut p: i32 = 0;
        if mode != 0 {
            self.defaultVector(position);
            p = position;
            self.storeVector(p, model + field::ItemModel_previousPosition);
        }
        out = world;
        self.multiplyMatrices(out, data::itemAxes, model + field::ItemModel_transform);
        self.geWorldMatrix(world);
        self.geMaterialDiffuse(0xffffff);
        self.geMaterialAmbient(
            ((self.f32((model + field::ItemModel_color) + field::Vec4_x) as i32)
                | ((self.f32((model + field::ItemModel_color) + field::Vec4_y) as i32)
                    .wrapping_shl(8)
                    | ((self.f32((model + field::ItemModel_color) + field::Vec4_w) as i32)
                        .wrapping_shl(24)
                        | (self.f32((model + field::ItemModel_color) + field::Vec4_z) as i32)
                            .wrapping_shl(16)))) as u32,
        );
        self.geSpecularPower(0.0f32);
        i = 0;
        'cycle1: while i < self.i32(
            self.i32(
                self.i32(((geometry + field::ItemGeometry_parts) + 0) + field::ItemPart_shape)
                    + field::ItemShape_list,
            ) + field::ItemBatchList_count,
        ) {
            batch = self.i32(
                (self.i32(
                    self.i32(((geometry + field::ItemGeometry_parts) + 0) + field::ItemPart_shape)
                        + field::ItemShape_list,
                ) + field::ItemBatchList_batches)
                    + i * 4,
            );
            j = 0;
            'cycle2: while j < self.i32(batch + field::ItemBatch_count) {
                self.drawItemStrip(
                    self.i32(self.i32(batch + field::ItemBatch_vertices) + j * 4),
                    self.u32(
                        (data::modelResources
                            + (self.u16(model + field::ItemModel_resourceIndex) as i32) * 340)
                            + field::ModelResource_textureBase,
                    )
                    .wrapping_add(
                        self.i32(self.i32(batch + field::ItemBatch_textures) + j * 4) as u32,
                    ) as i32,
                    self.i32(self.i32(batch + field::ItemBatch_counts) + j * 4),
                    self.u32(self.i32(batch + field::ItemBatch_formats) + j * 4),
                );
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        {
            let place = model + field::ItemModel_flags;
            self.put_u32(place, self.u32(place) & ((!256) as u32));
        };
    }
    pub(crate) fn drawItemStrip(&self, vertices: i32, texture: i32, count: i32, format: u32) {
        self.geObjectTexture(texture);
        {
            let place = data::mapVertexCount;
            self.put_i32(
                place,
                self.i32(place) + self.geDraw(vertices, count as u16, 4, format),
            );
        };
    }
    pub(crate) fn drawExtraEffect(&self, entry: i32) {
        let model: i32 = entry;
        let geometry: i32 = self.i32(model + field::ItemModel_geometry);
        let mut mode: i32 = 0;
        if (self.u32(model + field::ItemModel_flags) & 0x4000) != 0 {
            mode = 1;
        }
        if (self.u32(model + field::ItemModel_flags) & 3) != 0 {
            {
                let place = model + field::ItemModel_flags;
                self.put_u32(place, self.u32(place) & ((!1) as u32));
            };
        }
        self.drawExtraGeometry(model, geometry);
    }
    pub(crate) fn drawExtraGeometry(&self, model: i32, geometry: i32) {}
}
