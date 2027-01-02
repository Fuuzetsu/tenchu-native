use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initItemModel(&self, model: i32, type_: i32, resource: i32) -> i32 {
        let mut pack: i32 = 0;
        if (self.u32((data::modelResources + type_ * 340) + field::ModelResource_flags) & 2048) != 0
        {
            return 0;
        }
        if !((self.u32((data::modelResources + type_ * 340) + field::ModelResource_flags) & 4096)
            != 0)
        {
            return 0;
        }
        pack = self.i32((data::modelResources + type_ * 340) + field::ModelResource_data);
        self.put_i32(
            model + field::ItemModel_textureBase,
            self.u32((data::modelResources + type_ * 340) + field::ModelResource_textureBase)
                as i32,
        );
        self.put_i32(
            model + field::ItemModel_textureCount,
            self.i32((data::modelResources + type_ * 340) + field::ModelResource_textureCount),
        );
        self.initItemGeometry(
            model,
            self.i32((pack + field::ItemPack_models) + resource * 4),
            self.i32(pack + field::ItemPack_sharedTextures),
            0,
            0,
        );
        self.put_u16(model + field::ItemModel_resourceIndex, type_ as u16);
        self.put_i32(model + field::ItemModel_pack, pack);
        1
    }
    pub(crate) fn selectItemModel(&self, model: i32, index: i32) -> i32 {
        let mut bound: i32 = 0;
        let pack: i32 = self.i32(model + field::ItemModel_pack);
        if self.i32((pack + field::ItemPack_models) + index * 4) == -1 {
            return 0;
        }
        self.put_i32(
            model + field::ItemModel_geometry,
            self.i32((pack + field::ItemPack_models) + index * 4),
        );
        bound = (self.i32(model + field::ItemModel_geometry) + field::ItemGeometry_bounds) + 16;
        self.storeVector((model + field::ItemModel_localBounds) + 0, bound);
        bound = (self.i32(model + field::ItemModel_geometry) + field::ItemGeometry_bounds) + 0;
        self.storeVector((model + field::ItemModel_localBounds) + 16, bound);
        1
    }
    pub(crate) fn itemModelAvailable(&self, type_: i32, index: i32) -> i32 {
        let mut pack: i32 = 0;
        if (self.u32((data::modelResources + type_ * 340) + field::ModelResource_flags) & 2048) != 0
        {
            return 0;
        }
        if !((self.u32((data::modelResources + type_ * 340) + field::ModelResource_flags) & 4096)
            != 0)
        {
            return 0;
        }
        pack = self.i32((data::modelResources + type_ * 340) + field::ModelResource_data);
        (self.i32((pack + field::ItemPack_models) + index * 4) != -1) as i32
    }
    pub(crate) fn relocateItemPack(&self, pack: i32) -> i32 {
        let mut left: i32 = 0;
        let mut index: i32 = 0;
        let mut model: i32 = 0;
        if !(pack != 0) {
            return 0;
        }
        if (self.u32(pack + field::ItemPack_magic) & 0x7fffffff) != 0x504b3250 {
            return 0;
        }
        if !((self.u32(pack + field::ItemPack_magic) & 0x80000000) != 0) {
            {
                let place = pack + field::ItemPack_magic;
                self.put_u32(place, self.u32(place) | 0x80000000);
            };
            index = 0;
            left = self.i32(pack + field::ItemPack_count);
            'cycle1: while left != 0 {
                model = self.i32((pack + field::ItemPack_models) + index * 4);
                if model == -1 {
                    index = index.wrapping_add(1);
                    continue 'cycle1;
                }
                left = left.wrapping_sub(1);
                self.put_i32((pack + field::ItemPack_models) + index * 4, model + pack);
                self.relocateItemGeometry(self.i32((pack + field::ItemPack_models) + index * 4), 0);
                index = index.wrapping_add(1);
            }
        }
        1
    }
    pub(crate) fn initItemGeometry(
        &self,
        model: i32,
        geometry: i32,
        shared: i32,
        base: i32,
        mut part: u32,
    ) {
        let mut i: i32 = 0;
        let mut dst: i32 = 0;
        self.put_u32((model + field::ItemModel_entry) + field::SceneEntry_key, 0);
        self.put_u16(
            (model + field::ItemModel_entry) + field::SceneEntry_flags,
            6,
        );
        self.put_i32((model + field::ItemModel_entry) + field::SceneEntry_prev, 0);
        self.put_i32(
            (model + field::ItemModel_entry) + field::SceneEntry_next,
            -1,
        );
        self.put_i32(model + field::ItemModel_geometry, geometry);
        self.put_i32(
            model + field::ItemModel_base,
            self.i32(model + field::ItemModel_geometry),
        );
        self.put_u16(
            model + field::ItemModel_partCount,
            self.relocateItemGeometry(geometry, base) as u16,
        );
        if ((self.i8(self.i32(model + field::ItemModel_geometry) + field::ItemGeometry_flags)
            as i32)
            & 1)
            != 0
        {
            self.put_u16(
                (model + field::ItemModel_entry) + field::SceneEntry_flags,
                7,
            );
        }
        if part != 0xffff {
            if (self.u16(model + field::ItemModel_partCount) as u32) < part {
                part = 0;
            }
            self.put_u16(model + field::ItemModel_part, part as u16);
        } else {
            self.put_u16(model + field::ItemModel_part, 0xffff);
            part = 0;
        }
        self.put_i32(model + field::ItemModel_reserved20, 0);
        self.put_i32(model + field::ItemModel_parent, 0);
        self.put_f32(model + field::ItemModel_distanceBias, 0.0f32);
        self.put_u16(model + field::ItemModel_joint, 0);
        self.put_u16(model + field::ItemModel_mode, 0);
        self.put_f32(model + field::ItemModel_size, 100.0f32);
        self.put_u32(model + field::ItemModel_flags, 0);
        self.put_f32(model + field::ItemModel_distanceSquared, 0.0f32);
        self.put_f32(model + field::ItemModel_scale, 1.0f32);
        self.put_u32(model + field::ItemModel_updatedFrame, 0);
        self.put_u32(model + field::ItemModel_queuedFrame, 0);
        self.put_i32(model + field::ItemModel_cullState, 0);
        self.put_u16(model + field::ItemModel_resourceIndex, 2048);
        self.put_u16(model + field::ItemModel_reserved50, 0);
        dst = (model + field::ItemModel_localBounds) + 0;
        self.storeVector(dst, (geometry + field::ItemGeometry_bounds) + 16);
        dst = (model + field::ItemModel_localBounds) + 16;
        self.storeVector(dst, (geometry + field::ItemGeometry_bounds) + 0);
        self.defaultVector(model + field::ItemModel_position);
        self.defaultVector(model + field::ItemModel_previousPosition);
        self.zeroVector(model + field::ItemModel_rotation);
        self.defaultMatrix(model + field::ItemModel_transform);
        i = 0;
        'cycle1: while i < 4 {
            self.put_u16((model + field::ItemModel_params) + i * 2, 0);
            i = i.wrapping_add(1);
        }
        self.put_u16((model + field::ItemModel_params) + 4, 1);
        self.put_u16(model + field::ItemModel_param4, 0);
        dst = model + field::ItemModel_color;
        self.storeVector(dst, data::itemWhite);
        self.put_u16(
            model + field::ItemModel_texture,
            self.i32(
                self.i32(
                    ((self.i32(model + field::ItemModel_geometry) + field::ItemGeometry_parts)
                        + (part as i32) * 12)
                        + field::ItemPart_shape,
                ) + field::ItemShape_texture,
            ) as u16,
        );
        if shared != 0 {
            self.put_i32(model + field::ItemModel_textures, 0);
            {
                let place = model + field::ItemModel_flags;
                self.put_u32(place, self.u32(place) | 2);
            };
        }
        if self.i32(
            self.i32(
                ((self.i32(model + field::ItemModel_geometry) + field::ItemGeometry_parts)
                    + (part as i32) * 12)
                    + field::ItemPart_shape,
            ) + field::ItemShape_list,
        ) == -1
        {
            return;
        }
    }
    pub(crate) fn relocateItemGeometry(&self, geometry: i32, mut base: i32) -> i32 {
        let mut shape: i32 = 0;
        let mut list: i32 = 0;
        let mut batch: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        if !(geometry != 0) {
            return -1;
        }
        base = if base != 0 { base } else { geometry };
        if self.u32(geometry + field::ItemGeometry_magic) != 0x444d4c4f {
            return -1;
        }
        if !(((self.i8(geometry + field::ItemGeometry_flags) as i32) & 128) != 0) {
            {
                let place = geometry + field::ItemGeometry_flags;
                self.put_i8(place, ((self.i8(place) as i32) | 128) as i8);
            };
            if self.i32(geometry + field::ItemGeometry_data) != -1 {
                self.put_i32(
                    geometry + field::ItemGeometry_data,
                    (self.i32(geometry + field::ItemGeometry_data) as u32).wrapping_add(base as u32)
                        as i32,
                );
            }
            if self.i32(((geometry + field::ItemGeometry_parts) + 0) + field::ItemPart_shape) != -1
            {
                self.put_i32(
                    ((geometry + field::ItemGeometry_parts) + 0) + field::ItemPart_shape,
                    (self.i32(((geometry + field::ItemGeometry_parts) + 0) + field::ItemPart_shape)
                        as u32)
                        .wrapping_add(base as u32) as i32,
                );
                shape =
                    self.i32(((geometry + field::ItemGeometry_parts) + 0) + field::ItemPart_shape);
                if self.i32(shape + field::ItemShape_list) != -1 {
                    self.put_i32(
                        shape + field::ItemShape_list,
                        (self.i32(shape + field::ItemShape_list) as u32).wrapping_add(base as u32)
                            as i32,
                    );
                    list = self.i32(shape + field::ItemShape_list);
                    i = 0;
                    'cycle1: while i < self.i32(list + field::ItemBatchList_count) {
                        if self.i32((list + field::ItemBatchList_batches) + i * 4) != -1 {
                            self.put_i32(
                                (list + field::ItemBatchList_batches) + i * 4,
                                (self.i32((list + field::ItemBatchList_batches) + i * 4) as u32)
                                    .wrapping_add(base as u32)
                                    as i32,
                            );
                            batch = self.i32((list + field::ItemBatchList_batches) + i * 4);
                            self.put_i32(
                                batch + field::ItemBatch_formats,
                                (self.i32(batch + field::ItemBatch_formats) as u32)
                                    .wrapping_add(base as u32)
                                    as i32,
                            );
                            self.put_i32(
                                batch + field::ItemBatch_textures,
                                (self.i32(batch + field::ItemBatch_textures) as u32)
                                    .wrapping_add(base as u32)
                                    as i32,
                            );
                            self.put_i32(
                                batch + field::ItemBatch_counts,
                                (self.i32(batch + field::ItemBatch_counts) as u32)
                                    .wrapping_add(base as u32)
                                    as i32,
                            );
                            self.put_i32(
                                batch + field::ItemBatch_vertices,
                                (self.i32(batch + field::ItemBatch_vertices) as u32)
                                    .wrapping_add(base as u32)
                                    as i32,
                            );
                            j = 0;
                            'cycle2: while j < self.i32(batch + field::ItemBatch_count) {
                                self.put_i32(
                                    self.i32(batch + field::ItemBatch_vertices) + j * 4,
                                    base + self
                                        .i32(self.i32(batch + field::ItemBatch_vertices) + j * 4)
                                        * 1,
                                );
                                j = j.wrapping_add(1);
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                }
            }
        }
        self.u8(geometry + field::ItemGeometry_partCount) as i32
    }
}
