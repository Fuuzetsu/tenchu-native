use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn changeActorModel(&self, model: i32, index: i32) -> i32 {
        if (self.u32((data::modelResources + index * 340) + field::ModelResource_flags) & 2048) != 0
        {
            return 0;
        }
        if !((self.u32((data::modelResources + index * 340) + field::ModelResource_flags) & 4096)
            != 0)
        {
            return 0;
        }
        self.resetActorModel(
            self.u32((data::modelResources + index * 340) + field::ModelResource_textureBase)
                as i32,
            self.i32((data::modelResources + index * 340) + field::ModelResource_textureCount)
                as u32,
            model,
            self.i32(((data::modelResources + index * 340) + field::ModelResource_sets) + 0),
            self.u32((data::modelResources + index * 340) + field::ModelResource_modelParam),
        );
        self.put_u16(model + field::ActorModel_resourceIndex, index as u16);
        self.put_i32(
            model + field::ActorModel_data,
            self.i32((data::modelResources + index * 340) + field::ModelResource_data),
        );
        {
            let place = model + field::ActorModel_state;
            self.put_u32(place, self.u32(place) | 4);
        };
        if (self.u32((data::modelResources + index * 340) + field::ModelResource_flags) & 64) != 0 {
            {
                let place = model + field::ActorModel_parts;
                self.put_u32(place, self.u32(place) | 4096);
            };
        }
        1
    }
    pub(crate) fn loadActorModel(&self, model: i32, index: i32, mode: i32) -> i32 {
        let mut i: i32 = 0;
        let mut set: i32 = 0;
        if (self.u32((data::modelResources + index * 340) + field::ModelResource_flags) & 2048) != 0
        {
            return 0;
        }
        if !((self.u32((data::modelResources + index * 340) + field::ModelResource_flags) & 4096)
            != 0)
        {
            return 0;
        }
        self.put_i32(
            model + field::ActorModel_textureBase,
            self.u32((data::modelResources + index * 340) + field::ModelResource_textureBase)
                as i32,
        );
        self.put_i32(
            model + field::ActorModel_textureCount,
            self.i32((data::modelResources + index * 340) + field::ModelResource_textureCount),
        );
        i = 0;
        'cycle1: while i < 4 {
            set = self
                .i32(((data::modelResources + index * 340) + field::ModelResource_sets) + i * 4);
            if set != -1 {
                self.initActorModel(
                    model,
                    set,
                    self.u32(
                        (data::modelResources + index * 340) + field::ModelResource_modelParam,
                    ),
                );
                break 'cycle1;
            }
            i = i.wrapping_add(1);
        }
        self.put_u16(model + field::ActorModel_resourceIndex, index as u16);
        self.put_i32(
            model + field::ActorModel_data,
            self.i32((data::modelResources + index * 340) + field::ModelResource_data),
        );
        {
            let place = model + field::ActorModel_state;
            self.put_u32(place, self.u32(place) | 4);
        };
        if (self.u32((data::modelResources + index * 340) + field::ModelResource_flags) & 16) != 0 {
            {
                let place = model + field::ActorModel_parts;
                self.put_u32(place, self.u32(place) | 8192);
            };
        }
        if (self.u32((data::modelResources + index * 340) + field::ModelResource_flags) & 64) != 0 {
            {
                let place = model + field::ActorModel_parts;
                self.put_u32(place, self.u32(place) | 4096);
            };
        }
        1
    }
    pub(crate) fn updateActorModel(&self, model: i32, mut options: i32) -> i32 {
        let mut limit: f32 = 0.0f32;
        self.refreshJoints(model);
        if self.i32(model + field::ActorModel_data)
            != self.i32(
                (data::modelResources
                    + (self.u16(model + field::ActorModel_resourceIndex) as i32) * 340)
                    + field::ModelResource_data,
            )
        {
            if self
                .u32(model + field::ActorModel_lastDrawFrame)
                .wrapping_add(3)
                < self.u32(data::frameCounter)
            {
                self.changeActorModel(
                    model,
                    self.u16(model + field::ActorModel_resourceIndex) as i32,
                );
            }
            {
                let place = model + field::ActorModel_state;
                self.put_u32(place, self.u32(place) | 4096);
            };
            return -1;
        }
        self.put_i32(
            data::sceneEntryCount,
            self.i32(data::sceneEntryCount).wrapping_add(1),
        );
        self.put_u32(
            model + field::ActorModel_lastUpdateFrame,
            self.u32(data::frameCounter),
        );
        self.updateSceneBounds(model);
        self.put_f32(
            model + field::ActorModel_distanceSquared,
            self.distanceSquaredXYZ(
                self.i32(data::mapView) + field::ActorView_eye,
                model + field::ActorModel_rootPosition,
            ),
        );
        {
            let place = model + field::ActorModel_distanceSquared;
            self.put_f32(place, self.f32(place) + ((35 * 35) as f32));
        };
        if self.f32(model + field::ActorModel_distanceSquared)
            > (self.f32(data::mapDrawDistance) * self.f32(data::mapDrawDistance))
        {
            if options & 3 == 3 {
                self.culled_actor(model);
            }
            self.put_i32(
                data::rejectedEntries,
                self.i32(data::rejectedEntries).wrapping_add(1),
            );
            return -1;
        }
        if !(((self.u16(data::sceneFlags) as i32) & 1) != 0) {
            limit = 48100.0f32;
            if (self.u16(model + field::ActorModel_resourceIndex) as i32) == 57 {
                limit = 62500.0f32;
            }
            if self.f32(model + field::ActorModel_distanceSquared) <= limit {
                if options & 3 == 3 {
                    self.culled_actor(model);
                }
                self.put_i32(
                    data::rejectedEntries,
                    self.i32(data::rejectedEntries).wrapping_add(1),
                );
                return -1;
            }
        }
        options = options | 0x4000;
        if (self.u32(model + field::ActorModel_state) & 0x40000) != 0 {
            options = options | 0x5000;
        }
        if (self.u32(model + field::ActorModel_state) & 0x3000) != 0 {
            {
                let place = model + field::ActorModel_state;
                self.put_u32(place, self.u32(place) & ((!4096) as u32));
            };
            self.put_i32(
                data::rejectedEntries,
                self.i32(data::rejectedEntries).wrapping_add(1),
            );
            return -1;
        }
        {
            let place = model + field::ActorModel_state;
            self.put_u32(place, self.u32(place) & ((!0x4100) as u32));
        };
        {
            let place = model + field::ActorModel_state;
            self.put_u32(place, self.u32(place) | 256);
        };
        self.put_u16(
            (model + field::ActorModel_entry) + field::SceneEntry_options,
            options as u16,
        );
        self.put_u32(
            (model + field::ActorModel_entry) + field::SceneEntry_key,
            (((options & 0x7000) as i32).wrapping_shl(16)
                + ((self.u16(
                    data::modelDrawOrder
                        + (self.u16(model + field::ActorModel_resourceIndex) as i32) * 2,
                ) as i32)
                    * 4)) as u32,
        );
        self.queueSceneEntry(model + field::ActorModel_entry);
        self.put_u32(
            model + field::ActorModel_lastDrawFrame,
            self.u32(data::frameCounter),
        );
        1
    }
    pub(crate) fn releaseActorModel(&self, model: i32) {
        if self.i32(model + field::ActorModel_skeleton) != 0 {
            self.put_i32(model + field::ActorModel_skeleton, 0);
            self.put_i32(model + field::ActorModel_data, 0);
            if self.i32(model + field::ActorModel_joints) != 0 {
                self.gameFree(self.i32(model + field::ActorModel_joints));
                self.put_i32(model + field::ActorModel_joints, 0);
            }
        }
    }
    pub(crate) fn setSkeleton(&self, model: i32, set: i32) {
        self.put_u32((model + field::ActorModel_entry) + field::SceneEntry_key, 0);
        self.put_u16(
            (model + field::ActorModel_entry) + field::SceneEntry_flags,
            3,
        );
        self.put_i32(
            (model + field::ActorModel_entry) + field::SceneEntry_prev,
            0,
        );
        self.put_i32(
            (model + field::ActorModel_entry) + field::SceneEntry_next,
            -1,
        );
        self.put_i32(
            model + field::ActorModel_data,
            self.put_i32(model + field::ActorModel_skeleton, set),
        );
    }
    pub(crate) fn resetParts(&self, model: i32) {
        let mut i: i32 = 0;
        'cycle1: while i < 4 {
            self.put_i32((model + field::ActorModel_partState) + i * 4, 0);
            self.put_i32((model + field::ActorModel_activeParts) + i * 4, 0);
            i = i.wrapping_add(1);
        }
        self.put_i32(model + field::ActorModel_reserved8C, 0);
    }
    pub(crate) fn resetActorModel(
        &self,
        textureBase: i32,
        textureCount: u32,
        model: i32,
        set: i32,
        parameter: u32,
    ) {
        self.setSkeleton(model, set);
        self.put_i32(model + field::ActorModel_frame, 0);
        self.put_u32(model + field::ActorModel_state, 0);
        self.put_u16(model + field::ActorModel_resourceIndex, 2048);
        self.put_u16(model + field::ActorModel_detail, 0);
        self.put_f32(model + field::ActorModel_distance, 0.0f32);
        self.put_u32(model + field::ActorModel_parts, 0);
        self.put_u32(model + field::ActorModel_lastUpdateFrame, 0);
        self.put_u32(model + field::ActorModel_lastDrawFrame, 0);
        self.resetParts(model);
        self.resetSkeleton(
            self.i32(model + field::ActorModel_skeleton) + field::JointMatrices_links,
            self.i32(model + field::ActorModel_skeleton) + field::JointMatrices_offsets,
            self.u16(model + field::ActorModel_jointCount),
            self.i32(model + field::ActorModel_joints),
        );
        self.put_f32(model + field::ActorModel_distance, 10000.0f32);
    }
    pub(crate) fn initActorModel(&self, model: i32, set: i32, parameter: u32) {
        let mut i: i32 = 0;
        let mut color: i32 = 0;
        self.setSkeleton(model, set);
        self.relocateJointSet(set);
        self.put_i32(model + field::ActorModel_frame, 0);
        self.put_u32(model + field::ActorModel_state, 0);
        self.put_u32(model + field::ActorModel_flags, 0x80000000);
        self.put_u16(model + field::ActorModel_resourceIndex, 0);
        self.put_u16(model + field::ActorModel_detail, 0);
        self.put_f32(model + field::ActorModel_motionTime, 0.0f32);
        self.put_f32(model + field::ActorModel_motionLength, 0.0f32);
        self.put_f32(model + field::ActorModel_motionSpeed, 1.0f32);
        self.put_u32(model + field::ActorModel_parts, 0);
        self.put_f32(model + field::ActorModel_distance, 0.0f32);
        self.put_f32(model + field::ActorModel_lookYaw, 0.0f32);
        self.put_f32(model + field::ActorModel_lookPitch, 0.0f32);
        self.put_u16(model + field::ActorModel_hitStop, 0);
        self.put_u32(model + field::ActorModel_lastUpdateFrame, 0);
        self.put_u32(model + field::ActorModel_lastDrawFrame, 0);
        self.put_i16(model + field::ActorModel_mode, 0);
        self.put_f32(model + field::ActorModel_scale, 1.0f32);
        self.defaultVector((model + field::ActorModel_localBounds) + 0);
        self.defaultVector((model + field::ActorModel_localBounds) + 16);
        self.resetParts(model);
        self.defaultVector(model + field::ActorModel_position);
        self.defaultVector(model + field::ActorModel_rootPosition);
        self.zeroVector(model + field::ActorModel_rotation);
        self.zeroVector(model + field::ActorModel_rootRotation);
        self.defaultMatrix(model + field::ActorModel_transform);
        i = 0;
        'cycle1: while i < 4 {
            self.put_u16((model + field::ActorModel_params) + i * 2, 0);
            i = i.wrapping_add(1);
        }
        self.put_u16((model + field::ActorModel_params) + 4, 1);
        self.put_u16(model + field::ActorModel_param4, 0);
        self.defaultVector(model + field::ActorModel_reserved170);
        color = model + field::ActorModel_color;
        self.storeVector(color, data::actorWhite);
        self.put_i32(model + field::ActorModel_reserved2C, 0);
        self.put_i32(model + field::ActorModel_parentModel, 0);
        self.put_u16(model + field::ActorModel_parentJoint, 0);
        self.put_u16(model + field::ActorModel_parentMode, 0);
        if self.i32(model + field::ActorModel_textureBase) != -1 {
            self.put_i32(model + field::ActorModel_reserved24, 0);
            {
                let place = model + field::ActorModel_state;
                self.put_u32(place, self.u32(place) | 2);
            };
        } else {
            self.put_i32(model + field::ActorModel_reserved24, 0);
        }
        self.put_u16(model + field::ActorModel_jointCount, 27);
        self.put_i32(
            model + field::ActorModel_joints,
            self.gameAlloc((272 as u32).wrapping_mul(30) as i32, 0),
        );
        self.memset(
            self.i32(model + field::ActorModel_joints),
            0,
            (272 as u32).wrapping_mul(30),
        );
        self.initSkeleton(
            self.i32(model + field::ActorModel_skeleton) + field::JointMatrices_links,
            self.i32(model + field::ActorModel_skeleton) + field::JointMatrices_offsets,
            self.u16(model + field::ActorModel_jointCount),
            self.i32(model + field::ActorModel_joints),
        );
        self.defaultVector((model + field::ActorModel_localBounds) + 0);
        self.defaultVector((model + field::ActorModel_localBounds) + 16);
        self.put_f32(model + field::ActorModel_distance, 10000.0f32);
    }
}
