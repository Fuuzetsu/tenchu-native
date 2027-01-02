use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn chooseRandomRevival(&self, actor: i32) -> i32 {
        let mut point: i32 = 0;
        let mut choice1 = self.i16(actor + field::Actor_actionSubstep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    point = actor + field::Actor_revivalPoint;
                    self.storeVector(point, actor + field::Actor_position);
                    self.put_f32(
                        actor + field::Actor_aimYaw,
                        self.wrapAngle(
                            (3.1415927410125732f32 / 4.0f32) * (self.randomBelow(8) as f32),
                        ),
                    );
                    self.put_i16(actor + field::Actor_revivalProbe, 0);
                    self.put_i16(actor + field::Actor_actionSubstep, 1);
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.findRevivalPosition(actor, 200.0f32) != 0 {
                        self.put_i16(
                            actor + field::Actor_revivalProbe,
                            self.i16(actor + field::Actor_revivalProbe).wrapping_add(1),
                        );
                        self.put_i16(actor + field::Actor_actionSubstep, 2);
                    } else {
                        self.put_f32(
                            actor + field::Actor_aimYaw,
                            self.wrapAngle(
                                (3.1415927410125732f32 / 4.0f32)
                                    + self.f32(actor + field::Actor_revivalYaw),
                            ),
                        );
                        if ({
                            let place = actor + field::Actor_revivalProbe;
                            let prior_value = self.i16(place);
                            let changed = self.put_i16(place, prior_value.wrapping_add(1));
                            changed
                        } as i32)
                            >= 8
                        {
                            point = actor + field::Actor_revivalPoint;
                            self.storeVector(point, actor + field::Actor_position);
                            self.put_i16(actor + field::Actor_actionSubstep, 3);
                        }
                    }
                    break 'cases1;
                }
                2 => {
                    if ({
                        let place = actor + field::Actor_revivalProbe;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_add(1));
                        changed
                    } as i32)
                        < 8
                    {
                        break 'cases1;
                    }
                    self.put_i16(actor + field::Actor_actionSubstep, 3);
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    return 1;
                }
                _ => {}
            }
            break;
        }
        0
    }
    pub(crate) fn chooseRevivalNearAttacker(&self, actor: i32) -> i32 {
        let locals = self.locals(32);
        let offsets = locals.at(0);
        let mut point: i32 = 0;
        self.memset(offsets, 0, 24);
        self.put_f32(offsets + 0, 0.0f32);
        self.put_f32(offsets + 4, 1.5707963705062866f32);
        self.put_f32(offsets + 8, -1.5707963705062866f32);
        self.put_f32(offsets + 12, 3.1415927410125732f32);
        self.put_f32(offsets + 16, -3.1415927410125732f32 / 8.0f32);
        self.put_f32(offsets + 20, 3.1415927410125732f32 / 8.0f32);
        let mut choice1 = self.i16(actor + field::Actor_actionSubstep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    point = actor + field::Actor_revivalPoint;
                    self.storeVector(point, actor + field::Actor_position);
                    self.put_i16(actor + field::Actor_revivalProbe, 0);
                    self.put_i16(actor + field::Actor_actionSubstep, 1);
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_f32(
                        actor + field::Actor_aimYaw,
                        self.wrapAngle(
                            self.f32(actor + field::Actor_revivalYaw)
                                + self.f32(
                                    offsets
                                        + (self.i16(actor + field::Actor_revivalProbe) as i32) * 4,
                                ),
                        ),
                    );
                    if self.findRevivalPosition(actor, 200.0f32) != 0 {
                        self.put_i16(actor + field::Actor_actionSubstep, 2);
                    } else if ({
                        let place = actor + field::Actor_revivalProbe;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_add(1));
                        changed
                    } as i32)
                        >= 6
                    {
                        point = actor + field::Actor_revivalPoint;
                        self.storeVector(point, actor + field::Actor_position);
                        self.put_i16(actor + field::Actor_actionSubstep, 3);
                    }
                    break 'cases1;
                }
                2 => {
                    if ({
                        let place = actor + field::Actor_revivalProbe;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_add(1));
                        changed
                    } as i32)
                        < 6
                    {
                        break 'cases1;
                    }
                    self.put_i16(actor + field::Actor_actionSubstep, 3);
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    return 1;
                }
                _ => {}
            }
            break;
        }
        0
    }
    pub(crate) fn revivePlayer(&self, actor: i32) {
        let mut point: i32 = 0;
        let mut center: i32 = 0;
        let mut nearAttacker: i32 = 0;
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if self.isPlayer(actor) != 0 {
                        self.recordItemUse(self.i16(actor + field::Actor_slot) as i32);
                    }
                    point = (actor + 80) + field::Actor_collisionCenter;
                    self.storeVector(point, actor + field::Actor_position);
                    if (((self.isCombatantId(self.i16(actor + field::Actor_damageSourceId)) != 0)
                        && (self.i32(actor + field::Actor_damageSource) != 0))
                        && (self.i32(actor + field::Actor_damageSource) != actor))
                        && !(self.i8(self.i32(
                            self.i32(actor + field::Actor_damageSource) + field::Actor_profile,
                        ) + field::ActorProfile_pickupPolicy)
                            != 0)
                    {
                        nearAttacker = 1;
                    }
                    if nearAttacker != 0 {
                        center = (self.i32(actor + field::Actor_damageSource) + 80)
                            + field::Actor_collisionCenter;
                        self.storeVector(actor + field::Actor_revivalAnchor, center);
                        self.put_f32(
                            (actor + field::Actor_revivalAnchor) + field::Vec4_y,
                            self.f32((actor + field::Actor_position) + field::Vec4_y),
                        );
                        self.put_f32(
                            actor + field::Actor_revivalYaw,
                            self.f32(
                                (self.i32(actor + field::Actor_damageSource)
                                    + field::Actor_collisionRotation)
                                    + field::Vec4_y,
                            ),
                        );
                        self.put_i16(actor + field::Actor_randomRevival, 0);
                    } else {
                        point = actor + field::Actor_revivalAnchor;
                        self.storeVector(point, actor + field::Actor_position);
                        self.put_f32(
                            actor + field::Actor_revivalYaw,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        self.put_i16(actor + field::Actor_randomRevival, 1);
                    }
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            0x2735,
                            0,
                            7,
                            self.i32(actor + field::Actor_action) as i16,
                        ),
                    );
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !256);
                    };
                    self.put_i32(
                        (actor + field::Actor_task) + field::Task_update,
                        data::updateRevival,
                    );
                    self.put_i32(
                        (actor + field::Actor_task) + field::Task_alternate,
                        data::drawRevival,
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if (self
                        .u32(self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags)
                        & 0x10000)
                        != 0
                    {
                        self.put_u64(actor + field::Actor_actionFlags, 256);
                        self.sheatheWeapon(actor);
                        self.put_i16(actor + field::Actor_actionTimer, 90);
                        self.put_i16(actor + field::Actor_actionSubstep, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        < 0
                    {
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            (if (self.i16(actor + field::Actor_randomRevival) as i32) == 0 {
                                3
                            } else {
                                4
                            }) as i16,
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    if self.chooseRevivalNearAttacker(actor) != 0 {
                        self.put_i16(actor + field::Actor_actionStep, 5);
                    }
                    break 'cases1;
                }
                4 => {
                    if self.chooseRandomRevival(actor) != 0 {
                        self.put_i16(actor + field::Actor_actionStep, 5);
                    }
                    break 'cases1;
                }
                5 => {
                    self.put_i16(actor + field::Actor_actionStep, 6);
                    choice1 = 6;
                    continue 'cases1;
                }
                6 => {
                    self.actorEffectCue(0, 10);
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !256);
                    };
                    self.showActor(actor);
                    self.put_f32(
                        actor + field::Actor_previousHealth,
                        self.f32(actor + field::Actor_health),
                    );
                    self.put_f32(
                        ((data::playerHud + field::PlayerHud_players)
                            + (self.i16(actor + field::Actor_slot) as i32) * 28)
                            + field::PlayerHealth_previousHealth,
                        self.f32(actor + field::Actor_health),
                    );
                    self.put_f32(
                        actor + field::Actor_health,
                        self.f32(
                            ((data::playerHud + field::PlayerHud_players)
                                + (self.i16(actor + field::Actor_slot) as i32) * 28)
                                + field::PlayerHealth_maxHealth,
                        ),
                    );
                    self.put_f32(
                        ((data::playerHud + field::PlayerHud_players)
                            + (self.i16(actor + field::Actor_slot) as i32) * 28)
                            + field::PlayerHealth_health,
                        self.f32(actor + field::Actor_health),
                    );
                    self.put_i32(
                        (actor + field::Actor_task) + field::Task_update,
                        data::controlPlayer,
                    );
                    self.put_i32(
                        (actor + field::Actor_task) + field::Task_alternate,
                        data::drawPausedPlayer,
                    );
                    self.drawWeapon(actor);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_state;
                        self.put_u32(place, self.u32(place) & ((!128) as u32));
                    };
                    point = actor + field::Actor_previousPosition;
                    self.storeVector(point, actor + field::Actor_revivalPoint);
                    self.resetActorMovement(actor);
                    self.playMotion(actor, 73, 0);
                    self.put_f32(
                        (actor + field::Actor_rotation) + field::Vec4_y,
                        self.lockYaw(
                            self.f32((actor + field::Actor_revivalAnchor) + field::Vec4_x)
                                - self.f32((actor + field::Actor_revivalPoint) + field::Vec4_x),
                            self.f32((actor + field::Actor_revivalAnchor) + field::Vec4_z)
                                - self.f32((actor + field::Actor_revivalPoint) + field::Vec4_z),
                        ),
                    );
                    self.setModelRotation(
                        actor + field::Actor_model,
                        actor + field::Actor_rotation,
                        actor,
                    );
                    self.setModelPosition(
                        actor + field::Actor_model,
                        actor + field::Actor_previousPosition,
                        actor,
                    );
                    self.put_u8(actor + field::Actor_terrainIndex, 0);
                    {
                        let place =
                            self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x4000);
                    };
                    self.put_i32(actor + field::Actor_heldObject, 0);
                    self.put_i16(actor + field::Actor_stance, 0);
                    self.resetPlayerView(0, self.i16(actor + field::Actor_slot) as i32);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                7 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 4, 4);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
