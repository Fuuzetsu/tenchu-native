use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn sortPlayerBindings(&self, bindings: i32) {
        let locals = self.locals(80);
        let buttons = locals.at(0);
        let temp = locals.at(48);
        let weight = locals.at(64);
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut saved: i8 = 0;
        self.memset(buttons, 0, 48);
        self.put_u32(buttons + 0, 16);
        self.put_u32(buttons + 4, 64);
        self.put_u32(buttons + 8, 32);
        self.put_u32(buttons + 12, 128);
        self.put_u32(buttons + 16, 4096);
        self.put_u32(buttons + 20, 0x4000);
        self.put_u32(buttons + 24, 8192);
        self.put_u32(buttons + 28, 0x8000);
        self.put_u32(buttons + 32, 256);
        self.put_u32(buttons + 36, 512);
        self.put_u32(buttons + 40, 8);
        self.put_u32(buttons + 44, 1);
        i = 0;
        'cycle1: while i < 14 {
            self.put_i8(weight + i, 0);
            j = 0;
            'cycle2: while (j as u32) < (48 / 4) {
                if (self.u32(
                    ((bindings + field::PlayerBindings_buttons) + i * 8)
                        + field::ButtonBinding_mask,
                ) & self.u32(buttons + j * 4))
                    != 0
                {
                    {
                        let place = weight + i;
                        self.put_i8(place, self.i8(place).wrapping_add(1));
                    };
                }
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle3: while i < 14 {
            j = i + 1;
            'cycle4: while j < 14 {
                if (self.i8(weight + i) as i32) < (self.i8(weight + j) as i32) {
                    self.memcpy(temp, (bindings + field::PlayerBindings_buttons) + i * 8, 8);
                    self.memcpy(
                        (bindings + field::PlayerBindings_buttons) + i * 8,
                        (bindings + field::PlayerBindings_buttons) + j * 8,
                        8,
                    );
                    self.memcpy((bindings + field::PlayerBindings_buttons) + j * 8, temp, 8);
                    saved = self.i8(weight + i);
                    self.put_i8(weight + i, self.i8(weight + j));
                    self.put_i8(weight + j, saved);
                }
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn setupPlayerBindings(&self, bindings: i32, slot: i32) {
        let locals = self.locals(128);
        let option = locals.at(0);
        let defaults = locals.at(64);
        let mut i: i32 = 0;
        self.memset(option, 0, 56);
        self.put_i32(option + 0, 0);
        self.put_i32(option + 4, 3);
        self.put_i32(option + 8, 2);
        self.put_i32(option + 12, 1);
        self.put_i32(option + 16, 8);
        self.put_i32(option + 20, 5);
        self.put_i32(option + 24, 1);
        self.put_i32(option + 28, -1);
        self.put_i32(option + 32, 4);
        self.put_i32(option + 36, 5);
        self.put_i32(option + 40, 1);
        self.put_i32(option + 44, -1);
        self.put_i32(option + 48, -1);
        self.put_i32(option + 52, 1);
        self.memset(defaults, 0, 56);
        self.put_u32(defaults + 0, 0x8000);
        self.put_u32(defaults + 4, 0x4000);
        self.put_u32(defaults + 8, 4096);
        self.put_u32(defaults + 12, 8192);
        self.put_u32(defaults + 16, (256 | 512) as u32);
        self.put_u32(defaults + 20, 512);
        self.put_u32(defaults + 24, 8192);
        self.put_u32(defaults + 28, 0);
        self.put_u32(defaults + 32, 256);
        self.put_u32(defaults + 36, 512);
        self.put_u32(defaults + 40, 8192);
        self.put_u32(defaults + 44, 1);
        self.put_u32(defaults + 48, 8);
        self.put_u32(defaults + 52, 8192);
        self.memset(bindings, 0, 4);
        i = 0;
        'cycle1: while i < 14 {
            if self.i32(option + i * 4) == -1 {
                self.put_u32(
                    ((bindings + field::PlayerBindings_buttons) + i * 8)
                        + field::ButtonBinding_mask,
                    self.u32(defaults + i * 4),
                );
                self.put_i32(
                    ((bindings + field::PlayerBindings_buttons) + i * 8)
                        + field::ButtonBinding_action,
                    i,
                );
            } else if self.i32(option + i * 4) != 8 {
                self.put_u32(
                    ((bindings + field::PlayerBindings_buttons) + i * 8)
                        + field::ButtonBinding_mask,
                    self.u32(
                        data::optionButtons
                            + (self
                                .i8((data::playerOptions + slot * 8) + self.i32(option + i * 4) * 1)
                                as i32)
                                * 4,
                    ),
                );
                self.put_i32(
                    ((bindings + field::PlayerBindings_buttons) + i * 8)
                        + field::ButtonBinding_action,
                    i,
                );
            } else {
                self.put_u32(
                    ((bindings + field::PlayerBindings_buttons) + i * 8)
                        + field::ButtonBinding_mask,
                    self.u32(
                        data::optionButtons
                            + (self.i8((data::playerOptions + slot * 8) + 5) as i32) * 4,
                    ) | self.u32(
                        data::optionButtons
                            + (self.i8((data::playerOptions + slot * 8) + 4) as i32) * 4,
                    ),
                );
                self.put_i32(
                    ((bindings + field::PlayerBindings_buttons) + i * 8)
                        + field::ButtonBinding_action,
                    i,
                );
            }
            i = i.wrapping_add(1);
        }
        self.put_i32(
            bindings + field::PlayerBindings_useDpad,
            self.i8((data::playerOptions + slot * 8) + 6) as i32,
        );
        self.put_i32(bindings + field::PlayerBindings_reserved74, 0);
        self.put_i32(
            bindings + field::PlayerBindings_toggleLock,
            self.i8((data::playerOptions + slot * 8) + 7) as i32,
        );
        self.put_i32(bindings + field::PlayerBindings_reserved7C, 0);
        self.sortPlayerBindings(bindings);
    }
}
