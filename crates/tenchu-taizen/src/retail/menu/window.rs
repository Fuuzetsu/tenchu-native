use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn createWindow(
        &self,
        output: i32,
        priority: i32,
        spacing: u32,
        flags: u32,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        confirmSound: i32,
        cancelSound: i32,
        moveSound: i32,
        style: i32,
        timeout: i32,
        selection: i32,
        count: i32,
        itemFlags: i32,
        items: i32,
        itemSize: i32,
        draw: i32,
        onClose: i32,
    ) -> i32 {
        let window: i32 = self.createTask(
            data::updateWindow,
            priority as i16,
            436,
            0,
            2,
            data::windowName,
            0,
            0,
            0,
        );
        self.put_i32(
            (window + field::Window_task) + field::Task_alternate,
            data::drawWindow,
        );
        self.put_i32(window + field::Window_state, 0);
        self.put_i32(window + field::Window_inputLocked, 0);
        self.put_i32(window + field::Window_reserved74, 0);
        self.put_i32(window + field::Window_hidden, 0);
        self.put_i32(window + field::Window_cursorTime, -1);
        self.put_i32(window + field::Window_age, 0);
        self.put_i32(window + field::Window_timeout, timeout);
        self.put_i32(window + field::Window_itemFlags, itemFlags);
        self.put_i32(window + field::Window_selection, selection);
        self.put_i32(window + field::Window_style, style);
        self.put_i32(window + field::Window_count, count);
        self.put_u32(window + field::Window_flags, flags);
        self.put_i32(window + field::Window_output, output);
        self.put_i32(self.i32(window + field::Window_output), -1);
        self.put_i32(window + field::Window_items, items);
        self.put_i32(window + field::Window_itemSize, itemSize);
        self.put_i32(window + field::Window_draw, draw);
        self.put_i32(window + field::Window_onClose, onClose);
        self.put_f32(window + field::Window_x, x);
        self.put_f32(window + field::Window_y, y);
        self.put_f32(window + field::Window_width, width);
        self.put_f32(window + field::Window_height, height);
        self.put_f32(window + field::Window_spacing, spacing as f32);
        self.put_i32(window + field::Window_confirmSound, confirmSound);
        self.put_i32(window + field::Window_cancelSound, cancelSound);
        self.put_i32(window + field::Window_moveSound, moveSound);
        self.skipDisabledEntries(window, 1);
        window
    }
    pub(crate) fn skipDisabledEntries(&self, window: i32, direction: i32) {
        let mut flags: i32 = 0;
        let mut i: i32 = 0;
        let mut disabled: i32 = 0;
        let mut selection: i32 = 0;
        if !(self.i32(window + field::Window_itemFlags) != 0) {
            return;
        }
        disabled = 0;
        flags = self.i32(window + field::Window_itemFlags);
        i = 0;
        'cycle1: while i < self.i32(window + field::Window_count) {
            if ((self.u8(flags) as i32) & 1) != 0 {
                disabled = disabled.wrapping_add(1);
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = flags;
                    flags = prior_value.wrapping_add(1);
                }
            };
        }
        if disabled == self.i32(window + field::Window_count) {
            self.put_i32(window + field::Window_allDisabled, 1);
        } else {
            self.put_i32(window + field::Window_allDisabled, 0);
        }
        if !(self.i32(window + field::Window_allDisabled) != 0) {
            if direction > 0 {
                flags = self.i32(window + field::Window_itemFlags);
                selection = self.i32(window + field::Window_selection);
                'cycle2: while ((self.u8(flags + selection) as i32) & 1) != 0 {
                    selection = ((selection + 1) + self.i32(window + field::Window_count))
                        % self.i32(window + field::Window_count);
                }
                self.put_i32(window + field::Window_selection, selection);
            } else {
                flags = self.i32(window + field::Window_itemFlags);
                selection = self.i32(window + field::Window_selection);
                'cycle3: while ((self.u8(flags + selection) as i32) & 1) != 0 {
                    selection = ((selection - 1) + self.i32(window + field::Window_count))
                        % self.i32(window + field::Window_count);
                }
                self.put_i32(window + field::Window_selection, selection);
            }
        }
    }
    pub(crate) fn setWindowStyle(&self, window: i32, style: i32) {
        self.put_i32(window + field::Window_style, style);
    }
    pub(crate) fn windowSelection(&self, window: i32) -> i32 {
        self.i32(window + field::Window_selection)
    }
    pub(crate) fn moveWindowCursor(&self, window: i32, delta: i32) {
        let previous: i32 = self.i32(window + field::Window_selection);
        let direction: i32 = if delta > 0 { 1 } else { -1 };
        {
            let place = window + field::Window_selection;
            self.put_i32(place, self.i32(place) + delta);
        };
        if self.i32(window + field::Window_selection) < 0 {
            if !((self.u32(window + field::Window_flags) & 4) != 0) {
                self.put_i32(window + field::Window_selection, 0);
            } else {
                self.put_i32(
                    window + field::Window_selection,
                    self.i32(window + field::Window_count) - 1,
                );
            }
        } else if self.i32(window + field::Window_selection)
            >= self.i32(window + field::Window_count)
        {
            if !((self.u32(window + field::Window_flags) & 4) != 0) {
                self.put_i32(
                    window + field::Window_selection,
                    self.i32(window + field::Window_count) - 1,
                );
            } else {
                self.put_i32(window + field::Window_selection, 0);
            }
        }
        self.skipDisabledEntries(window, direction);
        if previous != self.i32(window + field::Window_selection) {
            self.put_i32(window + field::Window_cursorTime, 0);
            self.playSound(
                (self.i32(window + field::Window_moveSound) as u16) as u32,
                4095,
                4095,
            );
        }
    }
    pub(crate) fn setWindowLock(&self, window: i32, locked: i32) {
        if window != 0 {
            self.put_i32(window + field::Window_inputLocked, locked);
        }
    }
    pub(crate) fn hideWindow(&self, window: i32, hidden: i32) {
        if window != 0 {
            self.put_i32(window + field::Window_hidden, hidden);
        }
    }
    pub(crate) fn windowLocked(&self, window: i32) -> i32 {
        if window != 0 {
            self.i32(window + field::Window_inputLocked)
        } else {
            0
        }
    }
    pub(crate) fn windowHidden(&self, window: i32) -> i32 {
        if window != 0 {
            self.i32(window + field::Window_hidden)
        } else {
            0
        }
    }
    pub(crate) fn openWindow(&self, window: i32) {
        if window != 0 {
            self.put_i32(window + field::Window_state, 1);
        }
    }
    pub(crate) fn activateWindow(&self, window: i32) {
        if window != 0 {
            self.put_i32(window + field::Window_state, 2);
        }
    }
    pub(crate) fn closeWindow(&self, window: i32) {
        if window != 0 {
            self.put_i32(window + field::Window_state, 4);
        }
    }
    pub(crate) fn finishWindow(&self, window: i32) {
        if window != 0 {
            self.put_i32(window + field::Window_state, 4);
        }
    }
    pub(crate) fn updateWindow(&self, task: i32) {
        let window: i32 = task;
        let repeat: u32 = self.u32(data::buttonsRepeated);
        let pressed: u32 = self.u32(data::buttonsPressed);
        'cases1: {
            match self.i32(window + field::Window_state) {
                2 => {
                    if self.i32(window + field::Window_timeout) > 0 {
                        self.put_i32(
                            window + field::Window_timeout,
                            self.i32(window + field::Window_timeout).wrapping_sub(1),
                        );
                        if self.i32(window + field::Window_timeout) == 0 {
                            self.put_i32(window + field::Window_result, -2);
                            if (self.u32(window + field::Window_flags) & 32) != 0 {
                                self.put_i32(
                                    self.i32(window + field::Window_output),
                                    self.i32(window + field::Window_result),
                                );
                            }
                            self.put_i32(window + field::Window_state, 3);
                            break 'cases1;
                        }
                    }
                    if self.i32(window + field::Window_inputLocked) != 0 {
                        break 'cases1;
                    }
                    if self.i32(window + field::Window_count) != 0 {
                        if (repeat & 64) != 0 {
                            if (self.u32(window + field::Window_flags) & 3) == 1 {
                                self.moveWindowCursor(window, 1);
                            }
                        } else if (repeat & 16) != 0 {
                            if (self.u32(window + field::Window_flags) & 3) == 1 {
                                self.moveWindowCursor(window, -1);
                            }
                        } else if (repeat & 32) != 0 {
                            if (self.u32(window + field::Window_flags) & 3) == 2 {
                                self.moveWindowCursor(window, 1);
                            }
                        } else if (repeat & 128) != 0 {
                            if (self.u32(window + field::Window_flags) & 3) == 2 {
                                self.moveWindowCursor(window, -1);
                            }
                        }
                    }
                    if (pressed & 8192) != 0 {
                        if !((self.u32(window + field::Window_flags) & 8) != 0) {
                            self.put_i32(
                                window + field::Window_result,
                                self.i32(window + field::Window_selection),
                            );
                            if (self.u32(window + field::Window_flags) & 32) != 0 {
                                self.put_i32(
                                    self.i32(window + field::Window_output),
                                    self.i32(window + field::Window_result),
                                );
                            }
                            self.playSound(
                                (self.i32(window + field::Window_confirmSound) as u16) as u32,
                                4095,
                                4095,
                            );
                            if !((self.u32(window + field::Window_flags) & 64) != 0) {
                                self.put_i32(window + field::Window_state, 3);
                            }
                        }
                    } else if (pressed & 0x4000) != 0 {
                        if !((self.u32(window + field::Window_flags) & 16) != 0) {
                            self.playSound(
                                (self.i32(window + field::Window_cancelSound) as u16) as u32,
                                4095,
                                4095,
                            );
                            self.put_i32(window + field::Window_result, -2);
                            if (self.u32(window + field::Window_flags) & 32) != 0 {
                                self.put_i32(
                                    self.i32(window + field::Window_output),
                                    self.i32(window + field::Window_result),
                                );
                            }
                            if !((self.u32(window + field::Window_flags) & 128) != 0) {
                                self.put_i32(window + field::Window_state, 3);
                            }
                        }
                    }
                }
                4 => {
                    if !((self.u32(window + field::Window_flags) & 32) != 0) {
                        self.put_i32(
                            self.i32(window + field::Window_output),
                            self.i32(window + field::Window_result),
                        );
                    }
                    if self.i32(window + field::Window_onClose) != 0 {
                        self.dispatch(self.i32(window + field::Window_onClose), &[window as i32]);
                    }
                    self.endTask(task);
                    return;
                }
                _ => {}
            }
        }
        self.drawWindow(task);
        if self.i32(window + field::Window_cursorTime) != -1 {
            self.put_i32(
                window + field::Window_cursorTime,
                self.i32(window + field::Window_cursorTime).wrapping_add(1),
            );
        }
        if self.i32(window + field::Window_age) != -1 {
            self.put_i32(
                window + field::Window_age,
                self.i32(window + field::Window_age).wrapping_add(1),
            );
        }
    }
    pub(crate) fn drawWindow(&self, task: i32) {
        let window: i32 = task;
        if self.i32(window + field::Window_hidden) != 0 {
            return;
        }
        self.dispatch(self.i32(window + field::Window_draw), &[window as i32]);
    }
}
