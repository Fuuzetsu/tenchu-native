use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn finishWeaponShot(&self, object: i32) {
        match self.i16(object + field::HeldObject_step) as i32 {
            0 => {
                self.createEffect(
                    52,
                    ((object + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    0,
                    0,
                    0,
                );
                self.markItemForRemoval(object);
                self.put_i16(
                    object + field::HeldObject_step,
                    self.i16(object + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
    }
    pub(crate) fn launchHeldObject(&self, object: i32, direction: i32) {
        self.detachItem(object, self.i16(object + field::HeldObject_joint) as i32);
        self.setItemAction(
            object,
            self.i32(
                self.i32(
                    (data::itemTypes
                        + ((self.i16((object + field::HeldObject_hit) + field::Hitbox_id) as i32)
                            - 10000)
                            * 12)
                        + field::ItemType_actions,
                ) + 4,
            ),
        );
        self.storeVector((object + 592) + field::HeldObject_direction, direction);
        {
            let place = object + field::HeldObject_flags;
            self.put_u32(place, self.u32(place) & ((!4096) as u32));
        };
    }
    pub(crate) fn aimHeldShot(&self, object: i32, yaw: f32, pitch: f32) {
        self.detachItem(object, self.i16(object + field::HeldObject_joint) as i32);
        self.aimItem(
            object,
            (object + 592) + field::HeldObject_direction,
            yaw,
            pitch,
        );
        self.setItemAction(
            object,
            self.i32(
                self.i32(
                    (data::itemTypes
                        + ((self.i16((object + field::HeldObject_hit) + field::Hitbox_id) as i32)
                            - 10000)
                            * 12)
                        + field::ItemType_actions,
                ) + 4,
            ),
        );
        {
            let place = object + field::HeldObject_flags;
            self.put_u32(place, self.u32(place) & ((!4096) as u32));
        };
    }
    pub(crate) fn orientShot(&self, item: i32, position: i32) {
        self.directionRotation(
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item + field::HeldObject_velocity,
        );
        self.setItemRotation(
            item + field::HeldObject_model,
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item,
        );
        self.setItemPosition(item + field::HeldObject_model, position, item);
    }
    pub(crate) fn advanceShot10097(&self, item: i32, position: i32) {
        let contact: i32 = self.traceItemPath(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius),
            item + field::HeldObject_velocity,
            position,
        );
        self.put_f32(position + field::Vec4_w, 1.0f32);
        {
            let place = (item + field::HeldObject_velocity) + field::Vec4_y;
            self.put_f32(place, self.f32(place) + 0.009999999776482582f32);
        };
        self.orientShot(item, position);
        if contact != 0 {
            self.setItemAction(
                item,
                self.i32(
                    self.i32(
                        (data::itemTypes
                            + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id)
                                as i32)
                                - 10000)
                                * 12)
                            + field::ItemType_actions,
                    ) + 8,
                ),
            );
        } else {
            self.setHitSphere(
                item + field::HeldObject_hit,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                5.0f32,
                0,
            );
        }
    }
    pub(crate) fn throwItem10097(&self, item: i32) {
        let locals = self.locals(16);
        let position = locals.at(0);
        let mut speed: f32 = 0.0f32;
        let mut velocity: i32 = 0;
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                        0,
                    );
                    self.put_u32(
                        (item + field::HeldObject_hit) + field::Hitbox_flags,
                        0x4020012,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                        self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                    };
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        5.0f32,
                    );
                    self.advanceHitSerial(item);
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                        10.0f32,
                    );
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_offset,
                        10.0f32,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                        self.put_u8(place, ((self.u8(place) as i32) | 2) as u8);
                    };
                    self.enableItemHit(item);
                    self.defaultVector(item + field::HeldObject_velocity);
                    self.orientShot(
                        item,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    );
                    self.createEffect(97, 0, 0, item, 0);
                    self.playSoundAtActor(57, item);
                    speed = if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        57.599998474121094f32
                    } else {
                        48.0f32
                    };
                    velocity = item + field::HeldObject_velocity;
                    self.scaleXYZ(velocity, speed, (item + 592) + field::HeldObject_direction);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.defaultVector(position);
        self.advanceShot10097(item, position);
        self.drawItem(item);
    }
    pub(crate) fn redirectItem10097(&self, item: i32) {
        let locals = self.locals(16);
        let mut owner: i32 = 0;
        let position = locals.at(0);
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        self.defaultVector(position);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                {
                    let place = (item + field::HeldObject_velocity) + field::Vec4_x;
                    self.put_f32(place, self.f32(place) * -1.0f32);
                };
                {
                    let place = (item + field::HeldObject_velocity) + field::Vec4_z;
                    self.put_f32(place, self.f32(place) * -1.0f32);
                };
                self.orientShot(
                    item,
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                );
                self.createEffect(98, 0, 0, owner, 0);
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            1 => {
                self.advanceShot10097(item, position);
            }
            _ => {}
        }
        self.drawItem(item);
    }
    pub(crate) fn advanceLightShot(&self, item: i32, position: i32) {
        let mut velocity: i32 = 0;
        let contact: i32 = self.traceItemPath(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius),
            item + field::HeldObject_velocity,
            position,
        );
        self.put_f32(position + field::Vec4_w, 1.0f32);
        velocity = item + field::HeldObject_velocity;
        self.scaleVectorXYZ(velocity, 0.9998000264167786f32);
        {
            let place = (item + field::HeldObject_velocity) + field::Vec4_y;
            self.put_f32(place, self.f32(place) + 0.019999999552965164f32);
        };
        self.orientShot(item, position);
        if contact != 0 {
            self.setItemAction(
                item,
                self.i32(
                    self.i32(
                        (data::itemTypes
                            + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id)
                                as i32)
                                - 10000)
                                * 12)
                            + field::ItemType_actions,
                    ) + 8,
                ),
            );
        } else {
            self.setHitSphere(
                item + field::HeldObject_hit,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                5.0f32,
                0,
            );
        }
    }
    pub(crate) fn redirectItem10092(&self, item: i32) {
        let locals = self.locals(16);
        let position = locals.at(0);
        self.defaultVector(position);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                {
                    let place = (item + field::HeldObject_velocity) + field::Vec4_x;
                    self.put_f32(place, self.f32(place) * -1.0f32);
                };
                {
                    let place = (item + field::HeldObject_velocity) + field::Vec4_z;
                    self.put_f32(place, self.f32(place) * -1.0f32);
                };
                self.orientShot(
                    item,
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                );
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            1 => {
                self.advanceLightShot(item, position);
            }
            _ => {}
        }
        self.drawItem(item);
    }
    pub(crate) fn redirectItem10093(&self, item: i32) {
        let locals = self.locals(16);
        let mut owner: i32 = 0;
        let position = locals.at(0);
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        self.defaultVector(position);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.put_f32(
                    (item + field::HeldObject_velocity) + field::Vec4_x,
                    8.0f32
                        * -self.angleSin(
                            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                        ),
                );
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 0.0f32);
                self.put_f32(
                    (item + field::HeldObject_velocity) + field::Vec4_z,
                    8.0f32
                        * -self.angleCos(
                            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                        ),
                );
                self.orientShot(
                    item,
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                );
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            1 => {
                self.advanceLightShot(item, position);
            }
            _ => {}
        }
        self.drawItem(item);
    }
    pub(crate) fn advanceShot10090(&self, item: i32) {
        let locals = self.locals(16);
        let mut contact: i32 = 0;
        let position = locals.at(0);
        self.defaultVector(position);
        contact = self.traceItemPath(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius),
            item + field::HeldObject_velocity,
            position,
        );
        self.put_f32(position + field::Vec4_w, 1.0f32);
        self.setItemRotation(
            item + field::HeldObject_model,
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item,
        );
        self.setItemPosition(item + field::HeldObject_model, position, item);
        if contact != 0 {
            if contact == 2 {
                self.setItemAction(
                    item,
                    self.i32(
                        self.i32(
                            (data::itemTypes
                                + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id)
                                    as i32)
                                    - 10000)
                                    * 12)
                                + field::ItemType_actions,
                        ) + 36,
                    ),
                );
            } else {
                self.setItemAction(
                    item,
                    self.i32(
                        self.i32(
                            (data::itemTypes
                                + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id)
                                    as i32)
                                    - 10000)
                                    * 12)
                                + field::ItemType_actions,
                        ) + 8,
                    ),
                );
            }
        } else {
            self.setHitSphere(
                item + field::HeldObject_hit,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                15.0f32,
                0,
            );
        }
        self.drawItem(item);
    }
    pub(crate) fn redirectItem10090(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                {
                    let place = (item + field::HeldObject_velocity) + field::Vec4_x;
                    self.put_f32(place, self.f32(place) * -1.0f32);
                };
                {
                    let place = (item + field::HeldObject_velocity) + field::Vec4_z;
                    self.put_f32(place, self.f32(place) * -1.0f32);
                };
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 0.0f32);
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                self.normalizeInPlace(item + field::HeldObject_velocity);
                {
                    let place = item + field::HeldObject_speed;
                    self.put_f32(place, self.f32(place) * 0.6000000238418579f32);
                };
                {
                    let place = (item + field::HeldObject_velocity) + field::Vec4_x;
                    self.put_f32(
                        place,
                        self.f32(place) * self.f32(item + field::HeldObject_speed),
                    );
                };
                {
                    let place = (item + field::HeldObject_velocity) + field::Vec4_z;
                    self.put_f32(
                        place,
                        self.f32(place) * self.f32(item + field::HeldObject_speed),
                    );
                };
                self.put_f32(
                    (item + field::HeldObject_velocity) + field::Vec4_y,
                    0.20000000298023224f32 * self.f32(item + field::HeldObject_speed),
                );
                self.directionRotation(
                    (item + field::HeldObject_hit) + field::Hitbox_rotation,
                    item + field::HeldObject_velocity,
                );
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) & ((!512) as u32));
                };
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        self.advanceShot10090(item);
    }
    pub(crate) fn enableLightShot(&self, item: i32) {
        {
            let place = (item + field::HeldObject_hit) + field::Hitbox_group;
            self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
        };
        self.put_f32(
            (item + field::HeldObject_hit) + field::Hitbox_attackPower,
            5.0f32,
        );
        self.advanceHitSerial(item);
        self.put_f32(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
            20.0f32,
        );
        self.put_f32(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_offset,
            10.0f32,
        );
        {
            let place = (item + field::HeldObject_hit) + field::Hitbox_type;
            self.put_u8(place, ((self.u8(place) as i32) | 2) as u8);
        };
        self.enableItemHit(item);
    }
    pub(crate) fn shootForward(&self, item: i32, owner: i32) {
        self.put_f32(
            (item + field::HeldObject_velocity) + field::Vec4_x,
            -20.0f32
                * self.angleSin(self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y)),
        );
        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 0.0f32);
        self.put_f32(
            (item + field::HeldObject_velocity) + field::Vec4_z,
            -20.0f32
                * self.angleCos(self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y)),
        );
        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 1.0f32);
    }
    pub(crate) fn throwItem10092(&self, item: i32) {
        let locals = self.locals(16);
        let mut owner: i32 = 0;
        let position = locals.at(0);
        let mut actor: i32 = 0;
        let mut i: i32 = 0;
        let mut speed: f32 = 0.0f32;
        let mut velocity: i32 = 0;
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        self.defaultVector(position);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                        0,
                    );
                    self.put_u32(
                        (item + field::HeldObject_hit) + field::Hitbox_flags,
                        0x406000b,
                    );
                    i = 0;
                    'cycle2: while i < (self.i16(data::roster + field::ActorRoster_count) as i32) {
                        actor = self.i32((data::roster + field::ActorRoster_actors) + i * 4);
                        if ((actor != 0)
                            && ((self.u16(
                                self.i32(actor + field::Actor_profile) + field::ActorProfile_id,
                            ) as i32)
                                == 100))
                            && (self.f32(actor + field::Actor_health) > 1.0f32)
                        {
                            {
                                let place = (item + field::HeldObject_hit) + field::Hitbox_flags;
                                self.put_u32(place, self.u32(place) & ((!0x40000) as u32));
                            };
                        }
                        i = i.wrapping_add(1);
                    }
                    self.enableLightShot(item);
                    if (self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32)
                        != 0x276c
                    {
                        self.put_u16(
                            (item + field::HeldObject_hit) + field::Hitbox_serial,
                            self.i16(item + field::HeldObject_volleySerial) as u16,
                        );
                    }
                    if !(self.isPlayer(owner) != 0) && (self.i32(owner + field::Actor_target) != 0)
                    {
                        if (self.i8(item + field::HeldObject_mode) as i32) == 6 {
                            self.shootForward(item, owner);
                        } else {
                            self.jointPosition(
                                item + field::HeldObject_velocity,
                                self.i32(owner + field::Actor_target) + field::Actor_model,
                                1,
                            );
                            velocity = item + field::HeldObject_velocity;
                            self.subtractPosition(
                                velocity,
                                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                            );
                            self.squareRoot(
                                self.lengthSquaredXYZ(item + field::HeldObject_velocity),
                            );
                            self.aimAtActor(item, item + field::HeldObject_velocity);
                            speed = 20.0f32
                                * self.itemSpeedMultiplier(self.i32(
                                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_owner,
                                ));
                            self.scaleVectorXYZ(item + field::HeldObject_velocity, speed);
                        }
                    } else {
                        self.shootForward(item, owner);
                    }
                    self.orientShot(
                        item,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    );
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.advanceLightShot(item, position);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.drawItem(item);
    }
    pub(crate) fn throwItem10093(&self, item: i32) {
        let locals = self.locals(64);
        let mut owner: i32 = 0;
        let position = locals.at(0);
        let mut src: i32 = 0;
        let mut contact: i32 = 0;
        let mut p: i32 = 0;
        let mut shot: i32 = 0;
        let offsets = locals.at(16);
        let mut p2: i32 = 0;
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        self.defaultVector(position);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                        0,
                    );
                    self.put_u32(
                        (item + field::HeldObject_hit) + field::Hitbox_flags,
                        0x402800b,
                    );
                    self.enableLightShot(item);
                    if !(self.i16(item + field::HeldObject_shotIndex) != 0) {
                        self.zeroVector(item + field::HeldObject_velocity);
                        self.put_f32(
                            (item + field::HeldObject_velocity) + field::Vec4_y,
                            -20.0f32,
                        );
                        self.put_i16(item + field::HeldObject_timer, 60);
                        self.put_i16(
                            item + field::HeldObject_step,
                            self.i16(item + field::HeldObject_step).wrapping_add(1),
                        );
                    } else {
                        self.put_f32(
                            (item + field::HeldObject_velocity) + field::Vec4_x,
                            self.put_f32(
                                (item + field::HeldObject_velocity) + field::Vec4_z,
                                0.0f32,
                            ),
                        );
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 20.0f32);
                        self.put_i16(item + field::HeldObject_step, 3);
                    }
                    self.orientShot(
                        item,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    );
                    break 'cases1;
                }
                1 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        > 0
                    {
                        p = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                        self.addXYZ(p, p, item + field::HeldObject_velocity);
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
                    self.put_f32(
                        (item + field::HeldObject_velocity) + field::Vec4_x,
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_z, 0.0f32),
                    );
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 20.0f32);
                    src = self.i32(data::primaryPlayer) + field::Actor_position;
                    self.storeVector(position, src);
                    {
                        let place = position + field::Vec4_x;
                        self.put_f32(
                            place,
                            self.f32(place)
                                - (20.0f32
                                    * self.angleSin(self.f32(
                                        (self.i32(data::primaryPlayer)
                                            + field::Actor_collisionRotation)
                                            + field::Vec4_y,
                                    ))),
                        );
                    };
                    {
                        let place = position + field::Vec4_z;
                        self.put_f32(
                            place,
                            self.f32(place)
                                - (20.0f32
                                    * self.angleCos(self.f32(
                                        (self.i32(data::primaryPlayer)
                                            + field::Actor_collisionRotation)
                                            + field::Vec4_y,
                                    ))),
                        );
                    };
                    {
                        let place = position + field::Vec4_y;
                        self.put_f32(place, self.f32(place) - 900.0f32);
                    };
                    self.setItemPosition(item + field::HeldObject_model, position, item);
                    self.put_i16(item + field::HeldObject_shotIndex, 0);
                    self.itemUseCue(
                        owner,
                        6,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            8
                        } else {
                            10
                        }) as i16,
                    );
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    shot = self.createHeldObject(owner, 0x276d, 15, 7, 0);
                    if shot != 0 {
                        self.memset(offsets, 0, 40);
                        self.put_f32(offsets + 0, 0.0f32);
                        self.put_f32(offsets + 4, 0.0f32);
                        self.put_f32(offsets + 8, 0.0f32);
                        self.put_f32(offsets + 12, 60.0f32);
                        self.put_f32(offsets + 16, 0.0f32);
                        self.put_f32(offsets + 20, -60.0f32);
                        self.put_f32(offsets + 24, 60.0f32);
                        self.put_f32(offsets + 28, 0.0f32);
                        self.put_f32(offsets + 32, -60.0f32);
                        self.put_f32(offsets + 36, 0.0f32);
                        self.put_i16(shot + field::HeldObject_shotIndex, {
                            let place = item + field::HeldObject_shotIndex;
                            let prior_value = self.i16(place);
                            let changed = self.put_i16(place, prior_value.wrapping_add(1));
                            changed
                        });
                        p2 = (shot + field::HeldObject_hit) + field::Hitbox_rotation;
                        self.storeVector(
                            p2,
                            (item + field::HeldObject_hit) + field::Hitbox_rotation,
                        );
                        p2 = ((shot + field::HeldObject_hit) + 80) + field::Hitbox_position;
                        self.storeVector(
                            p2,
                            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        );
                        {
                            let place = (((shot + field::HeldObject_hit) + 80)
                                + field::Hitbox_position)
                                + field::Vec4_x;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + self.f32(
                                        (offsets
                                            + (self.i16(item + field::HeldObject_shotIndex)
                                                as i32)
                                                * 8)
                                            + 0,
                                    ),
                            );
                        };
                        {
                            let place = (((shot + field::HeldObject_hit) + 80)
                                + field::Hitbox_position)
                                + field::Vec4_z;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + self.f32(
                                        (offsets
                                            + (self.i16(item + field::HeldObject_shotIndex)
                                                as i32)
                                                * 8)
                                            + 4,
                                    ),
                            );
                        };
                        if (self.i16(item + field::HeldObject_shotIndex) as i32) >= 4 {
                            self.put_i16(
                                item + field::HeldObject_step,
                                self.i16(item + field::HeldObject_step).wrapping_add(1),
                            );
                        }
                    }
                    break 'cases1;
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    contact = self.traceItemPath(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius),
                        item + field::HeldObject_velocity,
                        position,
                    );
                    self.put_f32(position + field::Vec4_w, 1.0f32);
                    self.orientShot(item, position);
                    if contact != 0 {
                        self.setItemAction(
                            item,
                            self.i32(
                                self.i32(
                                    (data::itemTypes
                                        + ((self
                                            .i16((item + field::HeldObject_hit) + field::Hitbox_id)
                                            as i32)
                                            - 10000)
                                            * 12)
                                        + field::ItemType_actions,
                                ) + 8,
                            ),
                        );
                    } else {
                        self.setHitSphere(
                            item + field::HeldObject_hit,
                            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                            5.0f32,
                            0,
                        );
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.drawItem(item);
    }
    pub(crate) fn throwItem10090(&self, item: i32) {
        let locals = self.locals(96);
        let mut owner: i32 = 0;
        let mut target: i32 = 0;
        let delta = locals.at(0);
        let forward = locals.at(16);
        let aim = locals.at(32);
        let mut pitch: f32 = 0.0f32;
        let mut speed: f32 = 0.0f32;
        let mut p: i32 = 0;
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        target = self.i32(owner + field::Actor_target);
        self.memset(forward, 0, 16);
        self.put_f32(forward + 0, 0.0f32);
        self.put_f32(forward + 4, 0.0f32);
        self.put_f32(forward + 8, -1.0f32);
        self.put_f32(forward + 12, 0.0f32);
        self.defaultVector(delta);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 512);
                };
                {
                    let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                    self.put_u8(place, ((self.u8(place) as i32) | 2) as u8);
                };
                self.put_i32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                    0,
                );
                self.put_u32(
                    (item + field::HeldObject_hit) + field::Hitbox_flags,
                    0x4026051,
                );
                {
                    let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                    self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                };
                self.put_f32(
                    (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                    10.0f32,
                );
                self.put_f32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                    15.0f32,
                );
                self.put_f32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_offset,
                    30.0f32,
                );
                self.enableItemHit(item);
                self.jointPosition(delta, target + field::Actor_model, 1);
                p = delta;
                self.subtractVector(
                    p,
                    p,
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                );
                pitch = self.bearing(
                    self.f32(delta + field::Vec4_y),
                    self.squareRoot(
                        (self.f32(delta + field::Vec4_x) * self.f32(delta + field::Vec4_x))
                            + (self.f32(delta + field::Vec4_z) * self.f32(delta + field::Vec4_z)),
                    ),
                );
                if pitch < (40.0f32 * 0.01745329238474369f32) {
                    pitch = 40.0f32 * 0.01745329238474369f32;
                }
                if pitch > (3.1415927410125732f32 / 3.0f32) {
                    pitch = 3.1415927410125732f32 / 3.0f32;
                }
                self.rotateMatrixX(aim, data::identityMatrix, pitch);
                self.rotateMatrixY(
                    aim,
                    aim,
                    self.f32(
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                    ),
                );
                self.rotateMatrixY(
                    aim,
                    aim,
                    self.f32((owner + field::Actor_rotation) + field::Vec4_y),
                );
                self.loadTransform(aim);
                p = (item + 592) + field::HeldObject_direction;
                self.transformVector(p, forward);
                speed = self.put_f32(
                    item + field::HeldObject_speed,
                    if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        57.599998474121094f32
                    } else {
                        48.0f32
                    },
                );
                p = item + field::HeldObject_velocity;
                self.scaleXYZ(p, speed, (item + 592) + field::HeldObject_direction);
                self.put_u16(
                    (item + field::HeldObject_hit) + field::Hitbox_serial,
                    self.i16(item + field::HeldObject_volleySerial) as u16,
                );
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        self.directionRotation(
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item + field::HeldObject_velocity,
        );
        self.advanceShot10090(item);
    }
    pub(crate) fn advanceWeaponShot(&self, item: i32, radius: f32, explosive: i32) {
        let locals = self.locals(16);
        let position = locals.at(0);
        let mut velocity: i32 = 0;
        let mut contact: i32 = 0;
        self.defaultVector(position);
        contact = self.traceItemPath(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius),
            item + field::HeldObject_velocity,
            position,
        );
        self.put_f32(position + field::Vec4_w, 1.0f32);
        velocity = item + field::HeldObject_velocity;
        self.scaleVectorXYZ(velocity, 0.9998000264167786f32);
        {
            let place = (item + field::HeldObject_velocity) + field::Vec4_y;
            self.put_f32(place, self.f32(place) + 0.09000000357627869f32);
        };
        self.orientShot(item, position);
        if contact != 0 {
            if (explosive != 0) && (contact == 2) {
                self.setItemAction(
                    item,
                    self.i32(
                        self.i32(
                            (data::itemTypes
                                + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id)
                                    as i32)
                                    - 10000)
                                    * 12)
                                + field::ItemType_actions,
                        ) + 36,
                    ),
                );
            } else {
                self.setItemAction(
                    item,
                    self.i32(
                        self.i32(
                            (data::itemTypes
                                + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id)
                                    as i32)
                                    - 10000)
                                    * 12)
                                + field::ItemType_actions,
                        ) + (if explosive != 0 { 3 } else { 2 }) * 4,
                    ),
                );
            }
        } else {
            self.setHitSphere(
                item + field::HeldObject_hit,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                radius,
                0,
            );
        }
    }
    pub(crate) fn reverseWeaponShot(&self, item: i32, deflected: i32) {
        if self.i32((item + field::HeldObject_model) + field::ItemModel_parent) != 0 {
            self.jointPosition(
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                self.i32((item + field::HeldObject_model) + field::ItemModel_parent),
                self.u16((item + field::HeldObject_model) + field::ItemModel_joint) as i32,
            );
            self.setItemParent(item + field::HeldObject_model, 0, 0, 0);
        }
        {
            let place = (item + field::HeldObject_velocity) + field::Vec4_x;
            self.put_f32(place, self.f32(place) * -1.0f32);
        };
        if deflected != 0 {
            self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 0.0f32);
        }
        {
            let place = (item + field::HeldObject_velocity) + field::Vec4_z;
            self.put_f32(place, self.f32(place) * -1.0f32);
        };
        if deflected != 0 {
            self.normalizeInPlace(item + field::HeldObject_velocity);
            {
                let place = (item + field::HeldObject_velocity) + field::Vec4_x;
                self.put_f32(place, self.f32(place) * 10.0f32);
            };
            self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 20.0f32);
            {
                let place = (item + field::HeldObject_velocity) + field::Vec4_z;
                self.put_f32(place, self.f32(place) * 10.0f32);
            };
        }
        self.orientShot(
            item,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
        );
        self.put_i16(
            item + field::HeldObject_step,
            self.i16(item + field::HeldObject_step).wrapping_add(1),
        );
    }
    pub(crate) fn redirectItem10061(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.reverseWeaponShot(item, 0);
            }
            1 => {
                if !(self.attachWeaponShot(item) != 0) {
                    self.advanceWeaponShot(item, 3.0f32, 0);
                }
            }
            _ => {}
        }
        self.drawWeaponShot(item);
    }
    pub(crate) fn deflectItem10061(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.reverseWeaponShot(item, 1);
            }
            1 => {
                if !(self.attachWeaponShot(item) != 0) {
                    self.advanceWeaponShot(item, 3.0f32, 0);
                }
            }
            _ => {}
        }
        self.drawWeaponShot(item);
    }
    pub(crate) fn dropItem10085(&self, item: i32) {
        let mut yaw: f32 = 0.0f32;
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                yaw = self.wrapAngle(
                    (3.1415927410125732f32 / 4.0f32)
                        + self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                );
                self.put_f32(
                    (item + field::HeldObject_velocity) + field::Vec4_x,
                    -18.0f32 * self.angleSin(yaw),
                );
                self.put_f32(
                    (item + field::HeldObject_velocity) + field::Vec4_y,
                    -20.0f32,
                );
                self.put_f32(
                    (item + field::HeldObject_velocity) + field::Vec4_z,
                    -18.0f32 * self.angleCos(yaw),
                );
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 1.0f32);
                self.orientShot(
                    item,
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                );
                {
                    let place = (item + field::HeldObject_model) + field::ItemModel_flags;
                    self.put_u32(place, self.u32(place) | 0x100000);
                };
                self.put_i16(item + field::HeldObject_timer, 60);
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            1 => {
                if ({
                    let place = item + field::HeldObject_timer;
                    let prior_value = self.i16(place);
                    let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                    changed
                } as i32)
                    > 0
                {
                    self.advanceWeaponShot(item, 15.0f32, 0);
                } else {
                    self.markItemForRemoval(item);
                }
            }
            _ => {}
        }
        self.drawWeaponShot(item);
    }
    pub(crate) fn checkExplosiveShot(&self, item: i32) -> i32 {
        let actor: i32 = self.i32((item + field::HeldObject_hit) + field::Hitbox_lastContact);
        if actor != 0 {
            self.setItemAction(
                item,
                self.i32(
                    self.i32(
                        (data::itemTypes
                            + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id)
                                as i32)
                                - 10000)
                                * 12)
                            + field::ItemType_actions,
                    ) + 12,
                ),
            );
            self.put_i32(
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                0,
            );
            return actor;
        }
        0
    }
    pub(crate) fn dropItem10061(&self, item: i32) {
        let mut yaw: f32 = 0.0f32;
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.put_i32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                    0,
                );
                self.put_u32(
                    (item + field::HeldObject_hit) + field::Hitbox_flags,
                    0x1002010b,
                );
                {
                    let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                    self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                };
                self.put_f32(
                    (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                    10.0f32,
                );
                self.advanceHitSerial(item);
                self.put_f32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                    20.0f32,
                );
                self.put_f32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_offset,
                    10.0f32,
                );
                {
                    let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                    self.put_u8(place, ((self.u8(place) as i32) | 2) as u8);
                };
                self.enableItemHit(item);
                yaw = self.wrapAngle(
                    self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y)
                        + (0.01745329238474369f32 * (45.0f32 * self.randomFraction())),
                );
                self.put_f32(
                    (item + field::HeldObject_velocity) + field::Vec4_x,
                    -20.0f32 * self.angleSin(yaw),
                );
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 0.0f32);
                self.put_f32(
                    (item + field::HeldObject_velocity) + field::Vec4_z,
                    -20.0f32 * self.angleCos(yaw),
                );
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 1.0f32);
                self.orientShot(
                    item,
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                );
                {
                    let place = (item + field::HeldObject_model) + field::ItemModel_flags;
                    self.put_u32(place, self.u32(place) | 0x100000);
                };
                self.createEffect(67, 0, 0, item, 0);
                self.playSoundAtActor(51, item);
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            1 => {
                if !(self.checkExplosiveShot(item) != 0) {
                    self.advanceWeaponShot(item, 10.0f32, 1);
                }
            }
            _ => {}
        }
        self.drawWeaponShot(item);
    }
    pub(crate) fn weaponShotSpeed(&self) -> f32 {
        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
            48.0f32
        } else {
            40.0f32
        }
    }
    pub(crate) fn launchWeaponShot(&self, item: i32, owner: i32, explosive: i32) {
        let locals = self.locals(16);
        let mut distance: f32 = 0.0f32;
        let mut speed: f32 = 0.0f32;
        let mut p: i32 = 0;
        let mut joint: f32 = 0.0f32;
        let direction = locals.at(0);
        let mut dst: i32 = 0;
        let mut src: i32 = 0;
        self.put_i32(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
            0,
        );
        self.put_u32(
            (item + field::HeldObject_hit) + field::Hitbox_flags,
            (if explosive != 0 {
                0x1002010b
            } else {
                0x402000b
            }) as u32,
        );
        {
            let place = (item + field::HeldObject_hit) + field::Hitbox_group;
            self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
        };
        self.put_f32(
            (item + field::HeldObject_hit) + field::Hitbox_attackPower,
            (if explosive != 0 { 50 } else { 10 }) as f32,
        );
        self.advanceHitSerial(item);
        self.put_f32(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
            20.0f32,
        );
        self.put_f32(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_offset,
            10.0f32,
        );
        {
            let place = (item + field::HeldObject_hit) + field::Hitbox_type;
            self.put_u8(place, ((self.u8(place) as i32) | 2) as u8);
        };
        self.enableItemHit(item);
        if !(self.isPlayer(owner) != 0) && (self.i32(owner + field::Actor_target) != 0) {
            if explosive != 0 {
                self.jointPosition(
                    item + field::HeldObject_velocity,
                    self.i32(owner + field::Actor_target) + field::Actor_model,
                    9,
                );
            } else {
                joint = (self.randomBelow(0) + 26) as f32;
                self.jointPosition(
                    item + field::HeldObject_velocity,
                    self.i32(owner + field::Actor_target) + field::Actor_model,
                    joint as i32,
                );
            }
            p = item + field::HeldObject_velocity;
            self.subtractPosition(
                p,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            );
            distance = self.squareRoot(self.lengthSquaredXYZ(item + field::HeldObject_velocity));
            if explosive != 0 {
                self.aimAtActor(item, item + field::HeldObject_velocity);
            } else {
                self.aimItem(
                    item,
                    item + field::HeldObject_velocity,
                    3.1415927410125732f32 / 3.0f32,
                    2.0f32 * 0.01745329238474369f32,
                );
            }
            speed = self.weaponShotSpeed()
                * self.itemSpeedMultiplier(
                    self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner),
                );
            self.scaleVectorXYZ(item + field::HeldObject_velocity, speed);
            {
                let place = (item + field::HeldObject_velocity) + field::Vec4_y;
                self.put_f32(
                    place,
                    self.f32(place)
                        - ((0.0010000000474974513f32 * distance)
                            + (2.0f32 * self.randomFraction())),
                );
            };
        } else if (self.i16(owner + field::Actor_stance) as i32) == 40 {
            self.defaultVector(direction);
            src = self.i32(owner + field::Actor_view) + field::ActorView_eye;
            dst = self.i32(owner + field::Actor_view) + field::ActorView_lookAt;
            self.subtractVector(direction, dst, src);
            self.normalizeInPlace(direction);
            dst = item + field::HeldObject_velocity;
            src = direction;
            self.scaleXYZ(dst, 1000.0f32, src);
            distance = self.squareRoot(self.lengthSquaredXYZ(item + field::HeldObject_velocity));
            self.normalizeInPlace(item + field::HeldObject_velocity);
            speed = self.weaponShotSpeed()
                * self.itemSpeedMultiplier(
                    self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner),
                );
            self.scaleVectorXYZ(item + field::HeldObject_velocity, speed);
            {
                let place = (item + field::HeldObject_velocity) + field::Vec4_y;
                self.put_f32(
                    place,
                    self.f32(place)
                        - ((0.0010000000474974513f32 * distance)
                            + (2.0f32 * self.randomFraction())),
                );
            };
        } else {
            self.put_f32(
                (item + field::HeldObject_velocity) + field::Vec4_x,
                -self.weaponShotSpeed()
                    * self.angleSin(
                        self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                    ),
            );
            self.put_f32(
                (item + field::HeldObject_velocity) + field::Vec4_y,
                -2.5f32 * self.randomFraction(),
            );
            self.put_f32(
                (item + field::HeldObject_velocity) + field::Vec4_z,
                -self.weaponShotSpeed()
                    * self.angleCos(
                        self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                    ),
            );
            self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 1.0f32);
        }
        self.orientShot(
            item,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
        );
        {
            let place = (item + field::HeldObject_model) + field::ItemModel_flags;
            self.put_u32(place, self.u32(place) | 0x100000);
        };
        if explosive != 0 {
            self.createEffect(67, 0, 0, item, 0);
            self.playSoundAtActor(51, item);
        }
        self.put_i16(
            item + field::HeldObject_step,
            self.i16(item + field::HeldObject_step).wrapping_add(1),
        );
    }
    pub(crate) fn throwItem10085(&self, item: i32) {
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.launchWeaponShot(item, owner, 0);
            }
            1 => {
                if !(self.attachWeaponShot(item) != 0) {
                    self.advanceWeaponShot(item, 3.0f32, 0);
                }
            }
            _ => {}
        }
        self.drawWeaponShot(item);
    }
    pub(crate) fn throwItem10061(&self, item: i32) {
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.launchWeaponShot(item, owner, 1);
            }
            1 => {
                if !(self.checkExplosiveShot(item) != 0) {
                    self.advanceWeaponShot(item, 10.0f32, 1);
                }
            }
            _ => {}
        }
        self.drawWeaponShot(item);
    }
}
