use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initializePlayer(&self, task: i32) {
        let mut i: i32 = 0;
        let mut spawn: i32 = 0;
        let mut position: i32 = 0;
        let actor: i32 = task;
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(data::terrainSounds, self.i32(data::defaultTerrainSounds));
                    self.put_i32(data::terrainTypes, self.i32(data::defaultTerrainTypes));
                    self.put_u16(actor + field::Actor_modifiers, 0);
                    self.put_u16(data::jumpRules, 0);
                    self.put_i16(actor + field::Actor_wallGripCharge, 6000);
                    self.registerPlayer(actor);
                    self.put_i16(actor + field::Actor_actionStep, 1);
                    self.put_i8(
                        actor + field::Actor_soundBank,
                        self.findSoundBank(
                            self.u16(
                                self.i32(actor + field::Actor_profile) + field::ActorProfile_model,
                            ) as i32,
                        ) as i8,
                    );
                    break 'cases1;
                }
                1 => {
                    if self.loadActorModel(
                        actor + field::Actor_model,
                        self.u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_model)
                            as i32,
                        0,
                    ) != 0
                    {
                        self.put_u16((actor + field::Actor_model) + field::ActorModel_detail, 1);
                        self.zeroVector((actor + field::Actor_model) + field::ActorModel_rotation);
                        self.defaultVector(
                            (actor + field::Actor_model) + field::ActorModel_position,
                        );
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    break 'cases1;
                }
                2 => {
                    i = 0;
                    'cycle2: while i < 4 {
                        self.put_u16(
                            ((actor + field::Actor_model) + field::ActorModel_params) + i * 2,
                            i as u16,
                        );
                        i = i.wrapping_add(1);
                    }
                    self.put_i16(actor + field::Actor_actionStep, 4);
                    break 'cases1;
                }
                4 => {
                    self.put_i16(actor + field::Actor_slideMotion, -1);
                    self.put_i32(
                        actor + field::Actor_view,
                        data::actorViews + ((self.i16(actor + field::Actor_slot) as i32) + 1) * 496,
                    );
                    self.put_u16(actor + field::Actor_reaction, 17);
                    self.put_i32(
                        actor + field::Actor_commandHistory,
                        data::playerCommands + (self.i16(actor + field::Actor_slot) as i32) * 136,
                    );
                    self.initCommandHistory(
                        self.i32(actor + field::Actor_commandHistory),
                        data::inputPatterns,
                    );
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 1);
                    };
                    self.put_i16(actor + field::Actor_actionStep, 5);
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if !((self.u64(actor + field::Actor_statusFlags) & 2) != 0) {
                        break 'cases1;
                    }
                    self.put_i16(
                        (actor + field::Actor_model) + field::ActorModel_mode,
                        self.i8(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_modelMode
                        ) as i16,
                    );
                    self.put_u8(actor + field::Actor_powerPercent, 100);
                    self.put_f32((actor + field::Actor_rotation) + field::Vec4_y, 0.0f32);
                    self.put_f32(
                        (actor + field::Actor_rotation) + field::Vec4_y,
                        self.f32(
                            (data::playerSpawns
                                + (self.i16(actor + field::Actor_slot) as i32) * 16)
                                + field::Vec4_w,
                        ),
                    );
                    self.setModelRotation(
                        actor + field::Actor_model,
                        actor + field::Actor_rotation,
                        actor,
                    );
                    spawn = data::playerSpawns + (self.i16(actor + field::Actor_slot) as i32) * 16;
                    self.copyXYZ(actor + field::Actor_previousPosition, spawn);
                    self.put_f32(
                        (actor + field::Actor_previousPosition) + field::Vec4_w,
                        1.0f32,
                    );
                    self.setModelPosition(
                        actor + field::Actor_model,
                        actor + field::Actor_previousPosition,
                        actor,
                    );
                    self.put_f32(
                        ((actor + field::Actor_model) + field::ActorModel_position) + field::Vec4_w,
                        1.0f32,
                    );
                    position = actor + field::Actor_position;
                    self.storeVector(position, actor + field::Actor_previousPosition);
                    self.put_i32(
                        (actor + field::Actor_task) + field::Task_update,
                        data::controlPlayer,
                    );
                    self.put_i32(
                        (actor + field::Actor_task) + field::Task_alternate,
                        data::drawPausedPlayer,
                    );
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x8000);
                    };
                    self.setActorAction(actor, 1);
                    self.playMotion(actor, 0, 0);
                    self.setActorMode(actor, 0);
                    self.initHitbox(
                        actor,
                        actor + field::Actor_previousPosition,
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
                    self.put_f32(
                        ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_w,
                        1.0f32,
                    );
                    position = ((actor + field::Actor_model) + field::ActorModel_worldBounds) + 0;
                    self.storeVector(position, (actor + 80) + field::Actor_collisionCenter);
                    position = ((actor + field::Actor_model) + field::ActorModel_worldBounds) + 16;
                    self.storeVector(position, (actor + 80) + field::Actor_collisionCenter);
                    self.put_f32(
                        actor + field::Actor_health,
                        self.put_f32(
                            actor + field::Actor_previousHealth,
                            self.f32(
                                self.i32(actor + field::Actor_profile) + field::ActorProfile_health,
                            ),
                        ),
                    );
                    self.put_u8(
                        actor + field::Actor_faction,
                        ((self.i16(actor + field::Actor_slot) as i32) + 2) as u8,
                    );
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 4096);
                    };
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
                    self.showActor(actor);
                    self.put_f32(
                        ((data::playerHud + field::PlayerHud_players)
                            + (self.i16(actor + field::Actor_slot) as i32) * 28)
                            + field::PlayerHealth_nearestDistance,
                        1400.0f32,
                    );
                    self.put_i32(
                        ((data::playerHud + field::PlayerHud_players)
                            + (self.i16(actor + field::Actor_slot) as i32) * 28)
                            + field::PlayerHealth_detectionState,
                        2,
                    );
                    self.put_f32(
                        ((data::playerHud + field::PlayerHud_players)
                            + (self.i16(actor + field::Actor_slot) as i32) * 28)
                            + field::PlayerHealth_previousHealth,
                        self.put_f32(
                            actor + field::Actor_maxHealth,
                            self.f32(
                                self.i32(actor + field::Actor_profile) + field::ActorProfile_health,
                            ),
                        ),
                    );
                    self.put_f32(
                        ((data::playerHud + field::PlayerHud_players)
                            + (self.i16(actor + field::Actor_slot) as i32) * 28)
                            + field::PlayerHealth_health,
                        self.f32(actor + field::Actor_maxHealth),
                    );
                    self.put_f32(
                        ((data::playerHud + field::PlayerHud_players)
                            + (self.i16(actor + field::Actor_slot) as i32) * 28)
                            + field::PlayerHealth_maxHealth,
                        self.f32(actor + field::Actor_maxHealth),
                    );
                    self.clearDetection(actor);
                    self.equipWeapon(
                        self.u16(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_weaponId,
                        ) as i32,
                        actor,
                    );
                    if self
                        .i8(self.i32(actor + field::Actor_profile) + field::ActorProfile_weaponMode)
                        != 0
                    {
                        self.sheatheWeapon(actor);
                        {
                            let place = (actor + field::Actor_weapon) + field::WeaponState_restore;
                            self.put_i16(place, ((self.i16(place) as i32) | 1) as i16);
                        };
                        self.put_i32(
                            (actor + field::Actor_inventory) + field::Inventory_equipped,
                            0x2762,
                        );
                    } else {
                        self.drawWeapon(actor);
                        {
                            let place = (actor + field::Actor_weapon) + field::WeaponState_restore;
                            self.put_i16(place, ((self.i16(place) as i32) & !1) as i16);
                        };
                        self.put_i32(
                            (actor + field::Actor_inventory) + field::Inventory_equipped,
                            0x2763,
                        );
                    }
                    self.spawnActorEffect(actor);
                    self.updateWeaponVolumes(actor);
                    self.saveAction(
                        (actor + field::Actor_weapon) + field::WeaponState_action,
                        actor,
                    );
                    self.put_i32(
                        data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4,
                        self.createPlayerCamera(actor),
                    );
                    if self.isLocalPlayer(actor) != 0 {
                        self.put_i32(
                            data::localCamera,
                            self.i32(
                                data::killCameras
                                    + (self.i16(actor + field::Actor_slot) as i32) * 4,
                            ),
                        );
                    }
                    self.applyModelFlags(actor);
                    self.createPlayCamera(actor);
                    self.setupPlayerBindings(
                        actor + field::Actor_bindings,
                        self.i16(actor + field::Actor_slot) as i32,
                    );
                    if self.itemQuantity(0x2743, actor + field::Actor_inventory) != 0 {
                        {
                            let place = actor + field::Actor_modifiers;
                            self.put_u16(place, ((self.u16(place) as i32) | 64) as u16);
                        };
                        self.recordItemUse(self.i16(actor + field::Actor_slot) as i32);
                    }
                    self.put_u32(
                        actor + field::Actor_abilities,
                        self.u16(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_abilities,
                        ) as u32,
                    );
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn spawnActorEffect(&self, actor: i32) {
        let locals = self.locals(32);
        let position = locals.at(0);
        let rotation = locals.at(16);
        self.defaultVector(position);
        self.defaultVector(rotation);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !0x800000000);
        };
        if self.i32(self.i32(actor + field::Actor_profile) + field::ActorProfile_spawnEffect) != 0 {
            self.createEffect(
                self.i32(self.i32(actor + field::Actor_profile) + field::ActorProfile_spawnEffect),
                0,
                0,
                actor,
                0,
            );
        }
    }
}
