use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resetMission(&self) {
        let mut i: i32 = 0;
        'cycle1: while i < 2 {
            self.put_i32((data::mission + field::MissionState_targets) + i * 4, -1);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < 3 {
            self.defaultVector((data::mission + field::MissionState_positions) + i * 16);
            self.put_i32((data::mission + field::MissionState_objects) + i * 4, 0);
            i = i.wrapping_add(1);
        }
        self.put_i32(data::mission + field::MissionState_player, -1);
        self.put_i32(data::mission + field::MissionState_event, -1);
        i = 0;
        'cycle3: while i < 2 {
            self.put_i32((data::mission + field::MissionState_eventCounts) + i * 4, 0);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle4: while i < 2 {
            self.put_i32((data::mission + field::MissionState_results) + i * 4, 0);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn incrementMissionEvent(&self, slot: i32, event: i32) {
        if self.i32(data::mission + field::MissionState_event) == -1 {
            return;
        }
        if self.i32(data::mission + field::MissionState_event) == event {
            {
                let place = (data::mission + field::MissionState_eventCounts) + slot * 4;
                self.put_i32(place, self.i32(place).wrapping_add(1));
            };
        }
    }
    pub(crate) fn decrementMissionEvent(&self, slot: i32, event: i32) {
        if ((self.i32(data::mission + field::MissionState_event) != -1)
            && (self.i32(data::mission + field::MissionState_event) == event))
            && (self.i32((data::mission + field::MissionState_eventCounts) + slot * 4) > 0)
        {
            {
                let place = (data::mission + field::MissionState_eventCounts) + slot * 4;
                self.put_i32(place, self.i32(place).wrapping_sub(1));
            };
        }
    }
    pub(crate) fn registerMissionObject(&self, object: i32, event: i32, savePosition: i32) {
        let mut i: i32 = 0;
        let mut dst: i32 = 0;
        let mut dst2: i32 = 0;
        if (self.i32(data::mission + field::MissionState_event) != -1)
            && (self.i32(data::mission + field::MissionState_event) == event)
        {
            i = 0;
            'cycle1: while i < 3 {
                if self.i32((data::mission + field::MissionState_objects) + i * 4) != 0 {
                    i = i.wrapping_add(1);
                    continue 'cycle1;
                }
                self.put_i32(
                    (data::mission + field::MissionState_objects) + i * 4,
                    object,
                );
                if savePosition != 0 {
                    dst = (data::mission + field::MissionState_positions) + i * 16;
                    self.storeVector(dst, object + field::MissionObject_position);
                } else {
                    dst2 = object + field::MissionObject_position;
                    self.storeVector(
                        dst2,
                        (data::mission + field::MissionState_positions) + i * 16,
                    );
                }
                break 'cycle1;
                i = i.wrapping_add(1);
            }
        }
    }
    pub(crate) fn unregisterMissionObject(&self, object: i32, event: i32) {
        let mut i: i32 = 0;
        if self.i32(data::mission + field::MissionState_event) == -1 {
            return;
        }
        if self.i32(data::mission + field::MissionState_event) == event {
            i = 0;
            'cycle1: while i < 3 {
                if self.i32((data::mission + field::MissionState_objects) + i * 4) == object {
                    self.put_i32((data::mission + field::MissionState_objects) + i * 4, 0);
                    break 'cycle1;
                }
                i = i.wrapping_add(1);
            }
        }
    }
    pub(crate) fn missionEventCount(&self, slot: i32, event: i32) -> i32 {
        if self.i32(data::mission + field::MissionState_event) == -1 {
            return 0;
        }
        if self.i32(data::mission + field::MissionState_event) == event {
            return self.i32((data::mission + field::MissionState_eventCounts) + slot * 4);
        }
        0
    }
    pub(crate) fn missionEventId(&self) -> i32 {
        if self.i32(data::mission + field::MissionState_event) == -1 {
            return 0;
        }
        self.i32(data::mission + field::MissionState_event)
    }
    pub(crate) fn setMissionResult(&self, slot: i32, result: i32) {
        self.put_i32(
            (data::mission + field::MissionState_results) + slot * 4,
            result,
        );
    }
    pub(crate) fn missionResult(&self, slot: i32) -> i32 {
        self.i32((data::mission + field::MissionState_results) + slot * 4)
    }
    pub(crate) fn markMissionPlayer(&self) {
        let mut actor: i32 = 0;
        let index: i32 = self.i32(data::mission + field::MissionState_player);
        if index == -1 {
            return;
        }
        actor = self.i32((data::roster + field::ActorRoster_actors) + index * 4);
        self.put_u8(actor + field::Actor_missionMarker, 1);
    }
    pub(crate) fn clearPlayerAilments(&self, type_: i32) {
        let mut i: u32 = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            self.clearAilments(self.i32(data::players + (i as i32) * 4));
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn getMissionMarker(&self, kind: i32, position: i32, yaw: i32) -> i32 {
        let first: i32 = self.i32((data::mission + field::MissionState_targets) + 0);
        let second: i32 = self.i32((data::mission + field::MissionState_targets) + 4);
        let player: i32 = self.i32(data::mission + field::MissionState_player);
        if kind == 1 {
            if (first != 254) && (second != 254) {
                return 0;
            }
            if self.getMissionFlagPosition(position) != 0 {
                return 1;
            }
            return 0;
        }
        if kind == 2 {
            if (first != 255) && (second != 255) {
                return 0;
            }
            if self.getMissionFlagPosition(position) != 0 {
                return 1;
            }
            return 0;
        }
        if kind == 3 {
            if ((first < 0) || (first == 254)) || (first == 255) {
                return 0;
            }
            if !(self.i32((data::roster + field::ActorRoster_actors) + first * 4) != 0) {
                return 0;
            }
            if (self.u8(
                self.i32((data::roster + field::ActorRoster_actors) + first * 4)
                    + field::Actor_missionMarker,
            ) as i32)
                != 1
            {
                return 0;
            }
            if (self.u64(
                self.i32((data::roster + field::ActorRoster_actors) + first * 4)
                    + field::Actor_actionFlags,
            ) & 32)
                != 0
            {
                return 0;
            }
            self.storeVector(
                position,
                (self.i32((data::roster + field::ActorRoster_actors) + first * 4) + 80)
                    + field::Actor_collisionCenter,
            );
            self.put_f32(
                yaw,
                self.f32(
                    (self.i32((data::roster + field::ActorRoster_actors) + first * 4)
                        + field::Actor_collisionRotation)
                        + field::Vec4_y,
                ),
            );
            return 1;
        }
        if kind == 4 {
            if ((second < 0) || (second == 254)) || (second == 255) {
                return 0;
            }
            if !(self.i32((data::roster + field::ActorRoster_actors) + second * 4) != 0) {
                return 0;
            }
            if (self.u8(
                self.i32((data::roster + field::ActorRoster_actors) + second * 4)
                    + field::Actor_missionMarker,
            ) as i32)
                != 1
            {
                return 0;
            }
            if (self.u64(
                self.i32((data::roster + field::ActorRoster_actors) + second * 4)
                    + field::Actor_actionFlags,
            ) & 32)
                != 0
            {
                return 0;
            }
            self.storeVector(
                position,
                (self.i32((data::roster + field::ActorRoster_actors) + second * 4) + 80)
                    + field::Actor_collisionCenter,
            );
            self.put_f32(
                yaw,
                self.f32(
                    (self.i32((data::roster + field::ActorRoster_actors) + second * 4)
                        + field::Actor_collisionRotation)
                        + field::Vec4_y,
                ),
            );
            return 1;
        }
        if kind == 5 {
            if player < 0 {
                return 0;
            }
            if !(self.i32((data::roster + field::ActorRoster_actors) + player * 4) != 0) {
                return 0;
            }
            if (self.u8(
                self.i32((data::roster + field::ActorRoster_actors) + player * 4)
                    + field::Actor_missionMarker,
            ) as i32)
                != 1
            {
                return 0;
            }
            if (self.u64(
                self.i32((data::roster + field::ActorRoster_actors) + player * 4)
                    + field::Actor_actionFlags,
            ) & 32)
                != 0
            {
                return 0;
            }
            if self.i32(data::markerMode) == 1 {
                if (!((self.u32(
                    self.i32((data::roster + field::ActorRoster_actors) + player * 4)
                        + field::Actor_flags,
                ) & 0x40000)
                    != 0)
                    || !((self.u64(
                        self.i32((data::roster + field::ActorRoster_actors) + player * 4)
                            + field::Actor_actionFlags,
                    ) & 1)
                        != 0))
                    || !(self.f32(
                        ((self.i32((data::roster + field::ActorRoster_actors) + player * 4)
                            + field::Actor_awareness)
                            + self.i32(data::localPlayerSlot) * 16)
                            + field::PlayerAwareness_distance,
                    ) < 1400.0f32)
                {
                    return 0;
                }
            }
            self.storeVector(
                position,
                (self.i32((data::roster + field::ActorRoster_actors) + player * 4) + 80)
                    + field::Actor_collisionCenter,
            );
            self.put_f32(
                yaw,
                self.f32(
                    (self.i32((data::roster + field::ActorRoster_actors) + player * 4)
                        + field::Actor_collisionRotation)
                        + field::Vec4_y,
                ),
            );
            return 1;
        }
        0
    }
}
