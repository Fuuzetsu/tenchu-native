use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startKeyboard(&self, text: i32, length: i32, limit: u16, mode: i32) {
        self.put_i32(data::editText, text);
        self.put_i32(data::editLength, length);
        self.put_u16(data::editLimit, limit);
        self.put_u16(data::editCursor, 0);
        self.put_u32(data::editMode, mode as u32);
        self.put_i32(data::editDialog, 0);
        self.put_i32(data::keyboardHelp, 0);
        self.put_i32(data::keyboardHelpScroll, 0);
        self.put_i32(data::readingLength, 0);
        self.put_i32(data::keyboardFocus, 0);
        let japanese = self.language == crate::Language::Japanese;
        self.put_i32(data::keyboardPage, if japanese { 0 } else { 2 });
        self.put_i32(data::keyboardReserved9C, 0);
        self.put_i32(
            data::keyboardColumn,
            if japanese {
                self.i32(data::keyboardColumns) - 1
            } else {
                0
            },
        );
        self.put_i32(data::keyboardRow, 0);
        self.put_i32(data::keyboardReservedBC, 0);
        self.put_i32(data::keyboardReservedB8, 0);
        self.put_i32(data::keyboardReservedB4, 0);
        self.put_i32(data::candidateIndex, 0);
        self.put_i32(data::preferredColumn, 0);
        self.put_i32(data::keyboardFrame, 0);
        self.put_i32(data::clipboardLength, 0);
        self.put_i32(data::selectionStart, 0);
        self.findKanji(0, 0);
    }
    pub(crate) fn drawKeyboardHeading(&self) {
        let mut u: i32 = 0;
        let mut v: i32 = 0;
        match self.u32(data::editMode) {
            0 => {
                u = 128;
                v = 0;
            }
            1 => {
                u = 0;
                v = 64;
            }
            2 => {
                u = 128;
                v = 96;
            }
            3 => {
                u = 128;
                v = 64;
            }
            4 => {
                u = 128;
                v = 32;
            }
            5 => {
                u = 0;
                v = 32;
            }
            6 => {
                u = 0;
                v = 0;
            }
            _ => {}
        }
        self.drawSpriteUV(
            data::keyboardHeading,
            (u as u16) as u32,
            (v as u16) as u32,
            0,
        );
    }
    pub(crate) fn enterKeyboardKey(
        &self,
        text: i32,
        length: i32,
        cursor: i32,
        column: i32,
        row: i32,
        page: i32,
    ) -> i32 {
        let mut key: u16 = 0;
        let mut base: u16 = 0;
        let mut i: i32 = 0;
        match page {
            0 => key = self.u16((data::hiraganaKeys + row * 28) + column * 2),
            1 => key = self.u16((data::katakanaKeys + row * 28) + column * 2),
            2 => key = self.u16((data::latinKeys + row * 26) + column * 2),
            3 => key = self.u16((data::punctuationKeys + row * 26) + column * 2),
            4 => key = self.u16((data::symbolKeys + row * 26) + column * 2),
            5 => key = self.u16((data::alphabetKeys + row * 26) + column * 2),
            _ => {
                return 0;
            }
        }
        match self.u32(data::editMode) {
            2 | 3 | 4 | 5 | 6 => {
                if (key as i32) == 598 {
                    return 0;
                }
            }
            _ => {}
        }
        if ((key as i32) == 10) && (page != 3) {
            if self.u16(cursor) != 0 {
                base = self.u16(text + ((self.u16(cursor) as i32) - 1) * 2);
                if page == 1 {
                    base = ((base as i32) - 83) as u16;
                }
                match base as i32 {
                    219 | 221 | 223 | 225 | 227 | 229 | 231 | 233 | 235 | 237 | 239 | 241 | 244
                    | 246 | 248 | 255 | 258 | 261 | 264 | 267 => {
                        {
                            let place = text + ((self.u16(cursor) as i32) - 1) * 2;
                            self.put_u16(place, self.u16(place).wrapping_add(1));
                        };
                    }
                    _ => {}
                }
            }
            return 0;
        }
        if ((key as i32) == 11) && (page != 3) {
            if self.u16(cursor) != 0 {
                base = self.u16(text + ((self.u16(cursor) as i32) - 1) * 2);
                if page == 1 {
                    base = ((base as i32) - 83) as u16;
                }
                match base as i32 {
                    255 | 258 | 261 | 264 | 267 => {
                        {
                            let place = text + ((self.u16(cursor) as i32) - 1) * 2;
                            self.put_u16(place, ((self.u16(place) as i32) + 2) as u16);
                        };
                    }
                    _ => {}
                }
            }
            return 0;
        }
        i = self.u16(length) as i32;
        'cycle5: while i > (self.u16(cursor) as i32) {
            self.put_u16(text + i * 2, self.u16(text + (i - 1) * 2));
            i = i.wrapping_sub(1);
        }
        self.put_u16(text + (self.u16(cursor) as i32) * 2, key);
        self.put_u16(cursor, self.u16(cursor).wrapping_add(1));
        self.put_u16(length, self.u16(length).wrapping_add(1));
        1
    }
}
