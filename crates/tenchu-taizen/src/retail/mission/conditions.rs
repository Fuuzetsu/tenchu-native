use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn allEnemiesDefeated(&self) -> i32 {
        let mut i: i32 = 0;
        'cycle1: while i < (self.i16(data::roster + field::ActorRoster_count) as i32) {
            if (!(self.i32((data::roster + field::ActorRoster_actors) + i * 4) != 0)
                || ((self.i16(
                    self.i32((data::roster + field::ActorRoster_actors) + i * 4) + field::Actor_id,
                ) as i32)
                    < 1000))
                || ((self.i16(
                    self.i32((data::roster + field::ActorRoster_actors) + i * 4) + field::Actor_id,
                ) as i32)
                    > 9600)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if !((self.u64(
                self.i32((data::roster + field::ActorRoster_actors) + i * 4)
                    + field::Actor_actionFlags,
            ) & 32)
                != 0)
            {
                break 'cycle1;
            }
            i = i.wrapping_add(1);
        }
        if i != (self.i16(data::roster + field::ActorRoster_count) as i32) {
            return 0;
        }
        if self.missionPlayersReady() != 0 {
            return 1;
        }
        0
    }
    pub(crate) fn missionTargetTriggered(&self) -> i32 {
        let index: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        if index == -1 {
            return 0;
        }
        if ((self.u32(
            self.i32((data::roster + field::ActorRoster_actors) + index * 4) + field::Actor_flags,
        ) & 0x80000000)
            != 0)
            && (self.missionPlayersReady() != 0)
        {
            return 1;
        }
        0
    }
    pub(crate) fn missionFlagReached(&self) -> i32 {
        if (self.flagPlayerMask(0) != 0) && (self.missionPlayersReady() != 0) {
            return 1;
        }
        0
    }
    pub(crate) fn missionPlayerReaction(&self) -> i32 {
        let index: i32 = self.i32(data::mission + field::MissionState_player);
        if index == -1 {
            return 0;
        }
        if (((self.u32(
            self.i32((data::roster + field::ActorRoster_actors) + index * 4) + field::Actor_flags,
        ) & 0x80000000)
            != 0)
            && ((self.u16(
                self.i32((data::roster + field::ActorRoster_actors) + index * 4)
                    + field::Actor_reaction,
            ) as i32)
                == 17))
            && (self.missionPlayersReady() != 0)
        {
            return 1;
        }
        0
    }
    pub(crate) fn meetPlayerAtFlag(&self) -> i32 {
        let mut actor: i32 = 0;
        let index: i32 = self.i32(data::mission + field::MissionState_player);
        if index == -1 {
            return 0;
        }
        if (self.flagPlayerMask(1) != 0) && (self.missionPlayersReady() != 0) {
            actor = self.i32((data::roster + field::ActorRoster_actors) + index * 4);
            self.put_i32(
                actor + field::Actor_target,
                self.i32(data::players + self.getFirstFlagPlayer() * 4),
            );
            self.faceActorTarget(actor, 1.0f32);
            return 1;
        }
        0
    }
    pub(crate) fn missionPlayerDefeated(&self) -> i32 {
        let index: i32 = self.i32(data::mission + field::MissionState_player);
        if index == -1 {
            return 0;
        }
        if (self.i32((data::roster + field::ActorRoster_actors) + index * 4) != 0)
            && ((self.u64(
                self.i32((data::roster + field::ActorRoster_actors) + index * 4)
                    + field::Actor_actionFlags,
            ) & 32)
                != 0)
        {
            return 1;
        }
        0
    }
    pub(crate) fn finishPlayerDefeat(&self) -> i32 {
        let index: i32 = self.i32(data::mission + field::MissionState_player);
        if index == -1 {
            return 0;
        }
        if ((self.i32((data::roster + field::ActorRoster_actors) + index * 4) != 0)
            && ((self.u64(
                self.i32((data::roster + field::ActorRoster_actors) + index * 4)
                    + field::Actor_actionFlags,
            ) & 32)
                != 0))
            && (self.missionPlayersReady() != 0)
        {
            return 1;
        }
        0
    }
    pub(crate) fn finishTargetDefeat(&self) -> i32 {
        let index: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        if index == -1 {
            return 0;
        }
        if ((self.i32((data::roster + field::ActorRoster_actors) + index * 4) != 0)
            && ((self.u64(
                self.i32((data::roster + field::ActorRoster_actors) + index * 4)
                    + field::Actor_actionFlags,
            ) & 32)
                != 0))
            && (self.missionPlayersReady() != 0)
        {
            return 1;
        }
        0
    }
    pub(crate) fn missionPlayerWeakened(&self) -> i32 {
        let index: i32 = self.i32(data::mission + field::MissionState_player);
        let limit: f32 = if (0.20000000298023224f32
            * self.f32(
                self.i32((data::roster + field::ActorRoster_actors) + index * 4)
                    + field::Actor_maxHealth,
            ))
            < 1.0f32
        {
            1.0f32
        } else {
            0.20000000298023224f32
                * self.f32(
                    self.i32((data::roster + field::ActorRoster_actors) + index * 4)
                        + field::Actor_maxHealth,
                )
        };
        if index == -1 {
            return 0;
        }
        if ((self.i32((data::roster + field::ActorRoster_actors) + index * 4) != 0)
            && (self.f32(
                self.i32((data::roster + field::ActorRoster_actors) + index * 4)
                    + field::Actor_health,
            ) <= limit))
            && (self.missionPlayersReady() != 0)
        {
            return 1;
        }
        0
    }
    pub(crate) fn replaceDefeatedTarget(&self) -> i32 {
        let mut target: i32 = 0;
        let mut actor: i32 = 0;
        let targetIndex: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        let playerIndex: i32 = self.i32(data::mission + field::MissionState_player);
        if (playerIndex == -1) || (targetIndex == -1) {
            return 0;
        }
        target = self.i32((data::roster + field::ActorRoster_actors) + targetIndex * 4);
        if ((target != 0) && ((self.u64(target + field::Actor_actionFlags) & 32) != 0))
            && (self.missionPlayersReady() != 0)
        {
            actor = self.i32((data::roster + field::ActorRoster_actors) + playerIndex * 4);
            if !(self.u8(target + field::Actor_preservePosition) != 0) {
                self.placeActor(
                    actor,
                    target + field::Actor_position,
                    self.f32((target + field::Actor_rotation) + field::Vec4_y),
                );
            }
            self.put_i32(actor + field::Actor_target, self.i32(data::players));
            self.faceActorTarget(actor, 1.0f32);
            return 1;
        }
        0
    }
    pub(crate) fn finishSpawnedPlayerDefeat(&self) -> i32 {
        let index: i32 = self.i32(data::mission + field::MissionState_player);
        if ((self.i32((data::roster + field::ActorRoster_actors) + index * 4) != 0)
            && ((self.u64(
                self.i32((data::roster + field::ActorRoster_actors) + index * 4)
                    + field::Actor_actionFlags,
            ) & 32)
                != 0))
            && (self.missionPlayersReady() != 0)
        {
            return 1;
        }
        0
    }
    pub(crate) fn reachedFlagAfterDefeat(&self) -> i32 {
        let index: i32 = self.i32((data::mission + field::MissionState_targets) + 4);
        if ((self.flagPlayerMask(0) != 0)
            && (self.i32((data::roster + field::ActorRoster_actors) + index * 4) != 0))
            && (self.u64(
                self.i32((data::roster + field::ActorRoster_actors) + index * 4)
                    + field::Actor_actionFlags,
            ) == 0x40000020)
        {
            return 1;
        }
        0
    }
    pub(crate) fn targetsInRange(&self) -> i32 {
        let first: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        let second: i32 = self.i32((data::mission + field::MissionState_targets) + 4);
        if (first == -1) || (second == -1) {
            return 0;
        }
        if (((self.u32(
            self.i32((data::roster + field::ActorRoster_actors) + second * 4) + field::Actor_flags,
        ) & 0x80000000)
            != 0)
            && (self.f32(
                self.i32((data::roster + field::ActorRoster_actors) + first * 4)
                    + field::Actor_targetDistance,
            ) < 300.0f32))
            && (self.missionPlayersReady() != 0)
        {
            return 1;
        }
        0
    }
    pub(crate) fn escortReady(&self) -> i32 {
        let mut actor: i32 = 0;
        let index: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        if index == -1 {
            return 0;
        }
        actor = self.i32((data::roster + field::ActorRoster_actors) + index * 4);
        if ((actor != 0) && ((self.u16(actor + field::Actor_behavior) as i32) == 31))
            && (self.missionPlayersReady() != 0)
        {
            return 1;
        }
        0
    }
    pub(crate) fn secondEscortReady(&self) -> i32 {
        let mut actor: i32 = 0;
        let index: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        if index == -1 {
            return 0;
        }
        actor = self.i32((data::roster + field::ActorRoster_actors) + index * 4);
        if ((actor != 0) && ((self.u16(actor + field::Actor_behavior) as i32) == 31))
            && (self.missionPlayersReady() != 0)
        {
            return 1;
        }
        0
    }
    pub(crate) fn escortInRangeAtFlag(&self) -> i32 {
        let index: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        if index == -1 {
            return 0;
        }
        if ((self.flagPlayerMask(0) != 0)
            && (self.f32(
                self.i32((data::roster + field::ActorRoster_actors) + index * 4)
                    + field::Actor_targetDistance,
            ) < 300.0f32))
            && (self.missionPlayersReady() != 0)
        {
            return 1;
        }
        0
    }
    pub(crate) fn targetCanResetInPlace(&self) -> i32 {
        let index: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        if ((self.u64(
            self.i32((data::roster + field::ActorRoster_actors) + index * 4)
                + field::Actor_actionFlags,
        ) & 32)
            != 0)
            && !(self.i8(
                self.i32((data::roster + field::ActorRoster_actors) + index * 4)
                    + field::Actor_resetAtSpawn,
            ) != 0)
        {
            return 1;
        }
        0
    }
    pub(crate) fn resetDefeatedTarget(&self) {
        let index: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        if (self.u64(
            self.i32((data::roster + field::ActorRoster_actors) + index * 4)
                + field::Actor_actionFlags,
        ) & 32)
            != 0
        {
            if !(self.i8(
                self.i32((data::roster + field::ActorRoster_actors) + index * 4)
                    + field::Actor_resetAtSpawn,
            ) != 0)
            {
                self.resetEnemyAt(
                    self.i32((data::roster + field::ActorRoster_actors) + index * 4),
                    (self.i32((data::roster + field::ActorRoster_actors) + index * 4) + 80)
                        + field::Actor_collisionCenter,
                    self.f32(
                        (self.i32((data::roster + field::ActorRoster_actors) + index * 4)
                            + field::Actor_collisionRotation)
                            + field::Vec4_y,
                    ),
                );
            } else {
                self.resetEnemyAtSpawn(index);
            }
        }
    }
    pub(crate) fn swapMissionActors(&self) {
        let locals = self.locals(16);
        let mut targetIndex: i32 = 0;
        let mut playerIndex: i32 = 0;
        let mut target: i32 = 0;
        let mut actor: i32 = 0;
        let position = locals.at(0);
        let mut yaw: f32 = 0.0f32;
        targetIndex = self.i32((data::mission + field::MissionState_targets) + 0);
        playerIndex = self.i32(data::mission + field::MissionState_player);
        if (targetIndex == -1) || (playerIndex == -1) {
            return;
        }
        target = self.i32((data::roster + field::ActorRoster_actors) + targetIndex * 4);
        actor = self.i32((data::roster + field::ActorRoster_actors) + playerIndex * 4);
        self.getActorPosition(target, position);
        yaw = self.f32((target + field::Actor_rotation) + field::Vec4_y);
        self.placeActor(
            target,
            actor + field::Actor_position,
            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
        );
        self.placeActor(actor, position, yaw);
        self.put_u8(actor + field::Actor_missionMarker, 1);
        self.put_i32(actor + field::Actor_target, self.i32(data::players));
        self.faceActorTarget(actor, 1.0f32);
    }
    pub(crate) fn missionTargetReaction(&self) -> i32 {
        let mut target: i32 = 0;
        let targetIndex: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        let playerIndex: i32 = self.i32(data::mission + field::MissionState_player);
        if (targetIndex == -1) || (playerIndex == -1) {
            return 0;
        }
        target = self.i32((data::roster + field::ActorRoster_actors) + targetIndex * 4);
        if ((target != 0) && ((self.u32(target + field::Actor_flags) & 0x80000000) != 0))
            && ((self.u16(target + field::Actor_reaction) as i32) == 17)
        {
            return 1;
        }
        0
    }
    pub(crate) fn collectedThreeItems(&self) -> i32 {
        let event: i32 = self.i32(data::mission + field::MissionState_event);
        let count: i32 = self.i32(
            (data::mission + field::MissionState_eventCounts) + self.i32(data::localPlayerSlot) * 4,
        );
        if event != 0x2777 {
            return 0;
        }
        if (count > 2) && (self.missionPlayersReady() != 0) {
            return 1;
        }
        0
    }
    pub(crate) fn deliverItemToTarget(&self) -> i32 {
        let mut target: i32 = 0;
        let event: i32 = self.i32(data::mission + field::MissionState_event);
        let count: i32 = self.i32(
            (data::mission + field::MissionState_eventCounts) + self.i32(data::localPlayerSlot) * 4,
        );
        let index: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        if ((event != 0x2777) && (event != 0x2782)) || (index == -1) {
            return 0;
        }
        target = self.i32((data::roster + field::ActorRoster_actors) + index * 4);
        if (((target != 0) && ((self.u32(target + field::Actor_flags) & 0x80000000) != 0))
            && (count > 0))
            && (self.missionPlayersReady() != 0)
        {
            return 1;
        }
        0
    }
    pub(crate) fn deliverItemToFlag(&self) -> i32 {
        let event: i32 = self.i32(data::mission + field::MissionState_event);
        let count: i32 = self.i32(
            (data::mission + field::MissionState_eventCounts) + self.i32(data::localPlayerSlot) * 4,
        );
        if (event != 0x2777) && (event != 0x2782) {
            return 0;
        }
        if ((self.flagPlayerMask(0) != 0) && (count > 0)) && (self.missionPlayersReady() != 0) {
            return 1;
        }
        0
    }
    pub(crate) fn dismissTarget(&self, actor: i32) {
        self.put_i32((data::mission + field::MissionState_targets) + 0, -1);
        self.put_u8(actor + field::Actor_missionMarker, 0);
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 0x4000);
        };
        self.put_i32(
            (actor + field::Actor_task) + field::Task_update,
            data::waitForMissionMarker,
        );
        self.put_i32((actor + field::Actor_task) + field::Task_alternate, 0);
        self.hideActor(actor);
    }
    pub(crate) fn dismissEscortAtFlag(&self) -> i32 {
        let mut target: i32 = 0;
        let index: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        if index == -1 {
            return 0;
        }
        target = self.i32((data::roster + field::ActorRoster_actors) + index * 4);
        if (((target != 0) && ((self.u16(target + field::Actor_behavior) as i32) == 31))
            && (self.flagPlayerMask(0) != 0))
            && (self.missionPlayersReady() != 0)
        {
            self.dismissTarget(target);
            return 1;
        }
        0
    }
    pub(crate) fn replaceMissionTarget(&self) {
        let mut target: i32 = 0;
        let mut actor: i32 = 0;
        let playerIndex: i32 = self.i32(data::mission + field::MissionState_player);
        let targetIndex: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        if targetIndex != -1 {
            target = self.i32((data::roster + field::ActorRoster_actors) + targetIndex * 4);
            actor = self.i32((data::roster + field::ActorRoster_actors) + playerIndex * 4);
            self.dismissTarget(target);
            self.put_u8(actor + field::Actor_missionMarker, 1);
            self.put_i32(actor + field::Actor_target, self.i32(data::players));
            self.faceActorTarget(actor, 1.0f32);
            return;
        }
    }
    pub(crate) fn escortAtSecondFlag(&self) -> i32 {
        let mut actor: i32 = 0;
        let index: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        if index == -1 {
            return 0;
        }
        actor = self.i32((data::roster + field::ActorRoster_actors) + index * 4);
        if (((actor != 0) && ((self.u16(actor + field::Actor_behavior) as i32) == 31))
            && (self.flagPlayerMask(1) != 0))
            && (self.missionPlayersReady() != 0)
        {
            return 1;
        }
        0
    }
    pub(crate) fn winByDetection(&self) -> i32 {
        let mut i: u32 = 0;
        let mut awareness: i32 = 0;
        let index: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        let mut detected: i32 = 0;
        if index == -1 {
            return 0;
        }
        {
            i = 0;
            awareness = self.i32((data::roster + field::ActorRoster_actors) + index * 4)
                + field::Actor_awareness;
        };
        'cycle1: while i < self.u32(data::playerCount) {
            if (self.i16(awareness + field::PlayerAwareness_alert) as i32) > 0 {
                self.put_i32(
                    (data::mission + field::MissionState_results) + (i as i32) * 4,
                    1,
                );
                detected = detected.wrapping_add(1);
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = awareness;
                    awareness = prior_value.wrapping_add(16);
                }
            };
        }
        if detected != 0 {
            if !(self.missionPlayersReady() != 0) {
                return 0;
            }
            self.setMissionControl(0);
            return 1;
        }
        0
    }
    pub(crate) fn setAllResults(&self, result: i32) {
        let mut i: u32 = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            self.put_i32(
                (data::mission + field::MissionState_results) + (i as i32) * 4,
                result,
            );
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn winByFinalHit(&self) -> i32 {
        let mut i: u32 = 0;
        let mut victim: i32 = 0;
        let mut attacker: i32 = 0;
        let mut slot: i32 = 0;
        let mut item: i32 = 0;
        let mut slot2: i32 = 0;
        let index: i32 = self.i32(data::mission + field::MissionState_player);
        if index == -1 {
            return 0;
        }
        victim = self.i32((data::roster + field::ActorRoster_actors) + index * 4);
        if ((victim != 0) && ((self.u64(victim + field::Actor_actionFlags) & 32) != 0))
            && (self.missionPlayersReady() != 0)
        {
            if (self.i8(victim + field::Actor_resetAtSpawn) as i32) != 0 {
                i = 0;
                'cycle1: while i < self.u32(data::playerCount) {
                    self.put_i32(
                        (data::mission + field::MissionState_results) + (i as i32) * 4,
                        3,
                    );
                    i = i.wrapping_add(1);
                }
            }
            attacker = self.i32(victim + field::Actor_damageSource);
            if !(attacker != 0) {
                i = 0;
                'cycle2: while i < self.u32(data::playerCount) {
                    self.put_i32(
                        (data::mission + field::MissionState_results) + (i as i32) * 4,
                        3,
                    );
                    i = i.wrapping_add(1);
                }
            } else {
                if self.isCombatantId(self.i16(victim + field::Actor_damageSourceId)) != 0 {
                    if self.isPlayer(attacker) != 0 {
                        slot = self.i16(attacker + field::Actor_slot) as i32;
                        self.put_i32((data::mission + field::MissionState_results) + slot * 4, 1);
                    } else {
                        i = 0;
                        'cycle3: while i < self.u32(data::playerCount) {
                            self.put_i32(
                                (data::mission + field::MissionState_results) + (i as i32) * 4,
                                3,
                            );
                            i = i.wrapping_add(1);
                        }
                    }
                } else {
                    item = self.i32(victim + field::Actor_damageSource);
                    if ((self.i16(item + field::Actor_id) as i32) >= 10000)
                        && ((self.i16(item + field::Actor_id) as i32) <= 0x278d)
                    {
                        if self.i32((item + 80) + field::Actor_owner) != 0 {
                            attacker = self.i32((item + 80) + field::Actor_owner);
                            if self.isPlayer(attacker) != 0 {
                                slot2 = self.i16(attacker + field::Actor_slot) as i32;
                                self.put_i32(
                                    (data::mission + field::MissionState_results) + slot2 * 4,
                                    1,
                                );
                            } else {
                                i = 0;
                                'cycle4: while i < self.u32(data::playerCount) {
                                    self.put_i32(
                                        (data::mission + field::MissionState_results)
                                            + (i as i32) * 4,
                                        3,
                                    );
                                    i = i.wrapping_add(1);
                                }
                            }
                        } else {
                            i = 0;
                            'cycle5: while i < self.u32(data::playerCount) {
                                self.put_i32(
                                    (data::mission + field::MissionState_results) + (i as i32) * 4,
                                    3,
                                );
                                i = i.wrapping_add(1);
                            }
                        }
                    } else {
                        i = 0;
                        'cycle6: while i < self.u32(data::playerCount) {
                            self.put_i32(
                                (data::mission + field::MissionState_results) + (i as i32) * 4,
                                3,
                            );
                            i = i.wrapping_add(1);
                        }
                    }
                }
                self.setMissionControl(0);
                return 1;
            }
        }
        0
    }
    pub(crate) fn winBySurvival(&self) -> i32 {
        let mut player: i32 = 0;
        let mut defeated: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < (self.i16(data::roster + field::ActorRoster_count) as i32) {
            if (!(self.i32((data::roster + field::ActorRoster_actors) + i * 4) != 0)
                || ((self.i16(
                    self.i32((data::roster + field::ActorRoster_actors) + i * 4) + field::Actor_id,
                ) as i32)
                    < 1000))
                || ((self.i16(
                    self.i32((data::roster + field::ActorRoster_actors) + i * 4) + field::Actor_id,
                ) as i32)
                    > 9600)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if !((self.u64(
                self.i32((data::roster + field::ActorRoster_actors) + i * 4)
                    + field::Actor_actionFlags,
            ) & 32)
                != 0)
            {
                break 'cycle1;
            }
            i = i.wrapping_add(1);
        }
        if i != (self.i16(data::roster + field::ActorRoster_count) as i32) {
            return 0;
        }
        i = 0;
        'cycle2: while (i as u32) < self.u32(data::playerCount) {
            player = self.i32(data::players + i * 4);
            if (player != 0) && (self.actorDeathState(player) != 1) {
                defeated = defeated.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        if defeated <= 0 {
            return 0;
        }
        if self.missionPlayersReady() != 0 {
            i = 0;
            'cycle3: while (i as u32) < self.u32(data::playerCount) {
                player = self.i32(data::players + i * 4);
                if (player != 0) && (self.actorDeathState(player) == 1) {
                    self.put_i32((data::mission + field::MissionState_results) + i * 4, 1);
                    self.setMissionControl(0);
                }
                i = i.wrapping_add(1);
            }
            return 1;
        }
        0
    }
    pub(crate) fn winByCollection(&self) -> i32 {
        let mut i: u32 = 0;
        if self.i32(data::mission + field::MissionState_event) != 0x2777 {
            return 0;
        }
        i = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            if (self.i32((data::mission + field::MissionState_eventCounts) + (i as i32) * 4) > 2)
                && (self.missionPlayersReady() != 0)
            {
                self.put_i32(
                    (data::mission + field::MissionState_results) + (i as i32) * 4,
                    1,
                );
                self.setMissionControl(0);
                return 1;
            }
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn resolveMissionDraw(&self) -> i32 {
        let mut finished: i32 = 0;
        let mut losses: i32 = 0;
        let mut wins: i32 = 0;
        let mut i: u32 = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            if self.i32((data::mission + field::MissionState_results) + (i as i32) * 4) == 1 {
                wins = wins.wrapping_add(1);
            }
            if self.i32((data::mission + field::MissionState_results) + (i as i32) * 4) == 2 {
                losses = losses.wrapping_add(1);
            }
            if self.i32((data::mission + field::MissionState_results) + (i as i32) * 4) > 0 {
                finished = finished.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        if (wins as u32) == self.u32(data::playerCount) {
            i = 0;
            'cycle2: while i < self.u32(data::playerCount) {
                self.put_i32(
                    (data::mission + field::MissionState_results) + (i as i32) * 4,
                    3,
                );
                i = i.wrapping_add(1);
            }
        }
        if (losses as u32) == self.u32(data::playerCount) {
            i = 0;
            'cycle3: while i < self.u32(data::playerCount) {
                self.put_i32(
                    (data::mission + field::MissionState_results) + (i as i32) * 4,
                    3,
                );
                i = i.wrapping_add(1);
            }
        }
        if (finished as u32) == self.u32(data::playerCount) {
            return 1;
        } else {
            return 0;
        }
        0
    }
    pub(crate) fn teamDetectionCheck(&self) -> i32 {
        let mut i: u32 = 0;
        let mut awareness: i32 = 0;
        let index: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        let mut detected: i32 = 0;
        if index == -1 {
            return 0;
        }
        {
            i = 0;
            awareness = self.i32((data::roster + field::ActorRoster_actors) + index * 4)
                + field::Actor_awareness;
        };
        'cycle1: while i < self.u32(data::playerCount) {
            if self.i16(awareness + field::PlayerAwareness_alert) != 0 {
                self.put_i32(
                    (data::mission + field::MissionState_results) + (i as i32) * 4,
                    1,
                );
                detected = detected.wrapping_add(1);
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = awareness;
                    awareness = prior_value.wrapping_add(16);
                }
            };
        }
        if (self.u32(data::missionRules) & 32) != 0 {
            if detected <= 0 {
                return 0;
            }
        } else if (detected as u32) < self.u32(data::playerCount) {
            return 0;
        }
        if self.missionPlayersReady() != 0 {
            return 1;
        }
        0
    }
    pub(crate) fn teamPlayerDefeatCheck(&self) -> i32 {
        if self.finishPlayerDefeat() != 0 {
            self.setAllResults(1);
            return 1;
        }
        0
    }
    pub(crate) fn teamEnemyDefeatCheck(&self) -> i32 {
        if self.allEnemiesDefeated() != 0 {
            self.setAllResults(1);
            return 1;
        }
        0
    }
    pub(crate) fn teamCollectionCheck(&self) -> i32 {
        let mut i: u32 = 0;
        let event: i32 = self.i32(data::mission + field::MissionState_event);
        let mut total: i32 = 0;
        if event != 0x2777 {
            return 0;
        }
        i = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            total = total
                + self.i32((data::mission + field::MissionState_eventCounts) + (i as i32) * 4);
            i = i.wrapping_add(1);
        }
        if total >= 3 {
            self.setAllResults(1);
            if self.missionPlayersReady() != 0 {
                return 1;
            }
        }
        0
    }
    pub(crate) fn protectedActorDefeated(&self) -> i32 {
        let mut i: i32 = 0;
        let mut actor: i32 = 0;
        if self.i32(
            (data::mission + field::MissionState_results) + self.i32(data::localPlayerSlot) * 4,
        ) == 1
        {
            return 0;
        }
        i = 0;
        'cycle1: while i < (self.i16(data::roster + field::ActorRoster_count) as i32) {
            if !(self.i32((data::roster + field::ActorRoster_actors) + i * 4) != 0) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            actor = self.i32((data::roster + field::ActorRoster_actors) + i * 4);
            if (((self.u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_id)
                as i32)
                >= 61)
                && ((self.u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_id)
                    as i32)
                    < 91))
                || (((self.u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_id)
                    as i32)
                    >= 96)
                    && ((self.u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_id)
                        as i32)
                        <= 140))
            {
                if ((self.u64(actor + field::Actor_actionFlags) & 32) != 0)
                    && !(self.i8(actor + field::Actor_resetAtSpawn) != 0)
                {
                    break 'cycle1;
                }
            }
            i = i.wrapping_add(1);
        }
        if i != (self.i16(data::roster + field::ActorRoster_count) as i32) {
            return 1;
        }
        0
    }
    pub(crate) fn loseByDetection(&self) -> i32 {
        let mut slot: u32 = 0;
        let mut awareness: i32 = 0;
        let mut lost: i32 = 0;
        let first: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        let second: i32 = self.i32((data::mission + field::MissionState_targets) + 4);
        let mode: i8 = self.i8(data::currentStage + field::MissionStage_gameMode);
        let mut i: i32 = 0;
        'cycle1: while i < (self.i16(data::roster + field::ActorRoster_count) as i32) {
            if ((first == i) || (second == i))
                || !(self.i32((data::roster + field::ActorRoster_actors) + i * 4) != 0)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            {
                slot = 0;
                awareness = self.i32((data::roster + field::ActorRoster_actors) + i * 4)
                    + field::Actor_awareness;
            };
            'cycle2: while slot < self.u32(data::playerCount) {
                if ((self.i32((data::mission + field::MissionState_results) + (slot as i32) * 4)
                    != 1)
                    && ((self.i16(awareness + field::PlayerAwareness_alert) as i32) > 0))
                    && ((self.u16(
                        self.i32(data::players + (slot as i32) * 4) + field::Actor_detectionState,
                    ) as i32)
                        == 16)
                {
                    self.setPlayerControl(0, slot);
                    self.put_i32(
                        (data::mission + field::MissionState_results) + (slot as i32) * 4,
                        2,
                    );
                    lost = lost.wrapping_add(1);
                }
                {
                    slot = slot.wrapping_add(1);
                    {
                        let prior_value = awareness;
                        awareness = prior_value.wrapping_add(16);
                    }
                };
            }
            i = i.wrapping_add(1);
        }
        if lost == 0 {
            return 0;
        }
        if lost == 2 {
            return 1;
        }
        i = 0;
        'cycle3: while (i as u32) < self.u32(data::playerCount) {
            if (self.i32(data::players + i * 4) != 0)
                && (self.i32((data::mission + field::MissionState_results) + i * 4) == 2)
            {
                slot = 0;
                'cycle4: while slot < self.u32(data::playerCount) {
                    if slot == (i as u32) {
                        slot = slot.wrapping_add(1);
                        continue 'cycle4;
                    }
                    if (mode as i32) == 1 {
                        self.put_i32(
                            (data::mission + field::MissionState_results) + (slot as i32) * 4,
                            1,
                        );
                    } else {
                        self.put_i32(
                            (data::mission + field::MissionState_results) + (slot as i32) * 4,
                            2,
                        );
                    }
                    slot = slot.wrapping_add(1);
                }
                break 'cycle3;
            }
            i = i.wrapping_add(1);
        }
        1
    }
    pub(crate) fn frameLimitReached(&self) -> i32 {
        let mut i: u32 = 0;
        let limit: i32 = self.i32(data::currentStage + field::MissionStage_timeLimit);
        let mut lost: i32 = 0;
        if self.u32(data::gameFrame) > (limit as u32) {
            i = 0;
            'cycle1: while i < self.u32(data::playerCount) {
                if (self.i32((data::mission + field::MissionState_results) + (i as i32) * 4) != 1)
                    && (self.i32(data::players + (i as i32) * 4) != 0)
                {
                    self.put_i32(
                        (data::mission + field::MissionState_results) + (i as i32) * 4,
                        2,
                    );
                    self.setPlayerControl(0, i);
                    lost = lost.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
        }
        if lost > 0 {
            return 1;
        }
        0
    }
    pub(crate) fn missionTimeExpired(&self) -> i32 {
        let mut i: u32 = 0;
        let limit: i32 = self.i32(data::currentStage + field::MissionStage_timeLimit) / 3;
        let mut lost: i32 = 0;
        if (self.i32(data::missionTime) as u32) > (limit as u32) {
            i = 0;
            'cycle1: while i < self.u32(data::playerCount) {
                if (self.i32((data::mission + field::MissionState_results) + (i as i32) * 4) != 1)
                    && (self.i32(data::players + (i as i32) * 4) != 0)
                {
                    self.put_i32(
                        (data::mission + field::MissionState_results) + (i as i32) * 4,
                        2,
                    );
                    self.setPlayerControl(0, i);
                    lost = lost.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
        }
        if lost > 0 {
            return 1;
        }
        0
    }
    pub(crate) fn secondaryTargetHarmed(&self) -> i32 {
        let mut target: i32 = 0;
        let index: i32 = self.i32((data::mission + field::MissionState_targets) + 4);
        if index == -1 {
            return 0;
        }
        if self.i32(
            (data::mission + field::MissionState_results) + self.i32(data::localPlayerSlot) * 4,
        ) == 1
        {
            return 0;
        }
        target = self.i32((data::roster + field::ActorRoster_actors) + index * 4);
        if target != 0 {
            if ((self.u16(target + field::Actor_reaction) as i32) == 17)
                && ((self.u16(
                    self.i32(data::players + self.i32(data::localPlayerSlot) * 4)
                        + field::Actor_detectionState,
                ) as i32)
                    == 16)
            {
                return 1;
            }
            if self.f32(target + field::Actor_health) < self.f32(target + field::Actor_maxHealth) {
                if self.actorAilments(target) != 0 {
                    self.clearAilments(target);
                }
                return 1;
            }
        }
        0
    }
    pub(crate) fn primaryTargetHarmed(&self) -> i32 {
        let mut target: i32 = 0;
        let index: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        if index == -1 {
            return 0;
        }
        if self.i32(
            (data::mission + field::MissionState_results) + self.i32(data::localPlayerSlot) * 4,
        ) == 1
        {
            return 0;
        }
        target = self.i32((data::roster + field::ActorRoster_actors) + index * 4);
        if (target != 0)
            && !(((self.u16(data::roster + field::ActorRoster_controlFlags) as i32) & 64) != 0)
        {
            if (self.u16(target + field::Actor_reaction) as i32) == 17 {
                return 1;
            }
            if self.f32(target + field::Actor_health) < self.f32(target + field::Actor_maxHealth) {
                if self.actorAilments(target) != 0 {
                    self.clearAilments(target);
                }
                return 1;
            }
        }
        0
    }
    pub(crate) fn loseByDefeat(&self) -> i32 {
        let mut mask: i32 = 0;
        let mut i: u32 = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            if (self.i32((data::mission + field::MissionState_results) + (i as i32) * 4) != 1)
                && (self.actorDeathState(self.i32(data::players + (i as i32) * 4)) != 1)
            {
                self.put_i32(
                    (data::mission + field::MissionState_results) + (i as i32) * 4,
                    2,
                );
                self.setPlayerControl(0, i);
                mask = mask | ((i as u32).wrapping_add(1) as i32);
            }
            i = i.wrapping_add(1);
        }
        mask
    }
    pub(crate) fn loseToWinner(&self) -> i32 {
        let mut mask: i32 = 0;
        let mut i: u32 = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            if self.i32((data::mission + field::MissionState_results) + (i as i32) * 4) == 1 {
                mask = mask | ((i as u32).wrapping_add(1) as i32);
            }
            i = i.wrapping_add(1);
        }
        if mask > 0 {
            i = 0;
            'cycle2: while i < self.u32(data::playerCount) {
                if !(((mask as u32) & (i as u32).wrapping_add(1)) != 0) {
                    self.setPlayerControl(0, i);
                    self.put_i32(
                        (data::mission + field::MissionState_results) + (i as i32) * 4,
                        2,
                    );
                }
                i = i.wrapping_add(1);
            }
            return 1;
        }
        0
    }
    pub(crate) fn loseByTargetDefeat(&self) -> i32 {
        let index: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        if self.i32(
            (data::mission + field::MissionState_results) + self.i32(data::localPlayerSlot) * 4,
        ) == 1
        {
            return 0;
        }
        ((self.u64(
            self.i32((data::roster + field::ActorRoster_actors) + index * 4)
                + field::Actor_actionFlags,
        ) & 32)
            != 0) as i32
    }
    pub(crate) fn missionPlayersReady(&self) -> i32 {
        let mut actor: i32 = 0;
        let mut i: u32 = 0;
        let mut ready: i32 = 0;
        let mode: i8 = self.i8(data::currentStage + field::MissionStage_gameMode);
        if (mode as i32) == 2 {
            i = 0;
            'cycle1: while i < self.u32(data::playerCount) {
                actor = self.i32(data::players + (i as i32) * 4);
                if (self.playerMissionState(actor) == 1) && (self.actorBusy(actor) == 0) {
                    ready = ready.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
            if (ready as u32) == self.u32(data::playerCount) {
                return 1;
            }
        } else if (mode as i32) == 1 {
            i = 0;
            'cycle2: while i < self.u32(data::playerCount) {
                actor = self.i32(data::players + (i as i32) * 4);
                if (self.playerMissionState(actor) == 1) && (self.actorBusy(actor) == 0) {
                    ready = ready.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
            if ready > 0 {
                return 1;
            }
        } else {
            actor = self.i32(data::players + self.i32(data::localPlayerSlot) * 4);
            if (self.playerMissionState(actor) == 1) && (self.actorBusy(actor) == 0) {
                return 1;
            }
        }
        0
    }
}
