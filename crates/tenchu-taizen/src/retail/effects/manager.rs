use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resetEffects(&self) {
        let mut i: i32 = 0;
        self.memset(data::effects, 0, 0x22000);
        i = 0;
        'cycle1: while i < 128 {
            self.put_i32(data::effectSlots + i * 4, 0);
            self.put_i8((data::effects + i * 1088) + field::Effect_slot, i as i8);
            i = i.wrapping_add(1);
        }
        self.put_i32(data::lastEffect, 0);
        self.put_i32(data::activeEffects, 0);
    }
    pub(crate) fn stopEffectsById(&self, id: i32) {
        let mut i: i32 = 0;
        'cycle1: while i < 128 {
            if id == (self.u16((data::effects + i * 1088) + field::Effect_id) as i32) {
                self.releaseEffect(data::effects + i * 1088);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn startEffects(&self) -> i32 {
        let mut parent: i32 = 0;
        let mut task: i32 = self.createTask(
            data::updateEffectManager,
            0x4e1f,
            100,
            1,
            2,
            0x3334a0,
            data::cleanupEffectTask,
            data::cleanupEffectTask,
            0,
        );
        if task != 0 {
            self.put_i32(task + field::Task_alternate, data::resetEffectMatrix);
            self.put_i32(data::effectManager, task);
            self.put_i32(data::effectsStopping, 0);
            self.put_u32(data::stageExitFlags, 0);
            self.put_f32(
                self.i32(data::mapView) + field::ActorView_distance,
                450.0f32,
            );
            self.resetBurning();
            if (self.u16(data::stageState) as i32) == 12 {
                match self.i8(data::currentStage + field::MissionStage_mapMode) as i32 {
                    0 => {}
                    4 => {
                        self.spawnEffect(12, 14, 0, 0, 0, 0, 0, 0);
                        self.spawnEffect(12, 14, 0, 0, 0, 0, 0, 0);
                        parent = self.spawnEffect(12, 17, 0, 0, 0, 0, 0, 0);
                        self.spawnEffect(12, 18, 0, 0, parent, 4, 0, 0);
                    }
                    5 => {
                        self.spawnEffect(12, 14, 0, 0, 0, 0, 0, 0);
                        self.spawnEffect(12, 14, 0, 0, 0, 0, 0, 0);
                        self.spawnEffect(12, 15, 0, 0, 0, 0, 0, 0);
                    }
                    6 => {
                        self.spawnEffect(12, 14, 0, 0, 0, 0, 0, 0);
                        self.spawnEffect(12, 14, 0, 0, 0, 0, 0, 0);
                        self.spawnEffect(12, 16, 0, 0, 0, 0, 0, 0);
                    }
                    7 | 8 | 9 | 10 => {
                        self.spawnEffect(12, 14, 0, 0, 0, 0, 0, 0);
                        self.spawnEffect(12, 14, 0, 0, 0, 0, 0, 0);
                    }
                    12 => {
                        self.spawnEffect(12, 19, 0, 0, 0, 0, 0, 0);
                    }
                    _ => {}
                }
            }
            task = self.createTask(
                data::updateEffectGroup,
                0x4e20,
                64,
                0,
                2,
                0x3334a8,
                data::cleanupEffectTask,
                data::cleanupEffectTask,
                0,
            );
            self.put_i32(task + field::Task_alternate, data::drawEffectGroup);
            task = self.createTask(
                data::updateEffectGroup,
                0x59d8,
                64,
                0,
                2,
                0x3334b0,
                data::cleanupEffectTask,
                data::cleanupEffectTask,
                0,
            );
            self.put_i32(task + field::Task_alternate, data::drawEffectGroup);
            task = self.createTask(
                data::updateEffectGroup,
                0x61b2,
                64,
                0,
                2,
                0x3334b8,
                data::cleanupEffectTask,
                data::cleanupEffectTask,
                0,
            );
            self.put_i32(task + field::Task_alternate, data::drawEffectGroup);
            return 1;
        }
        0
    }
    pub(crate) fn stopEffects(&self) {
        self.put_i32(data::effectsStopping, 1);
    }
    pub(crate) fn updateEffectManager(&self, task: i32) {
        let locals = self.locals(64);
        let mut manager: i32 = 0;
        let identity = locals.at(0);
        let mut i: i32 = 0;
        let mut result: i32 = 0;
        let mut first: i32 = 0;
        let mut second: i32 = 0;
        let mut result2: i32 = 0;
        let mut source: i32 = 0;
        let mut result3: i32 = 0;
        let mut source2: i32 = 0;
        let mut result4: i32 = 0;
        let mut result5: i32 = 0;
        manager = task;
        self.memset(identity, 0, 64);
        self.put_f32(identity + 0, 1.0f32);
        self.put_f32(identity + 4, 0.0f32);
        self.put_f32(identity + 8, 0.0f32);
        self.put_f32(identity + 12, 0.0f32);
        self.put_f32(identity + 16, 0.0f32);
        self.put_f32(identity + 20, 1.0f32);
        self.put_f32(identity + 24, 0.0f32);
        self.put_f32(identity + 28, 0.0f32);
        self.put_f32(identity + 32, 0.0f32);
        self.put_f32(identity + 36, 0.0f32);
        self.put_f32(identity + 40, 1.0f32);
        self.put_f32(identity + 44, 0.0f32);
        self.put_f32(identity + 48, 0.0f32);
        self.put_f32(identity + 52, 0.0f32);
        self.put_f32(identity + 56, 0.0f32);
        self.put_f32(identity + 60, 1.0f32);
        if ((self.u32(data::stageExitFlags) & 1) != 0) || (self.i32(data::effectsStopping) != 0) {
            self.endTask(task);
            return;
        }
        self.put_f32(
            data::effectEye + field::Vec4_x,
            self.f32((self.i32(data::mapView) + field::ActorView_eye) + field::Vec4_x),
        );
        self.put_f32(
            data::effectEye + field::Vec4_y,
            -self.f32((self.i32(data::mapView) + field::ActorView_eye) + field::Vec4_y),
        );
        self.put_f32(
            data::effectEye + field::Vec4_z,
            -self.f32((self.i32(data::mapView) + field::ActorView_eye) + field::Vec4_z),
        );
        self.put_f32(data::effectEye + field::Vec4_w, 0.0f32);
        self.put_f32(
            data::effectFocus + field::Vec4_x,
            self.f32((self.i32(data::mapView) + field::ActorView_lookAt) + field::Vec4_x),
        );
        self.put_f32(
            data::effectFocus + field::Vec4_y,
            -self.f32((self.i32(data::mapView) + field::ActorView_lookAt) + field::Vec4_y),
        );
        self.put_f32(
            data::effectFocus + field::Vec4_z,
            -self.f32((self.i32(data::mapView) + field::ActorView_lookAt) + field::Vec4_z),
        );
        self.put_f32(data::effectFocus + field::Vec4_w, 0.0f32);
        'cycle1: loop {
            result = (data::billboard + field::Matrix_column) + 32;
            first = data::effectEye;
            second = data::effectFocus;
            self.subtractXYZ(result, first, second);
            if !(0 != 0) {
                break 'cycle1;
            }
        }
        'cycle2: loop {
            result2 = (data::billboard + field::Matrix_column) + 32;
            source = (data::billboard + field::Matrix_column) + 32;
            self.normalizeXYZ(result2, source);
            if !(0 != 0) {
                break 'cycle2;
            }
        }
        self.crossProduct(
            (data::billboard + field::Matrix_column) + 0,
            data::effectUp,
            (data::billboard + field::Matrix_column) + 32,
        );
        'cycle3: loop {
            result3 = (data::billboard + field::Matrix_column) + 0;
            source2 = (data::billboard + field::Matrix_column) + 0;
            self.normalizeXYZ(result3, source2);
            if !(0 != 0) {
                break 'cycle3;
            }
        }
        self.crossProduct(
            (data::billboard + field::Matrix_column) + 16,
            (data::billboard + field::Matrix_column) + 32,
            (data::billboard + field::Matrix_column) + 0,
        );
        self.put_f32(
            ((data::billboard + field::Matrix_column) + 0) + field::Vec4_w,
            self.put_f32(
                ((data::billboard + field::Matrix_column) + 16) + field::Vec4_w,
                self.put_f32(
                    ((data::billboard + field::Matrix_column) + 32) + field::Vec4_w,
                    self.put_f32(
                        ((data::billboard + field::Matrix_column) + 48) + field::Vec4_x,
                        self.put_f32(
                            ((data::billboard + field::Matrix_column) + 48) + field::Vec4_y,
                            self.put_f32(
                                ((data::billboard + field::Matrix_column) + 48) + field::Vec4_z,
                                0.0f32,
                            ),
                        ),
                    ),
                ),
            ),
        );
        self.put_f32(
            ((data::billboard + field::Matrix_column) + 48) + field::Vec4_w,
            1.0f32,
        );
        if self.i32(data::primaryPlayer) != 0 {
            self.jointPosition(
                data::effectPlayerPosition,
                self.i32(data::primaryPlayer) + field::Actor_model,
                0,
            );
            self.put_f32(
                data::effectPlayerPosition + field::Vec4_y,
                -self.f32(data::effectPlayerPosition + field::Vec4_y),
            );
            self.put_f32(
                data::effectPlayerPosition + field::Vec4_z,
                -self.f32(data::effectPlayerPosition + field::Vec4_z),
            );
        }
        'cycle4: loop {
            result4 = data::effectView;
            self.copyMatrix(result4, data::viewMatrix);
            if !(0 != 0) {
                break 'cycle4;
            }
        }
        'cycle5: loop {
            result5 = data::effectProjection;
            self.copyMatrix(result5, data::projectionMatrix);
            if !(0 != 0) {
                break 'cycle5;
            }
        }
        i = 0;
        'cycle6: while i < 8 {
            if self.i32((manager + field::EffectManager_cooldown) + i * 4) > 0 {
                {
                    let place = (manager + field::EffectManager_cooldown) + i * 4;
                    self.put_i32(place, self.i32(place).wrapping_sub(1));
                };
            }
            i = i.wrapping_add(1);
        }
        self.checkBurning();
        self.sceGuSetMatrix(2, identity);
    }
    pub(crate) fn resetEffectMatrix(&self, task: i32) {
        let locals = self.locals(64);
        let identity = locals.at(0);
        self.memset(identity, 0, 64);
        self.put_f32(identity + 0, 1.0f32);
        self.put_f32(identity + 4, 0.0f32);
        self.put_f32(identity + 8, 0.0f32);
        self.put_f32(identity + 12, 0.0f32);
        self.put_f32(identity + 16, 0.0f32);
        self.put_f32(identity + 20, 1.0f32);
        self.put_f32(identity + 24, 0.0f32);
        self.put_f32(identity + 28, 0.0f32);
        self.put_f32(identity + 32, 0.0f32);
        self.put_f32(identity + 36, 0.0f32);
        self.put_f32(identity + 40, 1.0f32);
        self.put_f32(identity + 44, 0.0f32);
        self.put_f32(identity + 48, 0.0f32);
        self.put_f32(identity + 52, 0.0f32);
        self.put_f32(identity + 56, 0.0f32);
        self.put_f32(identity + 60, 1.0f32);
        self.sceGuSetMatrix(2, identity);
    }
    pub(crate) fn updateEffectGroup(&self, task: i32) {
        let mut i: i32 = 0;
        let group: i32 = task;
        let mut slot: i32 = self.i32(data::lastEffect);
        if ((self.u32(data::stageExitFlags) & 1) != 0) || (self.i32(data::effectsStopping) != 0) {
            self.endTask(task);
            return;
        }
        i = 0;
        'cycle1: while i < 128 {
            slot = (slot + 1) & (128 - 1);
            if (self.i32(data::effectSlots + slot * 4) != 0)
                && ((self.i16(group + field::Task_priority) as i32)
                    == (self.i16((data::effects + slot * 1088) + field::Effect_priority) as i32))
            {
                self.updateEffect(data::effects + slot * 1088);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn drawEffectGroup(&self, task: i32) {
        let mut slot: i32 = self.i32(data::lastEffect);
        let mut i: i32 = 0;
        'cycle1: while i < 128 {
            slot = (slot + 1) & (128 - 1);
            if (self.i32(data::effectSlots + slot * 4) != 0)
                && ((self.i16(task + field::Task_priority) as i32)
                    == (self.i16((data::effects + slot * 1088) + field::Effect_priority) as i32))
            {
                self.drawEffect(data::effects + slot * 1088);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn cleanupEffectTask(&self, task: i32) -> i32 {
        self.endTask(task);
        1
    }
    pub(crate) fn reserveEffect(&self) -> i32 {
        let mut i: i32 = 0;
        'cycle1: while i < 128 {
            self.put_i32(
                data::lastEffect,
                (self.i32(data::lastEffect) + 1) & (128 - 1),
            );
            if !(self.i32(data::effectSlots + self.i32(data::lastEffect) * 4) != 0) {
                self.put_i32(data::effectSlots + self.i32(data::lastEffect) * 4, 1);
                self.put_i32(
                    data::activeEffects,
                    self.i32(data::activeEffects).wrapping_add(1),
                );
                return data::effects + self.i32(data::lastEffect) * 1088;
            }
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn spawnEffect(
        &self,
        id: i32,
        type_: i32,
        position: i32,
        rotation: i32,
        owner: i32,
        attachment: i32,
        joint: i32,
        mut priority: i32,
    ) -> i32 {
        let mut i: i32 = 0;
        let settings: i32 = data::effectTypes + type_ * 184;
        let effect: i32 = self.reserveEffect();
        if !(effect != 0) {
            return 0;
        }
        if !(priority != 0) {
            priority = 0x59d8;
        }
        if position != 0 {
            self.storeVector(effect + field::Effect_position, position);
        } else {
            self.zeroVector(effect + field::Effect_position);
        }
        if rotation != 0 {
            self.storeVector(effect + field::Effect_rotation, rotation);
        } else {
            self.zeroVector(effect + field::Effect_rotation);
        }
        self.put_i32(effect + field::Effect_owner, owner);
        self.put_u16(effect + field::Effect_id, id as u16);
        self.put_u16(effect + field::Effect_type, type_ as u16);
        self.put_i16(
            effect + field::Effect_duration,
            self.i16(settings + field::EffectType_duration),
        );
        self.put_i8(effect + field::Effect_attachment, attachment as i8);
        self.put_i8(effect + field::Effect_joint, joint as i8);
        self.put_i16(effect + field::Effect_priority, priority as i16);
        if ((self.i8(effect + field::Effect_attachment) as i32) == 1)
            && (self.i32(effect + field::Effect_owner) != 0)
        {
            self.saveAction(
                effect + field::Effect_action,
                self.i32(effect + field::Effect_owner),
            );
        }
        i = 0;
        'cycle1: while i < (self.u8(settings + field::EffectType_count) as i32) {
            self.put_i16(
                ((effect + field::Effect_particles) + i * 128) + field::Particle_age,
                (-self.effectRandom(
                    self.i16(settings + field::EffectType_minDelay) as f32,
                    self.i16(settings + field::EffectType_maxDelay) as f32,
                )) as i16,
            );
            self.put_i16(
                ((effect + field::Effect_particles) + i * 128) + field::Particle_life,
                0,
            );
            if (self.i16(((effect + field::Effect_particles) + i * 128) + field::Particle_age)
                as i32)
                >= 0
            {
                self.initParticle(effect, i);
            }
            i = i.wrapping_add(1);
        }
        effect
    }
}
