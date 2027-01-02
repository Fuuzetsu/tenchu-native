use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn aimThrownItem(&self, item: i32, direction: i32, yaw: f32) {
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        if self.isPlayer(owner) != 0 {
            if self.usesViewAim(owner) != 0 {
                self.itemViewTarget(item, direction, 1000.0f32);
                self.subtractPosition(
                    direction,
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                );
                self.put_f32(direction + field::Vec4_w, 0.0f32);
                self.normalizeInPlace(direction);
                return;
            }
        } else if self.i32(owner + field::Actor_target) != 0 {
            self.aimAtActor(item, item + field::HeldObject_slowVelocity);
        }
        self.put_f32(direction + field::Vec4_x, -self.angleSin(yaw) * 2.0f32);
        self.put_f32(direction + field::Vec4_z, -self.angleCos(yaw) * 2.0f32);
        self.put_f32(
            direction + field::Vec4_y,
            self.put_f32(direction + field::Vec4_w, 0.0f32),
        );
        self.normalizeInPlace(direction);
    }
    pub(crate) fn itemSpeedMultiplier(&self, owner: i32) -> f32 {
        let mut multiplier: f32 = 1.0f32;
        if (owner != 0) && (((self.u16(owner + field::Actor_modifiers) as i32) & 64) != 0) {
            multiplier = multiplier * 1.5f32;
        }
        multiplier
    }
    pub(crate) fn traceViewAim(&self, view: i32, target: i32, distance: i32) -> i32 {
        let locals = self.locals(288);
        let hit = locals.at(0);
        let displacement = locals.at(240);
        let step = locals.at(256);
        let start = locals.at(272);
        let mut p: i32 = 0;
        let mut length: f32 = 0.0f32;
        let mut blocked: i32 = 0;
        self.defaultVector(displacement);
        self.defaultVector(step);
        self.defaultVector(start);
        p = step;
        self.subtractVector(
            p,
            view + field::ActorView_lookAt,
            view + field::ActorView_eye,
        );
        self.normalizeInPlace(step);
        length = self.f32(data::terrainCellSize);
        self.scaleVectorXYZ(step, length);
        self.zeroVector(displacement);
        p = start;
        self.storeVector(p, view + field::ActorView_lookAt);
        'cycle1: while self.f32(distance) > 0.0f32 {
            p = displacement;
            self.addXYZ(p, p, step);
            self.addVector(target, start, displacement);
            {
                let place = distance;
                self.put_f32(place, self.f32(place) - self.f32(data::terrainCellSize));
            };
        }
        if (self.traceTerrain(start, displacement, hit, 0x60000, 0, 0) != 0)
            && (self.i16(hit + field::TerrainHit_count) != 0)
        {
            self.put_f32(
                target + field::Vec4_x,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_x),
            );
            self.put_f32(
                target + field::Vec4_y,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
            );
            self.put_f32(
                target + field::Vec4_z,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_z),
            );
            self.put_f32(distance, self.f32(hit + field::TerrainHit_distance));
            blocked = 1;
        }
        blocked
    }
    pub(crate) fn itemViewTarget(&self, item: i32, target: i32, distance: f32) {
        let locals = self.locals(16);
        let mut view: i32 = 0;
        let range = locals.at(0);
        view = self.i32(
            self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                + field::Actor_view,
        );
        self.put_f32(range, distance);
        self.traceViewAim(view, target, range);
    }
    pub(crate) fn usesViewAim(&self, actor: i32) -> i32 {
        ((((self.i16(actor + field::Actor_stance) as i32) == 40)
            || ((self.i16(actor + field::Actor_stance) as i32) == 41))
            || ((self.i16(actor + field::Actor_stance) as i32) == 37)) as i32
    }
    pub(crate) fn aimItem(&self, item: i32, direction: i32, mut maxPitch: f32, mut maxYaw: f32) {
        let locals = self.locals(96);
        let aim = locals.at(0);
        let point = locals.at(64);
        let forward = locals.at(80);
        let mut owner: i32 = 0;
        let mut target: i32 = 0;
        let mut yaw: f32 = 0.0f32;
        let mut pitch: f32 = 0.0f32;
        self.memset(forward, 0, 16);
        self.put_f32(forward + 0, 0.0f32);
        self.put_f32(forward + 4, 0.0f32);
        self.put_f32(forward + 8, -1.0f32);
        self.put_f32(forward + 12, 0.0f32);
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        target = self.i32(owner + field::Actor_target);
        if !(target != 0) {
            self.flatItemDirection(
                direction,
                self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
            );
            return;
        }
        self.jointPosition(point, target + field::Actor_model, 20);
        self.subtractVector(
            direction,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            point,
        );
        yaw = self.relativeBearing(
            self.f32(direction + field::Vec4_x),
            self.f32(direction + field::Vec4_z),
            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
        );
        if (yaw as f32).abs() > maxYaw {
            if yaw < 0.0f32 {
                maxYaw = -maxYaw;
            }
            yaw = maxYaw;
        }
        pitch = self.bearing(
            -self.f32(direction + field::Vec4_y),
            self.squareRoot(
                (self.f32(direction + field::Vec4_x) * self.f32(direction + field::Vec4_x))
                    + (self.f32(direction + field::Vec4_z) * self.f32(direction + field::Vec4_z)),
            ),
        );
        if (pitch as f32).abs() > maxPitch {
            if pitch < 0.0f32 {
                maxPitch = -maxPitch;
            }
            pitch = maxPitch;
        }
        self.rotateMatrixX(aim, data::identityMatrix, pitch);
        self.rotateMatrixY(aim, aim, yaw);
        self.rotateMatrixY(
            aim,
            aim,
            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
        );
        self.loadTransform(aim);
        self.transformVector(direction, forward);
    }
    pub(crate) fn aimAtActor(&self, item: i32, direction: i32) {
        self.aimItem(
            item,
            direction,
            3.1415927410125732f32 / 3.0f32,
            2.0f32 * 0.01745329238474369f32,
        );
    }
    pub(crate) fn aimItemVelocity(&self, item: i32, target: i32, speed: f32) {
        let mut velocity: f32 = 0.0f32;
        let mut p: i32 = 0;
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        let distance: f32 = 1000.0f32;
        if (self.isPlayer(owner) != 0) && (self.usesViewAim(owner) != 0) {
            self.itemViewTarget(item, target, 1000.0f32);
            p = item + field::HeldObject_slowVelocity;
            self.subtractXYZ(
                p,
                target,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            );
            self.put_f32(
                (item + field::HeldObject_slowVelocity) + field::Vec4_w,
                0.0f32,
            );
            self.normalizeInPlace(item + field::HeldObject_slowVelocity);
        } else {
            if !(self.isPlayer(owner) != 0) && (self.i32(owner + field::Actor_target) != 0) {
                self.aimAtActor(item, item + field::HeldObject_slowVelocity);
            } else {
                self.put_f32(
                    (item + field::HeldObject_slowVelocity) + field::Vec4_x,
                    -self.angleSin(self.f32(
                        ((owner + field::Actor_model) + field::ActorModel_rotation) + field::Vec4_y,
                    )) * 8.0f32,
                );
                self.put_f32(
                    (item + field::HeldObject_slowVelocity) + field::Vec4_z,
                    -self.angleCos(self.f32(
                        ((owner + field::Actor_model) + field::ActorModel_rotation) + field::Vec4_y,
                    )) * 8.0f32,
                );
                self.put_f32(
                    (item + field::HeldObject_slowVelocity) + field::Vec4_y,
                    1.0f32,
                );
                self.put_f32(
                    (item + field::HeldObject_slowVelocity) + field::Vec4_w,
                    0.0f32,
                );
            }
            p = item + field::HeldObject_slowVelocity;
            self.normalizeXYZ(p, item + field::HeldObject_slowVelocity);
            p = item + field::HeldObject_velocity;
            self.scaleXYZ(p, distance, item + field::HeldObject_slowVelocity);
            self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
            p = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
            self.addXYZ(target, p, item + field::HeldObject_velocity);
        }
        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
        self.normalizeInPlace(item + field::HeldObject_slowVelocity);
        velocity = speed
            * self.itemSpeedMultiplier(
                self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner),
            );
        p = item + field::HeldObject_velocity;
        self.scaleXYZ(p, velocity, item + field::HeldObject_slowVelocity);
    }
    pub(crate) fn chooseShotDirection(&self, item: i32, target: i32, project: i32) {
        let mut direction: i32 = 0;
        let mut p: i32 = 0;
        let mut direction2: i32 = 0;
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        if (self.isPlayer(owner) != 0) && (self.usesViewAim(owner) != 0) {
            self.itemViewTarget(item, target, 1000.0f32);
            direction = item + field::HeldObject_slowVelocity;
            self.subtractXYZ(
                direction,
                target,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            );
            self.put_f32(
                (item + field::HeldObject_slowVelocity) + field::Vec4_w,
                0.0f32,
            );
            self.normalizeInPlace(item + field::HeldObject_slowVelocity);
        } else {
            if !(self.isPlayer(owner) != 0) && (self.i32(owner + field::Actor_target) != 0) {
                self.aimAtActor(item, item + field::HeldObject_slowVelocity);
            } else {
                self.flatItemDirection(
                    item + field::HeldObject_slowVelocity,
                    self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                );
            }
            if project != 0 {
                self.normalizeInPlace(item + field::HeldObject_slowVelocity);
                p = item + field::HeldObject_velocity;
                direction2 = item + field::HeldObject_slowVelocity;
                self.scaleXYZ(p, 1000.0f32, direction2);
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                direction2 = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                self.addXYZ(target, direction2, item + field::HeldObject_velocity);
            }
        }
    }
    pub(crate) fn aimFlyingItem(&self, item: i32, target: i32) {
        let mut p: i32 = 0;
        let mut speed: f32 = 0.0f32;
        self.chooseShotDirection(item, target, 1);
        self.put_f32(
            (item + field::HeldObject_slowVelocity) + field::Vec4_w,
            0.0f32,
        );
        self.normalizeInPlace(item + field::HeldObject_slowVelocity);
        speed = 24.0f32
            * self.itemSpeedMultiplier(
                self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner),
            );
        p = item + field::HeldObject_velocity;
        self.scaleXYZ(p, speed, item + field::HeldObject_slowVelocity);
    }
    pub(crate) fn aimItem10055(&self, item: i32, target: i32) {
        let mut p: i32 = 0;
        let mut speed: f32 = 0.0f32;
        self.chooseShotDirection(item, target, 0);
        p = item + field::HeldObject_slowVelocity;
        self.scaleXYZ(target, 600.0f32, p);
        self.put_f32(
            (item + field::HeldObject_slowVelocity) + field::Vec4_w,
            0.0f32,
        );
        self.normalizeInPlace(item + field::HeldObject_slowVelocity);
        speed = 32.0f32
            * self.itemSpeedMultiplier(
                self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner),
            );
        p = item + field::HeldObject_velocity;
        self.scaleXYZ(p, speed, item + field::HeldObject_slowVelocity);
    }
    pub(crate) fn flatItemDirection(&self, direction: i32, yaw: f32) {
        self.put_f32(direction + field::Vec4_x, -self.angleSin(yaw) * 2.0f32);
        self.put_f32(direction + field::Vec4_z, -self.angleCos(yaw) * 2.0f32);
        self.put_f32(
            direction + field::Vec4_y,
            self.put_f32(direction + field::Vec4_w, 0.0f32),
        );
        self.normalizeInPlace(direction);
    }
}
