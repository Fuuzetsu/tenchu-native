use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn countTextLines(&self, text: i32, count: u16) -> i32 {
        let mut lines: i32 = 1;
        let mut column: i32 = 1;
        let mut i: i32 = 0;
        'cycle1: while i < (count as i32) {
            if ((self.u16(text + i * 2) as i32) == 598) || (column == 12) {
                lines = lines.wrapping_add(1);
                column = 0;
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = column;
                    column = prior_value.wrapping_add(1);
                }
            };
        }
        lines
    }
    pub(crate) fn textOffset(&self, text: i32, length: u16, mut line: i32, mut column: i32) -> i32 {
        let mut i: i32 = 0;
        let mut offset: i32 = 0;
        let mut pos: i32 = 1;
        if line < 0 {
            return 0;
        }
        i = 0;
        'cycle1: while (i < (length as i32)) && (line > 0) {
            offset = offset.wrapping_add(1);
            if ((self.u16(text + i * 2) as i32) == 598) || (pos == 12) {
                line = line.wrapping_sub(1);
                pos = 0;
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = pos;
                    pos = prior_value.wrapping_add(1);
                }
            };
        }
        'cycle2: while (i < (length as i32)) && (column > 0) {
            if (self.u16(text + i * 2) as i32) == 598 {
                break 'cycle2;
            }
            offset = offset.wrapping_add(1);
            i = i.wrapping_add(1);
            column = column.wrapping_sub(1);
        }
        offset
    }
    pub(crate) fn commitReading(&self) {
        let mut i: i32 = 0;
        if self.i32(data::readingLength) != 0 {
            i = (self.u16(self.i32(data::editLength)) as i32) + (self.i32(data::readingLength) - 1);
            'cycle1: while i
                > ((self.u16(data::editCursor) as i32) + (self.i32(data::readingLength) - 1))
            {
                self.put_u16(
                    self.i32(data::editText) + i * 2,
                    self.u16(self.i32(data::editText) + (i - self.i32(data::readingLength)) * 2),
                );
                i = i.wrapping_sub(1);
            }
            i = 0;
            'cycle2: while i < self.i32(data::readingLength) {
                self.put_u16(
                    self.i32(data::editText) + ((self.u16(data::editCursor) as i32) + i) * 2,
                    self.u16(data::readingBuffer + i * 2),
                );
                i = i.wrapping_add(1);
            }
            {
                let place = data::editCursor;
                self.put_u16(
                    place,
                    ((self.u16(place) as i32) + self.i32(data::readingLength)) as u16,
                );
            };
            {
                let place = self.i32(data::editLength);
                self.put_u16(
                    place,
                    ((self.u16(place) as i32) + self.i32(data::readingLength)) as u16,
                );
            };
            self.put_i32(data::readingLength, 0);
            self.findKanji(0, 0);
        }
    }
    pub(crate) fn textPosition(&self, line: i32, column: i32, text: i32, cursor: u16) {
        let mut i: i32 = 0;
        self.put_i32(line, 0);
        self.put_i32(column, 1);
        i = 0;
        'cycle1: while i < (cursor as i32) {
            if ((self.u16(text + i * 2) as i32) == 598) || (self.i32(column) == 12) {
                self.put_i32(line, self.i32(line).wrapping_add(1));
                self.put_i32(column, 0);
            }
            {
                i = i.wrapping_add(1);
                {
                    let place = column;
                    self.put_i32(place, self.i32(place).wrapping_add(1));
                }
            };
        }
        self.put_i32(column, self.i32(column).wrapping_sub(1));
    }
    pub(crate) fn moveTextCursor(&self, vertical: i32, horizontal: i32) {
        let locals = self.locals(32);
        let mut last: i32 = 0;
        let line = locals.at(0);
        let column = locals.at(16);
        last = if (self.u16(self.i32(data::editLength)) as i32)
            < ((self.u16(data::editLimit) as i32) - 1)
        {
            self.u16(self.i32(data::editLength)) as i32
        } else {
            (self.u16(data::editLimit) as i32) - 1
        };
        if !(self.u32(data::editMode) != 0) {
            if ((self.u32(data::buttonsPressed) & ((16 | 32) as u32)) != 0)
                && ((self.u16(data::editCursor) as i32) == 0)
            {
                self.put_u16(data::editCursor, last as u16);
                self.textPosition(
                    line,
                    data::preferredColumn,
                    self.i32(data::editText),
                    self.u16(data::editCursor),
                );
            } else if ((self.u32(data::buttonsPressed) & ((64 | 128) as u32)) != 0)
                && ((self.u16(data::editCursor) as i32) == last)
            {
                self.put_u16(data::editCursor, 0);
                self.put_i32(data::preferredColumn, 0);
            } else {
                self.put_u16(
                    data::editCursor,
                    (if ((self.u16(data::editCursor) as i32) + vertical) < 0 {
                        0
                    } else if ((self.u16(data::editCursor) as i32) + vertical) > last {
                        last
                    } else {
                        (self.u16(data::editCursor) as i32) + vertical
                    }) as u16,
                );
                self.textPosition(
                    line,
                    column,
                    self.i32(data::editText),
                    self.u16(data::editCursor),
                );
                if vertical != 0 {
                    self.put_i32(data::preferredColumn, self.i32(column));
                }
                self.put_u16(
                    data::editCursor,
                    self.textOffset(
                        self.i32(data::editText),
                        last as u16,
                        self.i32(line) - horizontal,
                        self.i32(data::preferredColumn),
                    ) as u16,
                );
                self.textPosition(
                    line,
                    column,
                    self.i32(data::editText),
                    self.u16(data::editCursor),
                );
                if !(self.u16(data::editCursor) != 0) {
                    self.put_i32(data::preferredColumn, 0);
                } else if ((self.u16(data::editCursor) as i32) == last)
                    && (self.i32(data::preferredColumn) < self.i32(column))
                {
                    self.put_i32(data::preferredColumn, self.i32(column));
                }
            }
        } else if ((self.u32(data::buttonsPressed) & ((16 | 128) as u32)) != 0)
            && ((self.u16(data::editCursor) as i32) == 0)
        {
            self.put_u16(data::editCursor, last as u16);
            self.textPosition(
                line,
                data::preferredColumn,
                self.i32(data::editText),
                self.u16(data::editCursor),
            );
        } else if ((self.u32(data::buttonsPressed) & ((32 | 64) as u32)) != 0)
            && ((self.u16(data::editCursor) as i32) == last)
        {
            self.put_u16(data::editCursor, 0);
            self.put_i32(data::preferredColumn, 0);
        } else {
            self.put_u16(
                data::editCursor,
                (if ((self.u16(data::editCursor) as i32) + horizontal) < 0 {
                    0
                } else if ((self.u16(data::editCursor) as i32) + horizontal) > last {
                    last
                } else {
                    (self.u16(data::editCursor) as i32) + horizontal
                }) as u16,
            );
            self.textPosition(
                line,
                column,
                self.i32(data::editText),
                self.u16(data::editCursor),
            );
            if horizontal != 0 {
                self.put_i32(data::preferredColumn, self.i32(column));
            }
            self.put_u16(
                data::editCursor,
                self.textOffset(
                    self.i32(data::editText),
                    last as u16,
                    self.i32(line) + vertical,
                    self.i32(data::preferredColumn),
                ) as u16,
            );
            self.textPosition(
                line,
                column,
                self.i32(data::editText),
                self.u16(data::editCursor),
            );
            if !(self.u16(data::editCursor) != 0) {
                self.put_i32(data::preferredColumn, 0);
            } else if ((self.u16(data::editCursor) as i32) == last)
                && (self.i32(data::preferredColumn) < self.i32(column))
            {
                self.put_i32(data::preferredColumn, self.i32(column));
            }
        }
        if (horizontal != 0) || (vertical != 0) {
            self.playSound(21, 4095, 4095);
        }
    }
}
