use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn clearWeaponEffect(&self, actor: i32, hand: i32) {
        if hand != 0 {
            {
                let place = (actor + field::Actor_weapon) + field::WeaponState_flags;
                self.put_i16(place, ((self.i16(place) as i32) & !4) as i16);
            };
        } else {
            {
                let place = (actor + field::Actor_weapon) + field::WeaponState_flags;
                self.put_i16(place, ((self.i16(place) as i32) & !2) as i16);
            };
        }
    }
    pub(crate) fn clearWeaponHit(&self, actor: i32, hand: i32) {
        self.put_i8(
            ((actor + field::Actor_weapon) + field::WeaponState_hitType) + hand,
            0,
        );
    }
    pub(crate) fn advanceHitSerial(&self, actor: i32) {
        if ({
            let place = data::hitSerial;
            let prior_value = self.u16(place);
            let changed = self.put_u16(place, prior_value.wrapping_add(1));
            changed
        } as i32)
            > 0xc34f
        {
            self.put_u16(data::hitSerial, 0);
        }
        self.put_u16(actor + field::Actor_hitSerial, self.u16(data::hitSerial));
    }
    pub(crate) fn drawWeapon(&self, actor: i32) {
        let mut keep: i32 = 0;
        {
            let place = (actor + field::Actor_weapon) + field::WeaponState_flags;
            self.put_i16(place, ((self.i16(place) as i32) | 1) as i16);
        };
        {
            let place = (actor + field::Actor_weapon) + field::WeaponState_restore;
            self.put_i16(place, ((self.i16(place) as i32) & !2) as i16);
        };
        keep =
            self.i32(self.i32(actor + field::Actor_profile) + field::ActorProfile_keepWeaponPart);
        if ((self.isPlayer(actor) != 0)
            && (((self.u16(actor + field::Actor_modifiers) as i32) & 128) != 0))
            && ((self.u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_id) as i32)
                != 6)
        {
            keep = 1;
        }
        if !(keep != 0) {
            {
                let place = (actor + field::Actor_model) + field::ActorModel_parts;
                self.put_u32(place, self.u32(place) & ((!1) as u32));
            };
        }
        self.saveAction(
            (actor + field::Actor_weapon) + field::WeaponState_action,
            actor,
        );
    }
    pub(crate) fn sheatheWeapon(&self, actor: i32) {
        {
            let place = (actor + field::Actor_weapon) + field::WeaponState_flags;
            self.put_i16(place, ((self.i16(place) as i32) & !1) as i16);
        };
        {
            let place = (actor + field::Actor_model) + field::ActorModel_parts;
            self.put_u32(place, self.u32(place) | 1);
        };
    }
    pub(crate) fn sheatheForAction(&self, actor: i32) {
        {
            let place = (actor + field::Actor_weapon) + field::WeaponState_flags;
            self.put_i16(place, ((self.i16(place) as i32) & !1) as i16);
        };
        {
            let place = (actor + field::Actor_weapon) + field::WeaponState_restore;
            self.put_i16(place, ((self.i16(place) as i32) | 2) as i16);
        };
        if (self.u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_id) as i32) != 6 {
            {
                let place = (actor + field::Actor_model) + field::ActorModel_parts;
                self.put_u32(place, self.u32(place) | 1);
            };
        }
        self.saveAction(
            (actor + field::Actor_weapon) + field::WeaponState_action,
            actor,
        );
    }
    pub(crate) fn startWeaponEffect(&self, actor: i32, hand: i32) {
        if hand != 0 {
            {
                let place = (actor + field::Actor_weapon) + field::WeaponState_flags;
                self.put_i16(place, ((self.i16(place) as i32) | 4) as i16);
            };
        } else {
            {
                let place = (actor + field::Actor_weapon) + field::WeaponState_flags;
                self.put_i16(place, ((self.i16(place) as i32) | 2) as i16);
            };
        }
        self.saveAction(
            (actor + field::Actor_weapon) + field::WeaponState_action,
            actor,
        );
    }
    pub(crate) fn setupWeaponHit(
        &self,
        actor: i32,
        hand: i32,
        type_: i32,
        startJoint: i16,
        endJoint: i16,
        radius: f32,
        length: f32,
        x: f32,
        y: f32,
        z: f32,
        mut flags: u32,
        power: f32,
        guardPower: i16,
    ) {
        let mut scale: f32 = 1.0f32;
        if ((self.u16(actor + field::Actor_modifiers) as i32) & 2) != 0 {
            scale = scale * 2.4000000953674316f32;
        }
        if ((self.u16(actor + field::Actor_modifiers) as i32) & 4) != 0 {
            scale = scale * 1.5f32;
        }
        if ((self.u16(actor + field::Actor_modifiers) as i32) & 64) != 0 {
            scale = scale * 1.25f32;
        }
        if ((self.u16(actor + field::Actor_modifiers) as i32) & 256) != 0 {
            scale = scale * 1.25f32;
        }
        scale = scale * ((self.u8(actor + field::Actor_powerPercent) as f32) / 100.0f32);
        if ((self.isPlayer(actor) != 0) && ((self.u32(actor + field::Actor_abilities) & 512) != 0))
            && (self.i32(actor + field::Actor_motion) == 93)
        {
            flags = flags & ((!64) as u32);
            flags = flags | 896;
        }
        self.put_u32(actor + field::Actor_hitFlags, flags);
        self.put_f32(actor + field::Actor_attackPower, power * scale);
        self.put_i16(
            actor + field::Actor_guardDamage,
            (guardPower as i32).wrapping_shl(3) as i16,
        );
        {
            let place = actor + field::Actor_hitGroup;
            self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
        };
        self.advanceHitSerial(actor);
        self.put_i8(
            ((actor + field::Actor_weapon) + field::WeaponState_hitType) + hand,
            type_ as i8,
        );
        self.put_i16(
            (((actor + field::Actor_weapon) + field::WeaponState_joints) + hand * 4) + 0,
            startJoint,
        );
        self.put_i16(
            (((actor + field::Actor_weapon) + field::WeaponState_joints) + hand * 4) + 2,
            endJoint,
        );
        self.put_f32(
            ((actor + field::Actor_weapon) + field::WeaponState_radius) + hand * 4,
            radius,
        );
        self.put_f32(
            ((actor + field::Actor_weapon) + field::WeaponState_length) + hand * 4,
            length,
        );
        self.put_f32(
            (((actor + field::Actor_weapon) + field::WeaponState_offset) + hand * 16)
                + field::Vec4_x,
            -x,
        );
        self.put_f32(
            (((actor + field::Actor_weapon) + field::WeaponState_offset) + hand * 16)
                + field::Vec4_y,
            y,
        );
        self.put_f32(
            (((actor + field::Actor_weapon) + field::WeaponState_offset) + hand * 16)
                + field::Vec4_z,
            -z,
        );
        self.put_f32(
            (((actor + field::Actor_weapon) + field::WeaponState_offset) + hand * 16)
                + field::Vec4_w,
            1.0f32,
        );
        self.saveAction(
            (actor + field::Actor_weapon) + field::WeaponState_action,
            actor,
        );
    }
    pub(crate) fn updateWeapon(&self, actor: i32) {
        if (self.actionChanges((actor + field::Actor_weapon) + field::WeaponState_action) & 2) != 0
        {
            self.put_i8(
                ((actor + field::Actor_weapon) + field::WeaponState_hitType) + 0,
                0,
            );
            self.put_i8(
                ((actor + field::Actor_weapon) + field::WeaponState_hitType) + 1,
                0,
            );
            {
                let place = (actor + field::Actor_weapon) + field::WeaponState_flags;
                self.put_i16(place, ((self.i16(place) as i32) & !6) as i16);
            };
            if ((self.i16((actor + field::Actor_weapon) + field::WeaponState_restore) as i32) & 1)
                != 0
            {
                self.sheatheWeapon(actor);
            }
            if ((self.i16((actor + field::Actor_weapon) + field::WeaponState_restore) as i32) & 2)
                != 0
            {
                self.drawWeapon(actor);
            }
        }
        self.updateWeaponVolumes(actor);
    }
}
