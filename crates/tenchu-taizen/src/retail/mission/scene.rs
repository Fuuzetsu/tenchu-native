use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startCutscene(&self, scene: i32, transition: i32) {
        let scenes: i32 = data::currentStage + field::MissionStage_scenes;
        let cut: i32 = self.createTask(
            data::updateCutscene,
            0x7fbc,
            148,
            1,
            2,
            data::cutsceneName,
            0,
            0,
            0,
        );
        self.put_i32(cut + field::Cutscene_transition, transition);
        self.put_i32(self.i32(cut + field::Cutscene_transition), 0);
        self.put_i32(cut + field::Cutscene_step, 0);
        self.put_i32(cut + field::Cutscene_index, scene);
        self.put_i32(
            cut + field::Cutscene_lineCount,
            self.i8(
                (scenes + field::MissionScenes_count) + self.i32(cut + field::Cutscene_index) * 1
            ) as i32,
        );
        self.put_i32((cut + field::Cutscene_speakerLine) + 0, -1);
        self.put_i32((cut + field::Cutscene_speakerLine) + 4, -1);
    }
    pub(crate) fn updateCutscene(&self, task: i32) {
        let mut i: i32 = 0;
        let mut capacity: i32 = 0;
        let mut last: i32 = 0;
        let mut breaks: i32 = 0;
        let mut first: i32 = 0;
        let mut second: i32 = 0;
        let mut column: i32 = 0;
        let mut row: i32 = 0;
        let mut width: i32 = 0;
        let mut height: i32 = 0;
        let mut breaks2: i32 = 0;
        let mut first2: i32 = 0;
        let mut second2: i32 = 0;
        let mut column2: i32 = 0;
        let mut row2: i32 = 0;
        let mut width2: i32 = 0;
        let mut height2: i32 = 0;
        let mut remaining: i32 = 0;
        let cut: i32 = task;
        let scenes: i32 = data::currentStage + field::MissionStage_scenes;
        let mut line: i32 = ((scenes + field::MissionScenes_lines)
            + self.i32(cut + field::Cutscene_index) * 18432)
            + self.i32(cut + field::Cutscene_line) * 288;
        let mut upper: i32 = -1;
        let mut lower: i32 = -1;
        if ((self.i32(cut + field::Cutscene_step) >= 200)
            && (self.i32(cut + field::Cutscene_step) < 900))
            && ((self.u32(data::buttonsPressed) & 8) != 0)
        {
            self.put_i32(cut + field::Cutscene_step, 900);
            self.playSound(22, 4095, 4095);
        }
        let mut choice1 = self.i32(cut + field::Cutscene_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    if (self.u32(data::missionRules) & ((1 | 16) as u32)) != 0 {
                        self.put_i32(cut + field::Cutscene_step, 100);
                    } else {
                        {
                            let place = data::gameFlags;
                            self.put_u32(place, self.u32(place) | 0x1000000);
                        };
                        self.put_i32(
                            cut + field::Cutscene_step,
                            self.i32(cut + field::Cutscene_step).wrapping_add(1),
                        );
                    }
                    return;
                }
                1 => {
                    i = 0;
                    'cycle2: while i <= 43 {
                        self.freeTexture(
                            self.i32((data::cutsceneImages + i * 16) + field::TextureEntry_id),
                        );
                        i = i.wrapping_add(1);
                    }
                    self.put_i32(cut + field::Cutscene_loaded, 0);
                    self.loadTexture(
                        self.i32(data::cutsceneImages + field::TextureEntry_id),
                        data::cutsceneArchive,
                        self.i32(data::cutsceneImages + field::TextureEntry_offset),
                        self.i32(data::cutsceneImages + field::TextureEntry_size),
                        0,
                        cut + field::Cutscene_loaded,
                    );
                    self.put_i32(
                        cut + field::Cutscene_step,
                        self.i32(cut + field::Cutscene_step).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.i32(cut + field::Cutscene_loaded) != 0 {
                        self.put_i32(
                            cut + field::Cutscene_step,
                            self.i32(cut + field::Cutscene_step).wrapping_add(1),
                        );
                    }
                    return;
                }
                3 => {
                    if self.i32(cut + field::Cutscene_nextPortrait) > 6 {
                        self.put_i32(cut + field::Cutscene_step, 100);
                    }
                    self.put_i32(cut + field::Cutscene_loaded, 0);
                    'cycle3: while self.i32(cut + field::Cutscene_nextPortrait) < 7 {
                        i = (self.i8((scenes + field::MissionScenes_portrait) + {
                            let place = cut + field::Cutscene_nextPortrait;
                            let prior_value = self.i32(place);
                            self.put_i32(place, prior_value.wrapping_add(1));
                            prior_value
                        } * 1) as i32)
                            + 1;
                        self.loadTexture(
                            self.i32((data::cutsceneImages + i * 16) + field::TextureEntry_id),
                            data::cutsceneArchive,
                            self.i32((data::cutsceneImages + i * 16) + field::TextureEntry_offset),
                            self.i32((data::cutsceneImages + i * 16) + field::TextureEntry_size),
                            0,
                            cut + field::Cutscene_loaded,
                        );
                        if !(self.i32(cut + field::Cutscene_loaded) != 0) {
                            self.put_i32(
                                cut + field::Cutscene_step,
                                self.i32(cut + field::Cutscene_step).wrapping_add(1),
                            );
                            break 'cycle3;
                        }
                    }
                    return;
                }
                4 => {
                    if self.i32(cut + field::Cutscene_loaded) != 0 {
                        self.put_i32(
                            cut + field::Cutscene_step,
                            self.i32(cut + field::Cutscene_step).wrapping_sub(1),
                        );
                    }
                    return;
                }
                100 => {
                    {
                        let place = data::sceneFlags;
                        self.put_u16(place, ((self.u16(place) as i32) | 2) as u16);
                    };
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                    };
                    self.requestFade(5, 0x20000000);
                    self.put_i32(
                        cut + field::Cutscene_step,
                        self.i32(cut + field::Cutscene_step).wrapping_add(1),
                    );
                    self.startMusic(0x331828, 0);
                    break 'cases1;
                }
                101 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(cut + field::Cutscene_step, 200);
                    }
                    break 'cases1;
                }
                200 => {
                    if self.i32(cut + field::Cutscene_line)
                        >= self.i32(cut + field::Cutscene_lineCount)
                    {
                        self.put_i32(cut + field::Cutscene_step, 900);
                        break 'cases1;
                    }
                    match self.i8(line + field::SceneLine_speaker) as i32 {
                        0 => {
                            self.put_i32(cut + field::Cutscene_side, 1);
                            self.put_i32(
                                (cut + field::Cutscene_speakerLine)
                                    + self.i32(cut + field::Cutscene_side) * 4,
                                self.i32(cut + field::Cutscene_line),
                            );
                            self.put_i32(
                                cut + field::Cutscene_step,
                                self.i32(cut + field::Cutscene_step).wrapping_add(1),
                            );
                        }
                        1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 => {
                            self.put_i32(
                                (cut + field::Cutscene_speakerLine)
                                    + self.i32(cut + field::Cutscene_side) * 4,
                                self.i32(cut + field::Cutscene_line),
                            );
                            self.put_i32(
                                cut + field::Cutscene_step,
                                self.i32(cut + field::Cutscene_step).wrapping_add(1),
                            );
                        }
                        10 => {
                            self.put_i32(cut + field::Cutscene_side, 1);
                            self.put_i32((cut + field::Cutscene_speakerLine) + 0, -1);
                            self.put_i32((cut + field::Cutscene_speakerLine) + 4, -1);
                            self.put_i32(
                                cut + field::Cutscene_step,
                                self.i32(cut + field::Cutscene_step).wrapping_add(1),
                            );
                        }
                        _ => {
                            self.playSound(
                                (self.i32(
                                    data::sceneSoundCues
                                        + ((self.i8(line + field::SceneLine_speaker) as i32) - 11)
                                            * 4,
                                ) as u16) as u32,
                                4095,
                                4095,
                            );
                            self.put_i32(cut + field::Cutscene_cueDelay, 10);
                            if self.i32(
                                data::sceneFlashCues
                                    + ((self.i8(line + field::SceneLine_speaker) as i32) - 11) * 4,
                            ) != 0
                            {
                                self.startScreenFade(3, 0x20000000, 0xffffffff);
                            }
                            self.put_i32(
                                cut + field::Cutscene_line,
                                self.i32(cut + field::Cutscene_line).wrapping_add(1),
                            );
                            if self.i32(cut + field::Cutscene_line) != 1 {
                                if self.i32((cut + field::Cutscene_speakerLine) + 0) != -1 {
                                    upper = self.i8((((scenes + field::MissionScenes_lines)
                                        + self.i32(cut + field::Cutscene_index) * 18432)
                                        + self.i32((cut + field::Cutscene_speakerLine) + 0) * 288)
                                        + field::SceneLine_speaker)
                                        as i32;
                                }
                                if self.i32((cut + field::Cutscene_speakerLine) + 4) != -1 {
                                    lower = self.i8((((scenes + field::MissionScenes_lines)
                                        + self.i32(cut + field::Cutscene_index) * 18432)
                                        + self.i32((cut + field::Cutscene_speakerLine) + 4) * 288)
                                        + field::SceneLine_speaker)
                                        as i32;
                                }
                                line = ((scenes + field::MissionScenes_lines)
                                    + self.i32(cut + field::Cutscene_index) * 18432)
                                    + self.i32(cut + field::Cutscene_line) * 288;
                                if upper == (self.i8(line + field::SceneLine_speaker) as i32) {
                                    self.put_i32(cut + field::Cutscene_side, 0);
                                } else if lower == (self.i8(line + field::SceneLine_speaker) as i32)
                                {
                                    self.put_i32(cut + field::Cutscene_side, 1);
                                } else {
                                    self.put_i32(
                                        cut + field::Cutscene_side,
                                        1 - self.i32(cut + field::Cutscene_side),
                                    );
                                }
                            }
                            self.put_i32(cut + field::Cutscene_step, 204);
                        }
                    }
                    break 'cases1;
                }
                201 => {
                    if (self.i8(line + field::SceneLine_speaker) as i32) == 10 {
                        if (self.u16(line + field::SceneLine_length) as i32) == 0 {
                            self.put_i32(
                                cut + field::Cutscene_step,
                                self.i32(cut + field::Cutscene_step).wrapping_add(1),
                            );
                        } else {
                            self.put_i32(
                                cut + field::Cutscene_captionAlpha,
                                if (self.i32(cut + field::Cutscene_captionAlpha) + 64) < 0 {
                                    0
                                } else if (self.i32(cut + field::Cutscene_captionAlpha) + 64) > 255
                                {
                                    255
                                } else {
                                    self.i32(cut + field::Cutscene_captionAlpha) + 64
                                },
                            );
                            if self.i32(cut + field::Cutscene_captionAlpha) == 255 {
                                self.put_i32(
                                    cut + field::Cutscene_step,
                                    self.i32(cut + field::Cutscene_step).wrapping_add(1),
                                );
                            }
                        }
                    } else {
                        self.put_i32(
                            (cut + field::Cutscene_portraitAlpha)
                                + self.i32(cut + field::Cutscene_side) * 4,
                            if (self.i32(
                                (cut + field::Cutscene_portraitAlpha)
                                    + self.i32(cut + field::Cutscene_side) * 4,
                            ) + 64)
                                < 0
                            {
                                0
                            } else if (self.i32(
                                (cut + field::Cutscene_portraitAlpha)
                                    + self.i32(cut + field::Cutscene_side) * 4,
                            ) + 64)
                                > 255
                            {
                                255
                            } else {
                                self.i32(
                                    (cut + field::Cutscene_portraitAlpha)
                                        + self.i32(cut + field::Cutscene_side) * 4,
                                ) + 64
                            },
                        );
                        if self.i32(
                            (cut + field::Cutscene_portraitAlpha)
                                + self.i32(cut + field::Cutscene_side) * 4,
                        ) == 255
                        {
                            self.put_i32(
                                (cut + field::Cutscene_dialogueAlpha)
                                    + self.i32(cut + field::Cutscene_side) * 4,
                                if (self.i32(
                                    (cut + field::Cutscene_dialogueAlpha)
                                        + self.i32(cut + field::Cutscene_side) * 4,
                                ) + 64)
                                    < 0
                                {
                                    0
                                } else if (self.i32(
                                    (cut + field::Cutscene_dialogueAlpha)
                                        + self.i32(cut + field::Cutscene_side) * 4,
                                ) + 64)
                                    > 255
                                {
                                    255
                                } else {
                                    self.i32(
                                        (cut + field::Cutscene_dialogueAlpha)
                                            + self.i32(cut + field::Cutscene_side) * 4,
                                    ) + 64
                                },
                            );
                            if self.i32(
                                (cut + field::Cutscene_dialogueAlpha)
                                    + self.i32(cut + field::Cutscene_side) * 4,
                            ) == 255
                            {
                                self.put_i32(
                                    cut + field::Cutscene_step,
                                    self.i32(cut + field::Cutscene_step).wrapping_add(1),
                                );
                            }
                        }
                    }
                    break 'cases1;
                }
                202 => {
                    if (self.i8(line + field::SceneLine_fontSize) as i32) == 0 {
                        capacity = 56;
                    }
                    if (self.i8(line + field::SceneLine_fontSize) as i32) == 1 {
                        capacity = 36;
                    }
                    if (self.i8(line + field::SceneLine_fontSize) as i32) == 2 {
                        capacity = 28;
                    }
                    if (self.u16(line + field::SceneLine_length) as i32) == 0 {
                        self.put_i32(cut + field::Cutscene_step, 203);
                        break 'cases1;
                    }
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        'cycle5: loop {
                            last = self.i32(cut + field::Cutscene_pageStart)
                                + (self.f32(cut + field::Cutscene_reveal) as i32);
                            {
                                let place = cut + field::Cutscene_reveal;
                                self.put_f32(place, self.f32(place) + 1.0f32);
                            };
                            self.put_i32(
                                cut + field::Cutscene_visible,
                                (last - self.i32(cut + field::Cutscene_pageStart)) + 1,
                            );
                            if last >= (self.u16(line + field::SceneLine_length) as i32) {
                                self.put_i32(
                                    cut + field::Cutscene_step,
                                    self.i32(cut + field::Cutscene_step).wrapping_add(1),
                                );
                                break 'cycle5;
                            }
                            if (self.i8(line + field::SceneLine_speaker) as i32) != 10 {
                                breaks = 0;
                                first = 0;
                                second = 0;
                                i = self.i32(cut + field::Cutscene_pageStart);
                                'cycle6: while i <= last {
                                    if breaks == 1 {
                                        second = second.wrapping_add(1);
                                    }
                                    if (self.u16((line + field::SceneLine_text) + i * 2) as i32)
                                        == 598
                                    {
                                        breaks = breaks.wrapping_add(1);
                                    }
                                    if !(breaks != 0) {
                                        first = first.wrapping_add(1);
                                    }
                                    i = i.wrapping_add(1);
                                }
                                if breaks > 1 {
                                    self.put_i32(
                                        cut + field::Cutscene_step,
                                        self.i32(cut + field::Cutscene_step).wrapping_add(1),
                                    );
                                    break 'cycle5;
                                }
                                if (breaks == 1) && (first >= (capacity / 2)) {
                                    self.put_i32(
                                        cut + field::Cutscene_step,
                                        self.i32(cut + field::Cutscene_step).wrapping_add(1),
                                    );
                                    break 'cycle5;
                                }
                                if (breaks == 1) && (second >= (capacity / 2)) {
                                    self.put_i32(
                                        cut + field::Cutscene_step,
                                        self.i32(cut + field::Cutscene_step).wrapping_add(1),
                                    );
                                    break 'cycle5;
                                }
                                if self.i32(cut + field::Cutscene_visible) >= capacity {
                                    self.put_i32(
                                        cut + field::Cutscene_step,
                                        self.i32(cut + field::Cutscene_step).wrapping_add(1),
                                    );
                                    break 'cycle5;
                                }
                            } else if (self.i8(line + field::SceneLine_speaker) as i32) == 10 {
                                column = 0;
                                row = 0;
                                if (self.i8(line + field::SceneLine_fontSize) as i32) == 0 {
                                    width = 16;
                                    height = 8;
                                }
                                if (self.i8(line + field::SceneLine_fontSize) as i32) == 1 {
                                    width = 16;
                                    height = 8;
                                }
                                if (self.i8(line + field::SceneLine_fontSize) as i32) == 2 {
                                    width = 13;
                                    height = 6;
                                }
                                i = 0;
                                'cycle7: while i < self.i32(cut + field::Cutscene_visible) {
                                    if (self.u16((line + field::SceneLine_text) + i * 2) as i32)
                                        == 598
                                    {
                                        column = 0;
                                        row = row.wrapping_add(1);
                                    } else if column < (width - 1) {
                                        column = column.wrapping_add(1);
                                    } else {
                                        column = 0;
                                        row = row.wrapping_add(1);
                                    }
                                    if row >= height {
                                        self.put_i32(
                                            cut + field::Cutscene_step,
                                            self.i32(cut + field::Cutscene_step).wrapping_add(1),
                                        );
                                        break 'cycle7;
                                    }
                                    i = i.wrapping_add(1);
                                }
                                if row >= height {
                                    break 'cycle5;
                                }
                            }
                        }
                        self.playSound(23, 4095, 4095);
                    } else {
                        last = self.i32(cut + field::Cutscene_pageStart)
                            + (self.f32(cut + field::Cutscene_reveal) as i32);
                        {
                            let place = cut + field::Cutscene_reveal;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + ((((self.i8(line + field::SceneLine_speed) as i32) + 1)
                                        as f32)
                                        / 16.0f32),
                            );
                        };
                        self.put_i32(
                            cut + field::Cutscene_visible,
                            (last - self.i32(cut + field::Cutscene_pageStart)) + 1,
                        );
                        if last >= (self.u16(line + field::SceneLine_length) as i32) {
                            self.put_i32(
                                cut + field::Cutscene_step,
                                self.i32(cut + field::Cutscene_step).wrapping_add(1),
                            );
                            break 'cases1;
                        }
                        if (self.i8(line + field::SceneLine_speaker) as i32) != 10 {
                            breaks2 = 0;
                            first2 = 0;
                            second2 = 0;
                            i = self.i32(cut + field::Cutscene_pageStart);
                            'cycle8: while i <= last {
                                if breaks2 == 1 {
                                    second2 = second2.wrapping_add(1);
                                }
                                if (self.u16((line + field::SceneLine_text) + i * 2) as i32) == 598
                                {
                                    breaks2 = breaks2.wrapping_add(1);
                                }
                                if !(breaks2 != 0) {
                                    first2 = first2.wrapping_add(1);
                                }
                                i = i.wrapping_add(1);
                            }
                            if breaks2 > 1 {
                                self.put_i32(
                                    cut + field::Cutscene_step,
                                    self.i32(cut + field::Cutscene_step).wrapping_add(1),
                                );
                                break 'cases1;
                            }
                            if (breaks2 == 1) && (first2 >= (capacity / 2)) {
                                self.put_i32(
                                    cut + field::Cutscene_step,
                                    self.i32(cut + field::Cutscene_step).wrapping_add(1),
                                );
                                break 'cases1;
                            }
                            if (breaks2 == 1) && (second2 >= (capacity / 2)) {
                                self.put_i32(
                                    cut + field::Cutscene_step,
                                    self.i32(cut + field::Cutscene_step).wrapping_add(1),
                                );
                                break 'cases1;
                            }
                            if self.i32(cut + field::Cutscene_visible) >= capacity {
                                self.put_i32(
                                    cut + field::Cutscene_step,
                                    self.i32(cut + field::Cutscene_step).wrapping_add(1),
                                );
                                break 'cases1;
                            }
                        } else if (self.i8(line + field::SceneLine_speaker) as i32) == 10 {
                            column2 = 0;
                            row2 = 0;
                            if (self.i8(line + field::SceneLine_fontSize) as i32) == 0 {
                                width2 = 16;
                                height2 = 8;
                            }
                            if (self.i8(line + field::SceneLine_fontSize) as i32) == 1 {
                                width2 = 16;
                                height2 = 8;
                            }
                            if (self.i8(line + field::SceneLine_fontSize) as i32) == 2 {
                                width2 = 13;
                                height2 = 6;
                            }
                            i = 0;
                            'cycle9: while i < self.i32(cut + field::Cutscene_visible) {
                                if (self.u16((line + field::SceneLine_text) + i * 2) as i32) == 598
                                {
                                    column2 = 0;
                                    row2 = row2.wrapping_add(1);
                                } else if column2 < (width2 - 1) {
                                    column2 = column2.wrapping_add(1);
                                } else {
                                    column2 = 0;
                                    row2 = row2.wrapping_add(1);
                                }
                                if row2 >= height2 {
                                    self.put_i32(
                                        cut + field::Cutscene_step,
                                        self.i32(cut + field::Cutscene_step).wrapping_add(1),
                                    );
                                    break 'cycle9;
                                }
                                i = i.wrapping_add(1);
                            }
                            if row2 >= height2 {
                                break 'cases1;
                            }
                        }
                    }
                    break 'cases1;
                }
                203 => {
                    self.put_i32(cut + field::Cutscene_waiting, 1);
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(cut + field::Cutscene_waiting, 0);
                        {
                            let place = cut + field::Cutscene_pageStart;
                            self.put_i32(
                                place,
                                self.i32(place) + self.i32(cut + field::Cutscene_visible),
                            );
                        };
                        self.put_i32(cut + field::Cutscene_visible, 0);
                        self.put_f32(cut + field::Cutscene_reveal, 0.0f32);
                        if self.i32(cut + field::Cutscene_pageStart)
                            >= (self.u16(line + field::SceneLine_length) as i32)
                        {
                            self.put_i32(cut + field::Cutscene_pageStart, 0);
                            self.put_i32(
                                cut + field::Cutscene_line,
                                self.i32(cut + field::Cutscene_line).wrapping_add(1),
                            );
                            if (self.i32(cut + field::Cutscene_line)
                                < self.i32(cut + field::Cutscene_lineCount))
                                && ((self.i8((((scenes + field::MissionScenes_lines)
                                    + self.i32(cut + field::Cutscene_index) * 18432)
                                    + self.i32(cut + field::Cutscene_line) * 288)
                                    + field::SceneLine_speaker)
                                    as i32)
                                    < 11)
                            {
                                if self.i32((cut + field::Cutscene_speakerLine) + 0) != -1 {
                                    upper = self.i8((((scenes + field::MissionScenes_lines)
                                        + self.i32(cut + field::Cutscene_index) * 18432)
                                        + self.i32((cut + field::Cutscene_speakerLine) + 0) * 288)
                                        + field::SceneLine_speaker)
                                        as i32;
                                }
                                if self.i32((cut + field::Cutscene_speakerLine) + 4) != -1 {
                                    lower = self.i8((((scenes + field::MissionScenes_lines)
                                        + self.i32(cut + field::Cutscene_index) * 18432)
                                        + self.i32((cut + field::Cutscene_speakerLine) + 4) * 288)
                                        + field::SceneLine_speaker)
                                        as i32;
                                }
                                line = ((scenes + field::MissionScenes_lines)
                                    + self.i32(cut + field::Cutscene_index) * 18432)
                                    + self.i32(cut + field::Cutscene_line) * 288;
                                if upper == (self.i8(line + field::SceneLine_speaker) as i32) {
                                    self.put_i32(cut + field::Cutscene_side, 0);
                                } else if lower == (self.i8(line + field::SceneLine_speaker) as i32)
                                {
                                    self.put_i32(cut + field::Cutscene_side, 1);
                                } else {
                                    self.put_i32(
                                        cut + field::Cutscene_side,
                                        1 - self.i32(cut + field::Cutscene_side),
                                    );
                                }
                            }
                            self.put_i32(
                                cut + field::Cutscene_step,
                                self.i32(cut + field::Cutscene_step).wrapping_add(1),
                            );
                        } else {
                            self.put_i32(cut + field::Cutscene_step, 202);
                        }
                        self.playSound(23, 4095, 4095);
                    }
                    break 'cases1;
                }
                204 => {
                    remaining = 0;
                    if self.i32((cut + field::Cutscene_speakerLine) + 0) != -1 {
                        upper = self.i8((((scenes + field::MissionScenes_lines)
                            + self.i32(cut + field::Cutscene_index) * 18432)
                            + self.i32((cut + field::Cutscene_speakerLine) + 0) * 288)
                            + field::SceneLine_speaker) as i32;
                    }
                    if self.i32((cut + field::Cutscene_speakerLine) + 4) != -1 {
                        lower = self.i8((((scenes + field::MissionScenes_lines)
                            + self.i32(cut + field::Cutscene_index) * 18432)
                            + self.i32((cut + field::Cutscene_speakerLine) + 4) * 288)
                            + field::SceneLine_speaker) as i32;
                    }
                    if ((self.i8(line + field::SceneLine_speaker) as i32) == 10)
                        || (self.i32(cut + field::Cutscene_line)
                            >= self.i32(cut + field::Cutscene_lineCount))
                    {
                        self.put_i32(
                            (cut + field::Cutscene_portraitAlpha) + 0,
                            if (self.i32((cut + field::Cutscene_portraitAlpha) + 0) - 64) < 0 {
                                0
                            } else if (self.i32((cut + field::Cutscene_portraitAlpha) + 0) - 64)
                                > 255
                            {
                                255
                            } else {
                                self.i32((cut + field::Cutscene_portraitAlpha) + 0) - 64
                            },
                        );
                        self.put_i32(
                            (cut + field::Cutscene_portraitAlpha) + 4,
                            if (self.i32((cut + field::Cutscene_portraitAlpha) + 4) - 64) < 0 {
                                0
                            } else if (self.i32((cut + field::Cutscene_portraitAlpha) + 4) - 64)
                                > 255
                            {
                                255
                            } else {
                                self.i32((cut + field::Cutscene_portraitAlpha) + 4) - 64
                            },
                        );
                    } else if ((upper != (self.i8(line + field::SceneLine_speaker) as i32))
                        && (lower != (self.i8(line + field::SceneLine_speaker) as i32)))
                        && ((self.i8(line + field::SceneLine_speaker) as i32) < 11)
                    {
                        self.put_i32(
                            (cut + field::Cutscene_portraitAlpha)
                                + self.i32(cut + field::Cutscene_side) * 4,
                            if (self.i32(
                                (cut + field::Cutscene_portraitAlpha)
                                    + self.i32(cut + field::Cutscene_side) * 4,
                            ) - 64)
                                < 0
                            {
                                0
                            } else if (self.i32(
                                (cut + field::Cutscene_portraitAlpha)
                                    + self.i32(cut + field::Cutscene_side) * 4,
                            ) - 64)
                                > 255
                            {
                                255
                            } else {
                                self.i32(
                                    (cut + field::Cutscene_portraitAlpha)
                                        + self.i32(cut + field::Cutscene_side) * 4,
                                ) - 64
                            },
                        );
                    }
                    if (self.i8(line + field::SceneLine_speaker) as i32) != 10 {
                        remaining = self.put_i32(
                            cut + field::Cutscene_captionAlpha,
                            if (self.i32(cut + field::Cutscene_captionAlpha) - 64) < 0 {
                                0
                            } else if (self.i32(cut + field::Cutscene_captionAlpha) - 64) > 255 {
                                255
                            } else {
                                self.i32(cut + field::Cutscene_captionAlpha) - 64
                            },
                        );
                    }
                    self.put_i32(
                        (cut + field::Cutscene_dialogueAlpha) + 0,
                        if (self.i32((cut + field::Cutscene_dialogueAlpha) + 0) - 64) < 0 {
                            0
                        } else if (self.i32((cut + field::Cutscene_dialogueAlpha) + 0) - 64) > 255 {
                            255
                        } else {
                            self.i32((cut + field::Cutscene_dialogueAlpha) + 0) - 64
                        },
                    );
                    self.put_i32(
                        (cut + field::Cutscene_dialogueAlpha) + 4,
                        if (self.i32((cut + field::Cutscene_dialogueAlpha) + 4) - 64) < 0 {
                            0
                        } else if (self.i32((cut + field::Cutscene_dialogueAlpha) + 4) - 64) > 255 {
                            255
                        } else {
                            self.i32((cut + field::Cutscene_dialogueAlpha) + 4) - 64
                        },
                    );
                    self.put_i32(
                        cut + field::Cutscene_cueDelay,
                        if (self.i32(cut + field::Cutscene_cueDelay) - 1) < 0 {
                            0
                        } else if (self.i32(cut + field::Cutscene_cueDelay) - 1) > 255 {
                            255
                        } else {
                            self.i32(cut + field::Cutscene_cueDelay) - 1
                        },
                    );
                    if (remaining
                        + (self.i32(cut + field::Cutscene_cueDelay)
                            + (self.i32((cut + field::Cutscene_dialogueAlpha) + 0)
                                + self.i32((cut + field::Cutscene_dialogueAlpha) + 4))))
                        == 0
                    {
                        self.put_i32(cut + field::Cutscene_step, 200);
                    }
                    break 'cases1;
                    choice1 = 900;
                    continue 'cases1;
                }
                900 => {
                    self.requestFade(5, 0x40000000);
                    self.put_i32(
                        cut + field::Cutscene_step,
                        self.i32(cut + field::Cutscene_step).wrapping_add(1),
                    );
                    self.stopMusic(1);
                    break 'cases1;
                }
                901 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(cut + field::Cutscene_step, 999);
                    }
                    break 'cases1;
                }
                999 => {
                    {
                        let place = data::sceneFlags;
                        self.put_u16(place, ((self.u16(place) as i32) & !2) as u16);
                    };
                    self.put_i32(self.i32(cut + field::Cutscene_transition), 2);
                    self.endTask(cut + field::Cutscene_task);
                    return;
                }
                _ => {}
            }
            break;
        }
        self.drawCutscene(cut);
    }
    pub(crate) fn drawCutscene(&self, cut: i32) {
        let mut line: i32 = 0;
        let mut vertex: i32 = 0;
        let mut color: u32 = 0;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut width: i32 = 0;
        let mut used: i32 = 0;
        let mut i: i32 = 0;
        let mut alpha: i32 = 0;
        let mut blue: i32 = 0;
        let mut green: i32 = 0;
        let mut red: i32 = 0;
        let mut shadow: i32 = 0;
        let mut height: i32 = 0;
        let mut spacing: i32 = 0;
        let mut first: i32 = 0;
        let mut panel: i32 = 0;
        let scenes: i32 = data::currentStage + field::MissionStage_scenes;
        self.blendFrame(1, 2, 128, 255, 255, 255);
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.drawRectangle(0, 0, 0, 480, 272, 0x40000000);
        self.drawRectangle(0, 0, 0, 480, 16, 0xff000000);
        self.drawRectangle(0, 256, 0, 480, 272, 0xff000000);
        vertex = self.screenVertices();
        self.sceGuShadeModel(1);
        self.setScreenVertex(
            {
                let prior_value = vertex;
                vertex = prior_value.wrapping_add(12);
                prior_value
            },
            0,
            16,
            0,
            0xff000000,
        );
        self.setScreenVertex(
            {
                let prior_value = vertex;
                vertex = prior_value.wrapping_add(12);
                prior_value
            },
            480,
            16,
            0,
            0xff000000,
        );
        self.setScreenVertex(
            {
                let prior_value = vertex;
                vertex = prior_value.wrapping_add(12);
                prior_value
            },
            0,
            80,
            0,
            0,
        );
        self.setScreenVertex(
            {
                let prior_value = vertex;
                vertex = prior_value.wrapping_add(12);
                prior_value
            },
            480,
            80,
            0,
            0,
        );
        self.drawScreenQuad();
        self.setScreenVertex(
            {
                let prior_value = vertex;
                vertex = prior_value.wrapping_add(12);
                prior_value
            },
            0,
            192,
            0,
            0,
        );
        self.setScreenVertex(
            {
                let prior_value = vertex;
                vertex = prior_value.wrapping_add(12);
                prior_value
            },
            480,
            192,
            0,
            0,
        );
        self.setScreenVertex(
            {
                let prior_value = vertex;
                vertex = prior_value.wrapping_add(12);
                prior_value
            },
            0,
            256,
            0,
            0xff000000,
        );
        self.setScreenVertex(
            {
                let prior_value = vertex;
                vertex = prior_value.wrapping_add(12);
                prior_value
            },
            480,
            256,
            0,
            0xff000000,
        );
        self.drawScreenQuad();
        self.sceGuShadeModel(0);
        if self.i32((cut + field::Cutscene_speakerLine) + 0) != -1 {
            line = ((scenes + field::MissionScenes_lines)
                + self.i32(cut + field::Cutscene_index) * 18432)
                + self.i32((cut + field::Cutscene_speakerLine) + 0) * 288;
            self.bindTexture(
                (self.i8((scenes + field::MissionScenes_portrait)
                    + (self.i8(line + field::SceneLine_speaker) as i32) * 1)
                    as i32)
                    + 89,
            );
            color = (self.i32((cut + field::Cutscene_portraitAlpha) + 0) as u32).wrapping_shl(24)
                | 0xffffff;
            match self.i8(line + field::SceneLine_expression) as i32 {
                0 => {
                    self.drawSprite(352, 16, 0, 128, 128, 96, 0, 0xffa0, 128, color);
                }
                1 => {
                    self.drawSprite(
                        352,
                        16,
                        0,
                        128,
                        128,
                        (96 + 96) as u16,
                        0,
                        0xffa0,
                        128,
                        color,
                    );
                }
                2 => {
                    self.drawSprite(
                        352,
                        16,
                        0,
                        128,
                        128,
                        (96 + 192) as u16,
                        0,
                        0xffa0,
                        128,
                        color,
                    );
                }
                3 => {
                    self.drawSprite(
                        352,
                        16,
                        0,
                        128,
                        128,
                        (96 + 288) as u16,
                        0,
                        0xffa0,
                        128,
                        color,
                    );
                }
                4 => {
                    self.drawSprite(
                        352,
                        16,
                        0,
                        128,
                        128,
                        (96 + 384) as u16,
                        0,
                        0xffa0,
                        128,
                        color,
                    );
                }
                5 => {
                    self.drawSprite(352, 16, 0, 128, 128, 96, 0, 0xffa0, 128, color & 0xff000000);
                }
                _ => {}
            }
            if self.u16(line + field::SceneLine_length) != 0 {
                self.bindTexture(88);
                match self.i8(line + field::SceneLine_balloonColor) as i32 {
                    0 => {
                        color = (self.i32((cut + field::Cutscene_dialogueAlpha) + 0) as u32)
                            .wrapping_shl(24)
                            | 0xffffff;
                    }
                    1 => {
                        color = (self.i32((cut + field::Cutscene_dialogueAlpha) + 0) as u32)
                            .wrapping_shl(24);
                    }
                    2 => {
                        color = (self.i32((cut + field::Cutscene_dialogueAlpha) + 0) as u32)
                            .wrapping_shl(24)
                            | 0x1a1aff;
                    }
                    3 => {
                        color = (self.i32((cut + field::Cutscene_dialogueAlpha) + 0) as u32)
                            .wrapping_shl(24)
                            | 0xff3c14;
                    }
                    4 => {
                        color = (self.i32((cut + field::Cutscene_dialogueAlpha) + 0) as u32)
                            .wrapping_shl(24)
                            | 0x1ac9ff;
                    }
                    5 => {
                        color = (self.i32((cut + field::Cutscene_dialogueAlpha) + 0) as u32)
                            .wrapping_shl(24)
                            | 0x29cc00;
                    }
                    _ => {}
                }
                match self.i8(line + field::SceneLine_balloonStyle) as i32 {
                    0 => {
                        self.drawSprite(0, 8, 0, 352, 112, 352, 112, 0xfea0, 0xff90, color);
                    }
                    1 => {
                        self.drawSprite(-16, -8, 0, 368, 144, 368, 256, 0xfe90, 0xff70, color);
                    }
                    2 => {
                        self.drawSprite(-16, -8, 0, 368, 144, 368, 400, 0xfe90, 0xff70, color);
                    }
                    3 => {
                        self.drawSprite(0, 8, 0, 352, 112, 352, 512, 0xfea0, 0xff90, color);
                    }
                    _ => {}
                }
            }
            if (self.i8(line + field::SceneLine_expression) as i32) != 5 {
                self.setFontSize(16, 16);
                self.setFontColor(
                    (self.i32((cut + field::Cutscene_portraitAlpha) + 0) as u8) as u32,
                    255,
                    255,
                    255,
                );
                self.drawCenteredText(
                    (416 - 1) as f32,
                    136.0f32,
                    (scenes + field::MissionScenes_name)
                        + (self.i8(line + field::SceneLine_speaker) as i32) * 16,
                    self.u16(
                        (scenes + field::MissionScenes_nameLength)
                            + (self.i8(line + field::SceneLine_speaker) as i32) * 2,
                    ) as i32,
                    0,
                    0,
                );
                self.drawCenteredText(
                    (416 + 1) as f32,
                    136.0f32,
                    (scenes + field::MissionScenes_name)
                        + (self.i8(line + field::SceneLine_speaker) as i32) * 16,
                    self.u16(
                        (scenes + field::MissionScenes_nameLength)
                            + (self.i8(line + field::SceneLine_speaker) as i32) * 2,
                    ) as i32,
                    0,
                    0,
                );
                self.drawCenteredText(
                    416.0f32,
                    (136 - 1) as f32,
                    (scenes + field::MissionScenes_name)
                        + (self.i8(line + field::SceneLine_speaker) as i32) * 16,
                    self.u16(
                        (scenes + field::MissionScenes_nameLength)
                            + (self.i8(line + field::SceneLine_speaker) as i32) * 2,
                    ) as i32,
                    0,
                    0,
                );
                self.drawCenteredText(
                    416.0f32,
                    (136 + 1) as f32,
                    (scenes + field::MissionScenes_name)
                        + (self.i8(line + field::SceneLine_speaker) as i32) * 16,
                    self.u16(
                        (scenes + field::MissionScenes_nameLength)
                            + (self.i8(line + field::SceneLine_speaker) as i32) * 2,
                    ) as i32,
                    0,
                    0,
                );
                self.setFontColor(
                    (self.i32((cut + field::Cutscene_portraitAlpha) + 0) as u8) as u32,
                    32,
                    32,
                    32,
                );
                self.drawCenteredText(
                    416.0f32,
                    136.0f32,
                    (scenes + field::MissionScenes_name)
                        + (self.i8(line + field::SceneLine_speaker) as i32) * 16,
                    self.u16(
                        (scenes + field::MissionScenes_nameLength)
                            + (self.i8(line + field::SceneLine_speaker) as i32) * 2,
                    ) as i32,
                    0,
                    0,
                );
            }
            self.bindTexture(88);
            if (self.i32(cut + field::Cutscene_waiting) != 0)
                && (self.i32(cut + field::Cutscene_side) == 0)
            {
                self.drawSprite(256, 96, 0, 64, 32, 448, 64, 64, 32, 0xffffffff);
            }
        }
        if self.i32((cut + field::Cutscene_speakerLine) + 4) != -1 {
            line = ((scenes + field::MissionScenes_lines)
                + self.i32(cut + field::Cutscene_index) * 18432)
                + self.i32((cut + field::Cutscene_speakerLine) + 4) * 288;
            self.bindTexture(
                (self.i8((scenes + field::MissionScenes_portrait)
                    + (self.i8(line + field::SceneLine_speaker) as i32) * 1)
                    as i32)
                    + 89,
            );
            color = (self.i32((cut + field::Cutscene_portraitAlpha) + 4) as u32).wrapping_shl(24)
                | 0xffffff;
            match self.i8(line + field::SceneLine_expression) as i32 {
                0 => {
                    self.drawSprite(0, 128, 0, 128, 128, 0, 0, 96, 128, color);
                }
                1 => {
                    self.drawSprite(0, 128, 0, 128, 128, (0 + 96) as u16, 0, 96, 128, color);
                }
                2 => {
                    self.drawSprite(0, 128, 0, 128, 128, (0 + 192) as u16, 0, 96, 128, color);
                }
                3 => {
                    self.drawSprite(0, 128, 0, 128, 128, (0 + 288) as u16, 0, 96, 128, color);
                }
                4 => {
                    self.drawSprite(0, 128, 0, 128, 128, (0 + 384) as u16, 0, 96, 128, color);
                }
                5 => {
                    self.drawSprite(0, 128, 0, 128, 128, 0, 0, 96, 128, color & 0xff000000);
                }
                _ => {}
            }
            if self.u16(line + field::SceneLine_length) != 0 {
                self.bindTexture(88);
                match self.i8(line + field::SceneLine_balloonColor) as i32 {
                    0 => {
                        color = (self.i32((cut + field::Cutscene_dialogueAlpha) + 4) as u32)
                            .wrapping_shl(24)
                            | 0xffffff;
                    }
                    1 => {
                        color = (self.i32((cut + field::Cutscene_dialogueAlpha) + 4) as u32)
                            .wrapping_shl(24);
                    }
                    2 => {
                        color = (self.i32((cut + field::Cutscene_dialogueAlpha) + 4) as u32)
                            .wrapping_shl(24)
                            | 0x1a1aff;
                    }
                    3 => {
                        color = (self.i32((cut + field::Cutscene_dialogueAlpha) + 4) as u32)
                            .wrapping_shl(24)
                            | 0xff3c14;
                    }
                    4 => {
                        color = (self.i32((cut + field::Cutscene_dialogueAlpha) + 4) as u32)
                            .wrapping_shl(24)
                            | 0x1ac9ff;
                    }
                    5 => {
                        color = (self.i32((cut + field::Cutscene_dialogueAlpha) + 4) as u32)
                            .wrapping_shl(24)
                            | 0x29cc00;
                    }
                    _ => {}
                }
                match self.i8(line + field::SceneLine_balloonStyle) as i32 {
                    0 => {
                        self.drawSprite(128, 152, 0, 352, 112, 0, 0, 352, 112, color);
                    }
                    1 => {
                        self.drawSprite(128, 136, 0, 368, 144, 0, 112, 368, 144, color);
                    }
                    2 => {
                        self.drawSprite(128, 136, 0, 368, 144, 0, 256, 368, 144, color);
                    }
                    3 => {
                        self.drawSprite(128, 152, 0, 352, 112, 0, 400, 352, 112, color);
                    }
                    _ => {}
                }
            }
            if (self.i8(line + field::SceneLine_expression) as i32) != 5 {
                self.setFontSize(16, 16);
                self.setFontColor(
                    (self.i32((cut + field::Cutscene_portraitAlpha) + 4) as u8) as u32,
                    255,
                    255,
                    255,
                );
                self.drawCenteredText(
                    (64 - 1) as f32,
                    248.0f32,
                    (scenes + field::MissionScenes_name)
                        + (self.i8(line + field::SceneLine_speaker) as i32) * 16,
                    self.u16(
                        (scenes + field::MissionScenes_nameLength)
                            + (self.i8(line + field::SceneLine_speaker) as i32) * 2,
                    ) as i32,
                    0,
                    0,
                );
                self.drawCenteredText(
                    (64 + 1) as f32,
                    248.0f32,
                    (scenes + field::MissionScenes_name)
                        + (self.i8(line + field::SceneLine_speaker) as i32) * 16,
                    self.u16(
                        (scenes + field::MissionScenes_nameLength)
                            + (self.i8(line + field::SceneLine_speaker) as i32) * 2,
                    ) as i32,
                    0,
                    0,
                );
                self.drawCenteredText(
                    64.0f32,
                    (248 - 1) as f32,
                    (scenes + field::MissionScenes_name)
                        + (self.i8(line + field::SceneLine_speaker) as i32) * 16,
                    self.u16(
                        (scenes + field::MissionScenes_nameLength)
                            + (self.i8(line + field::SceneLine_speaker) as i32) * 2,
                    ) as i32,
                    0,
                    0,
                );
                self.drawCenteredText(
                    64.0f32,
                    (248 + 1) as f32,
                    (scenes + field::MissionScenes_name)
                        + (self.i8(line + field::SceneLine_speaker) as i32) * 16,
                    self.u16(
                        (scenes + field::MissionScenes_nameLength)
                            + (self.i8(line + field::SceneLine_speaker) as i32) * 2,
                    ) as i32,
                    0,
                    0,
                );
                self.setFontColor(
                    (self.i32((cut + field::Cutscene_portraitAlpha) + 4) as u8) as u32,
                    32,
                    32,
                    32,
                );
                self.drawCenteredText(
                    64.0f32,
                    248.0f32,
                    (scenes + field::MissionScenes_name)
                        + (self.i8(line + field::SceneLine_speaker) as i32) * 16,
                    self.u16(
                        (scenes + field::MissionScenes_nameLength)
                            + (self.i8(line + field::SceneLine_speaker) as i32) * 2,
                    ) as i32,
                    0,
                    0,
                );
            }
            self.bindTexture(88);
            if (self.i32(cut + field::Cutscene_waiting) != 0)
                && (self.i32(cut + field::Cutscene_side) == 1)
            {
                self.drawSprite(400, 240, 0, 64, 32, 448, 64, 64, 32, 0xffffffff);
            }
        }
        line = ((scenes + field::MissionScenes_lines)
            + self.i32(cut + field::Cutscene_index) * 18432)
            + self.i32(cut + field::Cutscene_line) * 288;
        if self.i32(cut + field::Cutscene_captionAlpha) != 0 {
            self.bindTexture(88);
            color =
                (self.i32(cut + field::Cutscene_captionAlpha) as u32).wrapping_shl(24) | 0xffffff;
            used = 0;
            'cycle7: while used < 9 {
                panel = data::captionPanel + used * 48;
                self.drawTintedSprite(
                    panel,
                    self.i32(panel + field::Sprite_x) as i16,
                    self.i32(panel + field::Sprite_y) as i16,
                    color,
                    0,
                );
                used = used.wrapping_add(1);
            }
        }
        if ((self.i8(line + field::SceneLine_speaker) as i32) == 10)
            && (self.i32(cut + field::Cutscene_waiting) != 0)
        {
            self.bindTexture(88);
            self.drawSprite(320, 224, 0, 64, 32, 448, 64, 64, 32, 0xffffffff);
        }
        if (!((self.u32(data::missionRules) & 1) != 0)
            && !((self.u32(data::missionRules) & 16) != 0))
            && !((self.u32(data::missionRules) & 32) != 0)
        {
            self.drawSpriteList(data::cutsceneControls, 1, 3, 0);
        }
        match (self.i8(line + field::SceneLine_textColor) as i32) % 6 {
            0 => {
                alpha = 255;
                blue = 255;
                green = 255;
                red = 255;
                shadow = 0;
            }
            1 => {
                alpha = 255;
                blue = 0;
                green = 0;
                red = 0;
                shadow = 255;
            }
            2 => {
                alpha = 255;
                blue = 26;
                green = 26;
                red = 255;
                shadow = 0;
            }
            3 => {
                alpha = 255;
                blue = 255;
                green = 60;
                red = 20;
                shadow = 0;
            }
            4 => {
                alpha = 255;
                blue = 26;
                green = 201;
                red = 255;
                shadow = 0;
            }
            5 => {
                alpha = 255;
                blue = 41;
                green = 204;
                red = 0;
                shadow = 0;
            }
            _ => {}
        }
        if (self.i8(line + field::SceneLine_speaker) as i32) == 10 {
            match self.i8(line + field::SceneLine_fontSize) as i32 {
                0 => {
                    x = 130;
                    y = 43;
                    self.setFontSize(14, 14);
                    width = 16;
                    height = 8;
                    spacing = 24;
                }
                1 => {
                    x = 112;
                    y = 40;
                    self.setFontSize(16, 16);
                    width = 16;
                    height = 8;
                    spacing = 24;
                }
                2 => {
                    x = 110;
                    y = 47;
                    self.setFontSize(20, 20);
                    width = 13;
                    height = 6;
                    spacing = 30;
                }
                _ => {}
            }
            if (self.i8(line + field::SceneLine_textColor) as i32) >= 6 {
                self.setFontColor(
                    255,
                    (shadow as u8) as u32,
                    (shadow as u8) as u32,
                    (shadow as u8) as u32,
                );
                {
                    i = 0;
                    used = 0;
                };
                'cycle10: while (i < height)
                    || ((self.i32(cut + field::Cutscene_visible) - used) > 0)
                {
                    used = used
                        + self.drawText(
                            (x + 1) as f32,
                            ((y + (i * spacing)) + 1) as f32,
                            (line + field::SceneLine_text)
                                + (self.i32(cut + field::Cutscene_pageStart) + used) * 2,
                            if width < (self.i32(cut + field::Cutscene_visible) - used) {
                                width
                            } else {
                                self.i32(cut + field::Cutscene_visible) - used
                            },
                            0,
                            0,
                        );
                    i = i.wrapping_add(1);
                }
            }
            self.setFontColor(
                (alpha as u8) as u32,
                (blue as u8) as u32,
                (green as u8) as u32,
                (red as u8) as u32,
            );
            {
                i = 0;
                used = 0;
            };
            'cycle11: while (i < height) || ((self.i32(cut + field::Cutscene_visible) - used) > 0) {
                used = used
                    + self.drawText(
                        x as f32,
                        (y + (i * spacing)) as f32,
                        (line + field::SceneLine_text)
                            + (self.i32(cut + field::Cutscene_pageStart) + used) * 2,
                        if width < (self.i32(cut + field::Cutscene_visible) - used) {
                            width
                        } else {
                            self.i32(cut + field::Cutscene_visible) - used
                        },
                        0,
                        0,
                    );
                i = i.wrapping_add(1);
            }
        } else {
            if self.i32(cut + field::Cutscene_side) == 0 {
                match self.i8(line + field::SceneLine_fontSize) as i32 {
                    0 => {
                        x = 28;
                        y = 43;
                        self.setFontSize(10, 10);
                        width = 28;
                    }
                    1 => {
                        x = 24;
                        y = 40;
                        self.setFontSize(16, 16);
                        width = 18;
                    }
                    2 => {
                        x = 28;
                        y = 38;
                        self.setFontSize(20, 20);
                        width = 14;
                    }
                    _ => {}
                }
            } else {
                match self.i8(line + field::SceneLine_fontSize) as i32 {
                    0 => {
                        x = 172;
                        y = 187;
                        self.setFontSize(10, 10);
                        width = 28;
                    }
                    1 => {
                        x = 168;
                        y = 184;
                        self.setFontSize(16, 16);
                        width = 18;
                    }
                    2 => {
                        x = 172;
                        y = 182;
                        self.setFontSize(20, 20);
                        width = 14;
                    }
                    _ => {}
                }
            }
            if (self.i8(line + field::SceneLine_textColor) as i32) >= 6 {
                self.setFontColor(
                    255,
                    (shadow as u8) as u32,
                    (shadow as u8) as u32,
                    (shadow as u8) as u32,
                );
                self.drawText(
                    (x + 1) as f32,
                    (y + 1) as f32,
                    (line + field::SceneLine_text)
                        + (self.i32(cut + field::Cutscene_pageStart) + 0) * 2,
                    if width < (self.i32(cut + field::Cutscene_visible) - 0) {
                        width
                    } else {
                        self.i32(cut + field::Cutscene_visible) - 0
                    },
                    0,
                    0,
                );
                if (self.i32(cut + field::Cutscene_visible) - width) > 0 {
                    self.drawText(
                        (x + 1) as f32,
                        (y + 33) as f32,
                        (line + field::SceneLine_text)
                            + (self.i32(cut + field::Cutscene_pageStart) + width) * 2,
                        if width < (self.i32(cut + field::Cutscene_visible) - width) {
                            width
                        } else {
                            self.i32(cut + field::Cutscene_visible) - width
                        },
                        0,
                        0,
                    );
                }
            }
            self.setFontColor(
                (alpha as u8) as u32,
                (blue as u8) as u32,
                (green as u8) as u32,
                (red as u8) as u32,
            );
            first = self.drawText(
                x as f32,
                y as f32,
                (line + field::SceneLine_text)
                    + (self.i32(cut + field::Cutscene_pageStart) + 0) * 2,
                if width < (self.i32(cut + field::Cutscene_visible) - 0) {
                    width
                } else {
                    self.i32(cut + field::Cutscene_visible) - 0
                },
                0,
                0,
            );
            self.drawText(
                x as f32,
                (y + 32) as f32,
                (line + field::SceneLine_text)
                    + (self.i32(cut + field::Cutscene_pageStart) + first) * 2,
                if width < (self.i32(cut + field::Cutscene_visible) - first) {
                    width
                } else {
                    self.i32(cut + field::Cutscene_visible) - first
                },
                0,
                0,
            );
        }
        self.resetFont();
    }
}
