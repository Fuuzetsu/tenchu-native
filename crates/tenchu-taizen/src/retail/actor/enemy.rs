use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn discardEnemy(&self, actor: i32) {
        self.put_i32(
            (data::roster + field::ActorRoster_actors)
                + self.i32(actor + field::Actor_spawnIndex) * 4,
            0,
        );
        self.put_i16(
            data::roster + field::ActorRoster_activeCount,
            self.i16(data::roster + field::ActorRoster_activeCount)
                .wrapping_sub(1),
        );
        self.endTask(actor + field::Actor_task);
    }
    pub(crate) fn setupEnemy(&self, task: i32) {
        let mut i: i32 = 0;
        let mut position: i32 = 0;
        let mut mask: i32 = 0;
        let mut item: u16 = 0;
        let mut player: i32 = 0;
        let mut target: i32 = 0;
        let mut player2: i32 = 0;
        let mut health: f32 = 0.0f32;
        let actor: i32 = task;
        let spawns: i32 = self.i32(data::enemySpawns);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if spawns != 0 {
                        if !(self.u8((spawns
                            + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                            + field::MissionSpawn_variant)
                            != 0)
                        {
                            self.discardEnemy(actor);
                            return;
                        }
                        self.put_i16(actor + field::Actor_slot, -1);
                        self.put_u32(actor + field::Actor_flags, 0);
                        self.put_i32(
                            actor + field::Actor_profile,
                            self.i32(
                                data::actorProfiles
                                    + (self.u8((spawns
                                        + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                        + field::MissionSpawn_type)
                                        as i32)
                                        * 4,
                            ),
                        );
                        match self.i16(data::difficulty) as i32 {
                            0 => mask = 1,
                            1 => mask = 2,
                            2 => mask = 4,
                            _ => {}
                        }
                        if !((mask
                            & self.i32(
                                (spawns + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                    + field::MissionSpawn_difficulties,
                            ))
                            != 0)
                        {
                            self.discardEnemy(actor);
                            return;
                        }
                        self.put_u8(
                            actor + field::Actor_killEligibility,
                            self.u8((spawns
                                + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                + field::MissionSpawn_killEligibility),
                        );
                        self.put_u8(
                            actor + field::Actor_damageFlags,
                            self.u8((spawns
                                + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                + field::MissionSpawn_damageFlags),
                        );
                        self.put_u8(
                            actor + field::Actor_missionMarker,
                            self.u8((spawns
                                + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                + field::MissionSpawn_active),
                        );
                        self.put_u8(
                            actor + field::Actor_scoreFlags,
                            self.u8((spawns
                                + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                + field::MissionSpawn_scoreFlags),
                        );
                        self.put_i32(
                            actor + field::Actor_motions,
                            self.i32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_motions,
                            ),
                        );
                        self.put_i32(
                            actor + field::Actor_idleBlends,
                            self.i32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_idleBlends,
                            ),
                        );
                        self.put_u16(
                            actor + field::Actor_spawnVariant,
                            self.u8((spawns
                                + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                + field::MissionSpawn_variant) as u16,
                        );
                        self.put_u16(
                            actor + field::Actor_spawnParam,
                            self.u16(
                                (spawns + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                    + field::MissionSpawn_spawnParam,
                            ),
                        );
                        self.put_u16(
                            actor + field::Actor_team,
                            self.u16(
                                (spawns + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                    + field::MissionSpawn_team,
                            ),
                        );
                        self.put_u16(actor + field::Actor_routeIndex, 0);
                        self.put_f32(
                            actor + field::Actor_homeRangeSquared,
                            self.f32(
                                (spawns + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                    + field::MissionSpawn_range,
                            ) * self.f32(
                                (spawns + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                    + field::MissionSpawn_range,
                            ),
                        );
                        self.defaultVector(actor + field::Actor_homePosition);
                        self.put_f32(
                            (actor + field::Actor_homePosition) + field::Vec4_x,
                            self.i16(
                                (spawns + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                    + field::MissionSpawn_homeX,
                            ) as f32,
                        );
                        self.put_f32(
                            (actor + field::Actor_homePosition) + field::Vec4_z,
                            self.i16(
                                (spawns + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                    + field::MissionSpawn_homeZ,
                            ) as f32,
                        );
                        self.put_f32(
                            (actor + field::Actor_homePosition) + field::Vec4_y,
                            self.f32(
                                ((spawns
                                    + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                    + field::MissionSpawn_position)
                                    + field::Vec4_y,
                            ),
                        );
                        self.put_u32(actor + field::Actor_reactionFlags, 0);
                        self.put_u32(
                            actor + field::Actor_reactionFlags,
                            ((self
                                .u32(
                                    (spawns
                                        + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                        + field::MissionSpawn_flags,
                                )
                                .wrapping_shr(7)
                                & 0xffff) as u32)
                                .wrapping_shl(17)
                                | (((self
                                    .u32(
                                        (spawns
                                            + (self.u16(actor + field::Actor_instanceId) as i32)
                                                * 64)
                                            + field::MissionSpawn_flags,
                                    )
                                    .wrapping_shr(23)
                                    & 7) as u32)
                                    .wrapping_shl(7)
                                    | (((self
                                        .u32(
                                            (spawns
                                                + (self.u16(actor + field::Actor_instanceId)
                                                    as i32)
                                                    * 64)
                                                + field::MissionSpawn_flags,
                                        )
                                        .wrapping_shr(4)
                                        & 7) as u32)
                                        .wrapping_shl(4)
                                        | (((self
                                            .u32(
                                                (spawns
                                                    + (self.u16(actor + field::Actor_instanceId)
                                                        as i32)
                                                        * 64)
                                                    + field::MissionSpawn_flags,
                                            )
                                            .wrapping_shr(2)
                                            & 3)
                                            as u32)
                                            .wrapping_shl(2)
                                            | ((self
                                                .u32(
                                                    (spawns
                                                        + (self.u16(actor + field::Actor_instanceId)
                                                            as i32)
                                                            * 64)
                                                        + field::MissionSpawn_flags,
                                                )
                                                .wrapping_shr(0)
                                                & 1)
                                                | ((self
                                                    .u32(
                                                        (spawns
                                                            + (self.u16(
                                                                actor + field::Actor_instanceId,
                                                            )
                                                                as i32)
                                                                * 64)
                                                            + field::MissionSpawn_flags,
                                                    )
                                                    .wrapping_shr(1)
                                                    & 1)
                                                    as u32)
                                                    .wrapping_shl(1))))),
                        );
                        self.put_i32(
                            actor + field::Actor_route,
                            self.i32(
                                (spawns + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                    + field::MissionSpawn_route,
                            ),
                        );
                        if ((self.i32(actor + field::Actor_route) != 0)
                            && (self.i32(
                                (self.i32(actor + field::Actor_route) + field::PatrolRoute_steps)
                                    + 0,
                            ) != 0))
                            && !(self.u16(actor + field::Actor_team) != 0)
                        {
                            {
                                let place = actor + field::Actor_flags;
                                self.put_u32(place, self.u32(place) | 0x40000);
                            };
                        }
                        i = 0;
                        'cycle3: while i < 4 {
                            item = self.u16(
                                ((spawns
                                    + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                    + field::MissionSpawn_params)
                                    + i * 2,
                            );
                            if ((item as i32) >= 10000) && ((item as i32) <= 0x275f) {
                                self.addItem(item as i32, actor + field::Actor_inventory, 1);
                            }
                            i = i.wrapping_add(1);
                        }
                        self.initEnemyCombat(actor);
                        self.put_i16(actor + field::Actor_spawnCounter, 4);
                        self.put_i8(
                            actor + field::Actor_soundBank,
                            self.findSoundBank(self.u16(
                                self.i32(actor + field::Actor_profile) + field::ActorProfile_model,
                            ) as i32) as i8,
                        );
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.i32(data::spawnedSpecialCount) != 0 {
                        self.discardEnemy(actor);
                        return;
                    }
                    if !(self.modelAvailable(
                        self.u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_model)
                            as i32,
                    ) != 0)
                    {
                        break 'cases1;
                    }
                    if !(self.loadActorModel(
                        actor + field::Actor_model,
                        self.u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_model)
                            as i32,
                        0,
                    ) != 0)
                    {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                3 => {
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    self.put_u16(
                        ((actor + field::Actor_model) + field::ActorModel_params) + 0,
                        0,
                    );
                    self.put_u16(
                        ((actor + field::Actor_model) + field::ActorModel_params) + 2,
                        3,
                    );
                    self.put_u16(
                        ((actor + field::Actor_model) + field::ActorModel_params) + 4,
                        1,
                    );
                    self.put_u16(
                        ((actor + field::Actor_model) + field::ActorModel_params) + 6,
                        2,
                    );
                    self.put_u16((actor + field::Actor_model) + field::ActorModel_detail, 1);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 128);
                    };
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.put_u16(actor + field::Actor_reactionSubstep, 0),
                    );
                    self.initTargetScores(actor);
                    self.resetTargetScores(actor);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.put_i16(
                            actor + field::Actor_actionSubstep,
                            self.put_i16(actor + field::Actor_fallStep, 0),
                        ),
                    );
                    if ((self.i8(self.i32(actor + field::Actor_profile)
                        + field::ActorProfile_retreatDifficulty) as i32)
                        - (self.i16(data::difficulty) as i32))
                        >= 0
                    {
                        self.put_i8(actor + field::Actor_retreatState, 0);
                    } else {
                        self.put_i8(actor + field::Actor_retreatState, -1);
                    }
                    self.put_i16(actor + field::Actor_retreatTimer, 0);
                    self.put_u64(actor + field::Actor_statusFlags, 1);
                    self.put_i16(actor + field::Actor_visibilityTimer, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 1024);
                    };
                    self.put_f32(
                        (actor + field::Actor_rotation) + field::Vec4_x,
                        self.put_f32((actor + field::Actor_rotation) + field::Vec4_z, 0.0f32),
                    );
                    self.put_f32(
                        (actor + field::Actor_rotation) + field::Vec4_y,
                        self.wrapAngle(
                            0.01745329238474369f32
                                * ((self.i16(
                                    (spawns
                                        + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                        + field::MissionSpawn_yaw,
                                ) as i32) as f32),
                        ),
                    );
                    self.initHitbox(
                        actor,
                        (spawns + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                            + field::MissionSpawn_position,
                        actor + field::Actor_rotation,
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius,
                        ),
                        -self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyHeight,
                        ),
                        (self.u16(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_variant,
                        ) as i16) as i32,
                        0,
                    );
                    self.put_i16(
                        actor + field::Actor_id,
                        self.u16(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_variant,
                        ) as i16,
                    );
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 4096);
                    };
                    if ((self.u8(actor + field::Actor_damageFlags) as i32) & 8) != 0 {
                        self.put_u8(actor + field::Actor_faction, 2);
                    } else {
                        self.put_u8(actor + field::Actor_faction, 0);
                    }
                    if !(self.u8((spawns
                        + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                        + field::MissionSpawn_special)
                        != 0)
                    {
                        self.assignPlayerTarget(actor, 0);
                        self.put_f32(actor + field::Actor_targetDistance, 10000000.0f32);
                        self.setActorMode(actor, 0);
                        self.put_u16(actor + field::Actor_reaction, 1);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                        };
                    } else {
                        self.assignPlayerTarget(
                            actor,
                            (self.u8(actor + field::Actor_faction) as i32) - 2,
                        );
                        target = (self.i32(actor + field::Actor_target) + 80)
                            + field::Actor_collisionCenter;
                        self.put_f32(
                            actor + field::Actor_targetDistance,
                            self.squareRoot(self.distanceSquaredXYZ(
                                (actor + 80) + field::Actor_collisionCenter,
                                target,
                            )),
                        );
                        self.put_u16(actor + field::Actor_spawnVariant, 83);
                        self.setActorMode(actor, 0);
                        self.put_u16(actor + field::Actor_reaction, 1);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                        };
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x40000) as u32));
                        };
                        player = self.i32(actor + field::Actor_target);
                        self.put_i32(player + field::Actor_alternateTarget, actor);
                        self.put_i32(actor + field::Actor_linkedPlayer, player);
                    }
                    if self.u8(
                        (spawns + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                            + field::MissionSpawn_playerLink,
                    ) != 0
                    {
                        player2 = self.i32(
                            data::players
                                + ((self.u8((spawns
                                    + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                    + field::MissionSpawn_playerLink)
                                    as i32)
                                    - 1)
                                    * 4,
                        );
                        self.put_i32(player2 + field::Actor_alternateTarget, actor);
                        self.put_i32(actor + field::Actor_linkedPlayer, player2);
                        self.put_u8(actor + field::Actor_faction, 1);
                    }
                    self.setModelRotation(
                        actor + field::Actor_model,
                        actor + field::Actor_rotation,
                        actor,
                    );
                    self.setModelPosition(
                        actor + field::Actor_model,
                        (spawns + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                            + field::MissionSpawn_position,
                        actor,
                    );
                    if (self.u16(actor + field::Actor_spawnVariant) as i32) == 81 {
                        self.put_f32(actor + field::Actor_previousHealth, 0.0f32);
                        self.playMotion(
                            actor,
                            if (self.nextRandom() & 1) != 0 { 61 } else { 63 },
                            0,
                        );
                        self.setActorAction(actor, 33);
                        self.put_f32(
                            actor + field::Actor_previousHealth,
                            self.put_f32(actor + field::Actor_health, 0.0f32),
                        );
                        self.put_f32(
                            actor + field::Actor_maxHealth,
                            self.f32(
                                self.i32(actor + field::Actor_profile) + field::ActorProfile_health,
                            ),
                        );
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 0x4000000);
                        };
                    } else {
                        self.playMotion(actor, 8, 0);
                        self.setActorAction(actor, 5);
                        health = self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_health,
                        ) * (((self.u8((spawns
                            + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                            + field::MissionSpawn_healthPercent)
                            as u32) as f32)
                            / 100.0f32);
                        if health < 1.0f32 {
                            health = 1.0f32;
                        }
                        self.put_f32(
                            actor + field::Actor_previousHealth,
                            self.put_f32(
                                actor + field::Actor_health,
                                self.put_f32(actor + field::Actor_maxHealth, health),
                            ),
                        );
                        self.put_u8(
                            actor + field::Actor_powerPercent,
                            self.u8((spawns
                                + (self.u16(actor + field::Actor_instanceId) as i32) * 64)
                                + field::MissionSpawn_powerPercent),
                        );
                    }
                    self.put_f32(
                        ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_w,
                        1.0f32,
                    );
                    position = ((actor + field::Actor_model) + field::ActorModel_worldBounds) + 0;
                    self.storeVector(position, (actor + 80) + field::Actor_collisionCenter);
                    position = ((actor + field::Actor_model) + field::ActorModel_worldBounds) + 16;
                    self.storeVector(position, (actor + 80) + field::Actor_collisionCenter);
                    self.put_f32(
                        ((actor + field::Actor_model) + field::ActorModel_position) + field::Vec4_w,
                        1.0f32,
                    );
                    position = actor + field::Actor_position;
                    self.storeVector(position, (actor + 80) + field::Actor_collisionCenter);
                    position = actor + field::Actor_previousPosition;
                    self.storeVector(position, actor + field::Actor_position);
                    self.zeroVector(actor + field::Actor_bodyOffset);
                    self.setBodyCylinder(
                        actor,
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius,
                        ),
                        -self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyHeight,
                        ),
                        actor + field::Actor_bodyOffset,
                    );
                    self.equipWeapon(
                        self.u16(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_weaponId,
                        ) as i32,
                        actor,
                    );
                    if self.specialEnemyId(actor) != 0 {
                        self.drawWeapon(actor);
                    } else {
                        self.sheatheWeapon(actor);
                    }
                    if self.enemyWeaponMode(actor) != 0 {
                        self.sheatheWeapon(actor);
                        {
                            let place = (actor + field::Actor_weapon) + field::WeaponState_restore;
                            self.put_i16(place, ((self.i16(place) as i32) | 1) as i16);
                        };
                    } else {
                        {
                            let place = (actor + field::Actor_weapon) + field::WeaponState_restore;
                            self.put_i16(place, ((self.i16(place) as i32) & !1) as i16);
                        };
                    }
                    self.updateWeaponVolumes(actor);
                    self.saveAction(
                        (actor + field::Actor_weapon) + field::WeaponState_action,
                        actor,
                    );
                    self.stopSlide(actor);
                    self.applyModelFlags(actor);
                    self.spawnActorEffect(actor);
                    if ((self.i16(actor + field::Actor_id) as i32) >= 1000)
                        && ((self.i16(actor + field::Actor_id) as i32) <= 9600)
                    {
                        if !(((self.u8(actor + field::Actor_scoreFlags) as i32) & 5) != 0) {
                            self.countEnemy();
                        }
                    } else if (self.i16(actor + field::Actor_id) as i32) == 100 {
                        self.countCivilian();
                    }
                    if ((self.u16((actor + field::Actor_model) + field::ActorModel_resourceIndex)
                        as i32)
                        == 63)
                        || ((self
                            .u16((actor + field::Actor_model) + field::ActorModel_resourceIndex)
                            as i32)
                            == 65)
                    {
                        self.put_i16(
                            (actor + field::Actor_model) + field::ActorModel_mode,
                            ((self.u16(actor + field::Actor_instanceId) as i32) % 3) as i16,
                        );
                    } else {
                        self.put_i16(
                            (actor + field::Actor_model) + field::ActorModel_mode,
                            self.i8(self.i32(actor + field::Actor_profile)
                                + field::ActorProfile_modelMode) as i16,
                        );
                    }
                    if !(self.u8(actor + field::Actor_missionMarker) != 0) {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 0x4000);
                        };
                        self.put_i32(
                            (actor + field::Actor_task) + field::Task_update,
                            data::waitForMissionMarker,
                        );
                        self.put_i32((actor + field::Actor_task) + field::Task_alternate, 0);
                    } else {
                        self.put_i32(
                            (actor + field::Actor_task) + field::Task_update,
                            data::updateEnemy,
                        );
                        self.put_i32(
                            (actor + field::Actor_task) + field::Task_alternate,
                            data::drawPausedEnemy,
                        );
                        self.showActor(actor);
                    }
                    self.put_i16(
                        actor + field::Actor_guardMeter,
                        (self.i16(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_guardLimit,
                        ) as i32)
                            .wrapping_shl(3) as i16,
                    );
                    if (self.u16(actor + field::Actor_spawnVariant) as i32) == 84 {
                        {
                            let place = data::roster + field::ActorRoster_controlFlags;
                            self.put_u16(place, ((self.u16(place) as i32) | 64) as u16);
                        };
                        self.put_i8(actor + field::Actor_ignoreItems, 1);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn cleanupEnemy(&self, task: i32) -> i32 {
        let mut i: i32 = 0;
        let mut player: i32 = 0;
        let actor: i32 = task;
        match self.i8(actor + field::Actor_removalStep) as i32 {
            0 => {
                self.put_i32((actor + field::Actor_task) + field::Task_alternate, 0);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 0x1000000);
                };
                self.hideActor(actor);
                self.releaseAttacker(actor);
                i = 0;
                'cycle2: while i < 2 {
                    player = self.i32(data::players + i * 4);
                    if (player != 0) && (self.i32(player + field::Actor_lockedTarget) == actor) {
                        self.put_i32(player + field::Actor_lockedTarget, 0);
                    }
                    i = i.wrapping_add(1);
                }
                self.put_i32(actor + field::Actor_action, -1);
                self.put_i32(actor + field::Actor_motion, -1);
                self.put_i8(
                    actor + field::Actor_removalStep,
                    self.i8(actor + field::Actor_removalStep).wrapping_add(1),
                );
            }
            1 => {
                self.put_i8(
                    actor + field::Actor_removalStep,
                    self.i8(actor + field::Actor_removalStep).wrapping_add(1),
                );
            }
            2 => {
                self.put_i32(
                    (data::roster + field::ActorRoster_actors)
                        + self.i32(actor + field::Actor_spawnIndex) * 4,
                    0,
                );
                if !((self.u32(actor + field::Actor_flags) & 2048) != 0) {
                    self.put_i16(
                        data::roster + field::ActorRoster_activeCount,
                        self.i16(data::roster + field::ActorRoster_activeCount)
                            .wrapping_sub(1),
                    );
                }
                self.releaseActorModel(actor + field::Actor_model);
                self.endTask(task);
                return 1;
            }
            _ => {}
        }
        0
    }
    pub(crate) fn removeEnemy(&self, task: i32) {
        self.cleanupEnemy(task);
    }
    pub(crate) fn queueEnemyRemoval(&self, actor: i32) {
        self.put_i32(
            (actor + field::Actor_task) + field::Task_update,
            data::removeEnemy,
        );
        self.put_i32((actor + field::Actor_task) + field::Task_alternate, 0);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 0x1000000);
        };
        self.put_i8(actor + field::Actor_removalStep, 0);
    }
    pub(crate) fn clearEnemySpawns(&self) {
        self.put_i32(data::enemySpawns, 0);
        self.put_i32(data::enemySpawnCount, 0);
    }
    pub(crate) fn setEnemySpawns(&self, entries: i32, count: i32) {
        self.put_i32(data::enemySpawns, entries);
        self.put_i32(data::enemySpawnCount, count);
    }
    pub(crate) fn enemyInRange(&self, actor: i32, range: f32, checkReaction: i32) -> i32 {
        let mut player: i32 = 0;
        let mut i: u32 = 0;
        if self.u16(actor + field::Actor_team) != 0 {
            return 1;
        }
        if (checkReaction != 0) && ((self.u16(actor + field::Actor_reaction) as i32) != 1) {
            return 1;
        }
        player = actor + field::Actor_awareness;
        i = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            if self.f32(player + field::PlayerAwareness_distance) <= range {
                return 1;
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = player;
                    player = prior_value.wrapping_add(16);
                }
            };
        }
        0
    }
    pub(crate) fn specialEnemyId(&self, actor: i32) -> i32 {
        match self.i16(actor + field::Actor_id) as i32 {
            9200 | 9300 | 9400 | 1300 | 1400 | 1500 => {
                return 1;
            }
            _ => {}
        }
        0
    }
    pub(crate) fn enemyWeaponMode(&self, actor: i32) -> i32 {
        self.i8(self.i32(actor + field::Actor_profile) + field::ActorProfile_weaponMode) as i32
    }
    pub(crate) fn resetEnemyAtSpawn(&self, index: i32) {
        let locals = self.locals(16);
        let mut spawns: i32 = 0;
        let mut actor: i32 = 0;
        let position = locals.at(0);
        let mut dst: i32 = 0;
        actor = self.i32((data::roster + field::ActorRoster_actors) + index * 4);
        self.defaultVector(position);
        spawns = self.i32(data::enemySpawns);
        dst = position;
        self.storeVector(dst, (spawns + index * 64) + field::MissionSpawn_position);
        self.resetEnemyAt(
            actor,
            position,
            self.i16((spawns + index * 64) + field::MissionSpawn_yaw) as f32,
        );
    }
    pub(crate) fn createEnemy(&self, id: i32, index: i32) -> i32 {
        let actor: i32 = self.createTask(
            data::setupEnemy,
            9100,
            9792,
            1,
            17,
            data::enemyTaskName,
            0,
            0,
            1,
        );
        self.put_i16(
            actor + field::Actor_actionStep,
            self.put_i16(
                actor + field::Actor_actionSubstep,
                self.put_i16(actor + field::Actor_fallStep, 0),
            ),
        );
        self.put_u16(actor + field::Actor_instanceId, id as u16);
        self.put_i32(actor + field::Actor_spawnIndex, index);
        self.put_i16(actor + field::Actor_actionTimer, 50);
        self.put_u64(actor + field::Actor_statusFlags, 0);
        self.put_i32(actor + field::Actor_reserved2564, 0);
        self.put_u16(
            actor + field::Actor_spawnParam,
            self.put_u16(actor + field::Actor_team, 0),
        );
        self.put_i8(
            actor + field::Actor_mode,
            self.put_i8(actor + field::Actor_previousMode, 0),
        );
        self.put_u16(actor + field::Actor_reaction, 1);
        self.put_i32(actor + field::Actor_profile, 0);
        self.put_i32(actor + field::Actor_motions, 0);
        self.put_i32(actor + field::Actor_idleBlends, 0);
        self.put_i32(actor + field::Actor_alternateTarget, 0);
        self.put_i32(actor + field::Actor_linkedPlayer, 0);
        actor
    }
    pub(crate) fn spawnEnemies(&self) {
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        self.resetRoster();
        self.startEnemyManager();
        self.put_i32(data::enemySpawnStep, 0);
        count = self.i32(data::enemySpawnCount);
        i = 0;
        'cycle1: while i < count {
            self.put_i32(
                (data::roster + field::ActorRoster_actors)
                    + (self.i16(data::roster + field::ActorRoster_count) as i32) * 4,
                self.createEnemy(i, i),
            );
            self.put_i16(
                data::roster + field::ActorRoster_activeCount,
                self.i16(data::roster + field::ActorRoster_activeCount)
                    .wrapping_add(1),
            );
            self.put_i16(
                data::roster + field::ActorRoster_count,
                self.i16(data::roster + field::ActorRoster_count)
                    .wrapping_add(1),
            );
            i = i.wrapping_add(1);
        }
        self.put_i32(data::spawnedSpecialCount, 0);
        self.put_i32(data::enemyEventCount, 0);
        self.put_i32(data::enemiesStarted, 1);
    }
    pub(crate) fn updateEnemyVisibility(&self, actor: i32) -> i32 {
        let mut visible: i32 = 0;
        let mut active: i32 = 1;
        if self.i8(actor + field::Actor_forceHidden) != 0 {
            visible = 0;
            self.put_i16(actor + field::Actor_visibilityTimer, 0);
        } else {
            visible = if self.practice.active {
                1
            } else {
                self.mapPositionVisible(
                    actor + field::Actor_position,
                    actor + field::Actor_visibilityCell,
                ) as i32
            }
        }
        if visible != 0 {
            self.put_i16(actor + field::Actor_visibilityTimer, 10);
        } else if (self.i16(actor + field::Actor_visibilityTimer) as i32) > 0 {
            self.put_i16(
                actor + field::Actor_visibilityTimer,
                self.i16(actor + field::Actor_visibilityTimer)
                    .wrapping_sub(1),
            );
            visible = 1;
        }
        if (self.u32(actor + field::Actor_flags) & 0x10000000) != 0 {
            visible = 0;
            self.put_i16(actor + field::Actor_visibilityTimer, 0);
        }
        if visible != 0 {
            if (self.u32(actor + field::Actor_flags) & 0x4000) != 0 {
                if (self.u32(actor + field::Actor_flags) & 8192) != 0 {
                    self.showActor(actor);
                } else if !(self.u16(actor + field::Actor_reaction) != 0) {
                    self.registerNearbyTarget(actor);
                }
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) & ((!0x6000) as u32));
                };
            }
        } else {
            active = 0;
            if !((self.u32(actor + field::Actor_flags) & 0x4000) != 0) {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x4000);
                };
                if !((self.u64(actor + field::Actor_statusFlags) & 4096) != 0) {
                    self.hideActor(actor);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 8192);
                    };
                } else if !(self.u16(actor + field::Actor_reaction) != 0)
                    && ((self.i16(actor + field::Actor_id) as i32) < 9000)
                {
                    self.unregisterNearbyTarget(actor);
                }
            }
        }
        active
    }
}
