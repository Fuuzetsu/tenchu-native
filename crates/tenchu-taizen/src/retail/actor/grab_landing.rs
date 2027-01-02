use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn selectRiseMotion(&self, actor: i32, landing: i32) {
        match landing {
            184 | 185 | 61 => {
                self.put_i16(actor + field::Actor_riseMotion, 62);
            }
            _ => {
                self.put_i16(actor + field::Actor_riseMotion, 64);
            }
        }
    }
    pub(crate) fn landGrabVictim(&self, actor: i32, landing: i32, frames: i32, keepMotion: i32) {
        {
            let place = actor + field::Actor_actionFlags;
            self.put_u64(place, self.u64(place) | 0x810000);
        };
        if !(keepMotion != 0) {
            self.playMotion(actor, landing, 0);
        }
        self.stopFall(actor);
        self.startFall(
            actor,
            self.f32(
                (data::fallPresets + self.i32(data::grabFallIndex) * 16) + field::FallPreset_lift,
            ),
            self.f32(
                (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                    + field::FallPreset_gravity,
            ),
        );
        self.selectRiseMotion(actor, landing);
        self.setKnockdownTimer(actor, frames);
        self.put_i16(
            actor + field::Actor_actionStep,
            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
        );
    }
    pub(crate) fn landAfterGrab(
        &self,
        actor: i32,
        motion: i32,
        blend: i32,
        landing: i32,
        frames: i32,
        camera: i32,
        attackerAction: i32,
    ) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.beginGrabVictim(actor, attacker, motion, blend, 4);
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
                    if camera != -1 {
                        self.startKillCamera(attacker, actor, camera);
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                2 => {
                    if self.tryGrabEscape(actor) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, attacker, attackerAction) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) == 1 {
                        self.landGrabVictim(actor, landing, frames, 0);
                    }
                }
                3 => {
                    self.updateKnockdown(actor);
                }
                _ => {}
            }
        }
    }
    pub(crate) fn fallAfterGrab(
        &self,
        actor: i32,
        motion: i32,
        fall: i32,
        blend: i32,
        landing: i32,
        frames: i32,
        camera: i32,
        keepMotion: i32,
        attackerAction: i32,
    ) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.beginGrabVictim(actor, attacker, motion, blend, 4);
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
                    if camera != -1 {
                        self.startKillCamera(attacker, actor, camera);
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                2 => {
                    if self.tryGrabEscape(actor) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, attacker, attackerAction) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        self.playPartnerMotion(actor, fall, 0);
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
                }
                3 => {
                    if self.updateFall(actor) == 1 {
                        self.landGrabVictim(actor, landing, frames, keepMotion);
                    }
                }
                4 => {
                    self.updateKnockdown(actor);
                }
                _ => {}
            }
        }
    }
    pub(crate) fn beginSuspendedGrab(&self, actor: i32, attacker: i32, motion: i32, blend: i32) {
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
        self.playPartnerMotionDirect(actor, motion, blend);
        self.startFall(actor, 0.0f32, 0.0f32);
        self.put_i16(
            actor + field::Actor_actionStep,
            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
        );
    }
    pub(crate) fn finishSuspendedGrab(&self, actor: i32, motion: i32, finish: i32) {
        let frames: i32 = 30;
        let camera: i32 = -1;
        let keepMotion: i32 = 1;
        let landing: i32 = 185;
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.prepareGrabVictim(actor, 4);
                    self.beginSuspendedGrab(actor, attacker, motion, 0);
                }
                1 => {
                    if camera != -1 {
                        self.startKillCamera(attacker, actor, camera);
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                2 => {
                    if self.tryGrabEscape(actor) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, attacker, 68) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.stopFall(actor);
                        self.playPartnerMotionDirect(actor, finish, 0);
                        self.startFall(actor, 0.0f32, 0.0f32);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                }
                3 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 0x810000);
                        };
                        if !(keepMotion != 0) {
                            self.playMotion(actor, 185, 0);
                        }
                        self.stopFall(actor);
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
                        self.selectRiseMotion(actor, landing);
                        self.setKnockdownTimer(actor, frames);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                }
                4 => {
                    self.updateKnockdown(actor);
                }
                _ => {}
            }
        }
    }
    pub(crate) fn actor11Grabbed69(&self, actor: i32) {
        self.finishSuspendedGrab(actor, 143, 144);
    }
    pub(crate) fn actor107Grabbed69(&self, actor: i32) {
        self.finishSuspendedGrab(actor, 87, 88);
    }
    pub(crate) fn fallFromSuspendedGrab(&self, actor: i32, motion: i32, follow: i32, falling: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.prepareGrabVictim(actor, 4);
                    self.beginSuspendedGrab(actor, attacker, motion, 0);
                }
                1 => {
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                2 => {
                    if self.tryGrabEscape(actor) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, attacker, 68) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.stopFall(actor);
                        self.playPartnerMotionDirect(actor, follow, 0);
                        self.startFall(actor, 0.0f32, 0.0f32);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                }
                3 => {
                    if self.tryGrabEscape(actor) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, attacker, 68) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.stopFall(actor);
                        self.playPartnerMotionDirect(actor, falling, 0);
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
                }
                4 => {
                    if self.updateFall(actor) == 1 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 0x810000);
                        };
                        self.stopFall(actor);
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
                        self.put_i16(actor + field::Actor_riseMotion, 62);
                        self.setKnockdownTimer(actor, 60);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                }
                5 => {
                    self.updateKnockdown(actor);
                }
                _ => {}
            }
        }
    }
    pub(crate) fn actor13Grabbed69(&self, actor: i32) {
        self.fallFromSuspendedGrab(actor, 145, 146, 147);
    }
    pub(crate) fn actor109Grabbed69(&self, actor: i32) {
        self.fallFromSuspendedGrab(actor, 170, 171, 172);
    }
    pub(crate) fn fallAfterTurn(&self, actor: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 12);
                    self.put_i16(actor + field::Actor_stance, 0);
                    self.put_u64(actor + field::Actor_actionFlags, 0x802000 | 4);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800000);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    self.faceGrabAttacker(actor, attacker, 187, 2);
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
                    self.startKillCamera(attacker, actor, 59);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.tryGrabEscape(actor) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    self.put_u64(actor + field::Actor_actionFlags, 0x802000 | 4);
                    if self.advanceFallOnMotionEnd(actor) != 0 {
                        self.stopFall(actor);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 0x810000);
                        };
                        self.playPartnerMotion(actor, 188, 0);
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
                    break 'cases1;
                }
                3 => {
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        self.put_i16(actor + field::Actor_riseMotion, 64);
                        self.setKnockdownTimer(actor, 30);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                4 => {
                    self.updateKnockdown(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor77Grabbed67(&self, actor: i32) {
        self.fallAfterTurn(actor);
    }
    pub(crate) fn actor25Grabbed67(&self, actor: i32) {
        self.fallAfterTurn(actor);
    }
    pub(crate) fn shortSuspendedGrab(&self, actor: i32, clip: i32, checkEarly: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let motion: i32 = clip;
        let blend: i32 = 0;
        let landing: i32 = 184;
        let frames: i32 = 2;
        let camera: i32 = -1;
        let action: i32 = 68;
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.prepareGrabVictim(actor, 4);
                    self.beginSuspendedGrab(actor, attacker, motion, blend);
                    break 'cases1;
                }
                1 => {
                    if camera != -1 {
                        self.startKillCamera(attacker, actor, camera);
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if self.tryGrabEscape(actor) != 0 {
                        break 'cases1;
                    }
                    if (checkEarly != 0) && (self.checkGrabBreak(actor, attacker, action) != 0) {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.checkGrabBreak(actor, attacker, action) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 0x810000);
                        };
                        self.playMotion(actor, landing, 0);
                        self.stopFall(actor);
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
                        self.selectRiseMotion(actor, landing);
                        self.setKnockdownTimer(actor, frames);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                4 => {
                    self.updateKnockdown(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor04Grabbed69(&self, actor: i32) {
        self.shortSuspendedGrab(actor, 143, 0);
    }
    pub(crate) fn actor50Grabbed69(&self, actor: i32) {
        self.shortSuspendedGrab(actor, 168, 1);
    }
    pub(crate) fn twoStageSuspendedGrab(&self, actor: i32, first: i32, second: i32, drop: i32) {
        let motion: i32 = first;
        let follow: i32 = second;
        let blend: i32 = 0;
        let landing: i32 = 184;
        let frames: i32 = 2;
        let camera: i32 = -1;
        let keepMotion: i32 = 1;
        let action: i32 = 70;
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.prepareGrabVictim(actor, 4);
                    self.beginSuspendedGrab(actor, attacker, motion, blend);
                    break 'cases1;
                }
                1 => {
                    if camera != -1 {
                        self.startKillCamera(attacker, actor, camera);
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if self.tryGrabEscape(actor) != 0 {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.checkGrabBreak(actor, attacker, action) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.stopFall(actor);
                        self.playPartnerMotionDirect(actor, follow, 0);
                        self.startFall(actor, 0.0f32, 0.0f32);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                4 => {
                    if (drop != 0) && (self.checkGrabBreak(actor, attacker, action) != 0) {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 0x810000);
                        };
                        if !(keepMotion != 0) {
                            self.playMotion(actor, landing, 0);
                        }
                        if drop != 0 {
                            self.stopFall(actor);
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
                        } else {
                            self.startFall(actor, 0.7699999809265137f32, 0.20000000298023224f32);
                        }
                        self.selectRiseMotion(actor, landing);
                        self.setKnockdownTimer(actor, frames);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                5 => {
                    self.updateKnockdown(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor04Grabbed71(&self, actor: i32) {
        self.twoStageSuspendedGrab(actor, 148, 149, 0);
    }
    pub(crate) fn actor50Grabbed71(&self, actor: i32) {
        self.twoStageSuspendedGrab(actor, 173, 174, 1);
    }
    pub(crate) fn releaseSuspendedGrab(&self, actor: i32, fall: i32) {
        let motion: i32 = 187;
        let follow: i32 = 189;
        let blend: i32 = 0;
        let landing: i32 = 183;
        let frames: i32 = 60;
        let camera: i32 = -1;
        let keepMotion: i32 = 0;
        let action: i32 = 66;
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.prepareGrabVictim(actor, 4);
                    self.beginSuspendedGrab(actor, attacker, motion, blend);
                }
                1 => {
                    if camera != -1 {
                        self.startKillCamera(attacker, actor, camera);
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                2 => {
                    if self.tryGrabEscape(actor) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, attacker, action) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.stopFall(actor);
                        self.playPartnerMotion(actor, follow, 0);
                        if fall != 0 {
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
                        } else {
                            self.startFall(actor, 0.0f32, 0.0f32);
                        }
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                }
                3 => {
                    if fall != 0 {
                        if self.updateFall(actor) != 1 {
                            break 'cases1;
                        }
                    } else if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 0x810000);
                    };
                    if !(keepMotion != 0) {
                        self.playMotion(actor, landing, 0);
                    }
                    self.stopFall(actor);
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
                    self.selectRiseMotion(actor, landing);
                    self.setKnockdownTimer(actor, frames);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                4 => {
                    self.updateKnockdown(actor);
                }
                _ => {}
            }
        }
    }
    pub(crate) fn actor13Grabbed67(&self, actor: i32) {
        self.releaseSuspendedGrab(actor, 0);
    }
    pub(crate) fn actor109Grabbed67(&self, actor: i32) {
        self.releaseSuspendedGrab(actor, 1);
    }
}
