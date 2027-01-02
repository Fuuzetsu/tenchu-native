use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn copyCollisionPose(&self, model: i32, actor: i32) {
        let mut out: i32 = model + field::ActorModel_position;
        self.storeVector(out, (actor + 80) + field::Actor_collisionCenter);
        out = model + field::ActorModel_rotation;
        self.storeVector(out, actor + field::Actor_collisionRotation);
    }
    pub(crate) fn startClip(&self, model: i32, bank: i32, clip: u32, actor: i32) {
        {
            let place = model + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) & ((!64) as u32));
        };
        self.copyCollisionPose(model, actor);
        self.selectModelClip(model, bank, clip);
    }
    pub(crate) fn startAirClip(
        &self,
        model: i32,
        bank: i32,
        clip: u32,
        actor: i32,
        joint: i32,
        adjust: i32,
    ) {
        let locals = self.locals(48);
        let point = locals.at(0);
        let before = locals.at(16);
        let after = locals.at(32);
        let mut p: i32 = 0;
        let mut height: f32 = 0.0f32;
        let mut ground: f32 = 0.0f32;
        let mut origin: i32 = 0;
        self.defaultVector(before);
        self.defaultVector(after);
        {
            let place = model + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) & ((!64) as u32));
        };
        self.jointPosition(before, model, joint);
        p = model + field::ActorModel_rotation;
        self.storeVector(p, actor + field::Actor_collisionRotation);
        p = model + field::ActorModel_position;
        self.storeVector(p, (actor + 80) + field::Actor_collisionCenter);
        self.selectModelClip(model, bank, clip);
        self.jointPosition(after, model, joint);
        height = self.f32(before + field::Vec4_y) - self.f32(after + field::Vec4_y);
        if adjust != 0 {
            origin = point;
            self.storeVector(origin, (actor + 80) + field::Actor_collisionCenter);
            {
                let place = point + field::Vec4_y;
                self.put_f32(place, self.f32(place) - 5.0f32);
            };
            ground = self.terrainHeight(point, 0, 0x20000, 0);
            if ground
                < (height + self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y))
            {
                height = ground
                    - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y);
            }
        }
        {
            let place = (model + field::ActorModel_position) + field::Vec4_y;
            self.put_f32(place, self.f32(place) + height);
        };
        {
            let place = (model + field::ActorModel_rootPosition) + field::Vec4_y;
            self.put_f32(place, self.f32(place) + height);
        };
        {
            let place = (((model + field::ActorModel_transform) + field::Matrix_column) + 48)
                + field::Vec4_y;
            self.put_f32(place, self.f32(place) + height);
        };
        {
            let place = ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y;
            self.put_f32(place, self.f32(place) + height);
        };
        self.updateRootJoints(model);
    }
    pub(crate) fn blendClip(&self, model: i32, bank: i32, clip: u32, frames: i32, actor: i32) {
        {
            let place = model + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) | 64);
        };
        self.copyCollisionPose(model, actor);
        self.resetRootPose(model);
        self.setModelTransform(model);
        self.updateRootJoints(model);
        self.selectBlendClip(model, bank, clip, frames);
        {
            let place = model + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) & !0x80000004);
        };
        self.put_f32(model + field::ActorModel_motionTime, 0.0f32);
        self.put_i32(model + field::ActorModel_frame, -1);
        self.put_u32(model + field::ActorModel_sampleIndex, 0);
        self.put_f32(
            model + field::ActorModel_motionLength,
            ((self.u16(self.i32(model + field::ActorModel_clip) + field::MotionClip_frameFlags)
                as i32)
                & 0x7ffe) as f32,
        );
    }
    pub(crate) fn flagActiveParts(&self, model: i32) {
        let mut i: i32 = 0;
        let mut part: i32 = 0;
        if (self.u32(model + field::ActorModel_parts) & 4096) != 0 {
            i = 0;
            'cycle1: while i < 4 {
                part = self.i32((model + field::ActorModel_activeParts) + i * 4);
                if (part != 0)
                    && (self.i32(
                        ((data::modelResources
                            + (self.u16(model + field::ActorModel_resourceIndex) as i32) * 340)
                            + field::ModelResource_partSlots)
                            + i * 4,
                    ) != -1)
                {
                    {
                        let place = part + field::ModelPart_flags;
                        self.put_i16(place, ((self.i16(place) as i32) | 6) as i16);
                    };
                }
                i = i.wrapping_add(1);
            }
        }
    }
}
