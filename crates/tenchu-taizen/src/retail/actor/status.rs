use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actorMovementMode(&self, actor: i32) -> i32 {
        if (self.u64(actor + field::Actor_actionFlags) & 256) != 0 {
            return 2;
        }
        if ((self.u16(actor + field::Actor_modifiers) as i32) & 16) != 0 {
            return 3;
        }
        if ((self.u16(actor + field::Actor_modifiers) as i32) & 8) != 0 {
            return 2;
        }
        if ((self.u16(actor + field::Actor_modifiers) as i32) & 32) != 0 {
            return 1;
        }
        0
    }
    pub(crate) fn placeActor(&self, actor: i32, position: i32, yaw: f32) {
        self.put_f32(
            (actor + field::Actor_rotation) + field::Vec4_x,
            self.put_f32((actor + field::Actor_rotation) + field::Vec4_z, 0.0f32),
        );
        self.put_f32(
            (actor + field::Actor_rotation) + field::Vec4_y,
            self.wrapAngle(yaw),
        );
        self.setModelRotation(
            actor + field::Actor_model,
            actor + field::Actor_rotation,
            actor,
        );
        self.setModelPosition(actor + field::Actor_model, position, actor);
        self.storeVector(actor + field::Actor_position, position);
        self.storeVector(actor + field::Actor_previousPosition, position);
    }
    pub(crate) fn actorBusy(&self, actor: i32) -> i32 {
        if !(actor != 0) {
            return 2;
        }
        ((self.u64(actor + field::Actor_actionFlags) & 0x20000000e264) != 0) as i32
    }
    pub(crate) fn actorDeathState(&self, actor: i32) -> i32 {
        if !(actor != 0) {
            return 0;
        }
        if (self.u32(actor + field::Actor_flags) & 0x10000000) != 0 {
            return 3;
        }
        if (self.u64(actor + field::Actor_actionFlags) & 32) != 0 {
            if (self.itemQuantity(0x2734, actor + field::Actor_inventory) == 0)
                && (self.i32(actor + field::Actor_action) != 101)
            {
                return 2;
            }
        }
        1
    }
    pub(crate) fn actorHealthState(&self, actor: i32) -> i32 {
        if !(actor != 0) {
            return 0;
        }
        if (self.u32(actor + field::Actor_flags) & 0x10000000) != 0 {
            return 3;
        }
        if self.f32(actor + field::Actor_health) < 1.0f32 {
            if (self.itemQuantity(0x2734, actor + field::Actor_inventory) == 0)
                && (self.i32(actor + field::Actor_action) != 101)
            {
                return 2;
            }
        }
        1
    }
    pub(crate) fn playerMissionState(&self, actor: i32) -> i32 {
        if !(actor != 0) {
            return 0;
        }
        if (self.i16(data::activeStealthKills) as i32) != 0 {
            return 7;
        }
        if (self.u64(actor + field::Actor_actionFlags) & 0x6200) != 0 {
            return 5;
        }
        match self.i32(actor + field::Actor_action) {
            101 => {
                return 4;
            }
            75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84 | 66 => {
                return 5;
            }
            _ => {}
        }
        if (self.i16(data::missionLock) as i32) != 0 {
            return 8;
        }
        if self.f32(actor + field::Actor_health) < 1.0f32 {
            if !((self.u32(actor + field::Actor_flags) & 0x10000000) != 0)
                && (self.itemQuantity(0x2734, actor + field::Actor_inventory) != 0)
            {
                return 4;
            }
            return 2;
        }
        1
    }
    pub(crate) fn terrainType(&self, index: u8) -> u8 {
        if self.i32(data::terrainTypes) == 0 {
            return 0;
        }
        self.u8(self.i32(data::terrainTypes) + (index as i32) * 1)
    }
    pub(crate) fn actorTerrainType(&self, actor: i32) -> u8 {
        let mut type_: u8 = 0;
        if actor != 0 {
            type_ = self.terrainType(self.u8(actor + field::Actor_terrainIndex));
        }
        type_
    }
    pub(crate) fn playerTerrainActions(&self, actor: i32) -> i32 {
        let mut flags: i32 = 0;
        match self.actorTerrainType(actor) as i32 {
            13 | 10 | 14 | 15 | 16 => {
                if (self.isPlayer(actor) != 0)
                    && !((self.u64(actor + field::Actor_actionFlags) & 578) != 0)
                {
                    match self.i32(actor + field::Actor_motion) {
                        71 | 72 | 74 | 76 | 78 | 201 | 202 | 203 | 205 => {
                            return flags;
                        }
                        _ => {}
                    }
                    flags = flags | 1;
                    if !(((self.u16(actor + field::Actor_modifiers) as i32) & 32) != 0) {
                        flags = flags | 2;
                    }
                }
            }
            _ => {}
        }
        flags
    }
    pub(crate) fn faceActorTarget(&self, actor: i32, fraction: f32) {
        let mut angle: f32 = 0.0f32;
        let mut delta: f32 = 0.0f32;
        if self.i32(actor + field::Actor_target) != 0 {
            angle = self.yawBetween(
                (self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter,
                (actor + 80) + field::Actor_collisionCenter,
            );
            delta = angle - self.f32((actor + field::Actor_rotation) + field::Vec4_y);
            if delta > 3.1415927410125732f32 {
                delta = delta - 6.2831854820251465f32;
            } else if delta < -3.1415927410125732f32 {
                delta = delta + 6.2831854820251465f32;
            }
            self.turnActor(actor, delta * fraction);
            return;
        }
    }
}
