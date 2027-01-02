use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateWeaponVolumes(&self, actor: i32) {
        let locals = self.locals(288);
        let mut weapon: i32 = 0;
        let mut first: i32 = 0;
        let mut second: i32 = 0;
        let mut hand: i32 = 0;
        let start = locals.at(0);
        let end = locals.at(16);
        let start2 = locals.at(32);
        let end2 = locals.at(48);
        let center = locals.at(64);
        let center2 = locals.at(80);
        let a = locals.at(96);
        let b = locals.at(112);
        let root = locals.at(128);
        let center3 = locals.at(192);
        let root2 = locals.at(208);
        let center4 = locals.at(272);
        first = self.i32(actor + field::Actor_equipment);
        second = self.i32(actor + field::Actor_otherEquipment);
        weapon = actor + field::Actor_weapon;
        hand = 0;
        'cycle1: while hand < 2 {
            let mut choice2 = self.i8((weapon + field::WeaponState_hitType) + hand) as i32;
            'cases2: loop {
                match choice2 {
                    1 => {
                        if first != 0 {
                            self.defaultVector(start);
                            self.defaultVector(end);
                            self.interpolateVector(
                                start,
                                (first + field::ActorEquipment_current) + field::BladeSegment_start,
                                (first + field::ActorEquipment_current) + field::BladeSegment_end,
                                0.30000001192092896f32,
                            );
                            self.interpolateVector(
                                end,
                                (first + field::ActorEquipment_previous)
                                    + field::BladeSegment_start,
                                (first + field::ActorEquipment_previous) + field::BladeSegment_end,
                                0.30000001192092896f32,
                            );
                            self.setHitCapsule(
                                actor,
                                start,
                                end,
                                self.f32(first + field::ActorEquipment_radius),
                                hand,
                            );
                        }
                        break 'cases2;
                    }
                    2 => {
                        if second != 0 {
                            self.defaultVector(start2);
                            self.defaultVector(end2);
                            self.interpolateVector(
                                start2,
                                (second + field::ActorEquipment_current)
                                    + field::BladeSegment_start,
                                (second + field::ActorEquipment_current) + field::BladeSegment_end,
                                0.30000001192092896f32,
                            );
                            self.interpolateVector(
                                end2,
                                (second + field::ActorEquipment_previous)
                                    + field::BladeSegment_start,
                                (second + field::ActorEquipment_previous) + field::BladeSegment_end,
                                0.30000001192092896f32,
                            );
                            self.setHitCapsule(
                                actor,
                                start2,
                                end2,
                                self.f32(second + field::ActorEquipment_radius),
                                hand,
                            );
                        }
                        break 'cases2;
                    }
                    3 => {
                        self.defaultVector(center);
                        self.jointPosition(
                            center,
                            actor + field::Actor_model,
                            self.i16(((weapon + field::WeaponState_joints) + hand * 4) + 0) as i32,
                        );
                        self.setHitSphere(
                            actor,
                            center,
                            self.f32((weapon + field::WeaponState_radius) + hand * 4),
                            hand,
                        );
                        break 'cases2;
                        choice2 = 4;
                        continue 'cases2;
                    }
                    4 => {
                        self.defaultVector(center2);
                        self.jointPosition(
                            center2,
                            actor + field::Actor_model,
                            self.i16(((weapon + field::WeaponState_joints) + hand * 4) + 0) as i32,
                        );
                        self.setHitVolume(
                            actor,
                            center2,
                            self.f32((weapon + field::WeaponState_radius) + hand * 4),
                            self.f32((weapon + field::WeaponState_length) + hand * 4),
                            hand,
                        );
                        break 'cases2;
                        choice2 = 5;
                        continue 'cases2;
                    }
                    5 => {
                        self.defaultVector(a);
                        self.defaultVector(b);
                        self.jointPosition(
                            a,
                            actor + field::Actor_model,
                            self.i16(((weapon + field::WeaponState_joints) + hand * 4) + 0) as i32,
                        );
                        self.jointPosition(
                            b,
                            actor + field::Actor_model,
                            self.i16(((weapon + field::WeaponState_joints) + hand * 4) + 2) as i32,
                        );
                        self.setHitBounds(actor, a, b, hand);
                        break 'cases2;
                        choice2 = 6;
                        continue 'cases2;
                    }
                    6 => {
                        self.defaultVector(center3);
                        self.jointMatrix(root, actor + field::Actor_model, 0, 0);
                        self.loadTransform(root);
                        self.transformVector(
                            center3,
                            (weapon + field::WeaponState_offset) + hand * 16,
                        );
                        self.setHitSphere(
                            actor,
                            center3,
                            self.f32((weapon + field::WeaponState_radius) + hand * 4),
                            hand,
                        );
                        break 'cases2;
                        choice2 = 7;
                        continue 'cases2;
                    }
                    7 => {
                        self.defaultVector(center4);
                        self.jointMatrix(root2, actor + field::Actor_model, 0, 0);
                        self.loadTransform(root2);
                        self.transformVector(
                            center4,
                            (weapon + field::WeaponState_offset) + hand * 16,
                        );
                        self.setHitVolume(
                            actor,
                            center4,
                            self.f32((weapon + field::WeaponState_radius) + hand * 4),
                            self.f32((weapon + field::WeaponState_length) + hand * 4),
                            hand,
                        );
                        break 'cases2;
                    }
                    _ => {
                        self.clearHitVolume(actor, hand);
                        break 'cases2;
                    }
                }
                break;
            }
            hand = hand.wrapping_add(1);
        }
    }
}
