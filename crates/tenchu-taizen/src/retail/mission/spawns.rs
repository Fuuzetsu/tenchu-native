use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn clearMissionSpawns(&self) {
        let mut i: i32 = 0;
        'cycle1: while i < 30 {
            self.memset(data::missionSpawns + i * 64, 0, 64);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn markMissionModels(
        &self,
        players: i32,
        models: i32,
        enemies: i32,
        count: i32,
    ) -> i32 {
        let mut i: i32 = 0;
        'cycle1: while i < enemies {
            {
                let place = models
                    + self.profileModel(
                        self.u8((data::missionSpawns + i * 64) + field::MissionSpawn_type) as i32,
                    ) * 1;
                self.put_u8(place, ((self.u8(place) as i32) | 3) as u8);
            };
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < count {
            {
                let place = models
                    + self.profileModel(
                        self.i16((players + i * 8) + field::MissionPlayer_character) as i32,
                    ) * 1;
                self.put_u8(place, ((self.u8(place) as i32) | 1) as u8);
            };
            i = i.wrapping_add(1);
        }
        count + enemies
    }
    pub(crate) fn readPlayerSpawns(&self, players: i32, positions: i32) -> i32 {
        let mut placement: i32 = 0;
        let mut count: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < 2 {
            self.put_i16((players + i * 8) + field::MissionPlayer_character, 0);
            self.put_f32((positions + i * 16) + field::Vec4_x, 0.0f32);
            self.put_f32((positions + i * 16) + field::Vec4_y, 0.0f32);
            self.put_f32((positions + i * 16) + field::Vec4_z, 0.0f32);
            self.put_f32((positions + i * 16) + field::Vec4_w, 1.0f32);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < self.i32(data::placementCount) {
            if self.u8(self.getPlacement(i) + field::Placement_active) != 0 {
                placement = self.getPlacement(i);
                if ((self.u16(placement + field::Placement_flags) as i32) & 1) != 0 {
                    self.put_i16(
                        (players + count * 8) + field::MissionPlayer_character,
                        self.getPlayerCharacter(count) as i16,
                    );
                    self.put_f32(
                        (positions + count * 16) + field::Vec4_x,
                        self.f32((placement + field::Placement_position) + field::Vec4_x),
                    );
                    self.put_f32(
                        (positions + count * 16) + field::Vec4_y,
                        self.f32((placement + field::Placement_position) + field::Vec4_y),
                    );
                    self.put_f32(
                        (positions + count * 16) + field::Vec4_z,
                        self.f32((placement + field::Placement_position) + field::Vec4_z),
                    );
                    self.put_f32(
                        (positions + count * 16) + field::Vec4_w,
                        0.5f32
                            * (3.1415927410125732f32
                                * ((self.i8(placement + field::Placement_direction) as i32)
                                    as f32)),
                    );
                    count = count.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        count
    }
    pub(crate) fn appendMissionSpawns(&self, mut count: i32) -> i32 {
        let mut spawn: i32 = 0;
        let mut placement: i32 = 0;
        let mut character: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < self.i32(data::placementCount) {
            if self.u8(self.getPlacement(i) + field::Placement_active) != 0 {
                placement = self.getPlacement(i);
                if ((self.u16(placement + field::Placement_flags) as i32) & 256) != 0 {
                    character = self.i32(
                        data::specialCharacters
                            + (self.u8(placement + field::Placement_index) as i32) * 4,
                    );
                    if character == 55 {
                        spawn = data::missionSpawns + count * 64;
                        self.put_u8(spawn + field::MissionSpawn_type, character as u8);
                        self.put_u8(spawn + field::MissionSpawn_variant, 81);
                        self.put_u16(spawn + field::MissionSpawn_spawnParam, 0);
                        self.put_u16(spawn + field::MissionSpawn_team, 0);
                        self.put_i16(
                            spawn + field::MissionSpawn_yaw,
                            ((self.i8(placement + field::Placement_direction) as i32) * 90) as i16,
                        );
                        self.put_u32(
                            spawn + field::MissionSpawn_flags,
                            self.u32(
                                ((data::spawnSettings + (self.i16(data::difficulty) as i32) * 680)
                                    + (self.u8(spawn + field::MissionSpawn_variant) as i32) * 8)
                                    + field::SpawnSettings_flags,
                            ),
                        );
                        self.put_f32(
                            spawn + field::MissionSpawn_range,
                            self.f32(
                                ((data::spawnSettings + (self.i16(data::difficulty) as i32) * 680)
                                    + (self.u8(spawn + field::MissionSpawn_variant) as i32) * 8)
                                    + field::SpawnSettings_range,
                            ),
                        );
                        self.put_f32(
                            (spawn + field::MissionSpawn_position) + field::Vec4_x,
                            self.f32((placement + field::Placement_position) + field::Vec4_x),
                        );
                        self.put_f32(
                            (spawn + field::MissionSpawn_position) + field::Vec4_y,
                            self.f32((placement + field::Placement_position) + field::Vec4_y),
                        );
                        self.put_f32(
                            (spawn + field::MissionSpawn_position) + field::Vec4_z,
                            self.f32((placement + field::Placement_position) + field::Vec4_z),
                        );
                        self.put_f32(
                            (spawn + field::MissionSpawn_position) + field::Vec4_w,
                            1.0f32,
                        );
                        self.put_i32(spawn + field::MissionSpawn_difficulties, 7);
                        self.put_u16((spawn + field::MissionSpawn_params) + 0, 0);
                        self.put_u16((spawn + field::MissionSpawn_params) + 2, 0);
                        self.put_u16((spawn + field::MissionSpawn_params) + 4, 0);
                        self.put_u16((spawn + field::MissionSpawn_params) + 6, 0);
                        self.put_u16((spawn + field::MissionSpawn_params) + 8, 0);
                        self.put_u16((spawn + field::MissionSpawn_params) + 10, 0);
                        self.put_i16(
                            spawn + field::MissionSpawn_homeX,
                            self.f32((placement + field::Placement_position) + field::Vec4_x)
                                as i16,
                        );
                        self.put_i16(
                            spawn + field::MissionSpawn_homeZ,
                            self.f32((placement + field::Placement_position) + field::Vec4_z)
                                as i16,
                        );
                        self.put_i32(
                            spawn + field::MissionSpawn_route,
                            self.buildPatrolRoute(placement),
                        );
                        self.put_u8(spawn + field::MissionSpawn_killEligibility, 0);
                        self.put_u8(spawn + field::MissionSpawn_damageFlags, 100);
                        self.put_u8(spawn + field::MissionSpawn_active, 1);
                        self.put_u8(spawn + field::MissionSpawn_scoreFlags, 0);
                    }
                    count = count.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        count
    }
    pub(crate) fn readEnemySpawns(&self) -> i32 {
        let mut source: i32 = 0;
        let mut roster: i32 = 0;
        let mut placement: i32 = 0;
        let mut character: i32 = 0;
        let mut character2: i32 = 0;
        let mut character3: i32 = 0;
        let mut character4: i32 = 0;
        let mut character5: i32 = 0;
        let mut character6: i32 = 0;
        let mut disguise: i32 = 0;
        let mut count: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < self.i32(data::placementCount) {
            if self.u8(self.getPlacement(i) + field::Placement_active) != 0 {
                placement = self.getPlacement(i);
                if ((self.u16(placement + field::Placement_flags) as i32) & 4) != 0 {
                    character = self.i32(
                        data::specialCharacters
                            + (self.u8(placement + field::Placement_index) as i32) * 4,
                    );
                    source = self.i32(
                        data::characterSources
                            + (self.u8(placement + field::Placement_index) as i32) * 4,
                    );
                    roster = data::currentStage + field::MissionStage_roster;
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_type,
                        character as u8,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_variant,
                        (character - 60) as u8,
                    );
                    self.put_u16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_spawnParam,
                        0,
                    );
                    self.put_u16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_team,
                        0,
                    );
                    self.put_i16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_yaw,
                        ((self.i8(placement + field::Placement_direction) as i32) * 90) as i16,
                    );
                    self.put_u32(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_flags,
                        self.u32(
                            ((data::spawnSettings + (self.i16(data::difficulty) as i32) * 680)
                                + (self.u8((data::missionSpawns + count * 64)
                                    + field::MissionSpawn_variant)
                                    as i32)
                                    * 8)
                                + field::SpawnSettings_flags,
                        ),
                    );
                    self.put_f32(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_range,
                        self.f32(
                            ((data::spawnSettings + (self.i16(data::difficulty) as i32) * 680)
                                + (self.u8((data::missionSpawns + count * 64)
                                    + field::MissionSpawn_variant)
                                    as i32)
                                    * 8)
                                + field::SpawnSettings_range,
                        ),
                    );
                    self.put_f32(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                            + field::Vec4_x,
                        self.f32((placement + field::Placement_position) + field::Vec4_x),
                    );
                    self.put_f32(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                            + field::Vec4_y,
                        self.f32((placement + field::Placement_position) + field::Vec4_y),
                    );
                    self.put_f32(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                            + field::Vec4_z,
                        self.f32((placement + field::Placement_position) + field::Vec4_z),
                    );
                    self.put_f32(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                            + field::Vec4_w,
                        1.0f32,
                    );
                    self.put_i32(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_difficulties,
                        7,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 0,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 2,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 4,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 6,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 8,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 10,
                        0,
                    );
                    self.put_i16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_homeX,
                        self.f32((placement + field::Placement_position) + field::Vec4_x) as i16,
                    );
                    self.put_i16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_homeZ,
                        self.f32((placement + field::Placement_position) + field::Vec4_z) as i16,
                    );
                    self.put_i32(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_route,
                        self.buildPatrolRoute(placement),
                    );
                    if self.isCivilianId(self.u16(
                        self.i32(
                            data::actorProfiles
                                + self.i32(
                                    data::specialCharacters
                                        + (self.u8(placement + field::Placement_index) as i32) * 4,
                                ) * 4,
                        ) + field::ActorProfile_variant,
                    ) as i16)
                        != 0
                    {
                        self.put_u8(
                            (data::missionSpawns + count * 64)
                                + field::MissionSpawn_killEligibility,
                            2,
                        );
                    } else {
                        self.put_u8(
                            (data::missionSpawns + count * 64)
                                + field::MissionSpawn_killEligibility,
                            1,
                        );
                    }
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_damageFlags,
                        0,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_active,
                        1,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_scoreFlags,
                        0,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_healthPercent,
                        self.u8((roster + field::StageCharacters_healthPercent) + source),
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_powerPercent,
                        self.u8((roster + field::StageCharacters_powerPercent) + source),
                    );
                    count = count.wrapping_add(1);
                } else if ((self.u16(placement + field::Placement_flags) as i32) & 16) != 0 {
                    character2 = self.i32(
                        data::specialCharacters
                            + (self.u8(placement + field::Placement_index) as i32) * 4,
                    );
                    source = self.i32(
                        data::characterSources
                            + (self.u8(placement + field::Placement_index) as i32) * 4,
                    );
                    roster = data::currentStage + field::MissionStage_roster;
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_type,
                        character2 as u8,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_variant,
                        (character2 - 60) as u8,
                    );
                    self.put_u16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_spawnParam,
                        0,
                    );
                    self.put_u16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_team,
                        0,
                    );
                    self.put_i16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_yaw,
                        ((self.i8(placement + field::Placement_direction) as i32) * 90) as i16,
                    );
                    self.put_u32(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_flags,
                        self.u32(
                            ((data::spawnSettings + (self.i16(data::difficulty) as i32) * 680)
                                + (self.u8((data::missionSpawns + count * 64)
                                    + field::MissionSpawn_variant)
                                    as i32)
                                    * 8)
                                + field::SpawnSettings_flags,
                        ),
                    );
                    self.put_f32(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_range,
                        self.f32(
                            ((data::spawnSettings + (self.i16(data::difficulty) as i32) * 680)
                                + (self.u8((data::missionSpawns + count * 64)
                                    + field::MissionSpawn_variant)
                                    as i32)
                                    * 8)
                                + field::SpawnSettings_range,
                        ),
                    );
                    self.put_f32(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                            + field::Vec4_x,
                        self.f32((placement + field::Placement_position) + field::Vec4_x),
                    );
                    self.put_f32(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                            + field::Vec4_y,
                        self.f32((placement + field::Placement_position) + field::Vec4_y),
                    );
                    self.put_f32(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                            + field::Vec4_z,
                        self.f32((placement + field::Placement_position) + field::Vec4_z),
                    );
                    self.put_f32(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                            + field::Vec4_w,
                        1.0f32,
                    );
                    self.put_i32(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_difficulties,
                        7,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 0,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 2,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 4,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 6,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 8,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 10,
                        0,
                    );
                    self.put_i16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_homeX,
                        self.f32((placement + field::Placement_position) + field::Vec4_x) as i16,
                    );
                    self.put_i16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_homeZ,
                        self.f32((placement + field::Placement_position) + field::Vec4_z) as i16,
                    );
                    self.put_i32(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_route,
                        self.buildPatrolRoute(placement),
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_killEligibility,
                        0,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_damageFlags,
                        0,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_active,
                        1,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_scoreFlags,
                        0,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_healthPercent,
                        self.u8((roster + field::StageCharacters_healthPercent) + source),
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_powerPercent,
                        self.u8((roster + field::StageCharacters_powerPercent) + source),
                    );
                    count = count.wrapping_add(1);
                } else if ((self.u16(placement + field::Placement_flags) as i32) & 2) != 0 {
                    character3 = self.i32(
                        data::specialCharacters
                            + (self.u8(placement + field::Placement_index) as i32) * 4,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_type,
                        character3 as u8,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_variant,
                        82,
                    );
                    self.put_u16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_spawnParam,
                        0,
                    );
                    self.put_u16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_team,
                        0,
                    );
                    self.put_i16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_yaw,
                        ((self.i8(placement + field::Placement_direction) as i32) * 90) as i16,
                    );
                    self.put_u32(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_flags,
                        self.u32(
                            ((data::spawnSettings + (self.i16(data::difficulty) as i32) * 680)
                                + (self.u8((data::missionSpawns + count * 64)
                                    + field::MissionSpawn_variant)
                                    as i32)
                                    * 8)
                                + field::SpawnSettings_flags,
                        ),
                    );
                    self.put_f32(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_range,
                        self.f32(
                            ((data::spawnSettings + (self.i16(data::difficulty) as i32) * 680)
                                + (self.u8((data::missionSpawns + count * 64)
                                    + field::MissionSpawn_variant)
                                    as i32)
                                    * 8)
                                + field::SpawnSettings_range,
                        ),
                    );
                    self.put_f32(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                            + field::Vec4_x,
                        self.f32((placement + field::Placement_position) + field::Vec4_x),
                    );
                    self.put_f32(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                            + field::Vec4_y,
                        self.f32((placement + field::Placement_position) + field::Vec4_y),
                    );
                    self.put_f32(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                            + field::Vec4_z,
                        self.f32((placement + field::Placement_position) + field::Vec4_z),
                    );
                    self.put_f32(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                            + field::Vec4_w,
                        1.0f32,
                    );
                    self.put_i32(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_difficulties,
                        7,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 0,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 2,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 4,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 6,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 8,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 10,
                        0,
                    );
                    self.put_i16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_homeX,
                        self.f32((placement + field::Placement_position) + field::Vec4_x) as i16,
                    );
                    self.put_i16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_homeZ,
                        self.f32((placement + field::Placement_position) + field::Vec4_z) as i16,
                    );
                    self.put_i32(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_route,
                        self.buildPatrolRoute(placement),
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_killEligibility,
                        0,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_damageFlags,
                        100,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_active,
                        1,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_scoreFlags,
                        0,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_healthPercent,
                        100,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_powerPercent,
                        100,
                    );
                    count = count.wrapping_add(1);
                } else if ((self.u16(placement + field::Placement_flags) as i32) & 8) != 0 {
                    character4 = self.i32(
                        data::specialCharacters
                            + (self.u8(placement + field::Placement_index) as i32) * 4,
                    );
                    source = self.i32(
                        data::characterSources
                            + (self.u8(placement + field::Placement_index) as i32) * 4,
                    );
                    roster = data::currentStage + field::MissionStage_roster;
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_type,
                        character4 as u8,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_variant,
                        (character4 - 60) as u8,
                    );
                    self.put_u16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_spawnParam,
                        0,
                    );
                    self.put_u16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_team,
                        0,
                    );
                    self.put_i16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_yaw,
                        ((self.i8(placement + field::Placement_direction) as i32) * 90) as i16,
                    );
                    self.put_u32(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_flags,
                        self.u32(
                            ((data::spawnSettings + (self.i16(data::difficulty) as i32) * 680)
                                + (self.u8((data::missionSpawns + count * 64)
                                    + field::MissionSpawn_variant)
                                    as i32)
                                    * 8)
                                + field::SpawnSettings_flags,
                        ),
                    );
                    self.put_f32(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_range,
                        self.f32(
                            ((data::spawnSettings + (self.i16(data::difficulty) as i32) * 680)
                                + (self.u8((data::missionSpawns + count * 64)
                                    + field::MissionSpawn_variant)
                                    as i32)
                                    * 8)
                                + field::SpawnSettings_range,
                        ),
                    );
                    self.put_f32(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                            + field::Vec4_x,
                        self.f32((placement + field::Placement_position) + field::Vec4_x),
                    );
                    self.put_f32(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                            + field::Vec4_y,
                        self.f32((placement + field::Placement_position) + field::Vec4_y),
                    );
                    self.put_f32(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                            + field::Vec4_z,
                        self.f32((placement + field::Placement_position) + field::Vec4_z),
                    );
                    self.put_f32(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                            + field::Vec4_w,
                        1.0f32,
                    );
                    self.put_i32(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_difficulties,
                        7,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 0,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 2,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 4,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 6,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 8,
                        0,
                    );
                    self.put_u16(
                        ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 10,
                        0,
                    );
                    self.put_i16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_homeX,
                        self.f32((placement + field::Placement_position) + field::Vec4_x) as i16,
                    );
                    self.put_i16(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_homeZ,
                        self.f32((placement + field::Placement_position) + field::Vec4_z) as i16,
                    );
                    self.put_i32(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_route,
                        self.buildPatrolRoute(placement),
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_killEligibility,
                        1,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_damageFlags,
                        0,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_active,
                        1,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_scoreFlags,
                        0,
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_healthPercent,
                        self.u8((roster + field::StageCharacters_healthPercent) + source),
                    );
                    self.put_u8(
                        (data::missionSpawns + count * 64) + field::MissionSpawn_powerPercent,
                        self.u8((roster + field::StageCharacters_powerPercent) + source),
                    );
                    count = count.wrapping_add(1);
                    if (self.i8(data::currentStage + field::MissionStage_missionType) as i32) == 15
                    {
                        character5 = self.i32(
                            data::specialCharacters
                                + (self.u8(placement + field::Placement_index) as i32) * 4,
                        );
                        source = self.i32(
                            data::characterSources
                                + (self.u8(placement + field::Placement_index) as i32) * 4,
                        );
                        roster = data::currentStage + field::MissionStage_roster;
                        self.put_u8(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_type,
                            character5 as u8,
                        );
                        self.put_u8(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_variant,
                            (character5 - 60) as u8,
                        );
                        self.put_u16(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_spawnParam,
                            0,
                        );
                        self.put_u16(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_team,
                            0,
                        );
                        self.put_i16(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_yaw,
                            ((self.i8(placement + field::Placement_direction) as i32) * 90) as i16,
                        );
                        self.put_u32(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_flags,
                            self.u32(
                                ((data::spawnSettings + (self.i16(data::difficulty) as i32) * 680)
                                    + (self.u8((data::missionSpawns + count * 64)
                                        + field::MissionSpawn_variant)
                                        as i32)
                                        * 8)
                                    + field::SpawnSettings_flags,
                            ),
                        );
                        self.put_f32(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_range,
                            self.f32(
                                ((data::spawnSettings + (self.i16(data::difficulty) as i32) * 680)
                                    + (self.u8((data::missionSpawns + count * 64)
                                        + field::MissionSpawn_variant)
                                        as i32)
                                        * 8)
                                    + field::SpawnSettings_range,
                            ),
                        );
                        self.put_f32(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                                + field::Vec4_x,
                            self.f32((placement + field::Placement_position) + field::Vec4_x),
                        );
                        self.put_f32(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                                + field::Vec4_y,
                            self.f32((placement + field::Placement_position) + field::Vec4_y),
                        );
                        self.put_f32(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                                + field::Vec4_z,
                            self.f32((placement + field::Placement_position) + field::Vec4_z),
                        );
                        self.put_f32(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                                + field::Vec4_w,
                            1.0f32,
                        );
                        self.put_i32(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_difficulties,
                            7,
                        );
                        self.put_u16(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 0,
                            0,
                        );
                        self.put_u16(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 2,
                            0,
                        );
                        self.put_u16(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 4,
                            0,
                        );
                        self.put_u16(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 6,
                            0,
                        );
                        self.put_u16(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 8,
                            0,
                        );
                        self.put_u16(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 10,
                            0,
                        );
                        self.put_i16(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_homeX,
                            self.f32((placement + field::Placement_position) + field::Vec4_x)
                                as i16,
                        );
                        self.put_i16(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_homeZ,
                            self.f32((placement + field::Placement_position) + field::Vec4_z)
                                as i16,
                        );
                        self.put_i32(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_route,
                            self.buildPatrolRoute(placement),
                        );
                        self.put_u8(
                            (data::missionSpawns + count * 64)
                                + field::MissionSpawn_killEligibility,
                            1,
                        );
                        self.put_u8(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_damageFlags,
                            0,
                        );
                        self.put_u8(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_active,
                            1,
                        );
                        self.put_u8(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_scoreFlags,
                            0,
                        );
                        self.put_u8(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_healthPercent,
                            self.u8((roster + field::StageCharacters_healthPercent) + source),
                        );
                        self.put_u8(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_powerPercent,
                            self.u8((roster + field::StageCharacters_powerPercent) + source),
                        );
                        count = count.wrapping_add(1);
                    }
                } else if ((self.u16(placement + field::Placement_flags) as i32) & 256) != 0 {
                    if self.i32(
                        data::specialCharacters
                            + (self.u8(placement + field::Placement_index) as i32) * 4,
                    ) == 56
                    {
                        character6 = self.i32(
                            data::specialCharacters
                                + (self.u8(placement + field::Placement_index) as i32) * 4,
                        );
                        disguise = self.i32(data::specialCharacters + 28);
                        source = self.i32(
                            data::characterSources
                                + (self.u8(placement + field::Placement_index) as i32) * 4,
                        );
                        roster = data::currentStage + field::MissionStage_roster;
                        self.put_u8(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_type,
                            character6 as u8,
                        );
                        self.put_u8(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_variant,
                            (disguise - 60) as u8,
                        );
                        self.put_u16(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_spawnParam,
                            0,
                        );
                        self.put_u16(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_team,
                            0,
                        );
                        self.put_i16(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_yaw,
                            ((self.i8(placement + field::Placement_direction) as i32) * 90) as i16,
                        );
                        self.put_u32(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_flags,
                            self.u32(
                                ((data::spawnSettings + (self.i16(data::difficulty) as i32) * 680)
                                    + (self.u8((data::missionSpawns + count * 64)
                                        + field::MissionSpawn_variant)
                                        as i32)
                                        * 8)
                                    + field::SpawnSettings_flags,
                            ),
                        );
                        self.put_f32(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_range,
                            self.f32(
                                ((data::spawnSettings + (self.i16(data::difficulty) as i32) * 680)
                                    + (self.u8((data::missionSpawns + count * 64)
                                        + field::MissionSpawn_variant)
                                        as i32)
                                        * 8)
                                    + field::SpawnSettings_range,
                            ),
                        );
                        self.put_f32(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                                + field::Vec4_x,
                            self.f32((placement + field::Placement_position) + field::Vec4_x),
                        );
                        self.put_f32(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                                + field::Vec4_y,
                            self.f32((placement + field::Placement_position) + field::Vec4_y),
                        );
                        self.put_f32(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                                + field::Vec4_z,
                            self.f32((placement + field::Placement_position) + field::Vec4_z),
                        );
                        self.put_f32(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_position)
                                + field::Vec4_w,
                            1.0f32,
                        );
                        self.put_i32(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_difficulties,
                            7,
                        );
                        self.put_u16(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 0,
                            0,
                        );
                        self.put_u16(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 2,
                            0,
                        );
                        self.put_u16(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 4,
                            0,
                        );
                        self.put_u16(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 6,
                            0,
                        );
                        self.put_u16(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 8,
                            0,
                        );
                        self.put_u16(
                            ((data::missionSpawns + count * 64) + field::MissionSpawn_params) + 10,
                            0,
                        );
                        self.put_i16(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_homeX,
                            self.f32((placement + field::Placement_position) + field::Vec4_x)
                                as i16,
                        );
                        self.put_i16(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_homeZ,
                            self.f32((placement + field::Placement_position) + field::Vec4_z)
                                as i16,
                        );
                        self.put_i32(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_route,
                            self.buildPatrolRoute(placement),
                        );
                        self.put_u8(
                            (data::missionSpawns + count * 64)
                                + field::MissionSpawn_killEligibility,
                            1,
                        );
                        self.put_u8(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_damageFlags,
                            0,
                        );
                        self.put_u8(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_active,
                            1,
                        );
                        self.put_u8(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_scoreFlags,
                            0,
                        );
                        self.put_u8(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_healthPercent,
                            self.u8((roster + field::StageCharacters_healthPercent) + source),
                        );
                        self.put_u8(
                            (data::missionSpawns + count * 64) + field::MissionSpawn_powerPercent,
                            self.u8((roster + field::StageCharacters_powerPercent) + source),
                        );
                        count = count.wrapping_add(1);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        count
    }
}
