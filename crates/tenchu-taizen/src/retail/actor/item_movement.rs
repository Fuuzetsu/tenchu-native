use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn applyItemMotion(&self, item: i32, position: i32) {
        self.setItemRotation(
            item + field::HeldObject_model,
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item,
        );
        self.setItemPosition(item + field::HeldObject_model, position, item);
    }
    pub(crate) fn decelerateItem(&self, item: i32) {
        {
            let place = (item + field::HeldObject_velocity) + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place) + self.f32(item + field::HeldObject_verticalAccel),
            );
        };
        if {
            let place = item + field::HeldObject_speed;
            let changed = self.put_f32(place, self.f32(place) - 0.05999999865889549f32);
            changed
        } <= 0.0f32
        {
            self.put_f32(item + field::HeldObject_speed, 0.0f32);
        }
    }
    pub(crate) fn moveItem10003(&self, item: i32, velocity: i32) {
        let locals = self.locals(16);
        let position = locals.at(0);
        let mut contact: i32 = 0;
        self.defaultVector(position);
        contact = self.moveItem(
            item,
            velocity,
            position,
            item + field::HeldObject_contactNormal,
            item + field::HeldObject_flags,
        );
        self.applyItemMotion(item, position);
        if (contact & 2) != 0 {
            if (contact & 8) != 0 {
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
                return;
            }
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
            {
                let place = (item + field::HeldObject_velocity) + field::Vec4_y;
                self.put_f32(place, self.f32(place) - 10.0f32);
            };
        } else if contact != 0 {
            if (contact & 4) != 0 {
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 0.0f32);
            }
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
    }
    pub(crate) fn moveItem10010(&self, item: i32) {
        let locals = self.locals(16);
        let position = locals.at(0);
        let mut origin: i32 = 0;
        let mut contact: i32 = 0;
        self.defaultVector(position);
        contact = self.moveItem(
            item,
            item + field::HeldObject_velocity,
            position,
            item + field::HeldObject_contactNormal,
            item + field::HeldObject_flags,
        );
        origin = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
        self.storeVector(
            origin,
            (item + field::HeldObject_model) + field::ItemModel_position,
        );
        self.applyItemMotion(item, position);
        if (contact & 2) != 0 {
            if (contact & 8) != 0 {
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
                        ) + 12,
                    ),
                );
                self.disableItemHit(item);
            }
        } else if contact != 0 {
            if !((self.u32(item + field::HeldObject_flags) & 0x40000) != 0) {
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
                self.disableItemHit(item);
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
                self.disableItemHit(item);
            }
        } else {
            self.decelerateItem(item);
        }
    }
    pub(crate) fn restorePickup(&self, item: i32) {
        self.setItemAction(
            item,
            self.i32(
                self.i32(
                    (data::itemTypes
                        + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32)
                            - 10000)
                            * 12)
                        + field::ItemType_actions,
                ) + 12,
            ),
        );
        self.put_f32(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
            10.0f32,
        );
        self.put_f32(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_offset,
            -10.0f32,
        );
        self.initPickupVolume(item);
        self.enableItemHit(item);
    }
    pub(crate) fn moveItem10031(&self, item: i32) {
        let locals = self.locals(16);
        let position = locals.at(0);
        let mut contact: i32 = 0;
        self.defaultVector(position);
        contact = self.moveItem(
            item,
            item + field::HeldObject_velocity,
            position,
            item + field::HeldObject_contactNormal,
            item + field::HeldObject_flags,
        );
        self.applyItemMotion(item, position);
        if (contact & 2) != 0 {
            if (contact & 8) != 0 {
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
                self.restorePickup(item);
                self.put_f32(
                    ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_x,
                    60.0f32 * 0.01745329238474369f32,
                );
                self.setItemRotation(
                    item + field::HeldObject_model,
                    (item + field::HeldObject_hit) + field::Hitbox_rotation,
                    item,
                );
            }
        } else if contact != 0 {
            if !((self.u32(item + field::HeldObject_flags) & 0x40000) != 0) {
                self.restorePickup(item);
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
                self.put_f32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                    10.0f32,
                );
                self.put_f32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_offset,
                    -10.0f32,
                );
            }
        } else {
            self.decelerateItem(item);
        }
    }
    pub(crate) fn traceItemPath(
        &self,
        origin: i32,
        radius: f32,
        velocity: i32,
        position: i32,
    ) -> i32 {
        let locals = self.locals(1088);
        let used = locals.at(0);
        let hit = locals.at(16);
        let delta = locals.at(256);
        let normal = locals.at(272);
        let contacts = locals.at(288);
        let mut i: i32 = 0;
        let mut contact: i32 = 0;
        self.defaultVector(normal);
        self.defaultVector(delta);
        self.storeVector(position, origin);
        self.storeVector(delta, velocity);
        self.squareRoot(
            (self.f32(delta + field::Vec4_x) * self.f32(delta + field::Vec4_x))
                + (self.f32(delta + field::Vec4_z) * self.f32(delta + field::Vec4_z)),
        );
        if self.traceTerrainContacts(
            position,
            radius,
            delta,
            hit,
            0x60000,
            0,
            contacts + field::ContactWorkspace_hits,
            16,
            used,
            0,
        ) != 0
        {
            if self.i16(hit + field::TerrainHit_count) != 0 {
                self.put_f32(
                    position + field::Vec4_x,
                    self.f32((hit + field::TerrainHit_point) + field::Vec4_x),
                );
                self.put_f32(
                    position + field::Vec4_y,
                    self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
                );
                self.put_f32(
                    position + field::Vec4_z,
                    self.f32((hit + field::TerrainHit_point) + field::Vec4_z),
                );
                return 1;
            }
            i = 0;
            'cycle1: while i < self.i32(used) {
                contact = (contacts + field::ContactWorkspace_hits) + i * 48;
                if self.f32(contact + field::Contact_distance) < radius {
                    self.put_f32(
                        position + field::Vec4_x,
                        self.f32((contact + field::Contact_point) + field::Vec4_x),
                    );
                    self.put_f32(
                        position + field::Vec4_y,
                        self.f32((contact + field::Contact_point) + field::Vec4_y),
                    );
                    self.put_f32(
                        position + field::Vec4_z,
                        self.f32((contact + field::Contact_point) + field::Vec4_z),
                    );
                    return 1;
                }
                i = i.wrapping_add(1);
            }
        }
        self.put_f32(position + field::Vec4_w, 1.0f32);
        self.addXYZ(position, position, delta);
        0
    }
    pub(crate) fn moveItem(
        &self,
        item: i32,
        velocity: i32,
        position: i32,
        result: i32,
        flags: i32,
    ) -> i32 {
        let locals = self.locals(1152);
        let mut contact: i32 = 0;
        let used = locals.at(0);
        let hit = locals.at(16);
        let normal = locals.at(256);
        let push = locals.at(272);
        let tangent = locals.at(288);
        let sum = locals.at(304);
        let delta = locals.at(320);
        let origin = locals.at(336);
        let contacts = locals.at(352);
        let mut minX: f32 = 0.0f32;
        let mut maxX: f32 = 0.0f32;
        let mut minZ: f32 = 0.0f32;
        let mut maxZ: f32 = 0.0f32;
        let mut nearest: f32 = 0.0f32;
        let mut reach: f32 = 0.0f32;
        let mut overlap: f32 = 0.0f32;
        let mut i: i32 = 0;
        let mut hasNormal: i32 = 0;
        let mut slope: i32 = 0;
        let mut surface: i32 = 0;
        let mut height: f32 = 0.0f32;
        let mut correction: f32 = 0.0f32;
        let mut start: i32 = 0;
        let mut total: i32 = 0;
        let mut total2: i32 = 0;
        let mut offset: i32 = 0;
        let mut other: i32 = 0;
        let mut total3: i32 = 0;
        let mut wall: i32 = 0;
        let mut total4: i32 = 0;
        let mut offset2: i32 = 0;
        contact = 0;
        nearest = 0.0f32;
        hasNormal = 0;
        slope = 0;
        self.defaultVector(normal);
        self.defaultVector(push);
        self.defaultVector(tangent);
        self.defaultVector(sum);
        self.defaultVector(delta);
        self.defaultVector(origin);
        minX = {
            minZ = {
                maxX = {
                    maxZ = 0.0f32;
                    maxZ
                };
                maxX
            };
            minZ
        };
        self.storeVector(delta, velocity);
        self.storeVector(
            position,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
        );
        start = origin;
        self.storeVector(
            start,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
        );
        height = self.f32(
            (data::itemTypes
                + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32) - 10000)
                    * 12)
                + field::ItemType_height,
        );
        {
            let place = origin + field::Vec4_y;
            self.put_f32(place, self.f32(place) + (height - 10.0f32));
        };
        self.zeroVector(sum);
        reach = self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius)
            + self.squareRoot(
                (self.f32(delta + field::Vec4_x) * self.f32(delta + field::Vec4_x))
                    + (self.f32(delta + field::Vec4_z) * self.f32(delta + field::Vec4_z)),
            );
        {
            let place = flags;
            self.put_u32(place, self.u32(place) & ((!0x60000) as u32));
        };
        if self.traceTerrainContacts(
            origin,
            self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius),
            delta,
            hit,
            0x2060000,
            0,
            contacts + field::ContactWorkspace_hits,
            16,
            used,
            0,
        ) != 0
        {
            if self.i16(hit + field::TerrainHit_count) != 0 {
                self.getFaceNormal(normal, hit + field::TerrainHit_face);
                if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 0x2000000)
                    != 0
                {
                    contact = contact | 16;
                }
                if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 0x20000)
                    != 0
                {
                    if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 128)
                        != 0
                    {
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x20000);
                        };
                    }
                    if self.f32(normal + field::Vec4_y) > -0.699999988079071f32 {
                        total = sum;
                        self.addXYZ(total, total, normal);
                        hasNormal = 1;
                        slope = 1;
                    }
                    self.put_f32(
                        position + field::Vec4_y,
                        self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
                    );
                    self.put_f32(delta + field::Vec4_y, 0.0f32);
                    contact = contact | 2;
                    surface = (self
                        .u32((hit + field::TerrainHit_face) + field::TerrainFace_tags)
                        .wrapping_shr(8)
                        & 7) as i32;
                    if (self.terrainType(surface as u8) as i32) == 15 {
                        contact = contact | 8;
                    }
                } else {
                    if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags)
                        & 0x400000)
                        != 0
                    {
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x40000);
                        };
                    }
                    if self.f32(normal + field::Vec4_y) > 0.699999988079071f32 {
                        self.put_f32(delta + field::Vec4_y, 0.0f32);
                        {
                            let place = sum + field::Vec4_y;
                            self.put_f32(place, self.f32(place) + 1.0f32);
                        };
                        contact = contact | 4;
                    } else {
                        total2 = sum;
                        self.addXYZ(total2, total2, normal);
                        hasNormal = 1;
                        overlap = reach - self.f32(hit + field::TerrainHit_distance);
                        if nearest > overlap {
                            nearest = overlap;
                        }
                        offset = push;
                        self.scaleXYZ(offset, overlap, normal);
                        'cycle1: loop {
                            if minX > self.f32(push + field::Vec4_x) {
                                minX = self.f32(push + field::Vec4_x);
                            } else if maxX < self.f32(push + field::Vec4_x) {
                                maxX = self.f32(push + field::Vec4_x);
                            }
                            if !(0 != 0) {
                                break 'cycle1;
                            }
                        }
                        'cycle2: loop {
                            if minZ > self.f32(push + field::Vec4_z) {
                                minZ = self.f32(push + field::Vec4_z);
                            } else if maxZ < self.f32(push + field::Vec4_z) {
                                maxZ = self.f32(push + field::Vec4_z);
                            }
                            if !(0 != 0) {
                                break 'cycle2;
                            }
                        }
                        contact = contact | 1;
                    }
                }
            }
            if !(slope != 0) {
                i = 0;
                'cycle3: while i < self.i32(used) {
                    other = (contacts + field::ContactWorkspace_hits) + i * 48;
                    if self.f32(other + field::Contact_distance)
                        < self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius)
                    {
                        self.copyTerrainFace(
                            hit + field::TerrainHit_otherFace,
                            self.i32(other + field::Contact_triangle),
                        );
                        self.getFaceNormal(normal, hit + field::TerrainHit_otherFace);
                        if (self.u32((hit + field::TerrainHit_otherFace) + field::TerrainFace_tags)
                            & 0x2000000)
                            != 0
                        {
                            contact = contact | 16;
                        }
                        if (self.u32((hit + field::TerrainHit_otherFace) + field::TerrainFace_tags)
                            & 0x20000)
                            != 0
                        {
                            if (self
                                .u32((hit + field::TerrainHit_otherFace) + field::TerrainFace_tags)
                                & 128)
                                != 0
                            {
                                {
                                    let place = item + field::HeldObject_flags;
                                    self.put_u32(place, self.u32(place) | 0x20000);
                                };
                            }
                            if self.f32(normal + field::Vec4_y) > -0.699999988079071f32 {
                                total3 = sum;
                                self.addXYZ(total3, total3, normal);
                                hasNormal = 1;
                            }
                            self.put_f32(
                                position + field::Vec4_y,
                                self.f32((other + field::Contact_point) + field::Vec4_y),
                            );
                            self.put_f32(delta + field::Vec4_y, 0.0f32);
                            contact = contact | 2;
                            surface = (self
                                .u32((hit + field::TerrainHit_otherFace) + field::TerrainFace_tags)
                                .wrapping_shr(8)
                                & 7) as i32;
                            if (self.terrainType(surface as u8) as i32) == 15 {
                                contact = contact | 8;
                            }
                        } else if (self
                            .u32((hit + field::TerrainHit_otherFace) + field::TerrainFace_tags)
                            & 0x40000)
                            != 0
                        {
                            if (self
                                .u32((hit + field::TerrainHit_otherFace) + field::TerrainFace_tags)
                                & 0x400000)
                                != 0
                            {
                                {
                                    let place = item + field::HeldObject_flags;
                                    self.put_u32(place, self.u32(place) | 0x40000);
                                };
                            }
                            wall = 1;
                            if (self.f32(normal + field::Vec4_y) > 0.699999988079071f32)
                                && (self.f32(delta + field::Vec4_y) < 0.0f32)
                            {
                                self.put_f32(delta + field::Vec4_y, 1.0f32);
                                {
                                    let place = sum + field::Vec4_y;
                                    self.put_f32(place, self.f32(place) + 1.0f32);
                                };
                                contact = contact | 4;
                                wall = 0;
                            }
                            if wall != 0 {
                                total4 = sum;
                                self.addXYZ(total4, total4, normal);
                                hasNormal = 1;
                                contact = contact | 1;
                                overlap = reach - self.f32(other + field::Contact_distance);
                                if nearest > overlap {
                                    nearest = overlap;
                                }
                                offset2 = push;
                                self.scaleXYZ(offset2, overlap, normal);
                                'cycle4: loop {
                                    if minX > self.f32(push + field::Vec4_x) {
                                        minX = self.f32(push + field::Vec4_x);
                                    } else if maxX < self.f32(push + field::Vec4_x) {
                                        maxX = self.f32(push + field::Vec4_x);
                                    }
                                    if !(0 != 0) {
                                        break 'cycle4;
                                    }
                                }
                                'cycle5: loop {
                                    if minZ > self.f32(push + field::Vec4_z) {
                                        minZ = self.f32(push + field::Vec4_z);
                                    } else if maxZ < self.f32(push + field::Vec4_z) {
                                        maxZ = self.f32(push + field::Vec4_z);
                                    }
                                    if !(0 != 0) {
                                        break 'cycle5;
                                    }
                                }
                                if ((self.f32(delta + field::Vec4_x) > 0.0f32)
                                    && (self.f32(normal + field::Vec4_x) < 0.0f32))
                                    || ((self.f32(delta + field::Vec4_x) < 0.0f32)
                                        && (self.f32(normal + field::Vec4_x) > 0.0f32))
                                {
                                    contact = contact | 1;
                                }
                                if ((self.f32(delta + field::Vec4_z) > 0.0f32)
                                    && (self.f32(normal + field::Vec4_z) < 0.0f32))
                                    || ((self.f32(delta + field::Vec4_z) < 0.0f32)
                                        && (self.f32(normal + field::Vec4_z) > 0.0f32))
                                {
                                    contact = contact | 1;
                                }
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
        }
        if (contact & (1 | 4)) != 0 {
            correction = minX + maxX;
            {
                let place = delta + field::Vec4_x;
                self.put_f32(place, self.f32(place) + correction);
            };
            correction = minZ + maxZ;
            {
                let place = delta + field::Vec4_z;
                self.put_f32(place, self.f32(place) + correction);
            };
        }
        self.addXYZ(position, position, delta);
        if (contact & 2) != 0 {
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) & ((!0x40000) as u32));
            };
        }
        if hasNormal != 0 {
            self.normalizeXYZ(result, sum);
        }
        contact
    }
    pub(crate) fn moveGroundItem(&self, item: i32, velocity: i32, position: i32) -> i32 {
        let locals = self.locals(1184);
        let surface = locals.at(0);
        let used = locals.at(16);
        let count = locals.at(32);
        let hit = locals.at(48);
        let origin = locals.at(288);
        let delta = locals.at(304);
        let normal = locals.at(320);
        let sum = locals.at(336);
        let direction = locals.at(352);
        let contacts = locals.at(368);
        let mut reach: f32 = 0.0f32;
        let mut minX: f32 = 0.0f32;
        let mut maxX: f32 = 0.0f32;
        let mut minZ: f32 = 0.0f32;
        let mut maxZ: f32 = 0.0f32;
        let mut value: f32 = 0.0f32;
        let mut floor: f32 = 0.0f32;
        let mut i: i32 = 0;
        let mut grounded: i32 = 0;
        let mut result: i32 = 0;
        let mut start: i32 = 0;
        let mut offset: i32 = 0;
        let mut other: i32 = 0;
        let mut total: i32 = 0;
        self.put_i32(count, 0);
        grounded = 0;
        result = 0;
        self.defaultVector(origin);
        self.defaultVector(delta);
        self.defaultVector(normal);
        self.defaultVector(sum);
        self.defaultVector(direction);
        self.addVector(
            position,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            velocity,
        );
        start = origin;
        self.storeVector(
            start,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
        );
        {
            let place = origin + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 15.0f32);
        };
        self.normalizeXYZ(direction, velocity);
        reach = self.squareRoot(
            (self.f32(velocity + field::Vec4_x) * self.f32(velocity + field::Vec4_x))
                + (self.f32(velocity + field::Vec4_z) * self.f32(velocity + field::Vec4_z)),
        );
        reach = reach + self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius);
        offset = delta;
        self.scaleXYZ(offset, reach, direction);
        self.zeroVector(sum);
        if self.f32(delta + field::Vec4_x) < 0.0f32 {
            minX = self.f32(delta + field::Vec4_x);
            maxX = 0.0f32;
        } else {
            minX = 0.0f32;
            maxX = self.f32(delta + field::Vec4_x);
        }
        if self.f32(delta + field::Vec4_z) < 0.0f32 {
            minZ = self.f32(delta + field::Vec4_z);
            maxZ = 0.0f32;
        } else {
            minZ = 0.0f32;
            maxZ = self.f32(delta + field::Vec4_z);
        }
        if self.traceTerrainContacts(
            origin,
            self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius),
            velocity,
            hit,
            0x840000,
            0,
            contacts,
            16,
            used,
            0,
        ) != 0
        {
            if self.i16(hit + field::TerrainHit_count) != 0 {
                self.getFaceNormal(normal, hit + field::TerrainHit_face);
                reach = reach - self.f32(hit + field::TerrainHit_distance);
                {
                    let place = position + field::Vec4_x;
                    self.put_f32(
                        place,
                        self.f32(place) + (self.f32(normal + field::Vec4_x) * reach),
                    );
                };
                {
                    let place = position + field::Vec4_z;
                    self.put_f32(
                        place,
                        self.f32(place) + (self.f32(normal + field::Vec4_z) * reach),
                    );
                };
                return 1;
            }
            i = 0;
            'cycle1: while i < self.i32(used) {
                other = contacts + i * 48;
                if self.f32(other + field::Contact_distance)
                    < self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius)
                {
                    reach = self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius)
                        - self.f32(other + field::Contact_distance);
                    self.copyTerrainFace(
                        hit + field::TerrainHit_otherFace,
                        self.i32(other + field::Contact_triangle),
                    );
                    self.getFaceNormal(normal, hit + field::TerrainHit_otherFace);
                    if self.f32(normal + field::Vec4_y).abs() < 0.8999999761581421f32 {
                        value = self.f32(normal + field::Vec4_x) * reach;
                        'cycle2: loop {
                            if minX > value {
                                minX = value;
                            } else if maxX < value {
                                maxX = value;
                            }
                            if !(0 != 0) {
                                break 'cycle2;
                            }
                        }
                        value = self.f32(normal + field::Vec4_z) * reach;
                        'cycle3: loop {
                            if minZ > value {
                                minZ = value;
                            } else if maxZ < value {
                                maxZ = value;
                            }
                            if !(0 != 0) {
                                break 'cycle3;
                            }
                        }
                        total = sum;
                        self.addXYZ(total, total, normal);
                        result = 1;
                        if self.dotXYZ(direction, normal) <= 0.0f32 {
                            return result;
                        }
                        self.put_i32(count, self.i32(count).wrapping_add(1));
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        if self.i32(count) != 0 {
            {
                let place = position + field::Vec4_x;
                self.put_f32(place, self.f32(place) + (minX + maxX));
            };
            {
                let place = position + field::Vec4_z;
                self.put_f32(place, self.f32(place) + (minZ + maxZ));
            };
        }
        if (self.f32(velocity + field::Vec4_x) != 0.0f32)
            || (self.f32(velocity + field::Vec4_z) != 0.0f32)
        {
            if (self.checkItemObstacles(item, self.i32(data::terrainTrace), position) & !0x10000)
                != 0
            {
                self.normalizeInPlace(item + field::HeldObject_contactNormal);
                if self.dotXYZ(direction, item + field::HeldObject_contactNormal) <= 0.0f32 {
                    result = 1;
                }
            }
        }
        self.storeVector(origin, position);
        {
            let place = origin + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 20.0f32);
        };
        self.put_f32(
            delta + field::Vec4_x,
            self.put_f32(delta + field::Vec4_z, 0.0f32),
        );
        self.put_f32(delta + field::Vec4_y, 30.0f32);
        if (self.traceTerrainWithNormal(
            origin,
            self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius),
            delta,
            hit,
            0x20080,
            0,
            1,
        ) != 0)
            && (self.i16(hit + field::TerrainHit_count) != 0)
        {
            self.put_f32(
                position + field::Vec4_y,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
            );
            grounded = 1;
            if (self.terrainType(
                (self
                    .u32((hit + field::TerrainHit_face) + field::TerrainFace_tags)
                    .wrapping_shr(8)
                    & 7) as u8,
            ) as i32)
                == 15
            {
                return 4;
            }
        }
        {
            let place = origin + field::Vec4_y;
            self.put_f32(place, self.f32(place) + self.f32(delta + field::Vec4_y));
        };
        floor = self.itemSupportHeight(origin, normal, count, surface);
        if grounded != 0 {
            self.put_f32(origin + field::Vec4_y, self.f32(position + field::Vec4_y));
        }
        if floor <= self.f32(origin + field::Vec4_y) {
            self.put_f32(position + field::Vec4_y, floor);
            grounded = 1;
            if (self.terrainType(self.u8(surface)) as i32) == 15 {
                return 4;
            }
            if self.i32(count) == 1 {
                self.put_f32(
                    position + field::Vec4_x,
                    self.f32(position + field::Vec4_x)
                        + (self.f32(normal + field::Vec4_x)
                            * self
                                .f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius)),
                );
                self.put_f32(
                    position + field::Vec4_z,
                    self.f32(position + field::Vec4_z)
                        + (self.f32(normal + field::Vec4_z)
                            * self
                                .f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius)),
                );
                grounded = 0;
            }
        }
        if !(grounded != 0) {
            result = result | 2;
        }
        result
    }
    pub(crate) fn checkItemObstacles(&self, item: i32, trace: i32, position: i32) -> i32 {
        0
    }
    pub(crate) fn itemSupportHeight(
        &self,
        position: i32,
        normal: i32,
        wall: i32,
        surface: i32,
    ) -> f32 {
        0.0f32
    }
}
