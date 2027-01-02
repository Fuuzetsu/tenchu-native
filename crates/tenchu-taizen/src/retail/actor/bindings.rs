use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn mapSharedButtons(
        &self,
        index: i32,
        bindings: i32,
        result: i32,
        slot: i32,
        actionFlags: u32,
    ) -> i32 {
        let locals = self.locals(64);
        let buttons = locals.at(0);
        let mut i: i32 = 0;
        self.memset(buttons, 0, 56);
        self.put_u32(buttons + 0, 1);
        self.put_u32(buttons + 4, 2);
        self.put_u32(buttons + 8, 4);
        self.put_u32(buttons + 12, 8);
        self.put_u32(buttons + 16, 256);
        self.put_u32(buttons + 20, 512);
        self.put_u32(buttons + 24, 1024);
        self.put_u32(buttons + 28, 2048);
        self.put_u32(buttons + 32, 4096);
        self.put_u32(buttons + 36, 8192);
        self.put_u32(buttons + 40, 0x4000);
        self.put_u32(buttons + 44, 0x8000);
        self.put_u32(buttons + 48, 0x10000);
        self.put_u32(buttons + 52, 0x20000);
        if (self.u32(
            buttons
                + self.i32(
                    ((bindings + field::PlayerBindings_buttons) + index * 8)
                        + field::ButtonBinding_action,
                ) * 4,
        ) & 256)
            != 0
        {
            i = 0;
            'cycle1: while i < 14 {
                if self.u32(
                    buttons
                        + self.i32(
                            ((bindings + field::PlayerBindings_buttons) + i * 8)
                                + field::ButtonBinding_action,
                        ) * 4,
                ) == 512
                {
                    break 'cycle1;
                }
                i = i.wrapping_add(1);
            }
            if !((self.u32(
                ((bindings + field::PlayerBindings_buttons) + i * 8) + field::ButtonBinding_mask,
            ) & !self.u32(
                ((bindings + field::PlayerBindings_buttons) + index * 8)
                    + field::ButtonBinding_mask,
            )) != 0)
            {
                {
                    let place = result;
                    self.put_u32(place, self.u32(place) | 512);
                };
            }
            if ((actionFlags & 8) != 0) || ((actionFlags & 0x80000000) != 0) {
                i = 0;
                'cycle2: while i < 14 {
                    if self.u32(
                        buttons
                            + self.i32(
                                ((bindings + field::PlayerBindings_buttons) + i * 8)
                                    + field::ButtonBinding_action,
                            ) * 4,
                    ) == 8192
                    {
                        break 'cycle2;
                    }
                    i = i.wrapping_add(1);
                }
                if !((self.u32(
                    ((bindings + field::PlayerBindings_buttons) + i * 8)
                        + field::ButtonBinding_mask,
                ) & !self.u32(
                    ((bindings + field::PlayerBindings_buttons) + index * 8)
                        + field::ButtonBinding_mask,
                )) != 0)
                {
                    {
                        let place = result;
                        self.put_u32(place, self.u32(place) | 8192);
                    };
                }
            }
        }
        1
    }
    pub(crate) fn remapButtons(
        &self,
        bindings: i32,
        mut input: u32,
        slot: i32,
        actionFlags: u32,
    ) -> u32 {
        let locals = self.locals(80);
        let result = locals.at(0);
        let buttons = locals.at(16);
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut held: u32 = 0;
        self.memset(buttons, 0, 56);
        self.put_u32(buttons + 0, 1);
        self.put_u32(buttons + 4, 2);
        self.put_u32(buttons + 8, 4);
        self.put_u32(buttons + 12, 8);
        self.put_u32(buttons + 16, 256);
        self.put_u32(buttons + 20, 512);
        self.put_u32(buttons + 24, 1024);
        self.put_u32(buttons + 28, 2048);
        self.put_u32(buttons + 32, 4096);
        self.put_u32(buttons + 36, 8192);
        self.put_u32(buttons + 40, 0x4000);
        self.put_u32(buttons + 44, 0x8000);
        self.put_u32(buttons + 48, 0x10000);
        self.put_u32(buttons + 52, 0x20000);
        self.put_u32(result, input & 0xffff0cf6);
        i = 0;
        'cycle1: while i < 14 {
            held = input
                & self.u32(
                    ((bindings + field::PlayerBindings_buttons) + i * 8)
                        + field::ButtonBinding_mask,
                );
            if held
                == self.u32(
                    ((bindings + field::PlayerBindings_buttons) + i * 8)
                        + field::ButtonBinding_mask,
                )
            {
                if self.mapSharedButtons(i, bindings, result, slot, actionFlags) != 0 {
                    {
                        let place = result;
                        self.put_u32(
                            place,
                            self.u32(place)
                                | self.u32(
                                    buttons
                                        + self.i32(
                                            ((bindings + field::PlayerBindings_buttons) + i * 8)
                                                + field::ButtonBinding_action,
                                        ) * 4,
                                ),
                        );
                    };
                    j = i + 1;
                    'cycle2: while j < 14 {
                        if self.u32(
                            ((bindings + field::PlayerBindings_buttons) + i * 8)
                                + field::ButtonBinding_mask,
                        ) == self.u32(
                            ((bindings + field::PlayerBindings_buttons) + j * 8)
                                + field::ButtonBinding_mask,
                        ) {
                            if self.mapSharedButtons(j, bindings, result, slot, actionFlags) != 0 {
                                {
                                    let place = result;
                                    self.put_u32(
                                        place,
                                        self.u32(place)
                                            | self.u32(
                                                buttons
                                                    + self.i32(
                                                        ((bindings
                                                            + field::PlayerBindings_buttons)
                                                            + j * 8)
                                                            + field::ButtonBinding_action,
                                                    ) * 4,
                                            ),
                                    );
                                };
                            }
                        }
                        j = j.wrapping_add(1);
                    }
                    input = input
                        & !self.u32(
                            ((bindings + field::PlayerBindings_buttons) + i * 8)
                                + field::ButtonBinding_mask,
                        );
                }
            }
            i = i.wrapping_add(1);
        }
        self.u32(result)
    }
    pub(crate) fn stickButtons(&self, stick: i32, mut flags: u32) -> u32 {
        if (self.i8((stick + field::StickPosition_axis) + 1) as i32) < 4 {
            flags = flags | 16;
        } else if (self.i8((stick + field::StickPosition_axis) + 1) as i32) > 4 {
            flags = flags | 64;
        }
        if (self.i8((stick + field::StickPosition_axis) + 0) as i32) < 4 {
            flags = flags | 128;
        } else if (self.i8((stick + field::StickPosition_axis) + 0) as i32) > 4 {
            flags = flags | 32;
        }
        flags
    }
    pub(crate) fn readMovement(
        &self,
        bindings: i32,
        yaw: i32,
        stick: i32,
        strength: i32,
        buttons: i32,
        slot: i32,
    ) {
        let locals = self.locals(16);
        let mut flags: u32 = 0;
        let mut x: f32 = 0.0f32;
        let mut y: f32 = 0.0f32;
        let mut magnitude: f32 = 0.0f32;
        let previous = locals.at(0);
        x = 0.0f32;
        y = 0.0f32;
        if self.i32(bindings + field::PlayerBindings_useDpad) != 0 {
            self.memcpy(previous, stick, 2);
            flags = self.u32(buttons) & ((!240) as u32);
            self.put_i8((stick + field::StickPosition_axis) + 1, 4);
            self.put_i8((stick + field::StickPosition_axis) + 0, 4);
            if (self.u32(buttons) & 16) != 0 {
                y = -127.0f32;
                self.put_i8((stick + field::StickPosition_axis) + 1, 0);
            } else if (self.u32(buttons) & 64) != 0 {
                y = 128.0f32;
                self.put_i8((stick + field::StickPosition_axis) + 1, 8);
            }
            if (self.u32(buttons) & 128) != 0 {
                x = -127.0f32;
                self.put_i8((stick + field::StickPosition_axis) + 0, 0);
            } else if (self.u32(buttons) & 32) != 0 {
                x = 128.0f32;
                self.put_i8((stick + field::StickPosition_axis) + 0, 8);
            }
            magnitude = if (x as f32).abs() > (y as f32).abs() {
                (x as f32).abs()
            } else {
                (y as f32).abs()
            };
            self.put_f32(
                yaw,
                if magnitude > 40.0f32 {
                    self.bearing(x, y)
                } else {
                    6.2831854820251465f32
                },
            );
            if magnitude > 40.0f32 {
                self.put_i16(strength, 2);
            } else {
                self.put_i16(strength, 0);
            }
            self.put_u32(buttons, self.stickButtons(stick, flags));
        } else {
            flags = self.u32(buttons) & ((!240) as u32);
            self.put_u32(buttons, self.stickButtons(stick, flags));
        }
    }
}
