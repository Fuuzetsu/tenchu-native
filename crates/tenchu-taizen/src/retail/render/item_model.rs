use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn transformItemModel(&self, model: i32) {
        let locals = self.locals(64);
        let parent = locals.at(0);
        let mut transform: i32 = 0;
        let mut world: i32 = 0;
        let mut world2: i32 = 0;
        if !((self.u32(model + field::ItemModel_flags) & 0x100000) != 0) {
            self.rotateMatrixX(
                model + field::ItemModel_transform,
                data::identityMatrix,
                self.f32((model + field::ItemModel_rotation) + field::Vec4_x),
            );
            self.rotateMatrixY(
                model + field::ItemModel_transform,
                model + field::ItemModel_transform,
                self.f32((model + field::ItemModel_rotation) + field::Vec4_y),
            );
            self.translateMatrix(
                model + field::ItemModel_transform,
                model + field::ItemModel_position,
            );
            if self.i32(model + field::ItemModel_parent) != 0 {
                self.jointMatrix(
                    parent,
                    self.i32(model + field::ItemModel_parent),
                    self.u16(model + field::ItemModel_joint) as i32,
                    self.u16(model + field::ItemModel_mode) as i32,
                );
                transform = model + field::ItemModel_transform;
                self.multiplyMatrices(transform, parent, model + field::ItemModel_transform);
                world = model + field::ItemModel_previousPosition;
                self.storeVector(
                    world,
                    ((model + field::ItemModel_transform) + field::Matrix_column) + 48,
                );
            } else {
                world2 = model + field::ItemModel_previousPosition;
                self.storeVector(world2, model + field::ItemModel_position);
            }
        }
        self.loadBoundsTransform(model + field::ItemModel_transform);
        self.transformCorner(
            (model + field::ItemModel_worldBounds) + 0,
            (model + field::ItemModel_localBounds) + 0,
        );
        self.transformCorner(
            (model + field::ItemModel_worldBounds) + 16,
            (model + field::ItemModel_localBounds) + 16,
        );
    }
    pub(crate) fn measureItemDistance(&self, model: i32) {
        let mut root: i32 = 0;
        if self.i32(model + field::ItemModel_parent) != 0 {
            root = self.i32(model + field::ItemModel_parent) + field::ActorModel_rootPosition;
            self.put_f32(
                model + field::ItemModel_distanceSquared,
                self.distanceSquaredXYZ(self.i32(data::mapView) + field::ActorView_eye, root),
            );
        } else {
            self.put_f32(
                model + field::ItemModel_distanceSquared,
                self.distanceSquaredXYZ(
                    self.i32(data::mapView) + field::ActorView_eye,
                    model + field::ItemModel_position,
                ),
            );
        }
    }
    pub(crate) fn updateItemModel(&self, model: i32, mut options: i32) -> i32 {
        let locals = self.locals(16);
        let center = locals.at(0);
        let mut visible: u32 = 0;
        let mut key: u32 = 0;
        let mut result: i32 = 0;
        self.defaultVector(center);
        self.put_i32(
            data::sceneEntryCount,
            self.i32(data::sceneEntryCount).wrapping_add(1),
        );
        self.put_u32(
            model + field::ItemModel_updatedFrame,
            self.u32(data::frameCounter),
        );
        self.transformItemModel(model);
        if (self.u16((model + field::ItemModel_entry) + field::SceneEntry_flags) as i32) != 7 {
            self.measureItemDistance(model);
            options = options | 0x4000;
        } else {
            self.measureItemDistance(model);
        }
        {
            let place = model + field::ItemModel_distanceSquared;
            self.put_f32(place, self.f32(place) + ((35 * 35) as f32));
        };
        if self.f32(model + field::ItemModel_distanceSquared)
            > (self.f32(data::mapDrawDistance) * self.f32(data::mapDrawDistance))
        {
            self.put_i32(
                data::rejectedEntries,
                self.i32(data::rejectedEntries).wrapping_add(1),
            );
            return -1;
        }
        if (self.u32(model + field::ItemModel_flags) & 0x3000) != 0 {
            {
                let place = model + field::ItemModel_flags;
                self.put_u32(place, self.u32(place) & ((!4096) as u32));
            };
            self.put_i32(
                data::rejectedEntries,
                self.i32(data::rejectedEntries).wrapping_add(1),
            );
            self.put_u8(model + field::ItemModel_culled, 1);
            return -1;
        }
        {
            let place = model + field::ItemModel_flags;
            self.put_u32(place, self.u32(place) & ((!0x4100) as u32));
        };
        visible = self.sceneCullFlags(model + field::ItemModel_worldBounds, 0);
        {
            let place = model + field::ItemModel_flags;
            self.put_u32(place, self.u32(place) | visible);
        };
        if !((options & 2048) != 0) {
            self.put_u8(
                model + field::ItemModel_culled,
                (!(visible != 0) as i32) as u8,
            );
        } else {
            self.put_u8(model + field::ItemModel_culled, 0);
            {
                let place = model + field::ItemModel_flags;
                self.put_u32(place, self.u32(place) | 256);
            };
        }
        result = (result as i32).wrapping_shr(8);
        self.put_u16(
            (model + field::ItemModel_entry) + field::SceneEntry_options,
            options as u16,
        );
        key = ((self.u16(model + field::ItemModel_resourceIndex) as i32) * 4) as u32;
        self.put_u32(
            (model + field::ItemModel_entry) + field::SceneEntry_key,
            (key as u32).wrapping_add(((options & 0x7000) as i32).wrapping_shl(16) as u32),
        );
        self.queueSceneEntry(model + field::ItemModel_entry);
        self.put_u32(
            model + field::ItemModel_queuedFrame,
            self.u32(data::frameCounter),
        );
        result
    }
    pub(crate) fn releaseItemModel(&self, model: i32) {}
}
