use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn changeEditPage(&self, step: i32) {
        self.put_i32(data::keyboardPage, self.edit_page(step));
        match self.i32(data::keyboardLayouts + self.i32(data::keyboardPage) * 4) {
            0 => {
                self.put_i32(data::keyboardFocus, 0);
                self.put_i32(
                    data::keyboardColumn,
                    self.i32(data::keyboardColumns + self.i32(data::keyboardPage) * 4) - 1,
                );
                self.put_i32(data::keyboardRow, 0);
            }
            2 => {
                self.put_i32(data::keyboardFocus, 0);
                self.put_i32(
                    data::keyboardColumn,
                    self.i32(data::keyboardColumns + self.i32(data::keyboardPage) * 4) - 1,
                );
                self.put_i32(data::keyboardRow, 0);
            }
            3 => {
                self.put_i32(data::keyboardFocus, 1);
            }
            4 => {
                self.put_i32(data::keyboardFocus, 3);
            }
            5 => {
                self.put_i32(data::keyboardFocus, 1);
            }
            _ => {}
        }
        self.playSound(23, 4095, 4095);
    }
    pub(crate) fn updateKeyboard(&self) -> i32 {
        let locals = self.locals(32);
        let mut vertical: i32 = 0;
        let mut page: i32 = 0;
        let mut horizontal: i32 = 0;
        let mut repeat: i32 = 0;
        let length = locals.at(0);
        let column = locals.at(16);
        let mut row: i32 = 0;
        let mut i: i32 = 0;
        let mut n: i32 = 0;
        let mut last: i32 = 0;
        let mut first: i32 = 0;
        let mut end: i32 = 0;
        let mut layout: i32 = 0;
        let mut lastWord: i32 = 0;
        let mut list: i32 = 0;
        let mut at: i32 = 0;
        vertical = 0;
        horizontal = 0;
        page = 0;
        repeat = 3;
        self.setRepeatRate(0, 6, 2);
        if ((self.u32(data::buttonsHeld) | self.u32(data::analogHeld)) & ((256 | 512) as u32)) != 0
        {
            self.setRepeatRate(0, 3, 1);
            repeat = 1;
        }
        if (self.u32(data::buttonsRepeated) & 16) != 0 {
            vertical = vertical.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
            vertical = vertical.wrapping_add(1);
        }
        if (self.u32(data::buttonsRepeated) & 128) != 0 {
            horizontal = horizontal.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 32) != 0 {
            horizontal = horizontal.wrapping_add(1);
        }
        if (self.u32(data::buttonsRepeated) & 256) != 0 {
            page = page.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 512) != 0 {
            page = page.wrapping_add(1);
        }
        if self.i32(data::editDialog) != 0 {
            if self.i32(data::editDialog) == 1 {
                self.put_i32(data::editDialog, 2);
                self.playSound(8, 4095, 4095);
            }
            if (self.u32(data::buttonsPressed) & (((8192 | 0x4000) | 0x8000) as u32)) != 0 {
                self.put_i32(data::editDialog, 0);
            }
            self.drawKeyboard(repeat);
            self.setDepthMode(0, 0);
            self.drawRectangle(0, 0, 0, 480, 272, 0xc0000000);
            self.bindTexture(34);
            self.drawSprite(112, 64, 0, 256, 128, 0, 0, 256, 128, 0xffffffff);
            return 0;
        }
        if !(self.i32(data::keyboardHelp) != 0) && ((self.u32(data::buttonsPressed) & 1) != 0) {
            self.put_i32(data::keyboardHelp, 1);
            self.put_i32(data::keyboardHelpScroll, 0);
            self.playSound(85, 4095, 4095);
        } else if self.i32(data::keyboardHelp) != 0 {
            if (self.u32(data::buttonsPressed) & ((1 | 0x4000) as u32)) != 0 {
                self.put_i32(data::keyboardHelp, 0);
                self.playSound(49, 4095, 4095);
            } else if ((self.u32(data::buttonsHeld) | self.u32(data::analogHeld)) & 16) != 0 {
                self.put_i32(
                    data::keyboardHelpScroll,
                    if (self.i32(data::keyboardHelpScroll) - 8) > 0 {
                        self.i32(data::keyboardHelpScroll) - 8
                    } else {
                        0
                    },
                );
            } else if ((self.u32(data::buttonsHeld) | self.u32(data::analogHeld)) & 64) != 0 {
                self.put_i32(
                    data::keyboardHelpScroll,
                    if (self.i32(data::keyboardHelpScroll) + 8) < 264 {
                        self.i32(data::keyboardHelpScroll) + 8
                    } else {
                        264
                    },
                );
            }
            self.drawRectangle(0, 0, 0, 480, 272, 0xff000000);
            self.drawSpriteList(data::keyboardBackground, 0, 13, 0);
            self.drawKeyboardHeading();
            self.setDepthMode(0, 0);
            self.bindTexture(35);
            self.drawSprite(
                0,
                32,
                0,
                480,
                208,
                0,
                self.i32(data::keyboardHelpScroll) as u16,
                480,
                208,
                0xffffffff,
            );
            return 0;
        }
        'cases1: {
            match self.i32(data::keyboardFocus) {
                0 => {
                    if (self.i32(data::keyboardPage) > 5)
                        && ((self.u32(data::buttonsRepeated) & ((8192 | 0x8000) as u32)) != 0)
                    {
                        n = 0;
                        self.put_i32(column, self.i32(data::keyboardColumn));
                        row = self.i32(data::keyboardRow);
                        i = 0;
                        'cycle2: while i < 5 {
                            if !(self.u16(
                                self.keyboardWord(
                                    self.i32(data::keyboardPage),
                                    row,
                                    self.i32(column),
                                ) + i * 2,
                            ) != 0)
                            {
                                break 'cycle2;
                            }
                            {
                                i = i.wrapping_add(1);
                                {
                                    let prior_value = n;
                                    n = prior_value.wrapping_add(1);
                                }
                            };
                        }
                        if (self.u16(data::editLimit) as i32)
                            < ((self.u16(self.i32(data::editLength)) as i32) + n)
                        {
                            self.put_i32(data::editDialog, 1);
                            break 'cases1;
                        }
                        i = (self.u16(self.i32(data::editLength)) as i32) + (n - 1);
                        'cycle3: while i > ((self.u16(data::editCursor) as i32) + (n - 1)) {
                            self.put_u16(
                                self.i32(data::editText) + i * 2,
                                self.u16(self.i32(data::editText) + (i - n) * 2),
                            );
                            i = i.wrapping_sub(1);
                        }
                        i = 0;
                        'cycle4: while i < n {
                            self.put_u16(
                                self.i32(data::editText)
                                    + ((self.u16(data::editCursor) as i32) + i) * 2,
                                self.u16(
                                    self.keyboardWord(
                                        self.i32(data::keyboardPage),
                                        row,
                                        self.i32(column),
                                    ) + i * 2,
                                ),
                            );
                            i = i.wrapping_add(1);
                        }
                        {
                            let place = data::editCursor;
                            self.put_u16(place, ((self.u16(place) as i32) + n) as u16);
                        };
                        {
                            let place = self.i32(data::editLength);
                            self.put_u16(place, ((self.u16(place) as i32) + n) as u16);
                        };
                        self.playSound(42, 4095, 4095);
                    } else if (self.i32(data::keyboardPage) >= 2)
                        && ((self.u32(data::buttonsRepeated) & ((8192 | 0x8000) as u32)) != 0)
                    {
                        if (self.u16(data::editLimit) as i32)
                            < ((self.u16(self.i32(data::editLength)) as i32) + 1)
                        {
                            self.put_i32(data::editDialog, 1);
                            break 'cases1;
                        }
                        self.put_i32(column, self.i32(data::keyboardColumn));
                        row = self.i32(data::keyboardRow);
                        self.enterKeyboardKey(
                            self.i32(data::editText),
                            self.i32(data::editLength),
                            data::editCursor,
                            self.i32(column),
                            row,
                            self.i32(data::keyboardPage),
                        );
                        self.playSound(42, 4095, 4095);
                    } else if (self.u32(data::buttonsRepeated) & 8192) != 0 {
                        if self.i32(data::readingLength) >= 4 {
                            if (self.u16(data::editLimit) as i32)
                                < (((self.u16(self.i32(data::editLength)) as i32)
                                    + self.i32(data::readingLength))
                                    + 1)
                            {
                                self.put_i32(data::editDialog, 1);
                                break 'cases1;
                            }
                            self.commitReading();
                            self.put_i32(column, self.i32(data::keyboardColumn));
                            row = self.i32(data::keyboardRow);
                            self.enterKeyboardKey(
                                self.i32(data::editText),
                                self.i32(data::editLength),
                                data::editCursor,
                                self.i32(column),
                                row,
                                self.i32(data::keyboardPage),
                            );
                        } else {
                            self.put_u16(length, self.i32(data::readingLength) as u16);
                            self.put_i32(column, self.i32(data::keyboardColumn));
                            row = self.i32(data::keyboardRow);
                            if (self.i32(column) == 0) && (row == 4) {
                                if (self.u16(data::editLimit) as i32)
                                    < (((self.u16(self.i32(data::editLength)) as i32)
                                        + self.i32(data::readingLength))
                                        + 1)
                                {
                                    self.put_i32(data::editDialog, 1);
                                    break 'cases1;
                                }
                                self.enterKeyboardKey(
                                    data::readingBuffer,
                                    length,
                                    data::readingLength,
                                    self.i32(column),
                                    row,
                                    self.i32(data::keyboardPage),
                                );
                                self.commitReading();
                                self.put_i32(data::candidateIndex, 1);
                                self.playSound(42, 4095, 4095);
                                break 'cases1;
                            }
                            self.enterKeyboardKey(
                                data::readingBuffer,
                                length,
                                data::readingLength,
                                self.i32(column),
                                row,
                                self.i32(data::keyboardPage),
                            );
                            self.findKanji(data::readingBuffer, self.i32(data::readingLength));
                        }
                        self.put_i32(data::candidateIndex, 1);
                        self.playSound(42, 4095, 4095);
                    } else if (self.u32(data::buttonsRepeated) & 0x8000) != 0 {
                        if self.i32(data::readingLength) != 0 {
                            if (self.u16(data::editLimit) as i32)
                                < ((self.u16(self.i32(data::editLength)) as i32)
                                    + self.i32(data::readingLength))
                            {
                                self.put_i32(data::editDialog, 1);
                                break 'cases1;
                            }
                            self.commitReading();
                        } else {
                            if (self.u16(data::editLimit) as i32)
                                < ((self.u16(self.i32(data::editLength)) as i32) + 1)
                            {
                                self.put_i32(data::editDialog, 1);
                                break 'cases1;
                            }
                            self.put_i32(column, self.i32(data::keyboardColumn));
                            row = self.i32(data::keyboardRow);
                            self.enterKeyboardKey(
                                self.i32(data::editText),
                                self.i32(data::editLength),
                                data::editCursor,
                                self.i32(column),
                                row,
                                self.i32(data::keyboardPage),
                            );
                        }
                        self.playSound(42, 4095, 4095);
                    } else if (self.u32(data::buttonsRepeated) & 0x4000) != 0 {
                        if self.i32(data::readingLength) != 0 {
                            self.put_i32(
                                data::readingLength,
                                self.i32(data::readingLength).wrapping_sub(1),
                            );
                            self.findKanji(data::readingBuffer, self.i32(data::readingLength));
                        } else if self.u16(self.i32(data::editLength)) != 0 {
                            if (self.u16(self.i32(data::editLength)) as i32)
                                == (self.u16(data::editCursor) as i32)
                            {
                                self.put_u16(
                                    data::editCursor,
                                    self.u16(data::editCursor).wrapping_sub(1),
                                );
                                {
                                    let place = self.i32(data::editLength);
                                    self.put_u16(place, self.u16(place).wrapping_sub(1));
                                };
                                self.put_u16(
                                    self.i32(data::editText)
                                        + (self.u16(self.i32(data::editLength)) as i32) * 2,
                                    0,
                                );
                            } else {
                                i = self.u16(data::editCursor) as i32;
                                'cycle5: while i
                                    < ((self.u16(self.i32(data::editLength)) as i32) - 1)
                                {
                                    self.put_u16(
                                        self.i32(data::editText) + i * 2,
                                        self.u16(self.i32(data::editText) + (i + 1) * 2),
                                    );
                                    i = i.wrapping_add(1);
                                }
                                {
                                    let place = self.i32(data::editLength);
                                    self.put_u16(place, self.u16(place).wrapping_sub(1));
                                };
                                self.put_u16(
                                    self.i32(data::editText)
                                        + (self.u16(self.i32(data::editLength)) as i32) * 2,
                                    0,
                                );
                            }
                        }
                        self.playSound(49, 4095, 4095);
                    } else if (self.u32(data::buttonsRepeated) & 4096) != 0 {
                        if self.i32(data::candidateCount) != 0 {
                            self.put_i32(data::keyboardFocus, 4);
                        } else if !(self.i32(data::readingLength) != 0) {
                            self.put_i32(data::keyboardFocus, 5);
                        }
                        self.playSound(10, 4095, 4095);
                    } else if (horizontal != 0) || (vertical != 0) {
                        if self.i32(data::keyboardLayouts + self.i32(data::keyboardPage) * 4) == 2 {
                            lastWord = self
                                .i32(data::keyboardColumns + self.i32(data::keyboardPage) * 4)
                                - 1;
                            if ((self.u32(data::buttonsPressed) & 32) != 0)
                                && (self.i32(data::keyboardColumn) == lastWord)
                            {
                                self.put_i32(data::keyboardColumn, 0);
                            } else if ((self.u32(data::buttonsPressed) & 128) != 0)
                                && (self.i32(data::keyboardColumn) == 0)
                            {
                                self.put_i32(data::keyboardColumn, lastWord);
                            } else {
                                self.put_i32(
                                    data::keyboardColumn,
                                    if (self.i32(data::keyboardColumn) + horizontal) < 0 {
                                        0
                                    } else if (self.i32(data::keyboardColumn) + horizontal)
                                        > (self.i32(
                                            data::keyboardColumns
                                                + self.i32(data::keyboardPage) * 4,
                                        ) - 1)
                                    {
                                        self.i32(
                                            data::keyboardColumns
                                                + self.i32(data::keyboardPage) * 4,
                                        ) - 1
                                    } else {
                                        self.i32(data::keyboardColumn) + horizontal
                                    },
                                );
                            }
                        } else {
                            self.put_i32(
                                data::keyboardColumn,
                                if (self.i32(data::keyboardColumn) + horizontal) < 0 {
                                    self.i32(
                                        data::keyboardColumns + self.i32(data::keyboardPage) * 4,
                                    ) - 1
                                } else if (self.i32(data::keyboardColumn) + horizontal)
                                    > (self.i32(
                                        data::keyboardColumns + self.i32(data::keyboardPage) * 4,
                                    ) - 1)
                                {
                                    0
                                } else {
                                    self.i32(data::keyboardColumn) + horizontal
                                },
                            );
                        }
                        self.put_i32(
                            data::keyboardRow,
                            if (self.i32(data::keyboardRow) + vertical) < 0 {
                                self.i32(data::keyboardRows + self.i32(data::keyboardPage) * 4) - 1
                            } else if (self.i32(data::keyboardRow) + vertical)
                                > (self.i32(data::keyboardRows + self.i32(data::keyboardPage) * 4)
                                    - 1)
                            {
                                0
                            } else {
                                self.i32(data::keyboardRow) + vertical
                            },
                        );
                        self.playSound(21, 4095, 4095);
                    } else if page != 0 {
                        layout = self.i32(data::keyboardLayouts + self.i32(data::keyboardPage) * 4);
                        if self.i32(data::readingLength) != 0 {
                            if (self.u16(data::editLimit) as i32)
                                < ((self.u16(self.i32(data::editLength)) as i32)
                                    + self.i32(data::readingLength))
                            {
                                self.put_i32(data::editDialog, 1);
                                break 'cases1;
                            }
                            self.commitReading();
                        }
                        self.put_i32(data::keyboardPage, self.edit_page(page));
                        if self.i32(data::keyboardLayouts + self.i32(data::keyboardPage) * 4) == 2 {
                            self.put_i32(
                                data::keyboardColumn,
                                self.i32(data::keyboardColumns + self.i32(data::keyboardPage) * 4)
                                    - 1,
                            );
                            self.put_i32(data::keyboardRow, 0);
                        } else if layout
                            == self.i32(data::keyboardLayouts + self.i32(data::keyboardPage) * 4)
                        {
                            self.put_i32(
                                data::keyboardColumn,
                                if self.i32(data::keyboardColumn) < 0 {
                                    0
                                } else if self.i32(data::keyboardColumn)
                                    > (self.i32(
                                        data::keyboardColumns + self.i32(data::keyboardPage) * 4,
                                    ) - 1)
                                {
                                    self.i32(
                                        data::keyboardColumns + self.i32(data::keyboardPage) * 4,
                                    ) - 1
                                } else {
                                    self.i32(data::keyboardColumn)
                                },
                            );
                            self.put_i32(
                                data::keyboardRow,
                                if self.i32(data::keyboardRow) < 0 {
                                    0
                                } else if self.i32(data::keyboardRow)
                                    > (self
                                        .i32(data::keyboardRows + self.i32(data::keyboardPage) * 4)
                                        - 1)
                                {
                                    self.i32(data::keyboardRows + self.i32(data::keyboardPage) * 4)
                                        - 1
                                } else {
                                    self.i32(data::keyboardRow)
                                },
                            );
                        } else {
                            match self.i32(data::keyboardLayouts + self.i32(data::keyboardPage) * 4)
                            {
                                0 => {
                                    self.put_i32(
                                        data::keyboardColumn,
                                        self.i32(
                                            data::keyboardColumns
                                                + self.i32(data::keyboardPage) * 4,
                                        ) - 1,
                                    );
                                    self.put_i32(data::keyboardRow, 0);
                                }
                                1 => {
                                    self.put_i32(data::keyboardColumn, 0);
                                    self.put_i32(data::keyboardRow, 0);
                                }
                                3 => {
                                    self.put_i32(data::keyboardColumn, 0);
                                    self.put_i32(data::keyboardRow, 0);
                                    self.put_i32(data::keyboardFocus, 1);
                                }
                                4 => {
                                    self.put_i32(data::keyboardColumn, 0);
                                    self.put_i32(data::keyboardRow, 0);
                                    self.put_i32(data::keyboardFocus, 3);
                                }
                                5 => {
                                    self.put_i32(data::keyboardColumn, 0);
                                    self.put_i32(data::keyboardRow, 0);
                                    self.put_i32(data::keyboardFocus, 1);
                                }
                                _ => {}
                            }
                        }
                        self.playSound(23, 4095, 4095);
                    }
                }
                1 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(data::selectionStart, self.u16(data::editCursor) as i32);
                        self.put_i32(data::keyboardFocus, 2);
                        self.playSound(42, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        break 'cases1;
                    } else if (self.u32(data::buttonsPressed) & 4096) != 0 {
                        break 'cases1;
                    } else if page != 0 {
                        self.changeEditPage(page);
                    } else {
                        self.moveTextCursor(vertical, horizontal);
                    }
                }
                2 => {
                    if ((self.u32(data::buttonsPressed) & 8192) != 0)
                        && (0 < (self.u16(self.i32(data::editLength)) as i32))
                    {
                        first = if self.i32(data::selectionStart)
                            < (self.u16(data::editCursor) as i32)
                        {
                            self.i32(data::selectionStart)
                        } else {
                            self.u16(data::editCursor) as i32
                        };
                        end = if self.i32(data::selectionStart)
                            > (self.u16(data::editCursor) as i32)
                        {
                            self.i32(data::selectionStart)
                        } else {
                            self.u16(data::editCursor) as i32
                        };
                        if first == (self.u16(self.i32(data::editLength)) as i32) {
                            first = first.wrapping_sub(1);
                        }
                        if end == (self.u16(self.i32(data::editLength)) as i32) {
                            end = end.wrapping_sub(1);
                        }
                        self.put_i32(data::clipboardLength, (end - first) + 1);
                        i = 0;
                        'cycle7: while i < self.i32(data::clipboardLength) {
                            self.put_u16(
                                data::clipboard + i * 2,
                                self.u16(self.i32(data::editText) + (first + i) * 2),
                            );
                            i = i.wrapping_add(1);
                        }
                        if self.i32(data::keyboardPage) == 13 {
                            i = 0;
                            'cycle8: while i < ((self.u16(self.i32(data::editLength)) as i32) - end)
                            {
                                self.put_u16(
                                    self.i32(data::editText) + (first + i) * 2,
                                    self.u16(self.i32(data::editText) + ((end + 1) + i) * 2),
                                );
                                i = i.wrapping_add(1);
                            }
                            self.put_u16(data::editCursor, first as u16);
                            {
                                let place = self.i32(data::editLength);
                                self.put_u16(
                                    place,
                                    ((self.u16(place) as i32) - self.i32(data::clipboardLength))
                                        as u16,
                                );
                            };
                            self.textPosition(
                                column,
                                data::preferredColumn,
                                self.i32(data::editText),
                                self.u16(data::editCursor),
                            );
                        }
                        self.put_i32(data::keyboardPage, 12);
                        self.put_i32(data::keyboardFocus, 3);
                        self.playSound(42, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(data::keyboardFocus, 1);
                        self.playSound(49, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 4096) != 0 {
                        break 'cases1;
                    } else if page != 0 {
                        self.changeEditPage(page);
                    } else {
                        self.moveTextCursor(vertical, horizontal);
                    }
                }
                3 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        if (self.u16(data::editLimit) as i32)
                            < ((self.u16(self.i32(data::editLength)) as i32)
                                + self.i32(data::clipboardLength))
                        {
                            self.put_i32(data::editDialog, 1);
                            break 'cases1;
                        }
                        i = (self.u16(self.i32(data::editLength)) as i32)
                            + (self.i32(data::clipboardLength) - 1);
                        'cycle9: while i
                            > ((self.u16(data::editCursor) as i32)
                                + (self.i32(data::clipboardLength) - 1))
                        {
                            self.put_u16(
                                self.i32(data::editText) + i * 2,
                                self.u16(
                                    self.i32(data::editText)
                                        + (i - self.i32(data::clipboardLength)) * 2,
                                ),
                            );
                            i = i.wrapping_sub(1);
                        }
                        i = 0;
                        'cycle10: while i < self.i32(data::clipboardLength) {
                            self.put_u16(
                                self.i32(data::editText)
                                    + ((self.u16(data::editCursor) as i32) + i) * 2,
                                self.u16(data::clipboard + i * 2),
                            );
                            i = i.wrapping_add(1);
                        }
                        {
                            let place = data::editCursor;
                            self.put_u16(
                                place,
                                ((self.u16(place) as i32) + self.i32(data::clipboardLength)) as u16,
                            );
                        };
                        {
                            let place = self.i32(data::editLength);
                            self.put_u16(
                                place,
                                ((self.u16(place) as i32) + self.i32(data::clipboardLength)) as u16,
                            );
                        };
                        self.textPosition(
                            column,
                            data::preferredColumn,
                            self.i32(data::editText),
                            self.u16(data::editCursor),
                        );
                        self.playSound(42, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        break 'cases1;
                    } else if (self.u32(data::buttonsPressed) & 4096) != 0 {
                        break 'cases1;
                    } else if page != 0 {
                        self.changeEditPage(page);
                    } else {
                        self.moveTextCursor(vertical, horizontal);
                    }
                }
                4 => {
                    if (self.u32(data::buttonsRepeated) & ((8192 | 0x8000) as u32)) != 0 {
                        list = data::candidates;
                        at = self.i32(data::candidateIndex);
                        if !(self.i8((list + at * 4) + field::Candidate_strokes) != 0) {
                            if (self.u16(data::editLimit) as i32)
                                < ((self.u16(self.i32(data::editLength)) as i32) + 1)
                            {
                                self.put_i32(data::editDialog, 1);
                                break 'cases1;
                            }
                            i = self.u16(self.i32(data::editLength)) as i32;
                            'cycle11: while i > (self.u16(data::editCursor) as i32) {
                                self.put_u16(
                                    self.i32(data::editText) + i * 2,
                                    self.u16(self.i32(data::editText) + (i - 1) * 2),
                                );
                                i = i.wrapping_sub(1);
                            }
                            self.put_u16(
                                self.i32(data::editText) + (self.u16(data::editCursor) as i32) * 2,
                                self.u16((list + at * 4) + field::Candidate_glyph),
                            );
                            self.put_u16(
                                data::editCursor,
                                self.u16(data::editCursor).wrapping_add(1),
                            );
                            {
                                let place = self.i32(data::editLength);
                                self.put_u16(place, self.u16(place).wrapping_add(1));
                            };
                            self.put_i32(data::readingLength, 0);
                            self.findKanji(0, 0);
                            self.put_i32(data::keyboardFocus, 0);
                            self.playSound(42, 4095, 4095);
                        }
                    } else if (self.u32(data::buttonsRepeated) & 4096) != 0 {
                        self.put_i32(data::keyboardFocus, 0);
                        self.playSound(10, 4095, 4095);
                    } else if (horizontal != 0) || (vertical != 0) {
                        last = self.i32(data::candidateCount) - 1;
                        if ((self.u32(data::buttonsPressed) & ((16 | 32) as u32)) != 0)
                            && !(self.i32(data::candidateIndex) != 0)
                        {
                            self.put_i32(data::candidateIndex, last);
                        } else if ((self.u32(data::buttonsPressed) & ((64 | 128) as u32)) != 0)
                            && (self.i32(data::candidateIndex) == last)
                        {
                            self.put_i32(data::candidateIndex, 0);
                        } else {
                            self.put_i32(
                                data::candidateIndex,
                                if ((self.i32(data::candidateIndex) + vertical) - (4 * horizontal))
                                    < 0
                                {
                                    0
                                } else if ((self.i32(data::candidateIndex) + vertical)
                                    - (4 * horizontal))
                                    > last
                                {
                                    last
                                } else {
                                    (self.i32(data::candidateIndex) + vertical) - (4 * horizontal)
                                },
                            );
                        }
                        self.playSound(21, 4095, 4095);
                    }
                }
                5 => {
                    self.textPosition(
                        column,
                        data::preferredColumn,
                        self.i32(data::editText),
                        self.u16(data::editCursor),
                    );
                    self.put_i32(data::keyboardFocus, 6);
                }
                6 => {
                    if (self.u32(data::buttonsRepeated) & ((4096 | 8192) as u32)) != 0 {
                        self.put_i32(data::keyboardFocus, 0);
                        self.playSound(10, 4095, 4095);
                    } else if ((self.u32(data::buttonsRepeated) & 0x8000) != 0)
                        && (self.u32(data::editMode) <= 1)
                    {
                        if (self.u16(data::editLimit) as i32)
                            < ((self.u16(self.i32(data::editLength)) as i32) + 1)
                        {
                            self.put_i32(data::editDialog, 1);
                            break 'cases1;
                        }
                        self.enterKeyboardKey(
                            self.i32(data::editText),
                            self.i32(data::editLength),
                            data::editCursor,
                            0,
                            4,
                            0,
                        );
                        self.textPosition(
                            column,
                            data::preferredColumn,
                            self.i32(data::editText),
                            self.u16(data::editCursor),
                        );
                        self.playSound(42, 4095, 4095);
                    } else if (self.u32(data::buttonsRepeated) & 0x4000) != 0 {
                        if self.u16(self.i32(data::editLength)) != 0 {
                            if (self.u16(self.i32(data::editLength)) as i32)
                                == (self.u16(data::editCursor) as i32)
                            {
                                self.put_u16(
                                    data::editCursor,
                                    self.u16(data::editCursor).wrapping_sub(1),
                                );
                                {
                                    let place = self.i32(data::editLength);
                                    self.put_u16(place, self.u16(place).wrapping_sub(1));
                                };
                                self.put_u16(
                                    self.i32(data::editText)
                                        + (self.u16(self.i32(data::editLength)) as i32) * 2,
                                    0,
                                );
                            } else {
                                i = self.u16(data::editCursor) as i32;
                                'cycle12: while i
                                    < ((self.u16(self.i32(data::editLength)) as i32) - 1)
                                {
                                    self.put_u16(
                                        self.i32(data::editText) + i * 2,
                                        self.u16(self.i32(data::editText) + (i + 1) * 2),
                                    );
                                    i = i.wrapping_add(1);
                                }
                                {
                                    let place = self.i32(data::editLength);
                                    self.put_u16(place, self.u16(place).wrapping_sub(1));
                                };
                                self.put_u16(
                                    self.i32(data::editText)
                                        + (self.u16(self.i32(data::editLength)) as i32) * 2,
                                    0,
                                );
                            }
                        }
                        self.textPosition(
                            column,
                            data::preferredColumn,
                            self.i32(data::editText),
                            self.u16(data::editCursor),
                        );
                        self.playSound(49, 4095, 4095);
                    } else {
                        self.moveTextCursor(vertical, horizontal);
                    }
                }
                _ => {}
            }
        }
        self.put_u16(
            data::editCursor,
            (if (self.u16(data::editCursor) as i32) < 0 {
                0
            } else if (self.u16(data::editCursor) as i32)
                > (if (self.u16(self.i32(data::editLength)) as i32)
                    < ((self.u16(data::editLimit) as i32) - 1)
                {
                    self.u16(self.i32(data::editLength)) as i32
                } else {
                    (self.u16(data::editLimit) as i32) - 1
                })
            {
                if (self.u16(self.i32(data::editLength)) as i32)
                    < ((self.u16(data::editLimit) as i32) - 1)
                {
                    self.u16(self.i32(data::editLength)) as i32
                } else {
                    (self.u16(data::editLimit) as i32) - 1
                }
            } else {
                self.u16(data::editCursor) as i32
            }) as u16,
        );
        self.drawKeyboard(repeat);
        self.restoreFontDefaults();
        if (self.u32(data::buttonsPressed) & 8) != 0 {
            self.resetRepeatRate(0);
            self.playSound(22, 4095, 4095);
            return 1;
        }
        0
    }
}
