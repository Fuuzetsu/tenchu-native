use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn findPlayerObstacle(
        &self,
        actor: i32,
        next: i32,
        radius: f32,
        offset: f32,
        id: i32,
    ) -> i32 {
        let mut box_: i32 = 0;
        let mut body: i32 = 0;
        let mut direction: i32 = 0;
        let mut farZ: f32 = 0.0f32;
        self.storeVector(data::playerProbe + field::HitVolume_position, next);
        direction = data::playerProbe + field::HitVolume_direction;
        self.storeVector(direction, (actor + 80) + field::Actor_collisionDirection);
        self.put_f32((data::playerProbe + 16) + field::HitVolume_radius, radius);
        self.put_f32((data::playerProbe + 16) + field::HitVolume_offset, offset);
        self.put_i32(
            (data::playerProbe + 16) + field::HitVolume_type,
            self.i32((actor + 80) + field::Actor_collisionMode),
        );
        self.put_i32(data::playerProbeActor, actor);
        self.put_i32(data::playerProbeIndex, 0);
        if self.i16(data::hitboxCount) != 0 {
            farZ = self.f32(next + field::Vec4_z) + radius;
            self.put_i32(data::playerProbeIndex, 0);
            'cycle1: while self.i32(data::playerProbeIndex)
                < (self.i16(data::hitboxCapacity) as i32)
            {
                box_ = self.i32(self.i32(data::hitboxes) + self.i32(data::playerProbeIndex) * 4);
                if !(box_ != 0) {
                    self.put_i32(
                        data::playerProbeIndex,
                        self.i32(data::playerProbeIndex).wrapping_add(1),
                    );
                    continue 'cycle1;
                }
                if (self.f32(((box_ + 80) + field::Hitbox_position) + field::Vec4_z)
                    - self.f32((box_ + 80) + field::Hitbox_radius))
                    > farZ
                {
                    break 'cycle1;
                }
                body = box_ + field::Hitbox_body;
                if self.hitVolumesOverlap(data::playerProbe, body) != 0 {
                    self.put_i16(id, self.i16(box_ + field::Hitbox_id));
                    return box_;
                }
                self.put_i32(
                    data::playerProbeIndex,
                    self.i32(data::playerProbeIndex).wrapping_add(1),
                );
            }
        }
        self.put_i32(data::playerProbeActor, 0);
        0
    }
    pub(crate) fn findEnemyObstacle(
        &self,
        actor: i32,
        next: i32,
        radius: f32,
        offset: f32,
        id: i32,
    ) -> i32 {
        let mut box_: i32 = 0;
        let mut body: i32 = 0;
        let mut direction: i32 = 0;
        let mut farZ: f32 = 0.0f32;
        let mut nearZ: f32 = 0.0f32;
        self.put_i32(data::enemyProbeActor, actor);
        self.put_i32(data::enemyProbeIndex, 0);
        self.storeVector(data::enemyProbe + field::HitVolume_position, next);
        direction = data::enemyProbe + field::HitVolume_direction;
        self.storeVector(direction, (actor + 80) + field::Actor_collisionDirection);
        self.put_f32((data::enemyProbe + 16) + field::HitVolume_radius, radius);
        self.put_f32((data::enemyProbe + 16) + field::HitVolume_offset, offset);
        self.put_i32(
            (data::enemyProbe + 16) + field::HitVolume_type,
            self.i32((actor + 80) + field::Actor_collisionMode),
        );
        if self.i16(data::hitboxCount) != 0 {
            farZ = self.f32(next + field::Vec4_z) + radius;
            nearZ = self.f32(next + field::Vec4_z) - radius;
            self.put_i32(data::enemyProbeIndex, 0);
            'cycle1: while self.i32(data::enemyProbeIndex) < (self.i16(data::hitboxCapacity) as i32)
            {
                box_ = self.i32(self.i32(data::hitboxes) + self.i32(data::enemyProbeIndex) * 4);
                if !(box_ != 0) || (box_ == actor) {
                    self.put_i32(
                        data::enemyProbeIndex,
                        self.i32(data::enemyProbeIndex).wrapping_add(1),
                    );
                    continue 'cycle1;
                }
                if (self.f32(((box_ + 80) + field::Hitbox_position) + field::Vec4_z)
                    + self.f32((box_ + 80) + field::Hitbox_radius))
                    < nearZ
                {
                    self.put_i32(
                        data::enemyProbeIndex,
                        self.i32(data::enemyProbeIndex).wrapping_add(1),
                    );
                    continue 'cycle1;
                }
                if (self.f32(((box_ + 80) + field::Hitbox_position) + field::Vec4_z)
                    - self.f32((box_ + 80) + field::Hitbox_radius))
                    > farZ
                {
                    break 'cycle1;
                }
                body = box_ + field::Hitbox_body;
                if self.hitVolumesOverlap(data::enemyProbe, body) != 0 {
                    self.put_i16(id, self.i16(box_ + field::Hitbox_id));
                    return box_;
                }
                self.put_i32(
                    data::enemyProbeIndex,
                    self.i32(data::enemyProbeIndex).wrapping_add(1),
                );
            }
        }
        self.put_i32(data::enemyProbeActor, 0);
        0
    }
    pub(crate) fn playerOverlapId(
        &self,
        player: i32,
        next: i32,
        radius: f32,
        offset: f32,
        type_: i32,
    ) -> i32 {
        let locals = self.locals(48);
        let probe = locals.at(0);
        let mut body: i32 = 0;
        if player != 0 {
            self.storeVector(probe + field::HitVolume_position, next);
            self.put_f32((probe + 16) + field::HitVolume_radius, radius);
            self.put_f32((probe + 16) + field::HitVolume_offset, offset);
            self.put_i32((probe + 16) + field::HitVolume_type, type_);
            self.defaultVector(probe + field::HitVolume_direction);
            body = player + field::Actor_body;
            if self.hitVolumesOverlap(probe, body) != 0 {
                return self.i16(player + field::Actor_id) as i32;
            }
        }
        0
    }
    pub(crate) fn findTouchingPlayer(
        &self,
        next: i32,
        radius: f32,
        offset: f32,
        type_: i32,
        id: i32,
    ) -> i32 {
        let mut player: i32 = 0;
        self.put_u32(data::collisionSlot, 0);
        'cycle1: while self.u32(data::collisionSlot) < self.u32(data::playerCount) {
            player = self.i32(data::collisionPlayers + (self.u32(data::collisionSlot) as i32) * 4);
            if player != 0 {
                self.put_i16(
                    id,
                    self.playerOverlapId(player, next, radius, offset, type_) as i16,
                );
                if self.i16(id) != 0 {
                    return player;
                }
            }
            self.put_u32(
                data::collisionSlot,
                self.u32(data::collisionSlot).wrapping_add(1),
            );
        }
        0
    }
    pub(crate) fn findTouchingPartner(
        &self,
        actor: i32,
        next: i32,
        radius: f32,
        offset: f32,
        type_: i32,
        id: i32,
    ) -> i32 {
        let mut player: i32 = 0;
        let mut self_: i32 = 0;
        self.put_u32(data::collisionSlot, 0);
        self_ = actor;
        'cycle1: while self.u32(data::collisionSlot) < self.u32(data::playerCount) {
            player = self.i32(data::collisionPlayers + (self.u32(data::collisionSlot) as i32) * 4);
            if (player != 0) && (player != self_) {
                self.put_i16(
                    id,
                    self.playerOverlapId(player, next, radius, offset, type_) as i16,
                );
                if self.i16(id) != 0 {
                    return player;
                }
            }
            self.put_u32(
                data::collisionSlot,
                self.u32(data::collisionSlot).wrapping_add(1),
            );
        }
        0
    }
}
