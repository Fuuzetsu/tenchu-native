use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn releaseOnTurn(&self, actor: i32, motion: i32) {
        let victim: i32 = self.i32(actor + field::Actor_victim);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    if (self.i16(victim + field::Actor_actionStep) as i32) == 0 {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_i16(actor + field::Actor_stance, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_f32(
                        (actor + field::Actor_rotation) + field::Vec4_y,
                        self.wrapAngle(
                            self.f32((victim + field::Actor_collisionRotation) + field::Vec4_y),
                        ),
                    );
                    self.setModelRotation(
                        actor + field::Actor_model,
                        actor + field::Actor_rotation,
                        actor,
                    );
                    self.setModelPosition(
                        actor + field::Actor_model,
                        (victim + field::Actor_model) + field::ActorModel_position,
                        actor,
                    );
                    self.playMotion(actor, motion, 0);
                    self.linkActors(actor, victim);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
                        > (0.30000001192092896f32
                            * self
                                .f32((actor + field::Actor_model) + field::ActorModel_motionLength))
                    {
                        self.unlinkActors(actor);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, victim, 69) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x30040) as u32));
                        };
                        self.blendToIdle(actor, 4, 4);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor06Grab68(&self, actor: i32) {
        self.releaseOnTurn(actor, 145);
    }
    pub(crate) fn actor102Grab68(&self, actor: i32) {
        self.releaseOnTurn(actor, 156);
    }
    pub(crate) fn holdForRelease(&self, actor: i32, motion: i32) {
        let victim: i32 = self.i32(actor + field::Actor_victim);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    if self.i32(victim + field::Actor_action) != 78 {
                        self.put_i16(actor + field::Actor_actionStep, 2);
                        break 'cases1;
                    }
                    if (self.i16(victim + field::Actor_actionStep) as i32) == 0 {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.alignGrab(actor, victim);
                    self.playMotion(actor, motion, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, victim, 78) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x30040) as u32));
                        };
                        self.blendToIdle(actor, 0, 0);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor17Grab70(&self, actor: i32) {
        self.holdForRelease(actor, 154);
    }
    pub(crate) fn actor68Grab70(&self, actor: i32) {
        self.holdForRelease(actor, 154);
    }
    pub(crate) fn releaseIntoHit(&self, actor: i32, motion: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.prepareGrabVictim(actor, 4);
                    self.faceGrabAttacker(actor, attacker, motion, 0);
                    self.startFall(
                        actor,
                        self.f32(
                            (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                + field::FallPreset_lift,
                        ),
                        self.f32(
                            (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                + field::FallPreset_gravity,
                        ),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                1 => {
                    self.startKillCamera(attacker, actor, 66);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                2 => {
                    if self.checkGrabBreak(actor, attacker, 70) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !8192);
                        };
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 4);
                        };
                        self.put_f32(actor + field::Actor_attackPower, 0.0f32);
                        self.triggerHitReaction(actor, attacker, 8320);
                        self.put_f32(
                            actor + field::Actor_hitYaw,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 0x40000000);
                        };
                    }
                }
                _ => {}
            }
        }
    }
    pub(crate) fn actor09Grabbed71(&self, actor: i32) {
        self.releaseIntoHit(actor, 145);
    }
    pub(crate) fn actor105Grabbed71(&self, actor: i32) {
        self.releaseIntoHit(actor, 191);
    }
    pub(crate) fn turnAndFall(&self, actor: i32, motion: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.prepareGrabVictim(actor, 4);
                    self.faceGrabAttacker(actor, attacker, motion, 0);
                    self.startFall(
                        actor,
                        self.f32(
                            (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                + field::FallPreset_lift,
                        ),
                        self.f32(
                            (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                + field::FallPreset_gravity,
                        ),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    self.startKillCamera(attacker, actor, 72);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.checkGrabBreak(actor, attacker, 68) != 0 {
                        break 'cases1;
                    }
                    if self.tryGrabEscape(actor) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) != 0 {
                        self.stopFall(actor);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 0x810000);
                        };
                        self.playMotion(actor, 63, 0);
                        self.put_i16(actor + field::Actor_riseMotion, 64);
                        self.setKnockdownTimer(actor, 170);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    self.updateKnockdown(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor06Grabbed69(&self, actor: i32) {
        self.turnAndFall(actor, 146);
    }
    pub(crate) fn actor102Grabbed69(&self, actor: i32) {
        self.turnAndFall(actor, 157);
    }
    pub(crate) fn frontGrab(&self, actor: i32, motion: i32) {
        let victim: i32 = self.i32(actor + field::Actor_victim);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    self.put_u64(actor + field::Actor_actionFlags, 20);
                    if (self.i16(victim + field::Actor_actionStep) as i32) == 0 {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_i16(actor + field::Actor_stance, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800000);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.setModelPosition(
                        actor + field::Actor_model,
                        (victim + field::Actor_model) + field::ActorModel_position,
                        actor,
                    );
                    self.setActorYaw(
                        actor,
                        self.wrapAngle(
                            3.1415927410125732f32
                                + self
                                    .f32((victim + field::Actor_collisionRotation) + field::Vec4_y),
                        ),
                    );
                    self.playMotionDirect(actor, motion, 2);
                    self.linkActors(actor, victim);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if self.checkGrabBreak(actor, victim, 71) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabEscape(actor, victim) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x30040) as u32));
                        };
                        self.blendToIdle(actor, 4, 4);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor04Grab70(&self, actor: i32) {
        self.frontGrab(actor, 147);
    }
    pub(crate) fn actor50Grab70(&self, actor: i32) {
        self.frontGrab(actor, 172);
    }
    pub(crate) fn fallFacingAttacker(&self, actor: i32, motion: i32) {
        let mut yaw: f32 = 0.0f32;
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 12);
                    self.put_u64(actor + field::Actor_actionFlags, 8192 | 4);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x800018);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !256);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.startFall(
                        actor,
                        self.f32(
                            (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                + field::FallPreset_lift,
                        ),
                        self.f32(
                            (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                + field::FallPreset_gravity,
                        ),
                    );
                    self.put_i16(actor + field::Actor_stance, 0);
                    yaw = self.put_f32(
                        ((actor + field::Actor_model) + field::ActorModel_rotation) + field::Vec4_y,
                        self.f32(
                            ((attacker + field::Actor_model) + field::ActorModel_rotation)
                                + field::Vec4_y,
                        ),
                    );
                    self.setActorYaw(actor, self.wrapAngle(3.1415927410125732f32 + yaw));
                    self.playPartnerMotion(actor, motion, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if self.tryGrabEscape(actor) != 0 {
                        return;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!64) as u32));
                        };
                        self.triggerHitReaction(actor, attacker, 8384);
                        self.setKnockdownTimer(actor, 60);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.checkGrabBreak(actor, attacker, 70);
    }
    pub(crate) fn actor05Grabbed71(&self, actor: i32) {
        self.fallFacingAttacker(actor, 145);
    }
    pub(crate) fn actor101Grabbed71(&self, actor: i32) {
        self.fallFacingAttacker(actor, 170);
    }
    pub(crate) fn actor11Grabbed67(&self, actor: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 12);
                    self.put_u64(actor + field::Actor_actionFlags, 8192);
                    self.put_f32(
                        actor + field::Actor_grabYaw,
                        self.bearing(
                            self.f32((actor + field::Actor_position) + field::Vec4_x)
                                - self.f32((attacker + field::Actor_position) + field::Vec4_x),
                            self.f32((actor + field::Actor_position) + field::Vec4_z)
                                - self.f32((attacker + field::Actor_position) + field::Vec4_z),
                        ),
                    );
                    self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800000);
                    };
                    self.playPartnerMotion(actor, 187, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_f32(
                        actor + field::Actor_resumeHeight,
                        self.f32((actor + field::Actor_position) + field::Vec4_y),
                    );
                    self.put_i16(actor + field::Actor_stance, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.tryGrabEscape(actor) != 0 {
                        return;
                    }
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !8192);
                        };
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 4);
                        };
                        self.triggerHitReaction(actor, attacker, 8256);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor107Grabbed67(&self, actor: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 12);
                    self.put_u64(actor + field::Actor_actionFlags, 8192);
                    self.put_f32(
                        actor + field::Actor_grabYaw,
                        self.bearing(
                            self.f32((actor + field::Actor_position) + field::Vec4_x)
                                - self.f32((attacker + field::Actor_position) + field::Vec4_x),
                            self.f32((actor + field::Actor_position) + field::Vec4_z)
                                - self.f32((attacker + field::Actor_position) + field::Vec4_z),
                        ),
                    );
                    self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800000);
                    };
                    self.playPartnerMotion(actor, 187, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_f32(
                        actor + field::Actor_resumeHeight,
                        self.f32((actor + field::Actor_position) + field::Vec4_y),
                    );
                    self.put_i16(actor + field::Actor_stance, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.tryGrabEscape(actor) != 0 {
                        return;
                    }
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !8192);
                        };
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 4);
                        };
                        self.triggerHitReaction(actor, attacker, 8256);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn grabWithImpact(&self, actor: i32, clip: i32) {
        let motion: i32 = clip;
        let action: i32 = 69;
        let blend: i32 = 0;
        let victim: i32 = self.i32(actor + field::Actor_victim);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    if self.i32(victim + field::Actor_action) != action {
                        self.put_i16(actor + field::Actor_actionStep, 2);
                        break 'cases1;
                    }
                    if (self.i16(victim + field::Actor_actionStep) as i32) == 0 {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.alignGrab(actor, victim);
                    self.playMotionDirect(actor, motion, blend);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, victim, action) != 0 {
                        break 'cases1;
                    }
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.createEffect(104, 0, 0, actor, 0);
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(place, ((self.i8(place) as i32) & !1) as i8);
                        };
                    }
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x30040) as u32));
                        };
                        self.blendToIdle(actor, 16, 16);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor11Grab68(&self, actor: i32) {
        self.grabWithImpact(actor, 142);
    }
    pub(crate) fn actor107Grab68(&self, actor: i32) {
        self.grabWithImpact(actor, 86);
    }
}
