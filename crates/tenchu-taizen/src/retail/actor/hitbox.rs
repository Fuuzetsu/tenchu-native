use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn setHitVolume(
        &self,
        box_: i32,
        position: i32,
        radius: f32,
        offset: f32,
        index: i32,
    ) {
        let volume: i32 = (box_ + field::Hitbox_volumes) + (index & 1) * 48;
        self.storeVector(volume + field::HitVolume_position, position);
        self.put_f32((volume + 16) + field::HitVolume_radius, radius);
        self.put_f32((volume + 16) + field::HitVolume_offset, offset);
        self.put_i32((volume + 16) + field::HitVolume_type, 2);
        self.zeroVector(volume + field::HitVolume_direction);
    }
    pub(crate) fn initHitbox(
        &self,
        box_: i32,
        position: i32,
        rotation: i32,
        radius: f32,
        offset: f32,
        id: i32,
        owner: i32,
    ) {
        self.storeVector((box_ + 80) + field::Hitbox_position, position);
        self.storeVector(box_ + field::Hitbox_rotation, rotation);
        self.put_f32((box_ + 80) + field::Hitbox_radius, radius);
        self.put_f32((box_ + 80) + field::Hitbox_offset, offset);
        self.defaultVector((box_ + 80) + field::Hitbox_direction);
        self.put_u32(box_ + field::Hitbox_reserved80, 0);
        self.put_u32(box_ + field::Hitbox_reserved84, 0);
        self.put_u32(box_ + field::Hitbox_reserved88, 0);
        self.put_u32(box_ + field::Hitbox_reserved8C, 0);
        self.put_f32(box_ + field::Hitbox_distanceSquared, 0.0f32);
        self.put_u32(box_ + field::Hitbox_flags, 0);
        self.defaultVector(((box_ + field::Hitbox_volumes) + 0) + field::HitVolume_position);
        self.put_f32(
            (((box_ + field::Hitbox_volumes) + 0) + 16) + field::HitVolume_radius,
            0.0f32,
        );
        self.put_f32(
            (((box_ + field::Hitbox_volumes) + 0) + 16) + field::HitVolume_offset,
            0.0f32,
        );
        self.put_i32(
            (((box_ + field::Hitbox_volumes) + 0) + 16) + field::HitVolume_reserved18,
            0,
        );
        self.defaultVector(((box_ + field::Hitbox_volumes) + 0) + field::HitVolume_direction);
        self.defaultVector(((box_ + field::Hitbox_volumes) + 48) + field::HitVolume_position);
        self.put_f32(
            (((box_ + field::Hitbox_volumes) + 48) + 16) + field::HitVolume_radius,
            0.0f32,
        );
        self.put_f32(
            (((box_ + field::Hitbox_volumes) + 48) + 16) + field::HitVolume_offset,
            0.0f32,
        );
        self.put_i32(
            (((box_ + field::Hitbox_volumes) + 48) + 16) + field::HitVolume_reserved18,
            0,
        );
        self.defaultVector(((box_ + field::Hitbox_volumes) + 48) + field::HitVolume_direction);
        self.put_i32(
            (((box_ + field::Hitbox_volumes) + 0) + 16) + field::HitVolume_type,
            self.put_i32(
                (((box_ + field::Hitbox_volumes) + 48) + 16) + field::HitVolume_type,
                0,
            ),
        );
        self.put_u16(box_ + field::Hitbox_serial, 0);
        self.put_i16(box_ + field::Hitbox_guardMeter, 0);
        self.put_i16(box_ + field::Hitbox_guardDamage, 0);
        self.put_i8(box_ + field::Hitbox_contactKind, 0);
        self.put_i8(box_ + field::Hitbox_hitKind, 0);
        self.put_i16(box_ + field::Hitbox_id, id as i16);
        self.put_u16(box_ + field::Hitbox_group, 0);
        self.put_i32(
            box_ + field::Hitbox_lastContact,
            self.put_i32(box_ + field::Hitbox_contactActor, 0),
        );
        self.put_u8(box_ + field::Hitbox_type, 0);
        self.put_i8(box_ + field::Hitbox_reserved10D, 0);
        self.put_u8(box_ + field::Hitbox_faction, 0);
        self.put_i32((box_ + 80) + field::Hitbox_mode, 2);
        self.put_i32((box_ + 80) + field::Hitbox_owner, owner);
    }
    pub(crate) fn registerHitbox(&self, box_: i32) -> i32 {
        let mut i: i32 = 0;
        let mut capacity: i32 = 0;
        if (self.i16(data::hitboxCapacity) as i32) <= ((self.i16(data::hitboxCount) as i32) + 1) {
            self.put_i32(
                data::hitboxes,
                self.gameRealloc(
                    self.i32(data::hitboxes),
                    (((self.i16(data::hitboxCapacity) as i32) + 300) as u32).wrapping_mul(4) as i32,
                    0,
                ),
            );
            capacity = (self.i16(data::hitboxCapacity) as i32) + 300;
            i = self.i16(data::hitboxCapacity) as i32;
            'cycle1: while i < capacity {
                self.put_i32(self.i32(data::hitboxes) + i * 4, 0);
                i = i.wrapping_add(1);
            }
            self.put_i16(data::hitboxCapacity, capacity as i16);
        }
        i = 0;
        'cycle2: while i < (self.i16(data::hitboxCapacity) as i32) {
            if !(self.i32(self.i32(data::hitboxes) + i * 4) != 0) {
                self.put_i32(self.i32(data::hitboxes) + i * 4, box_);
                break 'cycle2;
            }
            i = i.wrapping_add(1);
        }
        self.put_i16(
            data::hitboxCount,
            self.i16(data::hitboxCount).wrapping_add(1),
        );
        1
    }
    pub(crate) fn unregisterHitbox(&self, box_: i32) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut entry: i32 = 0;
        if !(self.i32(data::hitboxes) != 0) {
            return;
        }
        i = 0;
        'cycle1: while i < (self.i16(data::hitboxCapacity) as i32) {
            if self.i32(self.i32(data::hitboxes) + i * 4) == box_ {
                self.put_i32(self.i32(data::hitboxes) + i * 4, 0);
                if i < ((self.i16(data::hitboxCapacity) as i32) - 1) {
                    j = i + 1;
                    'cycle2: while j < (self.i16(data::hitboxCapacity) as i32) {
                        entry = self.i32(self.i32(data::hitboxes) + j * 4);
                        if !(entry != 0) {
                            break 'cycle2;
                        }
                        self.put_i32(self.i32(data::hitboxes) + j * 4, 0);
                        self.put_i32(self.i32(data::hitboxes) + (j - 1) * 4, entry);
                        j = j.wrapping_add(1);
                    }
                }
                self.put_i16(
                    data::hitboxCount,
                    self.i16(data::hitboxCount).wrapping_sub(1),
                );
                break 'cycle1;
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn heapSortHitboxes(&self, list: i32, mut last: i32) {
        let mut tmp: i32 = 0;
        let mut root: i32 = 0;
        let mut child: i32 = 0;
        let mut tmp2: i32 = 0;
        let mut root2: i32 = 0;
        let mut child2: i32 = 0;
        let mut tmp3: i32 = 0;
        let mut start: i32 = (last / 2) + 1;
        'cycle1: while start > 0 {
            start = start.wrapping_sub(1);
            root = start;
            child = root * 2;
            'cycle2: while child <= last {
                if (child < last)
                    && (self.f32(
                        ((self.i32(list + (child + 1) * 4) + 80) + field::Hitbox_position)
                            + field::Vec4_z,
                    ) > self.f32(
                        ((self.i32(list + child * 4) + 80) + field::Hitbox_position)
                            + field::Vec4_z,
                    ))
                {
                    child = child.wrapping_add(1);
                }
                if self.f32(
                    ((self.i32(list + root * 4) + 80) + field::Hitbox_position) + field::Vec4_z,
                ) >= self.f32(
                    ((self.i32(list + child * 4) + 80) + field::Hitbox_position) + field::Vec4_z,
                ) {
                    break 'cycle2;
                }
                tmp2 = self.i32(list + root * 4);
                self.put_i32(list + root * 4, self.i32(list + child * 4));
                self.put_i32(list + child * 4, tmp2);
                root = child;
                child = root * 2;
            }
        }
        'cycle3: while last > 0 {
            tmp = self.i32(list + 0);
            self.put_i32(list + 0, self.i32(list + last * 4));
            self.put_i32(list + last * 4, tmp);
            last = last.wrapping_sub(1);
            root2 = start;
            child2 = root2 * 2;
            'cycle4: while child2 <= last {
                if (child2 < last)
                    && (self.f32(
                        ((self.i32(list + (child2 + 1) * 4) + 80) + field::Hitbox_position)
                            + field::Vec4_z,
                    ) > self.f32(
                        ((self.i32(list + child2 * 4) + 80) + field::Hitbox_position)
                            + field::Vec4_z,
                    ))
                {
                    child2 = child2.wrapping_add(1);
                }
                if self.f32(
                    ((self.i32(list + root2 * 4) + 80) + field::Hitbox_position) + field::Vec4_z,
                ) >= self.f32(
                    ((self.i32(list + child2 * 4) + 80) + field::Hitbox_position) + field::Vec4_z,
                ) {
                    break 'cycle4;
                }
                tmp3 = self.i32(list + root2 * 4);
                self.put_i32(list + root2 * 4, self.i32(list + child2 * 4));
                self.put_i32(list + child2 * 4, tmp3);
                root2 = child2;
                child2 = root2 * 2;
            }
        }
    }
    pub(crate) fn sortHitboxes(&self) {
        let mut list: i32 = 0;
        let mut last: i32 = 0;
        let mut i: i32 = 0;
        let mut tmp: i32 = 0;
        if !(self.i16(data::hitboxCapacity) != 0) {
            return;
        }
        if ((self.i16(data::hitboxCount) as i32) > 3) && ((self.i16(data::hitboxCount) as i32) != 0)
        {
            self.heapSortHitboxes(
                self.i32(data::hitboxes),
                (self.i16(data::hitboxCount) as i32) - 1,
            );
        } else {
            last = (self.i16(data::hitboxCount) as i32) - 1;
            list = self.i32(data::hitboxes);
            i = 0;
            'cycle1: while i < last {
                if self
                    .f32(((self.i32(list + i * 4) + 80) + field::Hitbox_position) + field::Vec4_z)
                    > self.f32(
                        ((self.i32(list + (i + 1) * 4) + 80) + field::Hitbox_position)
                            + field::Vec4_z,
                    )
                {
                    tmp = self.i32(list + i * 4);
                    self.put_i32(list + i * 4, self.i32(list + (i + 1) * 4));
                    self.put_i32(list + (i + 1) * 4, tmp);
                }
                i = i.wrapping_add(1);
            }
        }
    }
    pub(crate) fn registerCollisionPlayer(&self, actor: i32, slot: i32) {
        self.put_i32(data::collisionPlayers + slot * 4, actor);
    }
    pub(crate) fn unregisterCollisionPlayer(&self, slot: i32) {
        self.put_i32(data::collisionPlayers + slot * 4, 0);
    }
    pub(crate) fn buildActorList(&self) {
        let locals = self.locals(16);
        let players = locals.at(0);
        let mut player: i32 = 0;
        let mut total: i32 = 0;
        let mut count: i32 = 0;
        let mut j: i32 = 0;
        let mut tmp: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < 2 {
            self.put_i32(players + i * 4, 0);
            i = i.wrapping_add(1);
        }
        count = 0;
        i = 0;
        'cycle2: while i < 2 {
            if self.i32(data::collisionPlayers + i * 4) != 0 {
                self.put_i32(
                    players + {
                        let prior_value = count;
                        count = prior_value.wrapping_add(1);
                        prior_value
                    } * 4,
                    self.i32(data::collisionPlayers + i * 4),
                );
            }
            i = i.wrapping_add(1);
        }
        if count > 1 {
            j = 0;
            'cycle3: while j < (count - 1) {
                if self.f32(
                    ((self.i32(players + j * 4) + 80) + field::Actor_collisionCenter)
                        + field::Vec4_z,
                ) > self.f32(
                    ((self.i32(players + (j + 1) * 4) + 80) + field::Actor_collisionCenter)
                        + field::Vec4_z,
                ) {
                    tmp = self.i32(players + j * 4);
                    self.put_i32(players + j * 4, self.i32(players + (j + 1) * 4));
                    self.put_i32(players + (j + 1) * 4, tmp);
                }
                j = j.wrapping_add(1);
            }
        }
        self.put_i16(data::actorCount, 0);
        i = 0;
        player = 0;
        total = 0;
        'cycle4: while i < (self.i16(data::hitboxCount) as i32) {
            'cycle5: while player < count {
                if !(self.f32(
                    ((self.i32(self.i32(data::hitboxes) + i * 4) + 80) + field::Hitbox_position)
                        + field::Vec4_z,
                ) < self.f32(
                    ((self.i32(players + player * 4) + 80) + field::Actor_collisionCenter)
                        + field::Vec4_z,
                )) {
                    break 'cycle5;
                }
                self.put_i32(
                    self.i32(data::actorList) + total * 4,
                    self.i32(players + player * 4),
                );
                player = player.wrapping_add(1);
                total = total.wrapping_add(1);
            }
            self.put_i32(
                self.i32(data::actorList) + total * 4,
                self.i32(self.i32(data::hitboxes) + i * 4),
            );
            total = total.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        'cycle6: while player < count {
            self.put_i32(
                self.i32(data::actorList) + total * 4,
                self.i32(players + player * 4),
            );
            total = total.wrapping_add(1);
            player = player.wrapping_add(1);
        }
        self.put_i16(data::actorCount, total as i16);
    }
    pub(crate) fn clearHitVolume(&self, box_: i32, index: i32) {
        self.put_i32(
            (((box_ + field::Hitbox_volumes) + index * 48) + 16) + field::HitVolume_type,
            0,
        );
    }
    pub(crate) fn setHitCapsule(&self, box_: i32, start: i32, end: i32, radius: f32, index: i32) {
        let volume: i32 = (box_ + field::Hitbox_volumes) + (index & 1) * 48;
        self.storeVector(volume + field::HitVolume_position, start);
        self.storeVector(volume + field::HitVolume_end, end);
        self.put_f32((volume + field::HitVolume_position) + field::Vec4_w, radius);
        self.put_i32((volume + 16) + field::HitVolume_type, 1);
    }
    pub(crate) fn setHitSphere(&self, box_: i32, position: i32, radius: f32, index: i32) {
        let volume: i32 = (box_ + field::Hitbox_volumes) + (index & 1) * 48;
        self.storeVector(volume + field::HitVolume_position, position);
        self.put_f32((volume + 16) + field::HitVolume_radius, radius);
        self.put_i32((volume + 16) + field::HitVolume_type, 3);
        self.zeroVector(volume + field::HitVolume_direction);
    }
    pub(crate) fn setHitBounds(&self, box_: i32, a: i32, b: i32, mut index: i32) {
        let locals = self.locals(32);
        let sum = locals.at(0);
        let upper = locals.at(16);
        let mut volume: i32 = 0;
        index = index & 1;
        self.defaultVector(sum);
        self.defaultVector(upper);
        volume = (box_ + field::Hitbox_volumes) + index * 48;
        self.maxVector(upper, a, b);
        self.addXYZ(sum, a, b);
        self.scaleXYZ(volume + field::HitVolume_position, 0.5f32, sum);
        self.subtractVector(
            volume + field::HitVolume_halfSize,
            upper,
            volume + field::HitVolume_position,
        );
        self.put_i32((volume + 16) + field::HitVolume_type, 4);
    }
    pub(crate) fn setBodyCylinder(&self, box_: i32, radius: f32, offset: f32, direction: i32) {
        self.put_f32((box_ + 80) + field::Hitbox_radius, radius);
        self.put_f32((box_ + 80) + field::Hitbox_offset, offset);
        self.put_i32((box_ + 80) + field::Hitbox_mode, 2);
        self.storeVector((box_ + 80) + field::Hitbox_direction, direction);
    }
    pub(crate) fn setBodySphere(&self, box_: i32, radius: f32, direction: i32) {
        self.put_f32((box_ + 80) + field::Hitbox_radius, radius);
        self.put_i32((box_ + 80) + field::Hitbox_mode, 3);
        self.storeVector((box_ + 80) + field::Hitbox_direction, direction);
    }
}
