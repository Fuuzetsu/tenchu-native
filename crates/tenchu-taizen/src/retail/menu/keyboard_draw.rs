use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn clipText(&self, left: i32, top: i32, right: i32, bottom: i32) {
        self.sceGuDepthFunc(1);
        self.setDepthMode(1, 1);
        self.drawRectangle(left as i16, top as i16, 1, right as i16, bottom as i16, 0);
        self.sceGuDepthFunc(4);
        self.setDepthMode(1, 0);
    }
    pub(crate) fn drawPageArrows(&self, y: i32) {
        self.drawSprite(
            (-self.f32(data::keyboardArrow)) as i16,
            y as i16,
            0,
            16,
            32,
            96,
            224,
            16,
            32,
            0xffffffff,
        );
        self.drawSprite(
            (240.0f32 + self.f32(data::keyboardArrow)) as i16,
            y as i16,
            0,
            16,
            32,
            112,
            224,
            16,
            32,
            0xffffffff,
        );
    }
    pub(crate) fn drawKeyboard(&self, repeat: i32) {
        let locals = self.locals(48);
        let line = locals.at(0);
        let column = locals.at(16);
        let mut baseX: i32 = 0;
        let mut baseY: i32 = 0;
        let mut i: i32 = 0;
        let mut first: i32 = 0;
        let mut last: i32 = 0;
        let mut count: i32 = 0;
        let strokes = locals.at(32);
        let mut offset: f32 = 0.0f32;
        let mut glyph: i32 = 0;
        let mut list: i32 = 0;
        let mut j: i32 = 0;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut x2: i32 = 0;
        let mut y2: i32 = 0;
        let mut x3: i32 = 0;
        let mut y3: i32 = 0;
        let mut word: i32 = 0;
        let mut x4: i32 = 0;
        let mut y4: i32 = 0;
        let mut shift: i32 = 0;
        let mut x5: i32 = 0;
        let mut y5: i32 = 0;
        let mut x6: i32 = 0;
        let mut y6: i32 = 0;
        self.put_i32(
            data::keyboardPulse,
            if (self.i32(data::keyboardPulse) + 12) < 0 {
                511
            } else if (self.i32(data::keyboardPulse) + 12) > 511 {
                0
            } else {
                self.i32(data::keyboardPulse) + 12
            },
        );
        if self.i32(data::keyboardPulse) >= 256 {
            self.put_i32(data::keyboardAlpha, -1 - self.i32(data::keyboardPulse));
        } else {
            self.put_i32(data::keyboardAlpha, self.i32(data::keyboardPulse));
        }
        self.put_f32(
            data::keyboardArrow,
            if (0.25f32 + self.f32(data::keyboardArrow)) < 0.0f32 {
                4.0f32
            } else if (0.25f32 + self.f32(data::keyboardArrow)) > 4.0f32 {
                0.0f32
            } else {
                0.25f32 + self.f32(data::keyboardArrow)
            },
        );
        self.setDepthMode(1, 1);
        self.drawRectangle(0, 0, 0, 480, 272, 0xff000000);
        self.drawSpriteList(data::keyboardBackground, 0, 13, 0);
        self.drawKeyboardHeading();
        match self.u32(data::editMode) {
            0 => {
                self.drawSpriteList(data::keyboardLabels, 0, 11, 0);
            }
            1 => {
                self.drawSpriteList(data::keyboardLabels, 19, 30, 0);
            }
            2 | 3 | 4 | 5 | 6 => {
                self.drawSpriteList(data::keyboardLabels, 38, 46, 0);
            }
            _ => {}
        }
        self.put_i32(data::fontWidth, 16);
        self.put_i32(data::fontHeight, 16);
        self.put_u32(data::fontColor, 0xffffffff);
        if self.i32(data::keyboardPage) < 6 {
            if (self.i32(data::keyboardPage) as u32) < 2 {
                baseX = 16;
                baseY = 98;
            } else {
                baseX = 24;
                baseY = 16;
            }
            if (self.i32(data::keyboardPage) as u32) < 2 {
                self.drawPageArrows(24);
                self.drawSpriteList(data::keyboardControls, 2, 21, 0);
            } else {
                self.drawSpriteList(data::keyboardControls, 37, 45, 0);
            }
            if self.i32(data::keyboardFocus) == 0 {
                x = baseX + (16 * self.i32(data::keyboardColumn));
                y = baseY + (16 * self.i32(data::keyboardRow));
                if (self.i32(data::keyboardRow) >= 5) && ((self.i32(data::keyboardPage) as u32) < 2)
                {
                    y = y + 8;
                }
                self.drawSpriteAt(data::keyCursor, x as i16, y as i16, 32);
                if (self.i32(data::keyboardPage) as u32) < 2 {
                    i = 29;
                    'cycle2: while i < (29 + 8) {
                        self.drawGradientSprite(
                            data::keyboardControls + i * 48,
                            (self.i32(data::keyboardAlpha) as u32).wrapping_shl(24) | 0xffffff,
                            0,
                        );
                        i = i.wrapping_add(1);
                    }
                } else {
                    i = 45;
                    'cycle3: while i < (45 + 8) {
                        self.drawGradientSprite(
                            data::keyboardControls + i * 48,
                            (self.i32(data::keyboardAlpha) as u32).wrapping_shl(24) | 0xffffff,
                            0,
                        );
                        i = i.wrapping_add(1);
                    }
                }
            }
            self.put_i32(column, 0);
            'cycle4: while self.i32(column)
                < self.i32(data::keyboardRows + self.i32(data::keyboardPage) * 4)
            {
                x2 = baseX;
                y2 = baseY + (16 * self.i32(column));
                match self.i32(data::keyboardPage) {
                    0 => glyph = data::hiraganaKeys + self.i32(column) * 28,
                    1 => glyph = data::katakanaKeys + self.i32(column) * 28,
                    2 => glyph = data::latinKeys + self.i32(column) * 26,
                    3 => glyph = data::punctuationKeys + self.i32(column) * 26,
                    4 => glyph = data::symbolKeys + self.i32(column) * 26,
                    5 => glyph = data::alphabetKeys + self.i32(column) * 26,
                    _ => {}
                }
                self.put_i32(line, 0);
                'cycle6: while self.i32(line)
                    < self.i32(data::keyboardColumns + self.i32(data::keyboardPage) * 4)
                {
                    self.drawText(
                        x2 as f32,
                        y2 as f32,
                        {
                            let prior_value = glyph;
                            glyph = prior_value.wrapping_add(2);
                            prior_value
                        },
                        1,
                        0,
                        1,
                    );
                    {
                        self.put_i32(line, self.i32(line).wrapping_add(1));
                        x2 = x2 + 16;
                    };
                }
                self.put_i32(column, self.i32(column).wrapping_add(1));
            }
        } else if self.i32(data::keyboardPage) < 11 {
            baseX = 20;
            baseY = 14;
            self.put_i32(line, self.i32(data::keyboardFrame) / 2);
            self.put_i32(
                data::firstWordColumn,
                if self.i32(data::firstWordColumn) < 0 {
                    0
                } else if self.i32(data::firstWordColumn)
                    > (self.i32(data::keyboardColumns + self.i32(data::keyboardPage) * 4) - 11)
                {
                    self.i32(data::keyboardColumns + self.i32(data::keyboardPage) * 4) - 11
                } else {
                    self.i32(data::firstWordColumn)
                },
            );
            if self.i32(data::keyboardColumn) < self.i32(data::firstWordColumn) {
                self.put_i32(data::firstWordColumn, self.i32(data::keyboardColumn));
                self.put_f32(data::wordSlide, repeat as f32);
            } else if (self.i32(data::keyboardColumn) - self.i32(data::firstWordColumn)) >= 11 {
                self.put_i32(data::firstWordColumn, self.i32(data::keyboardColumn) - 10);
                self.put_f32(data::wordSlide, (-repeat) as f32);
            }
            baseX = baseX - (20 * self.i32(data::firstWordColumn));
            self.drawPageArrows(28);
            self.drawSpriteList(data::keyboardControls, 55, 66, 0);
            if self.i32(data::keyboardFocus) == 0 {
                self.put_i32(line, baseX + (self.i32(data::keyboardColumn) * 20));
                self.put_i32(column, baseY + (self.i32(data::keyboardRow) * 84));
                self.drawSpriteAt(
                    data::readingCursor,
                    self.i32(line) as i16,
                    self.i32(column) as i16,
                    32,
                );
                self.drawReadingScroll(
                    data::readingBar,
                    self.i32(data::keyboardColumns + self.i32(data::keyboardPage) * 4),
                    11,
                    (self.i32(data::keyboardColumns + self.i32(data::keyboardPage) * 4) - 11)
                        - self.i32(data::firstWordColumn),
                );
                i = 66;
                'cycle7: while i < (66 + 8) {
                    self.drawGradientSprite(
                        data::keyboardControls + i * 48,
                        (self.i32(data::keyboardAlpha) as u32).wrapping_shl(24) | 0xffffff,
                        0,
                    );
                    i = i.wrapping_add(1);
                }
            }
            self.clipText(20, 14, 236, 178);
            self.put_i32(column, 0);
            'cycle8: while self.i32(column)
                < self.i32(data::keyboardRows + self.i32(data::keyboardPage) * 4)
            {
                x3 = baseX;
                y3 = baseY + (self.i32(column) * 84);
                self.put_i32(line, 0);
                'cycle9: while self.i32(line)
                    < self.i32(data::keyboardColumns + self.i32(data::keyboardPage) * 4)
                {
                    word = self.keyboardWord(
                        self.i32(data::keyboardPage),
                        self.i32(column),
                        self.i32(line),
                    );
                    self.drawText(x3 as f32, y3 as f32, word, 5, 1, 0);
                    {
                        self.put_i32(line, self.i32(line).wrapping_add(1));
                        x3 = x3 + 20;
                    };
                }
                self.put_i32(column, self.i32(column).wrapping_add(1));
            }
            self.sceGuDepthFunc(5);
        }
        self.bindTexture(33);
        match self.i32(data::keyboardPage) {
            0 | 1 => {
                self.drawSprite(
                    0,
                    200,
                    0,
                    64,
                    24,
                    0,
                    (if self.i32(data::keyboardPage) == 0 {
                        128
                    } else {
                        0
                    }) as u16,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(
                    48,
                    200,
                    0,
                    64,
                    24,
                    0,
                    (24 + (if self.i32(data::keyboardPage) == 1 {
                        128
                    } else {
                        0
                    })) as u16,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(96, 200, 0, 64, 24, 0, 48, 64, 24, 0xffffffff);
                self.drawSprite(144, 200, 0, 64, 24, 0, 72, 64, 24, 0xffffffff);
                self.drawSprite(192, 200, 0, 64, 24, 0, 96, 64, 24, 0xffffffff);
            }
            2 | 3 | 4 | 5 => {
                self.drawSprite(0, 190, 0, 64, 24, 0, 0, 64, 24, 0x80ffffff);
                self.drawSprite(48, 190, 0, 64, 24, 0, 24, 64, 24, 0x80ffffff);
                self.drawSprite(96, 190, 0, 64, 24, 0, 176, 64, 24, 0x80ffffff);
                self.drawSprite(144, 190, 0, 64, 24, 0, 72, 64, 24, 0x80ffffff);
                self.drawSprite(192, 190, 0, 64, 24, 0, 96, 64, 24, 0x80ffffff);
                self.drawSprite(
                    24,
                    214,
                    0,
                    64,
                    24,
                    64,
                    (0 + (if self.i32(data::keyboardPage) == 2 {
                        128
                    } else {
                        0
                    })) as u16,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(
                    72,
                    214,
                    0,
                    64,
                    24,
                    64,
                    (24 + (if self.i32(data::keyboardPage) == 3 {
                        128
                    } else {
                        0
                    })) as u16,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(
                    120,
                    214,
                    0,
                    64,
                    24,
                    64,
                    (48 + (if self.i32(data::keyboardPage) == 4 {
                        128
                    } else {
                        0
                    })) as u16,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(
                    168,
                    214,
                    0,
                    64,
                    24,
                    64,
                    (72 + (if self.i32(data::keyboardPage) == 5 {
                        128
                    } else {
                        0
                    })) as u16,
                    64,
                    24,
                    0xffffffff,
                );
            }
            6 | 7 | 8 | 9 | 10 => {
                self.drawSprite(0, 190, 0, 64, 24, 0, 0, 64, 24, 0x80ffffff);
                self.drawSprite(48, 190, 0, 64, 24, 0, 24, 64, 24, 0x80ffffff);
                self.drawSprite(96, 190, 0, 64, 24, 0, 48, 64, 24, 0x80ffffff);
                self.drawSprite(144, 190, 0, 64, 24, 0, 200, 64, 24, 0x80ffffff);
                self.drawSprite(192, 190, 0, 64, 24, 0, 96, 64, 24, 0x80ffffff);
                self.drawSprite(
                    24,
                    214,
                    0,
                    64,
                    24,
                    128,
                    (0 + (if self.i32(data::keyboardPage) == 6 {
                        128
                    } else {
                        0
                    })) as u16,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(
                    64,
                    214,
                    0,
                    64,
                    24,
                    128,
                    (24 + (if self.i32(data::keyboardPage) == 7 {
                        128
                    } else {
                        0
                    })) as u16,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(
                    108,
                    214,
                    0,
                    64,
                    24,
                    128,
                    (48 + (if self.i32(data::keyboardPage) == 8 {
                        128
                    } else {
                        0
                    })) as u16,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(
                    152,
                    214,
                    0,
                    64,
                    24,
                    128,
                    (72 + (if self.i32(data::keyboardPage) == 9 {
                        128
                    } else {
                        0
                    })) as u16,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(
                    196,
                    214,
                    0,
                    64,
                    24,
                    128,
                    (96 + (if self.i32(data::keyboardPage) == 10 {
                        128
                    } else {
                        0
                    })) as u16,
                    64,
                    24,
                    0xffffffff,
                );
            }
            11 | 12 | 13 => {
                self.drawSprite(0, 190, 0, 64, 24, 0, 0, 64, 24, 0x80ffffff);
                self.drawSprite(48, 190, 0, 64, 24, 0, 24, 64, 24, 0x80ffffff);
                self.drawSprite(96, 190, 0, 64, 24, 0, 48, 64, 24, 0x80ffffff);
                self.drawSprite(144, 190, 0, 64, 24, 0, 72, 64, 24, 0x80ffffff);
                self.drawSprite(192, 190, 0, 64, 24, 0, 224, 64, 24, 0x80ffffff);
                self.drawSprite(
                    108,
                    214,
                    0,
                    64,
                    24,
                    192,
                    (0 + (if self.i32(data::keyboardPage) == 11 {
                        128
                    } else {
                        0
                    })) as u16,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(
                    152,
                    214,
                    0,
                    64,
                    24,
                    192,
                    (24 + (if self.i32(data::keyboardPage) == 12 {
                        128
                    } else {
                        0
                    })) as u16,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(
                    196,
                    214,
                    0,
                    64,
                    24,
                    192,
                    (48 + (if self.i32(data::keyboardPage) == 13 {
                        128
                    } else {
                        0
                    })) as u16,
                    64,
                    24,
                    0xffffffff,
                );
            }
            _ => {}
        }
        list = data::candidates;
        count = self.i32(data::candidateCount);
        baseX = 220;
        baseY = 14;
        self.put_i32(line, self.i32(data::candidateIndex) / 4);
        if self.i32(line) < self.i32(data::firstCandidateColumn) {
            self.put_i32(data::firstCandidateColumn, self.i32(line));
            self.put_f32(data::candidateSlide, repeat as f32);
        } else if (self.i32(line) - self.i32(data::firstCandidateColumn)) >= 11 {
            self.put_i32(data::firstCandidateColumn, self.i32(line) - 10);
            self.put_f32(data::candidateSlide, (-repeat) as f32);
        }
        if self.f32(data::candidateSlide) != 0.0f32 {
            if self.f32(data::candidateSlide) > 0.0f32 {
                {
                    let place = data::candidateSlide;
                    let prior_value = self.f32(place);
                    self.put_f32(place, prior_value - 1.0f32);
                };
            } else {
                {
                    let place = data::candidateSlide;
                    let prior_value = self.f32(place);
                    self.put_f32(place, prior_value + 1.0f32);
                };
            }
        }
        j = self.i32(data::firstCandidateColumn) * 4;
        if self.i32(data::keyboardFocus) == 4 {
            shift =
                (self.i32(data::firstCandidateColumn) - (self.i32(data::candidateIndex) / 4)) * 20;
            x4 = shift + baseX;
            y4 = baseY + ((self.i32(data::candidateIndex) % 4) * 16);
            self.drawSpriteAt(data::keyCursor, x4 as i16, y4 as i16, 32);
            self.drawReadingScroll(
                data::candidateBar,
                (count + 3) / 4,
                11,
                self.i32(data::firstCandidateColumn),
            );
            i = 21;
            'cycle11: while i < (21 + 8) {
                self.drawGradientSprite(
                    data::keyboardControls + i * 48,
                    (self.i32(data::keyboardAlpha) as u32).wrapping_shl(24) | 0xffffff,
                    0,
                );
                i = i.wrapping_add(1);
            }
        }
        self.clipText(20, 14, 236, 78);
        self.put_i32(line, 0);
        'cycle12: while self.i32(line) < 12 {
            self.put_i32(column, 0);
            'cycle13: while self.i32(column) < 4 {
                if j >= count {
                    break 'cycle13;
                }
                if self.i8((list + j * 4) + field::Candidate_strokes) != 0 {
                    self.put_i32(
                        strokes,
                        (self.i8((list + j * 4) + field::Candidate_strokes) as i32) + 599,
                    );
                    self.put_u32(data::fontColor, 0xff808080);
                    self.drawText(
                        (baseX - (self.i32(line) * 20)) as f32,
                        (baseY + (self.i32(column) * 16)) as f32,
                        strokes,
                        1,
                        0,
                        0,
                    );
                    j = j.wrapping_add(1);
                } else {
                    self.put_u32(data::fontColor, 0xffffffff);
                    self.drawText(
                        (baseX - (self.i32(line) * 20)) as f32,
                        (baseY + (self.i32(column) * 16)) as f32,
                        (list + j * 4) + field::Candidate_glyph,
                        1,
                        0,
                        0,
                    );
                    j = j.wrapping_add(1);
                }
                self.put_i32(column, self.i32(column).wrapping_add(1));
            }
            self.put_i32(line, self.i32(line).wrapping_add(1));
        }
        self.sceGuDepthFunc(5);
        match self.u32(data::editMode) {
            0 => {
                first = if self.i32(data::selectionStart) < (self.u16(data::editCursor) as i32) {
                    self.i32(data::selectionStart)
                } else {
                    self.u16(data::editCursor) as i32
                };
                last = if self.i32(data::selectionStart) > (self.u16(data::editCursor) as i32) {
                    self.i32(data::selectionStart)
                } else {
                    self.u16(data::editCursor) as i32
                };
                if first == (self.u16(self.i32(data::editLength)) as i32) {
                    first = first.wrapping_sub(1);
                }
                if last == (self.u16(self.i32(data::editLength)) as i32) {
                    last = last.wrapping_sub(1);
                }
                baseX = if 1 != 0 { 446 } else { 268 };
                baseY = if 1 != 0 { 36 } else { 43 };
                self.textPosition(
                    line,
                    column,
                    self.i32(data::editText),
                    self.u16(data::editCursor),
                );
                if self.i32(line) < self.i32(data::firstEditColumn) {
                    self.put_i32(data::firstEditColumn, self.i32(line));
                    self.put_f32(data::columnSlide, repeat as f32);
                } else if (self.i32(line) - self.i32(data::firstEditColumn)) >= 10 {
                    self.put_i32(data::firstEditColumn, self.i32(line) - (10 - 1));
                    self.put_f32(data::columnSlide, (-repeat) as f32);
                }
                offset = (self.i32(data::firstEditColumn) * 20) as f32;
                if self.f32(data::columnSlide) != 0.0f32 {
                    offset = offset + (20.0f32 * (self.f32(data::columnSlide) / (repeat as f32)));
                    if self.f32(data::columnSlide) > 0.0f32 {
                        {
                            let place = data::columnSlide;
                            let prior_value = self.f32(place);
                            self.put_f32(place, prior_value - 1.0f32);
                        };
                    } else {
                        {
                            let place = data::columnSlide;
                            let prior_value = self.f32(place);
                            self.put_f32(place, prior_value + 1.0f32);
                        };
                    }
                }
                self.textPosition(
                    line,
                    column,
                    self.i32(data::editText),
                    self.u16(data::editCursor),
                );
                x5 = baseX - ((self.i32(line) - self.i32(data::firstEditColumn)) * 20);
                y5 = baseY + (self.i32(column) * 16);
                self.drawSpriteAt(data::editCaret, x5 as i16, y5 as i16, 32);
                self.drawReadingScroll(
                    data::verticalTextBar,
                    self.countTextLines(
                        self.i32(data::editText),
                        self.u16(self.i32(data::editLength)),
                    ),
                    10,
                    self.i32(data::firstEditColumn),
                );
                if (self.i32(data::keyboardFocus) == 6)
                    || ((self.i32(data::keyboardFocus) as u32).wrapping_sub(1) < 3)
                {
                    i = 11;
                    'cycle15: while i < (11 + 8) {
                        self.drawGradientSprite(
                            data::keyboardLabels + i * 48,
                            (self.i32(data::keyboardAlpha) as u32).wrapping_shl(24) | 0xffffff,
                            0,
                        );
                        i = i.wrapping_add(1);
                    }
                }
                self.clipText(266, 36, 462, 228);
                self.put_u32(data::fontColor, 0xffffffff);
                i = 0;
                self.put_i32(line, 0);
                self.put_i32(column, 0);
                'cycle16: while i < (self.u16(data::editCursor) as i32) {
                    if self.i32(data::keyboardFocus) == 2 {
                        if (first <= i) && (i <= last) {
                            self.put_u32(data::fontColor, 0xff00ff00);
                        } else {
                            self.put_u32(data::fontColor, 0xffffffff);
                        }
                    }
                    if -20.0f32 < (((self.i32(line) * 20) as f32) - offset) {
                        self.drawText(
                            offset + ((baseX - (self.i32(line) * 20)) as f32),
                            (baseY + (self.i32(column) * 16)) as f32,
                            self.i32(data::editText) + i * 2,
                            1,
                            0,
                            1,
                        );
                    }
                    if ((self.u16(self.i32(data::editText) + i * 2) as i32) == 598)
                        || (self.i32(column) == (12 - 1))
                    {
                        self.put_i32(line, self.i32(line).wrapping_add(1));
                        self.put_i32(column, 0);
                    } else {
                        self.put_i32(column, self.i32(column).wrapping_add(1));
                    }
                    i = i.wrapping_add(1);
                }
                self.put_u32(data::fontColor, 0xffffff80);
                j = 0;
                'cycle17: while j < self.i32(data::readingLength) {
                    self.drawText(
                        offset + ((baseX - (self.i32(line) * 20)) as f32),
                        (baseY + (self.i32(column) * 16)) as f32,
                        data::readingBuffer + j * 2,
                        1,
                        0,
                        1,
                    );
                    if self.i32(column) == (12 - 1) {
                        self.put_i32(line, self.i32(line).wrapping_add(1));
                        self.put_i32(column, 0);
                    } else {
                        self.put_i32(column, self.i32(column).wrapping_add(1));
                    }
                    j = j.wrapping_add(1);
                }
                self.put_u32(data::fontColor, 0xffffffff);
                'cycle18: while i < (self.u16(self.i32(data::editLength)) as i32) {
                    if self.i32(data::keyboardFocus) == 2 {
                        if (first <= i) && (i <= last) {
                            self.put_u32(data::fontColor, 0xff00ff00);
                        } else {
                            self.put_u32(data::fontColor, 0xffffffff);
                        }
                    }
                    if (((self.i32(line) * 20) as f32) - offset) < ((10 * 20) as f32) {
                        self.drawText(
                            offset + ((baseX - (self.i32(line) * 20)) as f32),
                            (baseY + (self.i32(column) * 16)) as f32,
                            self.i32(data::editText) + i * 2,
                            1,
                            0,
                            1,
                        );
                    }
                    if ((self.u16(self.i32(data::editText) + i * 2) as i32) == 598)
                        || (self.i32(column) == (12 - 1))
                    {
                        self.put_i32(line, self.i32(line).wrapping_add(1));
                        self.put_i32(column, 0);
                    } else {
                        self.put_i32(column, self.i32(column).wrapping_add(1));
                    }
                    i = i.wrapping_add(1);
                }
                self.sceGuDepthFunc(5);
            }
            1 => {
                first = if self.i32(data::selectionStart) < (self.u16(data::editCursor) as i32) {
                    self.i32(data::selectionStart)
                } else {
                    self.u16(data::editCursor) as i32
                };
                last = if self.i32(data::selectionStart) > (self.u16(data::editCursor) as i32) {
                    self.i32(data::selectionStart)
                } else {
                    self.u16(data::editCursor) as i32
                };
                if first == (self.u16(self.i32(data::editLength)) as i32) {
                    first = first.wrapping_sub(1);
                }
                if last == (self.u16(self.i32(data::editLength)) as i32) {
                    last = last.wrapping_sub(1);
                }
                baseX = if 0 != 0 { 446 } else { 268 };
                baseY = if 0 != 0 { 36 } else { 43 };
                self.textPosition(
                    line,
                    column,
                    self.i32(data::editText),
                    self.u16(data::editCursor),
                );
                if self.i32(line) < self.i32(data::firstEditRow) {
                    self.put_i32(data::firstEditRow, self.i32(line));
                    self.put_f32(data::rowSlide, repeat as f32);
                } else if (self.i32(line) - self.i32(data::firstEditRow)) >= 8 {
                    self.put_i32(data::firstEditRow, self.i32(line) - (8 - 1));
                    self.put_f32(data::rowSlide, (-repeat) as f32);
                }
                offset = (self.i32(data::firstEditRow) * 23) as f32;
                if self.f32(data::rowSlide) != 0.0f32 {
                    offset = offset + (23.0f32 * (self.f32(data::rowSlide) / (repeat as f32)));
                    if self.f32(data::rowSlide) > 0.0f32 {
                        {
                            let place = data::rowSlide;
                            let prior_value = self.f32(place);
                            self.put_f32(place, prior_value - 1.0f32);
                        };
                    } else {
                        {
                            let place = data::rowSlide;
                            let prior_value = self.f32(place);
                            self.put_f32(place, prior_value + 1.0f32);
                        };
                    }
                }
                self.textPosition(
                    line,
                    column,
                    self.i32(data::editText),
                    self.u16(data::editCursor),
                );
                x6 = baseX + (self.i32(column) * 16);
                y6 = baseY + ((self.i32(line) - self.i32(data::firstEditRow)) * 23);
                self.drawSpriteAt(data::editCaret, x6 as i16, y6 as i16, 32);
                self.drawLineScroll(
                    data::horizontalTextBar,
                    self.countTextLines(
                        self.i32(data::editText),
                        self.u16(self.i32(data::editLength)),
                    ),
                    8,
                    self.i32(data::firstEditRow),
                );
                if (self.i32(data::keyboardFocus) == 6)
                    || ((self.i32(data::keyboardFocus) as u32).wrapping_sub(1) < 3)
                {
                    i = 30;
                    'cycle19: while i < (30 + 8) {
                        self.drawGradientSprite(
                            data::keyboardLabels + i * 48,
                            (self.i32(data::keyboardAlpha) as u32).wrapping_shl(24) | 0xffffff,
                            0,
                        );
                        i = i.wrapping_add(1);
                    }
                }
                self.clipText(268, 43, 460, 220);
                self.put_u32(data::fontColor, 0xffffffff);
                i = 0;
                self.put_i32(line, 0);
                self.put_i32(column, 0);
                'cycle20: while i < (self.u16(data::editCursor) as i32) {
                    if self.i32(data::keyboardFocus) == 2 {
                        if (first <= i) && (i <= last) {
                            self.put_u32(data::fontColor, 0xff00ff00);
                        } else {
                            self.put_u32(data::fontColor, 0xffffffff);
                        }
                    }
                    if -23.0f32 < (((self.i32(line) * 23) as f32) - offset) {
                        self.drawText(
                            (baseX + (self.i32(column) * 16)) as f32,
                            ((baseY + (self.i32(line) * 23)) as f32) - offset,
                            self.i32(data::editText) + i * 2,
                            1,
                            0,
                            1,
                        );
                    }
                    if ((self.u16(self.i32(data::editText) + i * 2) as i32) == 598)
                        || (self.i32(column) == (12 - 1))
                    {
                        self.put_i32(line, self.i32(line).wrapping_add(1));
                        self.put_i32(column, 0);
                    } else {
                        self.put_i32(column, self.i32(column).wrapping_add(1));
                    }
                    i = i.wrapping_add(1);
                }
                self.put_u32(data::fontColor, 0xffffff80);
                j = 0;
                'cycle21: while j < self.i32(data::readingLength) {
                    self.drawText(
                        (baseX + (self.i32(column) * 16)) as f32,
                        ((baseY + (self.i32(line) * 23)) as f32) - offset,
                        data::readingBuffer + j * 2,
                        1,
                        0,
                        1,
                    );
                    if self.i32(column) == (12 - 1) {
                        self.put_i32(line, self.i32(line).wrapping_add(1));
                        self.put_i32(column, 0);
                    } else {
                        self.put_i32(column, self.i32(column).wrapping_add(1));
                    }
                    j = j.wrapping_add(1);
                }
                self.put_u32(data::fontColor, 0xffffffff);
                'cycle22: while i < (self.u16(self.i32(data::editLength)) as i32) {
                    if self.i32(data::keyboardFocus) == 2 {
                        if (first <= i) && (i <= last) {
                            self.put_u32(data::fontColor, 0xff00ff00);
                        } else {
                            self.put_u32(data::fontColor, 0xffffffff);
                        }
                    }
                    if (((self.i32(line) * 23) as f32) - offset) < ((8 * 23) as f32) {
                        self.drawText(
                            (baseX + (self.i32(column) * 16)) as f32,
                            ((baseY + (self.i32(line) * 23)) as f32) - offset,
                            self.i32(data::editText) + i * 2,
                            1,
                            0,
                            1,
                        );
                    }
                    if ((self.u16(self.i32(data::editText) + i * 2) as i32) == 598)
                        || (self.i32(column) == (12 - 1))
                    {
                        self.put_i32(line, self.i32(line).wrapping_add(1));
                        self.put_i32(column, 0);
                    } else {
                        self.put_i32(column, self.i32(column).wrapping_add(1));
                    }
                    i = i.wrapping_add(1);
                }
                self.sceGuDepthFunc(5);
            }
            2 | 3 | 4 | 5 | 6 => {
                first = if self.i32(data::selectionStart) < (self.u16(data::editCursor) as i32) {
                    self.i32(data::selectionStart)
                } else {
                    self.u16(data::editCursor) as i32
                };
                last = if self.i32(data::selectionStart) > (self.u16(data::editCursor) as i32) {
                    self.i32(data::selectionStart)
                } else {
                    self.u16(data::editCursor) as i32
                };
                if first == (self.u16(self.i32(data::editLength)) as i32) {
                    first = first.wrapping_sub(1);
                }
                if last == (self.u16(self.i32(data::editLength)) as i32) {
                    last = last.wrapping_sub(1);
                }
                baseX = 266;
                baseY = 124;
                self.drawSpriteAt(
                    data::editCaret,
                    (baseX + ((self.u16(data::editCursor) as i32) * 16)) as i16,
                    baseY as i16,
                    32,
                );
                if (self.i32(data::keyboardFocus) == 6)
                    || ((self.i32(data::keyboardFocus) as u32).wrapping_sub(1) < 3)
                {
                    i = 46;
                    'cycle23: while i < (46 + 8) {
                        self.drawGradientSprite(
                            data::keyboardLabels + i * 48,
                            (self.i32(data::keyboardAlpha) as u32).wrapping_shl(24) | 0xffffff,
                            0,
                        );
                        i = i.wrapping_add(1);
                    }
                }
                self.put_u32(data::fontColor, 0xffffffff);
                i = 0;
                self.put_i32(line, 0);
                self.put_i32(column, 0);
                'cycle24: while i < (self.u16(data::editCursor) as i32) {
                    if self.i32(data::keyboardFocus) == 2 {
                        if (first <= i) && (i <= last) {
                            self.put_u32(data::fontColor, 0xff00ff00);
                        } else {
                            self.put_u32(data::fontColor, 0xffffffff);
                        }
                    }
                    self.drawText(
                        (baseX + (self.i32(line) * 16)) as f32,
                        (baseY + (self.i32(column) * 23)) as f32,
                        self.i32(data::editText) + i * 2,
                        1,
                        0,
                        0,
                    );
                    {
                        i = i.wrapping_add(1);
                        {
                            let place = line;
                            self.put_i32(place, self.i32(place).wrapping_add(1));
                        }
                    };
                }
                self.put_u32(data::fontColor, 0xffffff80);
                j = 0;
                'cycle25: while j < self.i32(data::readingLength) {
                    if self.i32(line) == 12 {
                        self.put_i32(line, 0);
                        self.put_i32(column, 1);
                    }
                    self.drawText(
                        (baseX + (self.i32(line) * 16)) as f32,
                        (baseY + (self.i32(column) * 23)) as f32,
                        data::readingBuffer + j * 2,
                        1,
                        0,
                        0,
                    );
                    {
                        j = j.wrapping_add(1);
                        {
                            let place = line;
                            self.put_i32(place, self.i32(place).wrapping_add(1));
                        }
                    };
                }
                self.put_u32(data::fontColor, 0xffffffff);
                'cycle26: while i < (self.u16(self.i32(data::editLength)) as i32) {
                    if self.i32(line) == 12 {
                        self.put_i32(line, 0);
                        self.put_i32(column, self.i32(column).wrapping_add(1));
                    }
                    if self.i32(data::keyboardFocus) == 2 {
                        if (first <= i) && (i <= last) {
                            self.put_u32(data::fontColor, 0xff00ff00);
                        } else {
                            self.put_u32(data::fontColor, 0xffffffff);
                        }
                    }
                    self.drawText(
                        (baseX + (self.i32(line) * 16)) as f32,
                        (baseY + (self.i32(column) * 23)) as f32,
                        self.i32(data::editText) + i * 2,
                        1,
                        0,
                        0,
                    );
                    {
                        i = i.wrapping_add(1);
                        {
                            let place = line;
                            self.put_i32(place, self.i32(place).wrapping_add(1));
                        }
                    };
                }
            }
            _ => {}
        }
    }
}
