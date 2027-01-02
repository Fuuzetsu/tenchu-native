use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn inHookReach(&self, item: i32, point: i32) -> i32 {
        let locals = self.locals(16);
        let mut owner: i32 = 0;
        let delta = locals.at(0);
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        self.defaultVector(delta);
        if !(owner != 0) {
            return 0;
        }
        self.jointPosition(delta, owner + field::Actor_model, 9);
        self.subtractVector(delta, point, delta);
        (self.squareRoot(self.lengthSquaredXYZ(delta)) <= 1070.0f32) as i32
    }
    pub(crate) fn traceHook(&self, item: i32, target: i32, tags: i32, delta: i32) -> i32 {
        let locals = self.locals(288);
        let hit = locals.at(0);
        let start = locals.at(240);
        let step = locals.at(256);
        let point = locals.at(272);
        let mut p: i32 = 0;
        let mut cells: f32 = 0.0f32;
        let mut found: i32 = 0;
        self.defaultVector(start);
        self.defaultVector(step);
        self.defaultVector(point);
        cells = 1070.0f32 / self.f32(data::terrainCellSize);
        self.put_f32(
            step + field::Vec4_x,
            self.f32(delta + field::Vec4_x) / cells,
        );
        self.put_f32(
            step + field::Vec4_y,
            self.f32(delta + field::Vec4_y) / cells,
        );
        self.put_f32(
            step + field::Vec4_z,
            self.f32(delta + field::Vec4_z) / cells,
        );
        p = start;
        self.storeVector(
            p,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
        );
        self.subtractVector(
            delta,
            target,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
        );
        if self.traceTerrain(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            delta,
            hit,
            0x60000,
            0,
            0,
        ) != 0
        {
            if self.i16(hit + field::TerrainHit_count) != 0 {
                if self.inHookReach(item, hit + field::TerrainHit_point) != 0 {
                    self.put_i16(
                        tags,
                        self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) as i16,
                    );
                    self.storeVector(target, hit + field::TerrainHit_point);
                    if !((self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 8)
                        != 0)
                    {
                        found = 1;
                    } else {
                        found = 0
                    }
                }
            } else if (self.i16(hit + field::TerrainHit_otherCount) != 0)
                && (self.f32(hit + field::TerrainHit_otherDistance).abs() < 30.0f32)
            {
                if self.inHookReach(item, hit + field::TerrainHit_otherPoint) != 0 {
                    self.put_i16(
                        tags,
                        self.u32((hit + field::TerrainHit_otherFace) + field::TerrainFace_tags)
                            as i16,
                    );
                    self.storeVector(target, hit + field::TerrainHit_otherPoint);
                    if !((self.u32((hit + field::TerrainHit_otherFace) + field::TerrainFace_tags)
                        & 8)
                        != 0)
                    {
                        found = 1;
                    } else {
                        found = 0
                    }
                }
            }
        }
        found
    }
    pub(crate) fn aimHook(&self, item: i32, target: i32, tags: i32) -> i32 {
        let locals = self.locals(32);
        let delta = locals.at(0);
        let direction = locals.at(16);
        let mut view: i32 = 0;
        let mut out: i32 = 0;
        let mut p: i32 = 0;
        self.defaultVector(delta);
        self.defaultVector(direction);
        view = self.i32(
            self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                + field::Actor_view,
        );
        p = direction;
        self.subtractVector(
            p,
            view + field::ActorView_lookAt,
            view + field::ActorView_eye,
        );
        self.put_f32(direction + field::Vec4_w, 0.0f32);
        self.normalizeInPlace(direction);
        out = delta;
        p = direction;
        self.scaleXYZ(out, 1070.0f32, p);
        p = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
        self.storeVector(p, view + field::ActorView_lookAt);
        p = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
        self.addXYZ(target, p, delta);
        self.traceHook(item, target, tags, delta)
    }
    pub(crate) fn checkHookPath(&self, item: i32, target: i32, tags: i32, origin: i32) -> i32 {
        let locals = self.locals(16);
        let delta = locals.at(0);
        self.subtractXYZ(delta, target, origin);
        self.put_f32(delta + field::Vec4_w, 0.0f32);
        self.storeVector(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            origin,
        );
        self.traceHook(item, target, tags, delta)
    }
    pub(crate) fn lostHookOwner(&self, item: i32) -> i32 {
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        if (self.i16(item + field::HeldObject_parameter) as i32)
            != self.i32(owner + field::Actor_action)
        {
            self.markItemForRemoval(item);
            return 1;
        }
        0
    }
    pub(crate) fn updateAttachedHook(&self, item: i32) {
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        if self.lostHookOwner(item) != 0 {
            return;
        }
        if ((self.u64(owner + field::Actor_actionFlags) & 128) != 0)
            || ((self.u64(owner + field::Actor_actionFlags) & 0x200000000000) != 0)
        {
            self.drawItem(item);
            self.drawAttachedLine(item);
            return;
        } else {
            self.markItemForRemoval(item);
        }
    }
    pub(crate) fn monitorHookOwner(&self, item: i32) {
        if self.lostHookOwner(item) != 0 {
            return;
        }
    }
    pub(crate) fn drawReturningHook(&self, task: i32) {
        let item: i32 = task;
        self.drawItem(item);
        self.drawRetractingLine(item);
    }
    pub(crate) fn drawLineShot(&self, task: i32) {
        let item: i32 = task;
        self.drawItem(item);
        self.drawShotLine(item);
    }
    pub(crate) fn drawHook(&self, item: i32) {
        self.drawItem(item);
        match self.i8(item + field::HeldObject_lineMode) as i32 {
            0 => {
                self.drawStraightHookLine(item);
            }
            1 | 2 | 3 => {
                self.drawSlackHookLine(item);
            }
            _ => {}
        }
    }
    pub(crate) fn tightenHook(&self, item: i32) {
        if self.lostHookOwner(item) != 0 {
            return;
        }
        if self.f32(item + field::HeldObject_lineVerticalAccel) <= 0.0f32 {
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 0x4000);
            };
            self.setItemAction(item, data::updateAttachedHook);
            self.put_i32(item + field::HeldObject_drawLine, data::drawAttachedLine);
        }
        let mut choice1 = self.i8(item + field::HeldObject_lineMode) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = item + field::HeldObject_lineSideAccel;
                        self.put_f32(place, self.f32(place) - 1.2000000476837158f32);
                    };
                    {
                        let place = item + field::HeldObject_lineVerticalAccel;
                        self.put_f32(place, self.f32(place) - 0.6000000238418579f32);
                    };
                    break 'cases1;
                }
                1 => {
                    self.put_f32(item + field::HeldObject_drag, 0.23999999463558197f32);
                    self.put_f32(item + field::HeldObject_gravity, 0.10000000149011612f32);
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    {
                        let place = item + field::HeldObject_lineSideAccel;
                        self.put_f32(place, self.f32(place) - 0.009999999776482582f32);
                    };
                    {
                        let place = item + field::HeldObject_lineVerticalAccel;
                        self.put_f32(place, self.f32(place) - 0.029999999329447746f32);
                    };
                    break 'cases1;
                }
                3 => {
                    {
                        let place = item + field::HeldObject_lineSideAccel;
                        self.put_f32(place, self.f32(place) - 0.009999999776482582f32);
                    };
                    {
                        let place = item + field::HeldObject_lineVerticalAccel;
                        self.put_f32(place, self.f32(place) - 0.20000000298023224f32);
                    };
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.drawHook(item);
    }
    pub(crate) fn flyHook(&self, item: i32) {
        let locals = self.locals(16);
        let direction = locals.at(0);
        let mut out: i32 = 0;
        let mut step: i32 = 0;
        let mut p: i32 = 0;
        let mut side: f32 = 0.0f32;
        let mut change: f32 = 0.0f32;
        self.defaultVector(direction);
        if self.lostHookOwner(item) != 0 {
            return;
        }
        p = (item + 592) + field::HeldObject_hookPosition;
        self.addXYZ(p, p, (item + 592) + field::HeldObject_hookStep);
        self.put_f32(
            ((item + 592) + field::HeldObject_hookPosition) + field::Vec4_w,
            1.0f32,
        );
        self.setItemPosition(
            item + field::HeldObject_model,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            item,
        );
        if self.f32(((item + 592) + field::HeldObject_hookTarget) + field::Vec4_y)
            > self.f32(((item + 592) + field::HeldObject_hookOrigin) + field::Vec4_y)
        {
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 1024);
            };
            self.markItemForRemoval(item);
            return;
        }
        if self
            .f32((((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_y)
            <= self.f32(((item + 592) + field::HeldObject_hookTarget) + field::Vec4_y)
        {
            self.setItemAction(item, data::tightenHook);
            self.put_i32(
                item + field::HeldObject_drawLine,
                if self.i8(item + field::HeldObject_lineMode) != 0 {
                    data::drawSlackHookLine
                } else {
                    data::drawStraightHookLine
                },
            );
            self.playItemSound(item, 44, 3, 10);
            self.createEffect(48, (item + 592) + field::HeldObject_hookTarget, 0, 0, 0);
        } else {
            self.put_i16(
                item + field::HeldObject_hookFrame,
                self.i16(item + field::HeldObject_hookFrame).wrapping_add(1),
            );
            self.setItemPosition(
                item + field::HeldObject_model,
                (item + 592) + field::HeldObject_hookPosition,
                item,
            );
            match self.i8(item + field::HeldObject_lineMode) as i32 {
                0 => {}
                1 | 2 | 3 => {
                    change = {
                        let place = item + field::HeldObject_lineSideSpeed;
                        let changed = self.put_f32(
                            place,
                            self.f32(place) - self.f32(item + field::HeldObject_lineSideAccel),
                        );
                        changed
                    };
                    {
                        let place = item + field::HeldObject_lineSideOffset;
                        self.put_f32(place, self.f32(place) - change);
                    };
                    side = self.addYaw(
                        self.f32(
                            ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                + field::Vec4_y,
                        ),
                        1.5707963705062866f32,
                    );
                    {
                        let place = (((item + field::HeldObject_hit) + 80)
                            + field::Hitbox_position)
                            + field::Vec4_x;
                        self.put_f32(
                            place,
                            self.f32(place)
                                - (self.f32(item + field::HeldObject_lineSideOffset)
                                    * self.angleSin(side)),
                        );
                    };
                    {
                        let place = (((item + field::HeldObject_hit) + 80)
                            + field::Hitbox_position)
                            + field::Vec4_z;
                        self.put_f32(
                            place,
                            self.f32(place)
                                - (self.f32(item + field::HeldObject_lineSideOffset)
                                    * self.angleCos(side)),
                        );
                    };
                    change = {
                        let place = item + field::HeldObject_lineVerticalSpeed;
                        let changed = self.put_f32(
                            place,
                            self.f32(place) - self.f32(item + field::HeldObject_lineVerticalAccel),
                        );
                        changed
                    };
                    change = {
                        let place = item + field::HeldObject_lineVerticalOffset;
                        let changed = self.put_f32(place, self.f32(place) - change);
                        changed
                    };
                    {
                        let place = (((item + field::HeldObject_hit) + 80)
                            + field::Hitbox_position)
                            + field::Vec4_y;
                        self.put_f32(place, self.f32(place) + change);
                    };
                    self.setItemPosition(
                        item + field::HeldObject_model,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        item,
                    );
                }
                _ => {}
            }
            p = direction;
            self.storeVector(p, (item + 592) + field::HeldObject_hookStep);
            {
                let place = direction + field::Vec4_y;
                self.put_f32(
                    place,
                    self.f32(place) + self.f32(item + field::HeldObject_lineVerticalOffset),
                );
            };
            self.put_f32(direction + field::Vec4_w, 0.0f32);
            out = direction;
            step = (item + 592) + field::HeldObject_hookStep;
            self.scaleXYZ(out, -1.0f32, step);
            self.directionRotation(
                (item + field::HeldObject_hit) + field::Hitbox_rotation,
                direction,
            );
            self.setItemRotation(
                item + field::HeldObject_model,
                (item + field::HeldObject_hit) + field::Hitbox_rotation,
                item,
            );
        }
        self.drawHook(item);
    }
    pub(crate) fn launchHook(
        &self,
        item: i32,
        origin: i32,
        target: i32,
        speed: f32,
        tags: i32,
        attached: i32,
    ) {
        let locals = self.locals(32);
        let delta = locals.at(0);
        let direction = locals.at(16);
        let mut p: i32 = 0;
        self.defaultVector(delta);
        self.defaultVector(direction);
        self.setItemParent(item + field::HeldObject_model, 0, 0, 0);
        self.storeVector((item + 592) + field::HeldObject_hookOrigin, origin);
        self.storeVector((item + 592) + field::HeldObject_hookPosition, origin);
        self.setItemPosition(item + field::HeldObject_model, origin, item);
        self.storeVector((item + 592) + field::HeldObject_hookTarget, target);
        self.subtractXYZ(delta, target, origin);
        p = direction;
        self.normalizeXYZ(p, delta);
        self.setItemRotation(
            item + field::HeldObject_model,
            self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                + field::Actor_collisionRotation,
            item,
        );
        p = (item + 592) + field::HeldObject_hookStep;
        self.scaleXYZ(p, speed, direction);
        self.put_f32(item + field::HeldObject_speed, speed);
        if self.f32(((item + 592) + field::HeldObject_hookStep) + field::Vec4_y) != 0.0f32 {
            self.put_f32(
                item + field::HeldObject_hookFrames,
                self.f32(delta + field::Vec4_y)
                    / self.f32(((item + 592) + field::HeldObject_hookStep) + field::Vec4_y),
            );
        } else if self.f32(((item + 592) + field::HeldObject_hookStep) + field::Vec4_x) != 0.0f32 {
            self.put_f32(
                item + field::HeldObject_hookFrames,
                self.f32(delta + field::Vec4_x)
                    / self.f32(((item + 592) + field::HeldObject_hookStep) + field::Vec4_x),
            );
        } else {
            self.put_f32(
                item + field::HeldObject_hookFrames,
                self.f32(delta + field::Vec4_z),
            );
        }
        self.put_i16(item + field::HeldObject_hookFrame, 0);
        self.put_f32(item + field::HeldObject_lineSideOffset, 0.0f32);
        self.put_f32(
            item + field::HeldObject_lineSideAccel,
            0.05000000074505806f32,
        );
        self.put_f32(
            item + field::HeldObject_lineSideSpeed,
            self.f32(item + field::HeldObject_lineSideAccel)
                * (self.f32(item + field::HeldObject_hookFrames) / 2.0f32),
        );
        self.put_f32(item + field::HeldObject_lineVerticalOffset, 0.0f32);
        self.put_f32(
            item + field::HeldObject_lineVerticalAccel,
            0.20000000298023224f32,
        );
        self.put_f32(
            item + field::HeldObject_lineVerticalSpeed,
            self.f32(item + field::HeldObject_lineVerticalAccel)
                * (self.f32(item + field::HeldObject_hookFrames) / 2.0f32),
        );
        self.put_i8(item + field::HeldObject_lineMode, 2);
        if !(attached != 0) {
            self.put_i32(
                ((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_alternate,
                data::drawItemLineAlternate,
            );
            self.setItemAction(item, data::flyHook);
            self.put_i32(
                item + field::HeldObject_drawLine,
                if self.i8(item + field::HeldObject_lineMode) != 0 {
                    data::drawSlackHookLine
                } else {
                    data::drawStraightHookLine
                },
            );
        } else {
            self.put_i32(
                ((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_alternate,
                data::skipItemLineAlternate,
            );
            self.setItemAction(item, data::monitorHookOwner);
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 0x4000);
            };
        }
    }
    pub(crate) fn returnLineShot(&self, item: i32) {
        let locals = self.locals(32);
        let delta = locals.at(0);
        let offset = locals.at(16);
        let mut out: i32 = 0;
        let mut p: i32 = 0;
        let mut height: f32 = 0.0f32;
        self.defaultVector(delta);
        self.defaultVector(offset);
        if self.holdInterrupted(item) != 0 {
            self.markItemForRemoval(item);
            return;
        }
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    height =
                        self.f32(((item + 592) + field::HeldObject_hookTarget) + field::Vec4_y);
                    self.jointPosition(
                        (item + 592) + field::HeldObject_hookTarget,
                        self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                            + field::Actor_model,
                        17,
                    );
                    self.put_f32(
                        ((item + 592) + field::HeldObject_hookTarget) + field::Vec4_y,
                        height,
                    );
                    self.subtractVector(
                        delta,
                        (item + 592) + field::HeldObject_hookTarget,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    );
                    self.put_f32(delta + field::Vec4_w, 0.0f32);
                    p = item + field::HeldObject_velocity;
                    self.normalizeXYZ(p, delta);
                    self.scaleVectorXYZ(
                        item + field::HeldObject_velocity,
                        self.f32(item + field::HeldObject_speed),
                    );
                    if self.f32(delta + field::Vec4_x) > self.f32(delta + field::Vec4_z) {
                        self.put_f32(
                            item + field::HeldObject_hookFrames,
                            if self.f32(delta + field::Vec4_y) > self.f32(delta + field::Vec4_x) {
                                self.f32(delta + field::Vec4_y)
                                    / self.f32((item + field::HeldObject_velocity) + field::Vec4_y)
                            } else {
                                self.f32(delta + field::Vec4_x)
                                    / self.f32((item + field::HeldObject_velocity) + field::Vec4_x)
                            },
                        );
                    } else {
                        self.put_f32(
                            item + field::HeldObject_hookFrames,
                            if self.f32(delta + field::Vec4_y) > self.f32(delta + field::Vec4_z) {
                                self.f32(delta + field::Vec4_y)
                                    / self.f32((item + field::HeldObject_velocity) + field::Vec4_y)
                            } else {
                                self.f32(delta + field::Vec4_z)
                                    / self.f32((item + field::HeldObject_velocity) + field::Vec4_z)
                            },
                        );
                    }
                    p = (item + 592) + field::HeldObject_hookTarget;
                    self.storeVector(
                        p,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    );
                    self.disableItemHit(item);
                    self.put_i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task)
                            + field::Task_alternate,
                        data::drawReturningHook,
                    );
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    p = (item + 592) + field::HeldObject_hookTarget;
                    self.addXYZ(p, p, item + field::HeldObject_velocity);
                    self.zeroVector(offset);
                    out = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                    p = (item + 592) + field::HeldObject_hookTarget;
                    self.addXYZ(out, p, offset);
                    self.put_f32(
                        (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                            + field::Vec4_w,
                        1.0f32,
                    );
                    self.setItemPosition(
                        item + field::HeldObject_model,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        item,
                    );
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.drawItem(item);
        if {
            let place = item + field::HeldObject_hookFrames;
            let changed = self.put_f32(place, self.f32(place) - 1.0f32);
            changed
        } <= 0.0f32
        {
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 0x10000);
            };
            self.markItemForRemoval(item);
        }
    }
}
