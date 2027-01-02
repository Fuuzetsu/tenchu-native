use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn mission00(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 56 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 255);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 1);
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_type,
                    self.i32(data::specialCharacters + 28) as u8,
                );
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission01(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 56 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 255);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 1);
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_type,
                    self.i32(data::specialCharacters + 28) as u8,
                );
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission02(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission03(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission04(&self, spawns: i32, count: i32) {
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission05(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 56 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 255);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 1);
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_type,
                    self.i32(data::specialCharacters + 28) as u8,
                );
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 144);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission06(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 56 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 255);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 1);
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_type,
                    self.i32(data::specialCharacters + 28) as u8,
                );
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission07(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 56 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 255);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 1);
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_type,
                    self.i32(data::specialCharacters + 28) as u8,
                );
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission08(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 56 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 255);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 1);
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_type,
                    self.i32(data::specialCharacters + 28) as u8,
                );
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission09(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 54 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission10(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 52 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 72);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_variant, 83);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_special, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 4, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle3: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission11(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 56 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 255);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 1);
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_type,
                    self.i32(data::specialCharacters + 28) as u8,
                );
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission12(&self, spawns: i32, count: i32) {
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission13(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) >= 96 {
                if found == 0 {
                    self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                    self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                    self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                    self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                    self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                    found = found.wrapping_add(1);
                } else {
                    self.put_i32(data::mission + field::MissionState_player, i);
                    self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                    self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                    self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                    self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                    found = found.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission14(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 56 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 255);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 1);
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_type,
                    self.i32(data::specialCharacters + 28) as u8,
                );
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission15(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 56 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 255);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 1);
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_type,
                    self.i32(data::specialCharacters + 28) as u8,
                );
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission16(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 46 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission17(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if ((self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) >= 91)
                && ((self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) <= 95)
            {
                self.put_u8((spawns + i * 64) + field::MissionSpawn_variant, 81);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle3: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission18(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 53 {
                self.put_u8((spawns + i * 64) + field::MissionSpawn_variant, 81);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle3: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission19(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        self.put_i32(data::mission + field::MissionState_event, 0x2777);
    }
    pub(crate) fn mission20(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission21(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission22(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission23(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 50 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_variant, 84);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 144);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 56 {
                self.put_i32((data::mission + field::MissionState_targets) + 4, 255);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 1);
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_type,
                    self.i32(data::specialCharacters + 32) as u8,
                );
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_variant,
                    (self.i32(data::specialCharacters + 32) - 60) as u8,
                );
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle3: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission24(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission25(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 45 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_variant, 3);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 12);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission26(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission27(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        self.put_i32(data::mission + field::MissionState_event, 0x2777);
    }
    pub(crate) fn mission28(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 56 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 255);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 1);
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_type,
                    self.i32(data::specialCharacters + 28) as u8,
                );
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 144);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission29(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission30(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 56 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 255);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 1);
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_type,
                    self.i32(data::specialCharacters + 28) as u8,
                );
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission31(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 56 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 255);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 1);
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_type,
                    self.i32(data::specialCharacters + 28) as u8,
                );
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 144);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission32(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission33(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 51 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_variant, 84);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 144);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 4, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle3: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission34(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission35(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 39 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission36(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 38 {
                self.put_i32((data::mission + field::MissionState_targets) + 4, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_variant, 81);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle3: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission37(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 49 {
                self.put_i32((data::mission + field::MissionState_targets) + 4, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_variant, 38);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 144);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle3: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission38(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        self.put_i32(data::mission + field::MissionState_event, 0x2782);
    }
    pub(crate) fn mission39(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission40(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 43 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission41(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission42(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission43(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        self.put_i32(data::mission + field::MissionState_event, 0x2777);
    }
    pub(crate) fn mission44(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 43 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission45(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission46(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission47(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        self.put_i32(data::mission + field::MissionState_event, 0x2777);
    }
    pub(crate) fn mission48(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 56 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 255);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 1);
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_type,
                    self.i32(data::specialCharacters + 28) as u8,
                );
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn mission49(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 56 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 255);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 1);
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_type,
                    self.i32(data::specialCharacters + 28) as u8,
                );
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn challenge00(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 43 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn challenge01(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn challenge02(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn challenge03(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 42 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 72);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_variant, 83);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_special, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            } else if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 36 {
                self.put_i32((data::mission + field::MissionState_targets) + 4, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn challenge04(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 37 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_playerLink, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            } else if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 40 {
                self.put_i32((data::mission + field::MissionState_targets) + 4, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn challenge05(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 41 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        self.put_i32(data::mission + field::MissionState_event, 0x2777);
    }
    pub(crate) fn challenge06(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        self.put_i32(data::mission + field::MissionState_event, 0x2777);
    }
    pub(crate) fn challenge07(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 45 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_variant, 3);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 14);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn challenge08(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn challenge09(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 56 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 255);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 1);
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_type,
                    self.i32(data::specialCharacters + 28) as u8,
                );
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn challenge10(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 52 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 72);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_variant, 83);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_special, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 4, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle3: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn challenge11(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 37 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_playerLink, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 4, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle3: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn challenge12(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        self.put_i32(data::mission + field::MissionState_event, 0x2777);
    }
    pub(crate) fn challenge13(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 51 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_variant, 84);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 144);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 4, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle3: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn challenge14(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 50 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_variant, 84);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 144);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 56 {
                self.put_i32((data::mission + field::MissionState_targets) + 4, 255);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 1);
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_type,
                    self.i32(data::specialCharacters + 32) as u8,
                );
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_variant,
                    (self.i32(data::specialCharacters + 32) - 60) as u8,
                );
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle3: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 3);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn challenge15(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) >= 96 {
                if found == 0 {
                    self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                    self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                    self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                    self.put_i32((data::mission + field::MissionState_targets) + 0, i);
                    self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                    found = found.wrapping_add(1);
                } else {
                    self.put_i32(data::mission + field::MissionState_player, i);
                    self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                    self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                    self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                    self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                    found = found.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn challenge16(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 38 {
                self.put_i32((data::mission + field::MissionState_targets) + 4, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_variant, 81);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle3: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn challenge17(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 56 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 255);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 1);
                self.put_u8(
                    (spawns + i * 64) + field::MissionSpawn_type,
                    self.i32(data::specialCharacters + 28) as u8,
                );
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 144);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn challenge18(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 8);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn challenge19(&self, spawns: i32, count: i32) {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 55 {
                self.put_i32((data::mission + field::MissionState_targets) + 0, 254);
                self.spawnMissionFlag((spawns + i * 64) + field::MissionSpawn_position, 0);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle2: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) == 49 {
                self.put_i32((data::mission + field::MissionState_targets) + 4, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_variant, 38);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 144);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 1);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        found = 0;
        i = 0;
        'cycle3: while i < count {
            if (self.u8((spawns + i * 64) + field::MissionSpawn_type) as i32) > (96 - 1) {
                self.put_i32(data::mission + field::MissionState_player, i);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_killEligibility, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_damageFlags, 0);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_active, 1);
                self.put_u8((spawns + i * 64) + field::MissionSpawn_scoreFlags, 11);
                found = found.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn setupChallenge(&self, index: i32, type_: i32, spawns: i32, count: i32) {
        self.resetMission();
        if type_ < 0 {
            return;
        }
        if index == -1 {
            self.dispatch(
                self.i32(data::challengeSetups + type_ * 4),
                &[spawns as i32, count as i32],
            );
        } else {
            self.setupMission(index, spawns, count);
        }
    }
    pub(crate) fn setupMission(&self, index: i32, spawns: i32, count: i32) {
        self.resetMission();
        if index < 0 {
            return;
        }
        self.dispatch(
            self.i32(data::missionSetups + index * 4),
            &[spawns as i32, count as i32],
        );
    }
}
