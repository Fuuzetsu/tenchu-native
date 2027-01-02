use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn beginReaction(&self, actor: i32) {
        self.put_u64(actor + field::Actor_actionFlags, 0x4000);
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 0x30000);
        };
        self.put_u16(actor + field::Actor_reaction, 0);
        self.put_f32(actor + field::Actor_targetDistance, 10000000.0f32);
        self.put_i32((actor + field::Actor_model) + field::ActorModel_frame, 0);
        {
            let place = (actor + field::Actor_model) + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) | 1);
        };
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 64);
        };
    }
    pub(crate) fn hitEvent(&self, actor: i32, attacker: i32) {
        if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
            self.reportDamage(actor, attacker, 1);
            {
                let place = actor + field::Actor_motionEvents;
                self.put_i8(place, ((self.i8(place) as i32) & !1) as i8);
            };
        }
    }
    pub(crate) fn stopReaction(&self, actor: i32) {
        self.put_u16(actor + field::Actor_reaction, 0);
        self.put_u16((actor + field::Actor_model) + field::ActorModel_detail, 1);
        self.put_i16(
            actor + field::Actor_actionStep,
            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
        );
    }
    pub(crate) fn reactGeneric(&self, actor: i32) {
        let mut motion: i32 = 0;
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginReaction(actor);
                    if (self.u32(actor + field::Actor_flags) & 0x40000000) != 0 {
                        if (self.nextRandom() & 1) != 0 {
                            motion = 20;
                        } else {
                            motion = 21
                        }
                    } else {
                        motion = 19
                    }
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.playMotion(actor, motion, 0);
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.put_i16(actor + field::Actor_fallStep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    self.reportDamage(actor, attacker, 1);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    self.stopReaction(actor);
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.setActorAction(actor, 33);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn faceForDrop(&self, actor: i32, attacker: i32) {
        self.beginReaction(actor);
        self.bearing(
            self.f32((attacker + field::Actor_position) + field::Vec4_x)
                - self.f32((actor + field::Actor_position) + field::Vec4_x),
            self.f32((attacker + field::Actor_position) + field::Vec4_z)
                - self.f32((actor + field::Actor_position) + field::Vec4_z),
        );
        self.setActorYaw(
            actor,
            self.f32(
                ((attacker + field::Actor_model) + field::ActorModel_rotation) + field::Vec4_y,
            ),
        );
    }
    pub(crate) fn reactSlope(&self, actor: i32, motion: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.faceForDrop(actor, attacker);
                    self.playPartnerMotion(actor, motion, 0);
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.put_i16(actor + field::Actor_fallStep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    self.hitEvent(actor, attacker);
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    self.stopReaction(actor);
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.setActorAction(actor, 33);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn beginTurnReaction(&self, actor: i32, flags: u64) {
        self.put_u64(actor + field::Actor_actionFlags, flags);
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 0x30000);
        };
        self.put_u16(actor + field::Actor_reaction, 0);
        {
            let place = (actor + field::Actor_model) + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) | 1);
        };
        self.put_f32(actor + field::Actor_targetDistance, 10000000.0f32);
        self.put_i32((actor + field::Actor_model) + field::ActorModel_frame, 0);
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 64);
        };
    }
    pub(crate) fn relinkNearby(&self, actor: i32, attacker: i32) {
        if ((self
            .f32(((attacker + field::Actor_model) + field::ActorModel_position) + field::Vec4_y)
            - self.f32(((actor + field::Actor_model) + field::ActorModel_position) + field::Vec4_y))
            as f32)
            .abs()
            < 60.0f32
        {
            self.linkActors(
                self.i32(actor + field::Actor_attacker),
                self.i32(actor + field::Actor_victim),
            );
        }
    }
    pub(crate) fn playFinish(&self, actor: i32, finish: i32) {
        {
            let place = actor + field::Actor_actionFlags;
            self.put_u64(place, self.u64(place) | 4);
        };
        {
            let place = (actor + field::Actor_model) + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) | 1);
        };
        self.playMotion(actor, finish, 0);
        self.stopFall(actor);
        self.startFall(
            actor,
            self.f32((data::fallPresets + 64) + field::FallPreset_lift),
            self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
        );
        self.put_i16(
            actor + field::Actor_actionStep,
            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
        );
    }
    pub(crate) fn reactTurn(&self, actor: i32, yaw: f32, motion: i32, finish: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginTurnReaction(actor, 0x4000);
                    self.playPartnerMotion(actor, motion, 0);
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.put_i16(actor + field::Actor_fallStep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        (if finish == -1 { 2 } else { 1 }) as i16,
                    );
                    break 'cases1;
                }
                1 => {
                    self.hitEvent(actor, attacker);
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.playFinish(actor, finish);
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.hitEvent(actor, attacker);
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    self.stopReaction(actor);
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.setActorAction(actor, 33);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn reactTurnDirect(&self, actor: i32, yaw: f32, motion: i32, finish: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginTurnReaction(actor, 0x4000 | 4);
                    self.playPartnerMotionDirect(actor, motion, 0);
                    self.startFall(actor, 0.0f32, 0.0f32);
                    self.put_i16(actor + field::Actor_fallStep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        (if finish == -1 { 2 } else { 1 }) as i16,
                    );
                    break 'cases1;
                }
                1 => {
                    self.hitEvent(actor, attacker);
                    self.relinkNearby(actor, attacker);
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    self.playFinish(actor, finish);
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.hitEvent(actor, attacker);
                    if finish == -1 {
                        if !(self.motionEnded(actor) != 0) {
                            break 'cases1;
                        }
                    } else {
                        if self.updateFall(actor) != 1 {
                            break 'cases1;
                        }
                        self.stopFall(actor);
                    }
                    self.stopReaction(actor);
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.setActorAction(actor, 33);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn reactTurnPair(&self, actor: i32, yaw: f32, first: i32, second: i32, finish: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginTurnReaction(actor, 0x4000);
                    self.playPartnerMotion(actor, first, 0);
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.put_i16(actor + field::Actor_fallStep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    self.hitEvent(actor, attacker);
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.playPartnerMotion(actor, second, 0);
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        (if finish == -1 { 3 } else { 2 }) as i16,
                    );
                    break 'cases1;
                }
                2 => {
                    self.hitEvent(actor, attacker);
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    self.playMotion(actor, finish, 0);
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                3 => {
                    self.hitEvent(actor, attacker);
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    self.stopReaction(actor);
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    self.setActorAction(actor, 33);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn reactTurnDirectPair(
        &self,
        actor: i32,
        yaw: f32,
        first: i32,
        second: i32,
        finish: i32,
    ) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginTurnReaction(actor, 0x4000 | 4);
                    self.playPartnerMotionDirect(actor, first, 0);
                    self.startFall(actor, 0.0f32, 0.0f32);
                    self.put_i16(actor + field::Actor_fallStep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    self.hitEvent(actor, attacker);
                    self.relinkNearby(actor, attacker);
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.playPartnerMotionDirect(actor, second, 0);
                    self.startFall(actor, 0.0f32, 0.0f32);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        (if finish == -1 { 3 } else { 2 }) as i16,
                    );
                    break 'cases1;
                }
                2 => {
                    self.hitEvent(actor, attacker);
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    self.playMotion(actor, finish, 0);
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                3 => {
                    self.hitEvent(actor, attacker);
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    self.stopReaction(actor);
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    self.setActorAction(actor, 33);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn endDrop(&self, actor: i32) {
        self.put_u16(actor + field::Actor_reaction, 0);
        self.put_u16((actor + field::Actor_model) + field::ActorModel_detail, 1);
        self.setActorAction(actor, 33);
    }
    pub(crate) fn reactDrop(&self, actor: i32, motion: i32, finish: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.faceForDrop(actor, attacker);
                    self.playPartnerMotion(actor, motion, 0);
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.put_i16(actor + field::Actor_fallStep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    self.hitEvent(actor, attacker);
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    if finish == -1 {
                        self.endDrop(actor);
                        break 'cases1;
                    }
                    self.playMotion(actor, finish, 0);
                    self.stopFall(actor);
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    self.stopReaction(actor);
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.setActorAction(actor, 33);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn reactDropDirect(&self, actor: i32, motion: i32, finish: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.faceForDrop(actor, attacker);
                    self.playPartnerMotionDirect(actor, motion, 0);
                    self.startFall(actor, 0.0f32, 0.0f32);
                    self.put_i16(actor + field::Actor_fallStep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    self.hitEvent(actor, attacker);
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    if finish == -1 {
                        self.endDrop(actor);
                        break 'cases1;
                    }
                    self.playMotion(actor, finish, 0);
                    self.stopFall(actor);
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    self.stopReaction(actor);
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.setActorAction(actor, 33);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn reactDropPair(&self, actor: i32, first: i32, second: i32, finish: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.faceForDrop(actor, attacker);
                    self.playPartnerMotion(actor, first, 0);
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.put_i16(actor + field::Actor_fallStep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    self.hitEvent(actor, attacker);
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    self.playPartnerMotion(actor, second, 0);
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.hitEvent(actor, attacker);
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    if finish == -1 {
                        self.endDrop(actor);
                        break 'cases1;
                    }
                    self.playMotion(actor, finish, 0);
                    self.setActorYaw(
                        actor,
                        self.f32((attacker + field::Actor_rotation) + field::Vec4_y),
                    );
                    self.stopFall(actor);
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    self.stopReaction(actor);
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    self.setActorAction(actor, 33);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn prepareFatalFall(&self, actor: i32) {
        self.put_u64(actor + field::Actor_actionFlags, 0x4000);
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 0x30000);
        };
        self.put_u16(actor + field::Actor_reaction, 0);
        self.put_f32(actor + field::Actor_targetDistance, 10000000.0f32);
        self.put_i32((actor + field::Actor_model) + field::ActorModel_frame, 0);
        {
            let place = (actor + field::Actor_model) + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) | 1);
        };
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 0x200000);
        };
    }
    pub(crate) fn faceFatalFall(&self, actor: i32, attacker: i32, rotation: i32, motion: i32) {
        let out: i32 = rotation;
        self.storeVector(
            out,
            (attacker + field::Actor_model) + field::ActorModel_rotation,
        );
        self.put_f32(
            rotation + field::Vec4_y,
            self.bearing(
                self.f32((actor + field::Actor_position) + field::Vec4_x)
                    - self.f32((attacker + field::Actor_position) + field::Vec4_x),
                self.f32((actor + field::Actor_position) + field::Vec4_z)
                    - self.f32((attacker + field::Actor_position) + field::Vec4_z),
            ),
        );
        self.setModelRotation(actor + field::Actor_model, rotation, actor);
        self.playPartnerMotion(actor, motion, 0);
        self.startFall(
            actor,
            self.f32((data::fallPresets + 64) + field::FallPreset_lift),
            self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
        );
        self.put_i16(actor + field::Actor_fallStep, 0);
    }
    pub(crate) fn reactFatalFall(&self, actor: i32, motion: i32, finish: i32, wait: i16) {
        let locals = self.locals(16);
        let mut attacker: i32 = 0;
        let rotation = locals.at(0);
        attacker = self.i32(actor + field::Actor_attacker);
        self.defaultVector(rotation);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.prepareFatalFall(actor);
                    if (wait != 0) && !(self.i16(attacker + field::Actor_actionStep) != 0) {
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
                    self.faceFatalFall(actor, attacker, rotation, motion);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        (if finish == -1 { 3 } else { 2 }) as i16,
                    );
                    break 'cases1;
                }
                2 => {
                    self.hitEvent(actor, attacker);
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    if finish == -1 {
                        self.endDrop(actor);
                        break 'cases1;
                    }
                    self.playMotion(actor, finish, 0);
                    self.stopFall(actor);
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.stopReaction(actor);
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    self.setActorAction(actor, 33);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn reactFatalFallPair(
        &self,
        actor: i32,
        first: i32,
        second: i32,
        finish: i32,
        wait: i16,
    ) {
        let locals = self.locals(16);
        let mut attacker: i32 = 0;
        let rotation = locals.at(0);
        attacker = self.i32(actor + field::Actor_attacker);
        self.defaultVector(rotation);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.prepareFatalFall(actor);
                    if (wait != 0) && !(self.i16(attacker + field::Actor_actionStep) != 0) {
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
                    self.faceFatalFall(actor, attacker, rotation, first);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    self.hitEvent(actor, attacker);
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    self.playPartnerMotion(actor, second, 0);
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                3 => {
                    self.hitEvent(actor, attacker);
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    if finish == -1 {
                        self.endDrop(actor);
                        break 'cases1;
                    }
                    self.playMotion(actor, finish, 0);
                    self.stopFall(actor);
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.stopReaction(actor);
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    self.setActorAction(actor, 33);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
