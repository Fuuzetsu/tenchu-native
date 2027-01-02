use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn archiveClip(&self, archive: i32, clip: i32) -> i32 {
        self.i32(archive + clip * 4)
    }
    pub(crate) fn selectModelClip(&self, model: i32, bank: i32, clip: u32) {
        if self.i32((data::modelResources + bank * 340) + field::ModelResource_motions) != 0 {
            self.selectArchiveClip(model, self.getModelData(bank), clip);
            self.put_i32(model + field::ActorModel_clipStarted, 1);
            return;
        }
        {
            let place = model + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) | 0x80000000);
        };
        self.sampleCurrentClip(model);
        self.put_i32(model + field::ActorModel_clipStarted, 1);
    }
    pub(crate) fn selectArchiveClip(&self, model: i32, archive: i32, clip: u32) {
        let mut motion: i32 = 0;
        if clip > ((self.i32(archive + field::ModelArchive_count) + 2) as u32) {
            {
                let place = model + field::ActorModel_flags;
                self.put_u32(place, self.u32(place) | 0x80000000);
            };
            self.sampleCurrentClip(model);
            self.put_i32(model + field::ActorModel_clipStarted, 1);
            return;
        }
        if clip < 2 {
            {
                let place = model + field::ActorModel_flags;
                self.put_u32(place, self.u32(place) | 0x80000000);
            };
            self.sampleCurrentClip(model);
            self.put_i32(model + field::ActorModel_clipStarted, 1);
        } else {
            motion = self.archiveClip(archive, clip as i32);
            {
                let place = model + field::ActorModel_flags;
                self.put_u32(place, self.u32(place) & !0x80000004);
            };
            self.put_f32(model + field::ActorModel_motionTime, 0.0f32);
            self.put_i32(model + field::ActorModel_frame, -1);
            self.put_i32(model + field::ActorModel_clip, motion);
            self.put_u32(model + field::ActorModel_sampleIndex, 0);
            self.put_f32(
                model + field::ActorModel_motionLength,
                ((self.u16(self.i32(model + field::ActorModel_clip) + field::MotionClip_frameFlags)
                    as i32)
                    & 0x7ffe) as f32,
            );
            self.evaluateMotion(model, 1);
            self.put_i32(model + field::ActorModel_clipStarted, 1);
            self.put_i32(model + field::ActorModel_frame, 0);
            self.put_f32(model + field::ActorModel_motionTime, 0.0f32);
        }
    }
    pub(crate) fn unpackPosition(&self, out: i32, sample: i32) {
        self.put_f32(
            out + field::Vec4_x,
            0.03125f32 * ((self.i16(sample + field::MotionSample_x) as i32) as f32),
        );
        self.put_f32(
            out + field::Vec4_y,
            0.03125f32 * ((self.i16(sample + field::MotionSample_y) as i32) as f32),
        );
        self.put_f32(
            out + field::Vec4_z,
            0.03125f32 * ((self.i16(sample + field::MotionSample_z) as i32) as f32),
        );
        self.put_f32(out + field::Vec4_w, 1.0f32);
    }
    pub(crate) fn midpoint(&self, out: i32, a: i32, b: i32) {
        let left: i32 = a;
        let right: i32 = b;
        let half: f32 = 0.5f32;
        self.write3(out, (self.vec3(left) + self.vec3(right)) * half);
    }
    pub(crate) fn sampleMotionPosition(
        &self,
        out: i32,
        bank: i32,
        model: i32,
        clip: i32,
        mut frame: i32,
    ) -> i32 {
        let locals = self.locals(32);
        let mut last: i32 = 0;
        let mut ended: i32 = 0;
        let mut archive: i32 = 0;
        let mut sample: i32 = 0;
        let mut offset: i32 = 0;
        let mut base: i32 = 0;
        let a = locals.at(0);
        let b = locals.at(16);
        let mut next: i32 = 0;
        ended = 0;
        archive = self.getModelData(bank);
        if !(archive != 0) {
            self.defaultVector(out);
            return 1;
        }
        last = (self.u16(self.archiveClip(archive, clip) + field::MotionClip_frameFlags) as i32)
            & 0x7ffe;
        if frame >= last {
            ended = 1;
            frame = last;
        }
        offset = (((frame as i32).wrapping_shr(1)
            * ((self.u16(model + field::ActorModel_jointCount) as i32) - 1))
            as u32)
            .wrapping_mul(8) as i32;
        base = self.i32(archive + clip * 4) + field::MotionClip_samples;
        sample = base + offset;
        {
            let prior_value = sample;
            sample = prior_value.wrapping_add(8);
        };
        if ((frame & 1) != 0) && !(ended != 0) {
            self.defaultVector(a);
            self.defaultVector(b);
            next = sample + ((self.u16(model + field::ActorModel_jointCount) as i32) - 1) * 8;
            self.unpackPosition(a, sample);
            self.unpackPosition(b, next);
            self.midpoint(out, a, b);
        } else {
            self.unpackPosition(out, sample);
        }
        ended
    }
    pub(crate) fn sampleCurrentClip(&self, model: i32) {
        self.evaluateMotion(model, 0);
    }
    pub(crate) fn selectBlendClip(&self, model: i32, bank: i32, mut clip: u32, frames: i32) -> i32 {
        let mut archive: i32 = 0;
        if clip <= 1 {
            {
                let place = model + field::ActorModel_flags;
                self.put_u32(place, self.u32(place) | 0x80000000);
            };
            return 0;
        }
        if !({
            archive = self.getModelData(bank);
            archive
        } != 0)
        {
            return 0;
        }
        clip = self.i32(
            (archive + field::ModelArchive_entries) + ((clip as u32).wrapping_sub(2) as i32) * 4,
        ) as u32;
        self.put_i32(model + field::ActorModel_clip, clip as i32);
        self.beginJointBlend(model, frames)
    }
    pub(crate) fn advanceJointBlend(&self, model: i32) -> i32 {
        self.updateJointBlend(model)
    }
}
