use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn readInputCommands(&self, history: i32, actor: i32, mode: i32) -> u32 {
        let mut pattern: i32 = 0;
        let mut first: u32 = 0;
        let mut frame: i32 = 0;
        let mut index: i32 = 0;
        let mut list: i32 = 0;
        let mut remaining: f32 = 0.0f32;
        let mut tolerance: f32 = 0.0f32;
        let mut reference: f32 = 0.0f32;
        let mut yaw: f32 = 0.0f32;
        let mut angle: f32 = 0.0f32;
        self.put_u32(history + field::CommandHistory_matched, 0);
        match self.i16(actor + field::Actor_stick) as i32 {
            2 => {
                self.put_f32(
                    (history + field::CommandHistory_yaw)
                        + self.i32(history + field::CommandHistory_cursor) * 4,
                    self.f32(actor + field::Actor_inputYaw),
                );
            }
            _ => {
                self.put_f32(
                    (history + field::CommandHistory_yaw)
                        + self.i32(history + field::CommandHistory_cursor) * 4,
                    6.2831854820251465f32,
                );
            }
        }
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            list = self.i32(history + field::CommandHistory_sets) + 32;
            first = 1;
        } else if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
            list = self.i32(history + field::CommandHistory_sets) + 64;
            first = 256;
        } else if (self.u32(actor + field::Actor_recentPresses) & 8) != 0 {
            list = self.i32(history + field::CommandHistory_sets) + 96;
            first = 0x1000000;
        } else {
            list = self.i32(history + field::CommandHistory_sets) + 0;
            first = 0x10000;
        }
        index = 0;
        'cycle2: while index < 8 {
            pattern = self.i32(list + index * 4);
            if !(pattern != 0) {
                break 'cycle2;
            }
            if self.f32(pattern) == -1.0f32 {
                if !((self.u32(actor + field::Actor_inputFlags) & 4096) != 0) {
                    index = index.wrapping_add(1);
                    continue 'cycle2;
                }
                reference = self.viewDirection(actor);
                {
                    let prior_value = pattern;
                    pattern = prior_value.wrapping_add(4);
                };
                remaining = self.f32({
                    let prior_value = pattern;
                    pattern = prior_value.wrapping_add(4);
                    prior_value
                });
                tolerance = self.f32(pattern);
                frame = self.i32(history + field::CommandHistory_cursor);
                {
                    let prior_value = pattern;
                    pattern = prior_value.wrapping_add(4);
                };
                'cycle3: while remaining > 0.0f32 {
                    if {
                        let prior_value = frame;
                        frame = prior_value.wrapping_sub(1);
                        frame
                    } < 0
                    {
                        frame = 29;
                    }
                    yaw = self.f32((history + field::CommandHistory_yaw) + frame * 4);
                    if self.f32(pattern) == 6.2831854820251465f32 {
                        if (yaw == 6.2831854820251465f32)
                            && (self.f32({
                                let prior_value = pattern;
                                pattern = prior_value.wrapping_add(4);
                                pattern
                            }) == (3.0f32 * 6.2831854820251465f32))
                        {
                            {
                                let place = history + field::CommandHistory_matched;
                                self.put_u32(
                                    place,
                                    self.u32(place) | (first as u32).wrapping_shl(index as u32),
                                );
                            };
                            break 'cycle3;
                        }
                    } else if (yaw != 6.2831854820251465f32)
                        && (yaw != (2.0f32 * 6.2831854820251465f32))
                    {
                        angle = self.wrapAngle(reference - yaw);
                        angle = self.wrapAngle(
                            angle
                                - self
                                    .f32((actor + field::Actor_collisionRotation) + field::Vec4_y),
                        );
                        angle = (angle as f32).abs();
                        angle = self.wrapAngle(angle - self.f32(pattern));
                        if ((angle as f32).abs() < tolerance)
                            && (self.f32({
                                let prior_value = pattern;
                                pattern = prior_value.wrapping_add(4);
                                pattern
                            }) == (3.0f32 * 6.2831854820251465f32))
                        {
                            {
                                let place = history + field::CommandHistory_matched;
                                self.put_u32(
                                    place,
                                    self.u32(place) | (first as u32).wrapping_shl(index as u32),
                                );
                            };
                            break 'cycle3;
                        }
                    }
                    {
                        let prior_value = remaining;
                        remaining = prior_value - 1.0f32;
                    };
                }
            } else {
                reference = 6.2831854820251465f32;
                remaining = self.f32({
                    let prior_value = pattern;
                    pattern = prior_value.wrapping_add(4);
                    prior_value
                });
                tolerance = self.f32(pattern);
                frame = self.i32(history + field::CommandHistory_cursor);
                {
                    let prior_value = pattern;
                    pattern = prior_value.wrapping_add(4);
                };
                'cycle4: while remaining > 0.0f32 {
                    if {
                        let prior_value = frame;
                        frame = prior_value.wrapping_sub(1);
                        frame
                    } < 0
                    {
                        frame = 29;
                    }
                    yaw = self.f32((history + field::CommandHistory_yaw) + frame * 4);
                    if reference == 6.2831854820251465f32 {
                        if (yaw != 6.2831854820251465f32)
                            && (yaw != (2.0f32 * 6.2831854820251465f32))
                        {
                            reference = yaw;
                        }
                    } else if self.f32(pattern) == 6.2831854820251465f32 {
                        if (yaw == 6.2831854820251465f32)
                            && (self.f32({
                                let prior_value = pattern;
                                pattern = prior_value.wrapping_add(4);
                                pattern
                            }) == (3.0f32 * 6.2831854820251465f32))
                        {
                            {
                                let place = history + field::CommandHistory_matched;
                                self.put_u32(
                                    place,
                                    self.u32(place) | (first as u32).wrapping_shl(index as u32),
                                );
                            };
                            break 'cycle4;
                        }
                    } else if (yaw != 6.2831854820251465f32)
                        && (yaw != (2.0f32 * 6.2831854820251465f32))
                    {
                        angle = self.wrapAngle(yaw - reference);
                        angle = self.wrapAngle(angle - self.f32(pattern));
                        if ((angle as f32).abs() < tolerance)
                            && (self.f32({
                                let prior_value = pattern;
                                pattern = prior_value.wrapping_add(4);
                                pattern
                            }) == (3.0f32 * 6.2831854820251465f32))
                        {
                            {
                                let place = history + field::CommandHistory_matched;
                                self.put_u32(
                                    place,
                                    self.u32(place) | (first as u32).wrapping_shl(index as u32),
                                );
                            };
                            break 'cycle4;
                        }
                    }
                    {
                        let prior_value = remaining;
                        remaining = prior_value - 1.0f32;
                    };
                }
            }
            index = index.wrapping_add(1);
        }
        if {
            let place = history + field::CommandHistory_cursor;
            let prior_value = self.i32(place);
            let changed = self.put_i32(place, prior_value.wrapping_add(1));
            changed
        } > 29
        {
            self.put_i32(history + field::CommandHistory_cursor, 0);
        }
        self.u32(history + field::CommandHistory_matched)
    }
    pub(crate) fn initCommandHistory(&self, history: i32, sets: i32) {
        let mut i: i32 = 0;
        self.put_i32(history + field::CommandHistory_cursor, 0);
        i = 0;
        'cycle1: while i < 30 {
            self.put_f32(
                (history + field::CommandHistory_yaw) + i * 4,
                6.2831854820251465f32,
            );
            i = i.wrapping_add(1);
        }
        self.put_i32(history + field::CommandHistory_sets, sets);
    }
    pub(crate) fn chargeCommand(&self, actor: i32, command: u32) {
        if (self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32)
            != (self.u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_weaponId)
                as i32)
        {
            return;
        }
        match self.i16(actor + field::Actor_chargeStep) as i32 {
            0 => {
                if (self.u32(actor + field::Actor_inputFlags) & 1) != 0 {
                    if (self.i16(actor + field::Actor_chargeFrames) as i32) < 60 {
                        self.put_i16(actor + field::Actor_chargeWindow, 6);
                        self.put_i16(
                            actor + field::Actor_chargeFrames,
                            self.i16(actor + field::Actor_chargeFrames).wrapping_add(1),
                        );
                    }
                } else if (self.i16(actor + field::Actor_chargeFrames) as i32) == 60 {
                    self.put_i16(
                        actor + field::Actor_chargeStep,
                        self.i16(actor + field::Actor_chargeStep).wrapping_add(1),
                    );
                } else {
                    self.put_i16(actor + field::Actor_chargeFrames, 0);
                }
            }
            1 => {
                if ({
                    let place = actor + field::Actor_chargeWindow;
                    let prior_value = self.i16(place);
                    let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                    changed
                } as i32)
                    <= 0
                {
                    self.put_i16(
                        actor + field::Actor_chargeStep,
                        self.put_i16(actor + field::Actor_chargeFrames, 0),
                    );
                }
                {
                    let place = actor + field::Actor_commands;
                    self.put_u32(place, self.u32(place) | command);
                };
            }
            _ => {}
        }
    }
    pub(crate) fn dispatchPlayerInput(&self, actor: i32, slot: i32) -> i32 {
        let mut i: i32 = 0;
        let mut bit: u32 = 0;
        if self.isPlayer(actor) != 0 {
            self.put_u32(
                actor + field::Actor_commands,
                self.readInputCommands(self.i32(actor + field::Actor_commandHistory), actor, slot),
            );
            if (self.u32(actor + field::Actor_abilities) & 128) != 0 {
                self.chargeCommand(actor, 128);
            } else if ((self
                .u8(self.i32(actor + field::Actor_profile) + field::ActorProfile_specialMoves)
                as i32)
                & 32)
                != 0
            {
                self.chargeCommand(actor, 64);
            }
        }
        if (!((self.u64(actor + field::Actor_actionFlags) & 4) != 0)
            && !((self.u64(actor + field::Actor_statusFlags) & 8) != 0))
            && !((self.u32(actor + field::Actor_inputFlags) & 256) != 0)
        {
            bit = 1;
            i = 0;
            'cycle1: while i < 32 {
                match self.u32(actor + field::Actor_commands) & bit {
                    1 | 2 => {
                        if self.hasActorAction(actor, 53) != 0 {
                            if !((self.u32(actor + field::Actor_inputFlags) & 4096) != 0) {
                                self.put_f32(
                                    (actor + field::Actor_rotation) + field::Vec4_y,
                                    self.f32(actor + field::Actor_moveYaw),
                                );
                            }
                            self.setActorAction(actor, 53);
                            return 1;
                        }
                    }
                    4 => {
                        if (self.hasActorAction(actor, 52) != 0)
                            && !((self.u32(actor + field::Actor_inputFlags) & 4096) != 0)
                        {
                            self.put_f32(
                                (actor + field::Actor_rotation) + field::Vec4_y,
                                self.f32(actor + field::Actor_moveYaw),
                            );
                            self.setActorAction(actor, 52);
                            return 1;
                        }
                    }
                    8 => {}
                    16 => {
                        if self.hasActorAction(actor, 52) != 0 {
                            self.setActorAction(actor, 52);
                            return 1;
                        }
                    }
                    64 => {
                        self.setActorAction(actor, 57);
                        return 1;
                    }
                    128 => {
                        self.setActorAction(actor, 109);
                        return 1;
                    }
                    256 => {
                        if self.hasActorAction(actor, 22) != 0 {
                            if !((self.u32(actor + field::Actor_inputFlags) & 4096) != 0) {
                                self.put_f32(
                                    (actor + field::Actor_rotation) + field::Vec4_y,
                                    self.f32(actor + field::Actor_moveYaw),
                                );
                            }
                            self.setActorAction(actor, 22);
                            return 1;
                        }
                    }
                    512 => {
                        if self.hasActorAction(actor, 21) != 0 {
                            if !((self.u32(actor + field::Actor_inputFlags) & 4096) != 0) {
                                self.put_f32(
                                    (actor + field::Actor_rotation) + field::Vec4_y,
                                    self.f32(actor + field::Actor_moveYaw),
                                );
                            }
                            self.setActorAction(actor, 21);
                            return 1;
                        }
                    }
                    0x8000000 => {
                        if !((self.u32(actor + field::Actor_inputFlags) & 4096) != 0) {
                            self.put_f32(
                                (actor + field::Actor_rotation) + field::Vec4_y,
                                self.f32(actor + field::Actor_moveYaw),
                            );
                            if self.hasActorAction(actor, 111) != 0 {
                                self.setActorAction(actor, 111);
                                return 1;
                            }
                        }
                    }
                    0x20000000 => {
                        if self.hasActorAction(actor, 111) != 0 {
                            self.setActorAction(actor, 111);
                            return 1;
                        }
                    }
                    0x10000 | 0x1000000 => {}
                    _ => {}
                }
                bit = (bit as u32).wrapping_shl(1);
                i = i.wrapping_add(1);
            }
        }
        0
    }
}
