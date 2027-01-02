use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawSceneEditor(&self, editor: i32) {
        let locals = self.locals(32);
        let mut scenes: i32 = 0;
        let mut line: i32 = 0;
        let mut first: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut label: i32 = 0;
        let mut row: i32 = 0;
        let mut scrollFrames: i32 = 0;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut textX: i32 = 0;
        let mut textY: i32 = 0;
        let mut width: i32 = 0;
        let mut blue: i32 = 0;
        let mut green: i32 = 0;
        let mut red: i32 = 0;
        let mut shadow: i32 = 0;
        let mut color: u32 = 0;
        let mut top: f32 = 0.0f32;
        let mut cursorX: i32 = 0;
        let mut cursorY: i32 = 0;
        let mut shift: i32 = 0;
        let mut shift2: i32 = 0;
        let mut shift3: i32 = 0;
        let mut shift4: i32 = 0;
        let mut cursorX2: i32 = 0;
        let mut cursorY2: i32 = 0;
        let mut cursorX3: i32 = 0;
        let mut cursorY3: i32 = 0;
        let mut cursorX4: i32 = 0;
        let mut cursorY4: i32 = 0;
        let mut cursorX5: i32 = 0;
        let mut cursorY5: i32 = 0;
        let mut cursorX6: i32 = 0;
        let mut cursorY6: i32 = 0;
        let mut id: i32 = 0;
        let mut cursorX7: i32 = 0;
        let mut cursorY7: i32 = 0;
        let mut id2: i32 = 0;
        let mut cursorX8: i32 = 0;
        let mut cursorY8: i32 = 0;
        let offsets = locals.at(0);
        let mut cursorX9: i32 = 0;
        let mut cursorY9: i32 = 0;
        let mut cursorX10: i32 = 0;
        let mut cursorY10: i32 = 0;
        let mut cursorX11: i32 = 0;
        let mut cursorY11: i32 = 0;
        let mut cursorX12: i32 = 0;
        let mut cursorY12: i32 = 0;
        let mut cursorX13: i32 = 0;
        let mut cursorY13: i32 = 0;
        let mut cursorX14: i32 = 0;
        let mut cursorY14: i32 = 0;
        let mut count: i32 = 0;
        let mut drawn: i32 = 0;
        let mut count2: i32 = 0;
        let mut drawn2: i32 = 0;
        let mut cursorX15: i32 = 0;
        let mut cursorY15: i32 = 0;
        scenes = data::currentStage + field::MissionStage_scenes;
        line = ((scenes + field::MissionScenes_lines)
            + self.i32(editor + field::SceneEditor_scene) * 18432)
            + self.i32(editor + field::SceneEditor_line) * 288;
        scrollFrames = 3;
        self.put_f32(
            data::sceneArrowOffset,
            if (self.f32(data::sceneArrowOffset) + 0.25f32) < 0.0f32 {
                4.0f32
            } else if (self.f32(data::sceneArrowOffset) + 0.25f32) > 4.0f32 {
                0.0f32
            } else {
                self.f32(data::sceneArrowOffset) + 0.25f32
            },
        );
        self.setRepeatRate(0, 6, 2);
        self.setDepthMode(1, 1);
        self.setBlendMode(1);
        self.setFontSize(16, 16);
        self.setFontColor(255, 255, 255, 255);
        self.bindTexture(31);
        self.drawSprite(0, 0, 0, 480, 256, 0, 0, 480, 256, 0xffffffff);
        self.drawRectangle(0, 256, 0, 480, 272, 0xff000000);
        self.bindTexture(80);
        match self.i32(editor + field::SceneEditor_step) {
            0 => {
                self.drawSceneControls(1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1);
            }
            23 => {
                self.drawSceneControls(1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1);
            }
            24 => {
                self.drawSceneControls(1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1);
            }
            1 => {
                self.drawSceneControls(1, 1, 1, 1, 1, 0, 1, 0, 0, 1, 1);
            }
            2 => {
                self.drawSceneControls(1, 1, 1, 1, 1, 0, 1, 0, 0, 1, 1);
            }
            3 => {
                self.drawSceneControls(1, 1, 1, 1, 1, 0, 1, 0, 0, 1, 1);
            }
            4 => {
                self.drawSceneControls(1, 1, 1, 1, 1, 0, 1, 0, 0, 1, 1);
            }
            5 => {
                self.drawSceneControls(1, 1, 1, 1, 1, 0, 1, 0, 0, 1, 1);
            }
            6 => {
                self.drawSceneControls(1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0);
            }
            7 => {
                self.drawSceneControls(0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0);
            }
            8 => {
                self.drawSceneControls(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
            }
            9 => {
                self.drawSceneControls(1, 1, 1, 1, 1, 0, 1, 0, 0, 0, 0);
            }
            10 => {
                self.drawSceneControls(1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0);
            }
            11 => {
                self.drawSceneControls(1, 1, 1, 1, 1, 0, 1, 0, 0, 1, 1);
            }
            12 => {
                self.drawSceneControls(1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0);
            }
            13 => {
                self.drawSceneControls(1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0);
            }
            14 => {
                self.drawSceneControls(1, 1, 1, 1, 0, 0, 0, 1, 1, 0, 0);
            }
            15 => {
                self.drawSceneControls(1, 1, 1, 1, 1, 0, 1, 0, 0, 1, 1);
            }
            16 => {
                self.drawSceneControls(1, 1, 1, 1, 1, 0, 1, 0, 0, 1, 1);
            }
            17 => {
                self.drawSceneControls(1, 1, 1, 1, 1, 0, 1, 0, 0, 1, 1);
            }
            18 => {
                self.drawSceneControls(1, 1, 1, 1, 1, 0, 1, 0, 0, 1, 1);
            }
            19 => {
                self.drawSceneControls(1, 1, 1, 1, 1, 0, 1, 0, 0, 1, 1);
            }
            20 => {
                self.drawSceneControls(1, 1, 1, 1, 1, 0, 1, 0, 0, 1, 1);
            }
            21 => {
                self.drawSceneControls(0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0);
            }
            22 => {
                self.drawSceneControls(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
            }
            _ => {}
        }
        self.bindTexture(80);
        self.drawSprite(
            0,
            (32 + (self.i32(editor + field::SceneEditor_scene) * 32)) as i16,
            0,
            64,
            32,
            64,
            64,
            64,
            32,
            0xffffffff,
        );
        self.drawSprite(0, 32, 0, 56, 32, 0, 224, 56, 32, 0xffffffff);
        self.drawSprite(0, 64, 0, 56, 32, 56, 224, 56, 32, 0xffffffff);
        self.drawSprite(0, 96, 0, 56, 32, 112, 224, 56, 32, 0xffffffff);
        if self.i8((scenes + field::MissionScenes_skip) + 0) != 0 {
            self.drawSprite(0, 32, 0, 80, 32, 0, 96, 80, 32, 0xffffffff);
        }
        if self.i8((scenes + field::MissionScenes_skip) + 1) != 0 {
            self.drawSprite(0, 64, 0, 80, 32, 0, 96, 80, 32, 0xffffffff);
        }
        if self.i8((scenes + field::MissionScenes_skip) + 2) != 0 {
            self.drawSprite(0, 96, 0, 80, 32, 0, 96, 80, 32, 0xffffffff);
        }
        if self.i32(editor + field::SceneEditor_step) == 0 {
            self.drawSprite(
                11,
                (16.0f32 - self.f32(data::sceneArrowOffset)) as i16,
                0,
                32,
                16,
                64,
                0,
                32,
                16,
                0xffffffff,
            );
            self.drawSprite(
                11,
                (128.0f32 + self.f32(data::sceneArrowOffset)) as i16,
                0,
                32,
                16,
                64,
                16,
                32,
                16,
                0xffffffff,
            );
            cursorY = (self.i32(editor + field::SceneEditor_scene) * 32) + 12;
            cursorX = 48;
            cursorX = cursorX
                + self.i32(data::sceneCursorX + self.i32(editor + field::SceneEditor_cursor) * 4);
            cursorY = cursorY
                + self.i32(data::sceneCursorY + self.i32(editor + field::SceneEditor_cursor) * 4);
            self.bindTexture(80);
            self.drawSprite(
                cursorX as i16,
                cursorY as i16,
                0,
                32,
                48,
                80,
                96,
                32,
                48,
                0xffffffff,
            );
            if self.i32(editor + field::SceneEditor_cursor) != 0 {
                self.put_i32(
                    editor + field::SceneEditor_cursor,
                    self.i32(editor + field::SceneEditor_cursor).wrapping_sub(1),
                );
            }
        } else {
            self.drawRectangle(0, 0, 0, 480, 240, 0x20000000);
        }
        if self.i32(editor + field::SceneEditor_line)
            < self.i32(editor + field::SceneEditor_firstLine)
        {
            self.put_i32(
                editor + field::SceneEditor_firstLine,
                self.i32(editor + field::SceneEditor_line),
            );
            self.put_i32(editor + field::SceneEditor_scroll, -scrollFrames);
        } else if (self.i32(editor + field::SceneEditor_line)
            - self.i32(editor + field::SceneEditor_firstLine))
            >= 6
        {
            self.put_i32(
                editor + field::SceneEditor_firstLine,
                self.i32(editor + field::SceneEditor_line) - 5,
            );
            self.put_i32(editor + field::SceneEditor_scroll, scrollFrames);
        }
        top = 64.0f32;
        if self.i32(editor + field::SceneEditor_scroll) != 0 {
            top = top
                + (30.0f32
                    * ((self.i32(editor + field::SceneEditor_scroll) as f32)
                        / (scrollFrames as f32)));
            if self.i32(editor + field::SceneEditor_scroll) > 0 {
                self.put_i32(
                    editor + field::SceneEditor_scroll,
                    self.i32(editor + field::SceneEditor_scroll).wrapping_sub(1),
                );
            } else {
                self.put_i32(
                    editor + field::SceneEditor_scroll,
                    self.i32(editor + field::SceneEditor_scroll).wrapping_add(1),
                );
            }
        }
        row = if self.i32(editor + field::SceneEditor_firstLine) == 0 {
            0
        } else {
            -1
        };
        first = if 0 > (self.i32(editor + field::SceneEditor_firstLine) - 1) {
            0
        } else {
            self.i32(editor + field::SceneEditor_firstLine) - 1
        };
        j = if (self.i32(editor + field::SceneEditor_firstLine) + 7)
            < (self.i8((scenes + field::MissionScenes_count)
                + self.i32(editor + field::SceneEditor_scene) * 1) as i32)
        {
            self.i32(editor + field::SceneEditor_firstLine) + 7
        } else {
            self.i8((scenes + field::MissionScenes_count)
                + self.i32(editor + field::SceneEditor_scene) * 1) as i32
        };
        self.bindTexture(80);
        label = -1;
        if self.i32(editor + field::SceneEditor_step) == 1 {
            label = 0;
        }
        if (self.i32(editor + field::SceneEditor_step) == 2)
            || (self.i32(editor + field::SceneEditor_step) == 15)
        {
            label = 1;
        }
        if (self.i32(editor + field::SceneEditor_step) == 3)
            || (self.i32(editor + field::SceneEditor_step) == 16)
        {
            label = 2;
        }
        if ((self.i32(editor + field::SceneEditor_step) == 4)
            || (self.i32(editor + field::SceneEditor_step) == 17))
            || (self.i32(editor + field::SceneEditor_step) == 18)
        {
            label = 3;
        }
        if ((self.i32(editor + field::SceneEditor_step) == 5)
            || (self.i32(editor + field::SceneEditor_step) == 19))
            || (self.i32(editor + field::SceneEditor_step) == 20)
        {
            label = 4;
        }
        if (self.i32(editor + field::SceneEditor_step) == 7)
            || (self.i32(editor + field::SceneEditor_step) == 21)
        {
            label = 6;
        }
        if (self.i32(editor + field::SceneEditor_step) == 8)
            || (self.i32(editor + field::SceneEditor_step) == 22)
        {
            label = 7;
        }
        if label != -1 {
            self.drawSprite(
                384,
                24,
                0,
                80,
                24,
                176,
                ((label * 24) + 64) as u16,
                80,
                24,
                0xffffffff,
            );
        }
        self.sceGuDepthFunc(1);
        self.drawRectangle(0, 64, 1, 480, 244, 0);
        self.sceGuDepthFunc(4);
        self.setDepthMode(1, 0);
        match self.i32(editor + field::SceneEditor_step) {
            0 | 1 | 4 | 5 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 22 | 23 | 24 | 25 => {
                i = first;
                'cycle3: while i < j {
                    self.drawSceneLine(
                        editor + field::SceneEditor_task,
                        i,
                        (top + ((row * 30) as f32)) as i32,
                        255,
                    );
                    {
                        i = i.wrapping_add(1);
                        {
                            let prior_value = row;
                            row = prior_value.wrapping_add(1);
                        }
                    };
                }
            }
            2 | 15 | 17 | 18 | 19 => {
                i = first;
                'cycle4: while i <= self.i32(editor + field::SceneEditor_line) {
                    self.drawSceneLine(
                        editor + field::SceneEditor_task,
                        i,
                        (top + ((row * 30) as f32)) as i32,
                        255,
                    );
                    {
                        i = i.wrapping_add(1);
                        {
                            let prior_value = row;
                            row = prior_value.wrapping_add(1);
                        }
                    };
                }
                if (self.i32(editor + field::SceneEditor_step) == 15)
                    || (self.i32(editor + field::SceneEditor_step) == 18)
                {
                    if self.i32(editor + field::SceneEditor_timer) > 9 {
                        self.drawSceneLine(
                            editor + field::SceneEditor_task,
                            i,
                            (top + ((row * 30) as f32)) as i32,
                            (255.0f32
                                * (((self.i32(editor + field::SceneEditor_timer) - 9) as f32)
                                    / 9.0f32)) as u32,
                        );
                    }
                    i = i.wrapping_add(1);
                    row = row.wrapping_add(1);
                }
                'cycle5: while i < j {
                    shift = 0;
                    if ((self.i32(editor + field::SceneEditor_step) == 15)
                        || (self.i32(editor + field::SceneEditor_step) == 18))
                        && (self.i32(editor + field::SceneEditor_timer) < 9)
                    {
                        shift = (30.0f32
                            * (1.0f32
                                - ((self.i32(editor + field::SceneEditor_timer) as f32) / 9.0f32)))
                            as i32;
                    }
                    self.drawSceneLine(
                        editor + field::SceneEditor_task,
                        i,
                        ((top + ((row * 30) as f32)) - (shift as f32)) as i32,
                        255,
                    );
                    {
                        i = i.wrapping_add(1);
                        {
                            let prior_value = row;
                            row = prior_value.wrapping_add(1);
                        }
                    };
                }
            }
            3 | 16 => {
                i = first;
                'cycle6: while i < self.i32(editor + field::SceneEditor_line) {
                    self.drawSceneLine(
                        editor + field::SceneEditor_task,
                        i,
                        (top + ((row * 30) as f32)) as i32,
                        255,
                    );
                    {
                        i = i.wrapping_add(1);
                        {
                            let prior_value = row;
                            row = prior_value.wrapping_add(1);
                        }
                    };
                }
                if self.i32(editor + field::SceneEditor_step) == 16 {
                    if self.i32(editor + field::SceneEditor_timer) < 9 {
                        self.drawSceneLine(
                            editor + field::SceneEditor_task,
                            i,
                            (top + ((row * 30) as f32)) as i32,
                            (255.0f32
                                * (((9 - self.i32(editor + field::SceneEditor_timer)) as f32)
                                    / 9.0f32)) as u32,
                        );
                    }
                    i = i.wrapping_add(1);
                    row = row.wrapping_add(1);
                }
                'cycle7: while i < j {
                    shift2 = 0;
                    if (self.i32(editor + field::SceneEditor_step) == 16)
                        && (self.i32(editor + field::SceneEditor_timer) > 9)
                    {
                        shift2 = ((30.0f32
                            * ((self.i32(editor + field::SceneEditor_timer) - 9) as f32))
                            / 9.0f32) as i32;
                    }
                    self.drawSceneLine(
                        editor + field::SceneEditor_task,
                        i,
                        ((top + ((row * 30) as f32)) - (shift2 as f32)) as i32,
                        255,
                    );
                    {
                        i = i.wrapping_add(1);
                        {
                            let prior_value = row;
                            row = prior_value.wrapping_add(1);
                        }
                    };
                }
            }
            20 => {
                if self.i32(editor + field::SceneEditor_line)
                    > self.i32(editor + field::SceneEditor_savedValue)
                {
                    i = first;
                    'cycle8: while i < self.i32(editor + field::SceneEditor_savedValue) {
                        self.drawSceneLine(
                            editor + field::SceneEditor_task,
                            i,
                            (top + ((row * 30) as f32)) as i32,
                            255,
                        );
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = row;
                                row = prior_value.wrapping_add(1);
                            }
                        };
                    }
                    if (self.i32(editor + field::SceneEditor_timer) as f32) < 6.0f32 {
                        self.drawSceneLine(
                            editor + field::SceneEditor_task,
                            i,
                            (top + ((row * 30) as f32)) as i32,
                            (255.0f32
                                * (1.0f32
                                    - ((self.i32(editor + field::SceneEditor_timer) as f32)
                                        / 6.0f32))) as u32,
                        );
                    }
                    i = i.wrapping_add(1);
                    'cycle9: while i <= self.i32(editor + field::SceneEditor_line) {
                        shift3 = 30;
                        if ((self.i32(editor + field::SceneEditor_timer) as f32) >= 6.0f32)
                            && ((self.i32(editor + field::SceneEditor_timer) as f32) < 12.0f32)
                        {
                            shift3 = (30.0f32
                                * (1.0f32
                                    - (((self.i32(editor + field::SceneEditor_timer) as f32)
                                        - 6.0f32)
                                        / 6.0f32))) as i32;
                        } else if (self.i32(editor + field::SceneEditor_timer) as f32) >= 12.0f32 {
                            shift3 = 0;
                        }
                        self.drawSceneLine(
                            editor + field::SceneEditor_task,
                            i,
                            ((top + ((row * 30) as f32)) + (shift3 as f32)) as i32,
                            255,
                        );
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = row;
                                row = prior_value.wrapping_add(1);
                            }
                        };
                    }
                    if (self.i32(editor + field::SceneEditor_timer) as f32) >= 12.0f32 {
                        self.drawSceneLine(
                            editor + field::SceneEditor_task,
                            self.i32(editor + field::SceneEditor_savedValue),
                            (top + ((row * 30) as f32)) as i32,
                            (255.0f32
                                * (((self.i32(editor + field::SceneEditor_timer) as f32)
                                    - 12.0f32)
                                    / 6.0f32)) as u32,
                        );
                    }
                    row = row.wrapping_add(1);
                    'cycle10: while i < j {
                        self.drawSceneLine(
                            editor + field::SceneEditor_task,
                            i,
                            (top + ((row * 30) as f32)) as i32,
                            255,
                        );
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = row;
                                row = prior_value.wrapping_add(1);
                            }
                        };
                    }
                } else if self.i32(editor + field::SceneEditor_savedValue)
                    > (self.i32(editor + field::SceneEditor_line) + 1)
                {
                    i = first;
                    'cycle11: while i <= self.i32(editor + field::SceneEditor_line) {
                        self.drawSceneLine(
                            editor + field::SceneEditor_task,
                            i,
                            (top + ((row * 30) as f32)) as i32,
                            255,
                        );
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = row;
                                row = prior_value.wrapping_add(1);
                            }
                        };
                    }
                    if (self.i32(editor + field::SceneEditor_timer) as f32) >= 12.0f32 {
                        self.drawSceneLine(
                            editor + field::SceneEditor_task,
                            self.i32(editor + field::SceneEditor_savedValue),
                            (top + ((row * 30) as f32)) as i32,
                            (255.0f32
                                * (((self.i32(editor + field::SceneEditor_timer) as f32)
                                    - 12.0f32)
                                    / 6.0f32)) as u32,
                        );
                    }
                    'cycle12: while i < self.i32(editor + field::SceneEditor_savedValue) {
                        shift4 = 0;
                        if ((self.i32(editor + field::SceneEditor_timer) as f32) >= 6.0f32)
                            && ((self.i32(editor + field::SceneEditor_timer) as f32) < 12.0f32)
                        {
                            shift4 = ((30.0f32
                                * ((self.i32(editor + field::SceneEditor_timer) as f32) - 6.0f32))
                                / 6.0f32) as i32;
                        } else if (self.i32(editor + field::SceneEditor_timer) as f32) >= 12.0f32 {
                            shift4 = 30;
                        }
                        self.drawSceneLine(
                            editor + field::SceneEditor_task,
                            i,
                            ((top + ((row * 30) as f32)) + (shift4 as f32)) as i32,
                            255,
                        );
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = row;
                                row = prior_value.wrapping_add(1);
                            }
                        };
                    }
                    if (self.i32(editor + field::SceneEditor_timer) as f32) < 6.0f32 {
                        self.drawSceneLine(
                            editor + field::SceneEditor_task,
                            i,
                            (top + ((row * 30) as f32)) as i32,
                            (255.0f32
                                * (1.0f32
                                    - ((self.i32(editor + field::SceneEditor_timer) as f32)
                                        / 6.0f32))) as u32,
                        );
                    }
                    i = i.wrapping_add(1);
                    row = row.wrapping_add(1);
                    'cycle13: while i < j {
                        self.drawSceneLine(
                            editor + field::SceneEditor_task,
                            i,
                            (top + ((row * 30) as f32)) as i32,
                            255,
                        );
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = row;
                                row = prior_value.wrapping_add(1);
                            }
                        };
                    }
                }
            }
            _ => {}
        }
        self.sceGuDepthFunc(5);
        if (self.i32(editor + field::SceneEditor_step) != 6)
            && (self.i32(editor + field::SceneEditor_step) != 21)
        {
            self.bindTexture(81);
            self.drawSprite(116, 36, 0, 64, 24, 128, 144, 64, 24, 0xffffffff);
            self.drawSprite(162, 36, 0, 64, 24, 128, 168, 64, 24, 0xffffffff);
            self.drawSprite(216, 36, 0, 64, 24, 128, 192, 64, 24, 0xffffffff);
            if self.i32(editor + field::SceneEditor_field) == 0 {
                self.drawSprite(116, 36, 0, 64, 24, 192, 144, 64, 24, 0xffffffff);
            }
            if self.i32(editor + field::SceneEditor_field) == 1 {
                self.drawSprite(162, 36, 0, 64, 24, 192, 168, 64, 24, 0xffffffff);
            }
            if self.i32(editor + field::SceneEditor_field) == 2 {
                self.drawSprite(216, 36, 0, 64, 24, 192, 192, 64, 24, 0xffffffff);
            }
            if ((self.i32(editor + field::SceneEditor_step) == 0)
                || (self.i32(editor + field::SceneEditor_step) == 23))
                || (self.i32(editor + field::SceneEditor_step) == 24)
            {
                self.drawRectangle(80, 0, 0, 480, 240, 0x20000000);
            } else if !(self.i32(editor + field::SceneEditor_menuOpen) != 0)
                && (((((((((((self.i32(editor + field::SceneEditor_step) == 1)
                    || (self.i32(editor + field::SceneEditor_step) == 2))
                    || (self.i32(editor + field::SceneEditor_step) == 3))
                    || (self.i32(editor + field::SceneEditor_step) == 4))
                    || (self.i32(editor + field::SceneEditor_step) == 5))
                    || (self.i32(editor + field::SceneEditor_step) == 15))
                    || (self.i32(editor + field::SceneEditor_step) == 16))
                    || (self.i32(editor + field::SceneEditor_step) == 17))
                    || (self.i32(editor + field::SceneEditor_step) == 18))
                    || (self.i32(editor + field::SceneEditor_step) == 19))
                    || (self.i32(editor + field::SceneEditor_step) == 20))
            {
                self.bindTexture(80);
                self.drawSprite(
                    (100.0f32 - self.f32(data::sceneArrowOffset)) as i16,
                    32,
                    0,
                    16,
                    32,
                    96,
                    0,
                    16,
                    32,
                    0xffffffff,
                );
                self.drawSprite(
                    (280.0f32 + self.f32(data::sceneArrowOffset)) as i16,
                    32,
                    0,
                    16,
                    32,
                    112,
                    0,
                    16,
                    32,
                    0xffffffff,
                );
                self.drawSprite(
                    56,
                    (64.0f32 - self.f32(data::sceneArrowOffset)) as i16,
                    0,
                    32,
                    16,
                    64,
                    0,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    56,
                    (222.0f32 + self.f32(data::sceneArrowOffset)) as i16,
                    0,
                    32,
                    16,
                    64,
                    16,
                    32,
                    16,
                    0xffffffff,
                );
                y = ((self.i32(editor + field::SceneEditor_line)
                    - self.i32(editor + field::SceneEditor_firstLine))
                    * 30)
                    + 44;
                if self.i32(editor + field::SceneEditor_field) == 0 {
                    cursorY2 = y;
                    cursorX2 = 164;
                    cursorX2 = cursorX2
                        + self.i32(
                            data::sceneCursorX + self.i32(editor + field::SceneEditor_cursor) * 4,
                        );
                    cursorY2 = cursorY2
                        + self.i32(
                            data::sceneCursorY + self.i32(editor + field::SceneEditor_cursor) * 4,
                        );
                    self.bindTexture(80);
                    self.drawSprite(
                        cursorX2 as i16,
                        cursorY2 as i16,
                        0,
                        32,
                        48,
                        80,
                        96,
                        32,
                        48,
                        0xffffffff,
                    );
                    if self.i32(editor + field::SceneEditor_cursor) != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_cursor,
                            self.i32(editor + field::SceneEditor_cursor).wrapping_sub(1),
                        );
                    }
                }
                if self.i32(editor + field::SceneEditor_field) == 1 {
                    cursorY3 = y;
                    cursorX3 = 204;
                    cursorX3 = cursorX3
                        + self.i32(
                            data::sceneCursorX + self.i32(editor + field::SceneEditor_cursor) * 4,
                        );
                    cursorY3 = cursorY3
                        + self.i32(
                            data::sceneCursorY + self.i32(editor + field::SceneEditor_cursor) * 4,
                        );
                    self.bindTexture(80);
                    self.drawSprite(
                        cursorX3 as i16,
                        cursorY3 as i16,
                        0,
                        32,
                        48,
                        80,
                        96,
                        32,
                        48,
                        0xffffffff,
                    );
                    if self.i32(editor + field::SceneEditor_cursor) != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_cursor,
                            self.i32(editor + field::SceneEditor_cursor).wrapping_sub(1),
                        );
                    }
                }
                if self.i32(editor + field::SceneEditor_field) == 2 {
                    cursorY4 = y;
                    cursorX4 = 224;
                    cursorX4 = cursorX4
                        + self.i32(
                            data::sceneCursorX + self.i32(editor + field::SceneEditor_cursor) * 4,
                        );
                    cursorY4 = cursorY4
                        + self.i32(
                            data::sceneCursorY + self.i32(editor + field::SceneEditor_cursor) * 4,
                        );
                    self.bindTexture(80);
                    self.drawSprite(
                        cursorX4 as i16,
                        cursorY4 as i16,
                        0,
                        32,
                        48,
                        80,
                        96,
                        32,
                        48,
                        0xffffffff,
                    );
                    if self.i32(editor + field::SceneEditor_cursor) != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_cursor,
                            self.i32(editor + field::SceneEditor_cursor).wrapping_sub(1),
                        );
                    }
                }
            }
        }
        if ((self.i32(editor + field::SceneEditor_step) == 9)
            || (self.i32(editor + field::SceneEditor_step) == 12))
            || (self.i32(editor + field::SceneEditor_step) == 13)
        {
            self.put_i32(
                editor + field::SceneEditor_speakerAlpha,
                if (self.i32(editor + field::SceneEditor_speakerAlpha) + 32) < 0 {
                    0
                } else if (self.i32(editor + field::SceneEditor_speakerAlpha) + 32) > 255 {
                    255
                } else {
                    self.i32(editor + field::SceneEditor_speakerAlpha) + 32
                },
            );
            self.drawRectangle(0, 0, 0, 480, 240, 0x20000000);
        } else {
            self.put_i32(
                editor + field::SceneEditor_speakerAlpha,
                if (self.i32(editor + field::SceneEditor_speakerAlpha) - 32) < 0 {
                    0
                } else if (self.i32(editor + field::SceneEditor_speakerAlpha) - 32) > 255 {
                    255
                } else {
                    self.i32(editor + field::SceneEditor_speakerAlpha) - 32
                },
            );
        }
        if self.i32(editor + field::SceneEditor_speakerAlpha) != 0 {
            color = (self.i32(editor + field::SceneEditor_speakerAlpha) as u32).wrapping_shl(24)
                | 0xffffff;
            self.bindTexture(83);
            self.drawSprite(
                180,
                36,
                0,
                288,
                208,
                0,
                0,
                256,
                208,
                ((self.i32(editor + field::SceneEditor_speakerAlpha) / 2) as u32).wrapping_shl(24),
            );
            self.drawSprite(176, 32, 0, 288, 208, 0, 0, 256, 208, color);
            self.drawSprite(384, 24, 0, 80, 24, 0, 208, 80, 24, color);
            if (self.i8(line + field::SceneLine_speaker) as i32) < 10 {
                label = (self.i8(line + field::SceneLine_speaker) as i32)
                    - self.i32(editor + field::SceneEditor_firstSpeaker);
                self.bindTexture(80);
                self.drawSprite(
                    200,
                    ((label * 24) + 52) as i16,
                    0,
                    64,
                    24,
                    0,
                    152,
                    64,
                    24,
                    color,
                );
                self.setFontSize(20, 20);
                self.setFontColor(
                    (self.i32(editor + field::SceneEditor_speakerAlpha) as u8) as u32,
                    255,
                    255,
                    255,
                );
                self.drawCenteredText(
                    229.0f32,
                    ((label * 24) + 65) as f32,
                    (scenes + field::MissionScenes_name)
                        + (self.i8(line + field::SceneLine_speaker) as i32) * 16,
                    if (self.u16(
                        (scenes + field::MissionScenes_nameLength)
                            + (self.i8(line + field::SceneLine_speaker) as i32) * 2,
                    ) as i32)
                        > 3
                    {
                        3
                    } else {
                        self.u16(
                            (scenes + field::MissionScenes_nameLength)
                                + (self.i8(line + field::SceneLine_speaker) as i32) * 2,
                        ) as i32
                    },
                    0,
                    0,
                );
                self.setFontColor(
                    (self.i32(editor + field::SceneEditor_speakerAlpha) as u8) as u32,
                    0,
                    0,
                    0,
                );
                i = 0;
                'cycle14: while i < 7 {
                    self.drawCenteredText(
                        228.0f32,
                        ((i * 24) + 64) as f32,
                        (scenes + field::MissionScenes_name)
                            + (self.i32(editor + field::SceneEditor_firstSpeaker) + i) * 16,
                        if (self.u16(
                            (scenes + field::MissionScenes_nameLength)
                                + (self.i32(editor + field::SceneEditor_firstSpeaker) + i) * 2,
                        ) as i32)
                            > 3
                        {
                            3
                        } else {
                            self.u16(
                                (scenes + field::MissionScenes_nameLength)
                                    + (self.i32(editor + field::SceneEditor_firstSpeaker) + i) * 2,
                            ) as i32
                        },
                        0,
                        0,
                    );
                    i = i.wrapping_add(1);
                }
                if self.i32(editor + field::SceneEditor_portraitLoaded) != 0 {
                    self.bindTexture(138);
                    match self.i8(line + field::SceneLine_expression) as i32 {
                        0 => {
                            self.drawSprite(331, 94, 0, 128, 128, 96, 0, 0xffa0, 128, color);
                        }
                        1 => {
                            self.drawSprite(
                                331,
                                94,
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
                                331,
                                94,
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
                                331,
                                94,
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
                                331,
                                94,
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
                            self.drawSprite(
                                331,
                                94,
                                0,
                                128,
                                128,
                                96,
                                0,
                                0xffa0,
                                128,
                                color & 0xff000000,
                            );
                        }
                        _ => {}
                    }
                }
                if self.i32(editor + field::SceneEditor_step) == 9 {
                    self.bindTexture(80);
                    self.drawSprite(
                        212,
                        (32.0f32 - self.f32(data::sceneArrowOffset)) as i16,
                        0,
                        32,
                        16,
                        64,
                        0,
                        32,
                        16,
                        color,
                    );
                    self.drawSprite(
                        212,
                        (224.0f32 + self.f32(data::sceneArrowOffset)) as i16,
                        0,
                        32,
                        16,
                        64,
                        16,
                        32,
                        16,
                        color,
                    );
                    cursorY5 = (label * 24) + 28;
                    cursorX5 = 247;
                    cursorX5 = cursorX5
                        + self.i32(
                            data::sceneCursorX + self.i32(editor + field::SceneEditor_cursor) * 4,
                        );
                    cursorY5 = cursorY5
                        + self.i32(
                            data::sceneCursorY + self.i32(editor + field::SceneEditor_cursor) * 4,
                        );
                    self.bindTexture(80);
                    self.drawSprite(
                        cursorX5 as i16,
                        cursorY5 as i16,
                        0,
                        32,
                        48,
                        80,
                        96,
                        32,
                        48,
                        0xffffffff,
                    );
                    if self.i32(editor + field::SceneEditor_cursor) != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_cursor,
                            self.i32(editor + field::SceneEditor_cursor).wrapping_sub(1),
                        );
                    }
                }
            }
        }
        if self.i32(editor + field::SceneEditor_step) == 12 {
            self.put_i32(
                editor + field::SceneEditor_speakerMenuAlpha,
                if (self.i32(editor + field::SceneEditor_speakerMenuAlpha) + 32) < 0 {
                    0
                } else if (self.i32(editor + field::SceneEditor_speakerMenuAlpha) + 32) > 255 {
                    255
                } else {
                    self.i32(editor + field::SceneEditor_speakerMenuAlpha) + 32
                },
            );
            self.drawRectangle(0, 0, 0, 480, 240, 0x20000000);
        } else {
            self.put_i32(
                editor + field::SceneEditor_speakerMenuAlpha,
                if (self.i32(editor + field::SceneEditor_speakerMenuAlpha) - 32) < 0 {
                    0
                } else if (self.i32(editor + field::SceneEditor_speakerMenuAlpha) - 32) > 255 {
                    255
                } else {
                    self.i32(editor + field::SceneEditor_speakerMenuAlpha) - 32
                },
            );
        }
        if self.i32(editor + field::SceneEditor_speakerMenuAlpha) != 0 {
            color = (self.i32(editor + field::SceneEditor_speakerMenuAlpha) as u32)
                .wrapping_shl(24)
                | 0xffffff;
            self.bindTexture(82);
            self.drawSprite(
                380,
                12,
                0,
                96,
                112,
                416,
                0,
                96,
                112,
                ((self.i32(editor + field::SceneEditor_speakerMenuAlpha) / 2) as u32)
                    .wrapping_shl(24),
            );
            self.drawSprite(
                380,
                124,
                0,
                96,
                16,
                416,
                208,
                96,
                16,
                ((self.i32(editor + field::SceneEditor_speakerMenuAlpha) / 2) as u32)
                    .wrapping_shl(24),
            );
            self.drawSprite(376, 8, 0, 96, 112, 416, 0, 96, 112, color);
            self.drawSprite(376, 120, 0, 96, 16, 416, 208, 96, 16, color);
            self.bindTexture(80);
            self.drawSprite(
                384,
                ((self.i32(editor + field::SceneEditor_speakerMenu) + 1) * 24) as i16,
                0,
                80,
                24,
                0,
                128,
                80,
                24,
                color,
            );
            self.bindTexture(82);
            self.drawSprite(384, 24, 0, 80, 24, 336, 216, 80, 24, color);
            self.drawSprite(384, 48, 0, 80, 24, 248, 168, 80, 24, color);
            self.drawSprite(384, 72, 0, 80, 24, 248, 192, 80, 24, color);
            self.drawSprite(384, 96, 0, 80, 24, 248, 216, 80, 24, color);
            if self.i32(editor + field::SceneEditor_step) == 12 {
                cursorY6 = self.i32(editor + field::SceneEditor_speakerMenu) * 24;
                cursorX6 = 447;
                cursorX6 = cursorX6
                    + self
                        .i32(data::sceneCursorX + self.i32(editor + field::SceneEditor_cursor) * 4);
                cursorY6 = cursorY6
                    + self
                        .i32(data::sceneCursorY + self.i32(editor + field::SceneEditor_cursor) * 4);
                self.bindTexture(80);
                self.drawSprite(
                    cursorX6 as i16,
                    cursorY6 as i16,
                    0,
                    32,
                    48,
                    80,
                    96,
                    32,
                    48,
                    0xffffffff,
                );
                if self.i32(editor + field::SceneEditor_cursor) != 0 {
                    self.put_i32(
                        editor + field::SceneEditor_cursor,
                        self.i32(editor + field::SceneEditor_cursor).wrapping_sub(1),
                    );
                }
            }
        }
        if self.i32(editor + field::SceneEditor_portraitRow)
            < self.i32(editor + field::SceneEditor_firstPortrait)
        {
            self.put_i32(
                editor + field::SceneEditor_firstPortrait,
                self.i32(editor + field::SceneEditor_portraitRow),
            );
        } else if (self.i32(editor + field::SceneEditor_portraitRow)
            - self.i32(editor + field::SceneEditor_firstPortrait))
            >= 7
        {
            self.put_i32(
                editor + field::SceneEditor_firstPortrait,
                self.i32(editor + field::SceneEditor_portraitRow) - 6,
            );
        }
        if self.i32(editor + field::SceneEditor_step) == 13 {
            self.put_i32(
                editor + field::SceneEditor_portraitAlpha,
                if (self.i32(editor + field::SceneEditor_portraitAlpha) + 32) < 0 {
                    0
                } else if (self.i32(editor + field::SceneEditor_portraitAlpha) + 32) > 255 {
                    255
                } else {
                    self.i32(editor + field::SceneEditor_portraitAlpha) + 32
                },
            );
            self.drawRectangle(0, 0, 0, 480, 240, 0x20000000);
        } else {
            self.put_i32(
                editor + field::SceneEditor_portraitAlpha,
                if (self.i32(editor + field::SceneEditor_portraitAlpha) - 32) < 0 {
                    0
                } else if (self.i32(editor + field::SceneEditor_portraitAlpha) - 32) > 255 {
                    255
                } else {
                    self.i32(editor + field::SceneEditor_portraitAlpha) - 32
                },
            );
        }
        if self.i32(editor + field::SceneEditor_portraitAlpha) != 0 {
            x = self.i32(editor + field::SceneEditor_portraitColumn);
            y = self.i32(editor + field::SceneEditor_portraitRow)
                - self.i32(editor + field::SceneEditor_firstPortrait);
            color = (self.i32(editor + field::SceneEditor_portraitAlpha) as u32).wrapping_shl(24)
                | 0xffffff;
            self.bindTexture(84);
            self.drawSprite(
                268,
                48,
                0,
                200,
                184,
                0,
                0,
                128,
                128,
                ((self.i32(editor + field::SceneEditor_portraitAlpha) / 2) as u32).wrapping_shl(24),
            );
            self.drawSprite(264, 44, 0, 200, 184, 0, 0, 128, 128, color);
            if self.i32(editor + field::SceneEditor_portraitLoaded) != 0 {
                self.bindTexture(138);
                match self.i8(line + field::SceneLine_expression) as i32 {
                    0 => {
                        self.drawSprite(
                            331,
                            94,
                            0,
                            128,
                            128,
                            96,
                            0,
                            0xffa0,
                            128,
                            ((self.i32(editor + field::SceneEditor_portraitAlpha) / 2) as u32)
                                .wrapping_shl(24)
                                | 0xffffff,
                        );
                    }
                    1 => {
                        self.drawSprite(
                            331,
                            94,
                            0,
                            128,
                            128,
                            192,
                            0,
                            0xffa0,
                            128,
                            ((self.i32(editor + field::SceneEditor_portraitAlpha) / 2) as u32)
                                .wrapping_shl(24)
                                | 0xffffff,
                        );
                    }
                    2 => {
                        self.drawSprite(
                            331,
                            94,
                            0,
                            128,
                            128,
                            288,
                            0,
                            0xffa0,
                            128,
                            ((self.i32(editor + field::SceneEditor_portraitAlpha) / 2) as u32)
                                .wrapping_shl(24)
                                | 0xffffff,
                        );
                    }
                    3 => {
                        self.drawSprite(
                            331,
                            94,
                            0,
                            128,
                            128,
                            384,
                            0,
                            0xffa0,
                            128,
                            ((self.i32(editor + field::SceneEditor_portraitAlpha) / 2) as u32)
                                .wrapping_shl(24)
                                | 0xffffff,
                        );
                    }
                    4 => {
                        self.drawSprite(
                            331,
                            94,
                            0,
                            128,
                            128,
                            480,
                            0,
                            0xffa0,
                            128,
                            ((self.i32(editor + field::SceneEditor_portraitAlpha) / 2) as u32)
                                .wrapping_shl(24)
                                | 0xffffff,
                        );
                    }
                    5 => {
                        self.drawSprite(
                            331,
                            94,
                            0,
                            128,
                            128,
                            96,
                            0,
                            0xffa0,
                            128,
                            ((self.i32(editor + field::SceneEditor_portraitAlpha) / 2) as u32)
                                .wrapping_shl(24),
                        );
                    }
                    _ => {}
                }
            }
            self.bindTexture(83);
            self.drawSprite(384, 24, 0, 80, 24, 0, 232, 80, 24, color);
            self.bindTexture(80);
            self.drawSprite(
                (272 + (x * 64)) as i16,
                (52 + (y * 24)) as i16,
                0,
                64,
                24,
                0,
                152,
                64,
                24,
                color,
            );
            self.drawSprite(
                348,
                (36.0f32 - self.f32(data::sceneArrowOffset)) as i16,
                0,
                32,
                16,
                64,
                0,
                32,
                16,
                color,
            );
            self.drawSprite(
                348,
                (220.0f32 + self.f32(data::sceneArrowOffset)) as i16,
                0,
                32,
                16,
                64,
                16,
                32,
                16,
                color,
            );
            self.drawSprite(
                (256.0f32 - self.f32(data::sceneArrowOffset)) as i16,
                120,
                0,
                16,
                32,
                96,
                0,
                16,
                32,
                0xffffffff,
            );
            self.drawSprite(
                (456.0f32 + self.f32(data::sceneArrowOffset)) as i16,
                120,
                0,
                16,
                32,
                112,
                0,
                16,
                32,
                0xffffffff,
            );
            self.bindTexture(82);
            row = 0;
            j = self.i32(editor + field::SceneEditor_firstPortrait);
            'cycle17: while j < (self.i32(editor + field::SceneEditor_firstPortrait) + 7) {
                i = 0;
                'cycle18: while i < 3 {
                    id = self.i32((data::portraitGrid + j * 12) + i * 4);
                    if id != -1 {
                        first = (id / 10) * 64;
                        label = (id % 10) * 24;
                        if (i == self.i32(editor + field::SceneEditor_portraitColumn))
                            && (j == self.i32(editor + field::SceneEditor_portraitRow))
                        {
                            self.drawSprite(
                                (((i * 64) + 268) + 1) as i16,
                                ((row * 24) + 53) as i16,
                                0,
                                64,
                                24,
                                first as u16,
                                label as u16,
                                64,
                                24,
                                (self.i32(editor + field::SceneEditor_portraitAlpha) as u32)
                                    .wrapping_shl(24)
                                    | 0xffffff,
                            );
                        }
                        self.drawSprite(
                            ((i * 64) + 268) as i16,
                            ((row * 24) + 52) as i16,
                            0,
                            64,
                            24,
                            first as u16,
                            label as u16,
                            64,
                            24,
                            (self.i32(editor + field::SceneEditor_portraitAlpha) as u32)
                                .wrapping_shl(24),
                        );
                    }
                    i = i.wrapping_add(1);
                }
                {
                    j = j.wrapping_add(1);
                    {
                        let prior_value = row;
                        row = prior_value.wrapping_add(1);
                    }
                };
            }
            if self.i32(editor + field::SceneEditor_step) == 13 {
                cursorY7 = 28 + (y * 24);
                cursorX7 = 319 + (x * 64);
                cursorX7 = cursorX7
                    + self
                        .i32(data::sceneCursorX + self.i32(editor + field::SceneEditor_cursor) * 4);
                cursorY7 = cursorY7
                    + self
                        .i32(data::sceneCursorY + self.i32(editor + field::SceneEditor_cursor) * 4);
                self.bindTexture(80);
                self.drawSprite(
                    cursorX7 as i16,
                    cursorY7 as i16,
                    0,
                    32,
                    48,
                    80,
                    96,
                    32,
                    48,
                    0xffffffff,
                );
                if self.i32(editor + field::SceneEditor_cursor) != 0 {
                    self.put_i32(
                        editor + field::SceneEditor_cursor,
                        self.i32(editor + field::SceneEditor_cursor).wrapping_sub(1),
                    );
                }
            }
        }
        if self.i32(editor + field::SceneEditor_cueRow)
            < self.i32(editor + field::SceneEditor_firstCue)
        {
            self.put_i32(
                editor + field::SceneEditor_firstCue,
                self.i32(editor + field::SceneEditor_cueRow),
            );
        } else if (self.i32(editor + field::SceneEditor_cueRow)
            - self.i32(editor + field::SceneEditor_firstCue))
            >= 7
        {
            self.put_i32(
                editor + field::SceneEditor_firstCue,
                self.i32(editor + field::SceneEditor_cueRow) - 6,
            );
        }
        if self.i32(editor + field::SceneEditor_step) == 14 {
            self.put_i32(
                editor + field::SceneEditor_cueAlpha,
                if (self.i32(editor + field::SceneEditor_cueAlpha) + 32) < 0 {
                    0
                } else if (self.i32(editor + field::SceneEditor_cueAlpha) + 32) > 255 {
                    255
                } else {
                    self.i32(editor + field::SceneEditor_cueAlpha) + 32
                },
            );
            self.drawRectangle(0, 0, 0, 480, 240, 0x20000000);
        } else {
            self.put_i32(
                editor + field::SceneEditor_cueAlpha,
                if (self.i32(editor + field::SceneEditor_cueAlpha) - 32) < 0 {
                    0
                } else if (self.i32(editor + field::SceneEditor_cueAlpha) - 32) > 255 {
                    255
                } else {
                    self.i32(editor + field::SceneEditor_cueAlpha) - 32
                },
            );
        }
        if self.i32(editor + field::SceneEditor_cueAlpha) != 0 {
            x = self.i32(editor + field::SceneEditor_cueColumn);
            y = self.i32(editor + field::SceneEditor_cueRow)
                - self.i32(editor + field::SceneEditor_firstCue);
            color =
                (self.i32(editor + field::SceneEditor_cueAlpha) as u32).wrapping_shl(24) | 0xffffff;
            self.bindTexture(83);
            self.drawSprite(
                180,
                36,
                0,
                288,
                208,
                0,
                0,
                256,
                208,
                ((self.i32(editor + field::SceneEditor_cueAlpha) / 2) as u32).wrapping_shl(24),
            );
            self.drawSprite(176, 32, 0, 288, 208, 0, 0, 256, 208, color);
            self.drawSprite(384, 24, 0, 80, 24, 80, 232, 80, 24, color);
            self.bindTexture(80);
            self.drawSprite(
                (192 + (x * 64)) as i16,
                (52 + (y * 24)) as i16,
                0,
                64,
                24,
                0,
                152,
                64,
                24,
                color,
            );
            self.drawSprite(
                304,
                (32.0f32 - self.f32(data::sceneArrowOffset)) as i16,
                0,
                32,
                16,
                64,
                0,
                32,
                16,
                color,
            );
            self.drawSprite(
                304,
                (224.0f32 + self.f32(data::sceneArrowOffset)) as i16,
                0,
                32,
                16,
                64,
                16,
                32,
                16,
                color,
            );
            self.drawSprite(
                (176.0f32 - self.f32(data::sceneArrowOffset)) as i16,
                120,
                0,
                16,
                32,
                96,
                0,
                16,
                32,
                color,
            );
            self.drawSprite(
                (448.0f32 + self.f32(data::sceneArrowOffset)) as i16,
                120,
                0,
                16,
                32,
                112,
                0,
                16,
                32,
                color,
            );
            self.bindTexture(87);
            row = 0;
            j = self.i32(editor + field::SceneEditor_firstCue);
            'cycle19: while j < (self.i32(editor + field::SceneEditor_firstCue) + 7) {
                i = 0;
                'cycle20: while i < 4 {
                    id2 = self.i32((data::cueGrid + j * 16) + i * 4);
                    if id2 != -1 {
                        first = (id2 / 10) * 64;
                        label = (id2 % 10) * 24;
                        if (i == self.i32(editor + field::SceneEditor_cueColumn))
                            && (j == self.i32(editor + field::SceneEditor_cueRow))
                        {
                            self.drawSprite(
                                (((i * 64) + 192) + 1) as i16,
                                ((row * 24) + 53) as i16,
                                0,
                                64,
                                24,
                                first as u16,
                                label as u16,
                                64,
                                24,
                                (self.i32(editor + field::SceneEditor_cueAlpha) as u32)
                                    .wrapping_shl(24)
                                    | 0xffffff,
                            );
                        }
                        self.drawSprite(
                            ((i * 64) + 192) as i16,
                            ((row * 24) + 52) as i16,
                            0,
                            64,
                            24,
                            first as u16,
                            label as u16,
                            64,
                            24,
                            (self.i32(editor + field::SceneEditor_cueAlpha) as u32)
                                .wrapping_shl(24),
                        );
                    }
                    i = i.wrapping_add(1);
                }
                {
                    j = j.wrapping_add(1);
                    {
                        let prior_value = row;
                        row = prior_value.wrapping_add(1);
                    }
                };
            }
            if self.i32(editor + field::SceneEditor_step) == 14 {
                cursorY8 = 28 + (y * 24);
                cursorX8 = 248 + (x * 64);
                cursorX8 = cursorX8
                    + self
                        .i32(data::sceneCursorX + self.i32(editor + field::SceneEditor_cursor) * 4);
                cursorY8 = cursorY8
                    + self
                        .i32(data::sceneCursorY + self.i32(editor + field::SceneEditor_cursor) * 4);
                self.bindTexture(80);
                self.drawSprite(
                    cursorX8 as i16,
                    cursorY8 as i16,
                    0,
                    32,
                    48,
                    80,
                    96,
                    32,
                    48,
                    0xffffffff,
                );
                if self.i32(editor + field::SceneEditor_cursor) != 0 {
                    self.put_i32(
                        editor + field::SceneEditor_cursor,
                        self.i32(editor + field::SceneEditor_cursor).wrapping_sub(1),
                    );
                }
            }
        }
        if self.i32(editor + field::SceneEditor_step) == 10 {
            self.put_i32(
                editor + field::SceneEditor_expressionAlpha,
                if (self.i32(editor + field::SceneEditor_expressionAlpha) + 32) < 0 {
                    0
                } else if (self.i32(editor + field::SceneEditor_expressionAlpha) + 32) > 255 {
                    255
                } else {
                    self.i32(editor + field::SceneEditor_expressionAlpha) + 32
                },
            );
            self.drawRectangle(0, 0, 0, 480, 240, 0x20000000);
        } else {
            self.put_i32(
                editor + field::SceneEditor_expressionAlpha,
                if (self.i32(editor + field::SceneEditor_expressionAlpha) - 32) < 0 {
                    0
                } else if (self.i32(editor + field::SceneEditor_expressionAlpha) - 32) > 255 {
                    255
                } else {
                    self.i32(editor + field::SceneEditor_expressionAlpha) - 32
                },
            );
        }
        if self.i32(editor + field::SceneEditor_expressionAlpha) != 0 {
            self.memset(offsets, 0, 24);
            self.put_i32(offsets + 0, 96);
            self.put_i32(offsets + 4, 0);
            self.put_i32(offsets + 8, 32);
            self.put_i32(offsets + 12, 64);
            self.put_i32(offsets + 16, 128);
            self.put_i32(offsets + 20, 160);
            color = (self.i32(editor + field::SceneEditor_expressionAlpha) as u32).wrapping_shl(24)
                | 0xffffff;
            self.bindTexture(83);
            self.drawSprite(
                217,
                36,
                0,
                248,
                208,
                0,
                0,
                256,
                208,
                ((self.i32(editor + field::SceneEditor_expressionAlpha) / 2) as u32)
                    .wrapping_shl(24),
            );
            self.drawSprite(216, 32, 0, 248, 208, 0, 0, 256, 208, color);
            self.drawSprite(384, 24, 0, 80, 24, 80, 208, 80, 24, color);
            self.bindTexture(80);
            self.drawSprite(
                264,
                (self.i32(offsets + (self.i8(line + field::SceneLine_expression) as i32) * 4) + 40)
                    as i16,
                0,
                32,
                32,
                80,
                144,
                32,
                32,
                color,
            );
            self.bindTexture(81);
            self.drawSprite(268, 44, 0, 24, 24, 24, 176, 24, 24, color);
            self.drawSprite(268, 76, 0, 24, 24, 48, 176, 24, 24, color);
            self.drawSprite(268, 108, 0, 24, 24, 72, 176, 24, 24, color);
            self.drawSprite(268, 140, 0, 24, 24, 0, 176, 24, 24, color);
            self.drawSprite(268, 172, 0, 24, 24, 96, 176, 24, 24, color);
            self.drawSprite(268, 204, 0, 24, 24, 0, 200, 24, 24, color);
            self.bindTexture(80);
            self.drawSprite(
                264,
                (28.0f32 - self.f32(data::sceneArrowOffset)) as i16,
                0,
                32,
                16,
                64,
                0,
                32,
                16,
                color,
            );
            self.drawSprite(
                264,
                (228.0f32 + self.f32(data::sceneArrowOffset)) as i16,
                0,
                32,
                16,
                64,
                16,
                32,
                16,
                color,
            );
            cursorY9 =
                self.i32(offsets + (self.i8(line + field::SceneLine_expression) as i32) * 4) + 20;
            cursorX9 = 288;
            cursorX9 = cursorX9
                + self.i32(data::sceneCursorX + self.i32(editor + field::SceneEditor_cursor) * 4);
            cursorY9 = cursorY9
                + self.i32(data::sceneCursorY + self.i32(editor + field::SceneEditor_cursor) * 4);
            self.bindTexture(80);
            self.drawSprite(
                cursorX9 as i16,
                cursorY9 as i16,
                0,
                32,
                48,
                80,
                96,
                32,
                48,
                0xffffffff,
            );
            if self.i32(editor + field::SceneEditor_cursor) != 0 {
                self.put_i32(
                    editor + field::SceneEditor_cursor,
                    self.i32(editor + field::SceneEditor_cursor).wrapping_sub(1),
                );
            }
            if self.i32(editor + field::SceneEditor_portraitLoaded) != 0 {
                self.bindTexture(138);
                match self.i8(line + field::SceneLine_expression) as i32 {
                    0 => {
                        self.drawSprite(331, 94, 0, 128, 128, 96, 0, 0xffa0, 128, color);
                    }
                    1 => {
                        self.drawSprite(
                            331,
                            94,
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
                            331,
                            94,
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
                            331,
                            94,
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
                            331,
                            94,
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
                        self.drawSprite(
                            331,
                            94,
                            0,
                            128,
                            128,
                            96,
                            0,
                            0xffa0,
                            128,
                            color & 0xff000000,
                        );
                    }
                    _ => {}
                }
            }
        }
        if self.i32(editor + field::SceneEditor_step) == 6 {
            self.put_i32(
                editor + field::SceneEditor_formatAlpha,
                if (self.i32(editor + field::SceneEditor_formatAlpha) + 32) < 0 {
                    0
                } else if (self.i32(editor + field::SceneEditor_formatAlpha) + 32) > 255 {
                    255
                } else {
                    self.i32(editor + field::SceneEditor_formatAlpha) + 32
                },
            );
        } else {
            self.put_i32(
                editor + field::SceneEditor_formatAlpha,
                if (self.i32(editor + field::SceneEditor_formatAlpha) - 32) < 0 {
                    0
                } else if (self.i32(editor + field::SceneEditor_formatAlpha) - 32) > 255 {
                    255
                } else {
                    self.i32(editor + field::SceneEditor_formatAlpha) - 32
                },
            );
        }
        if self.i32(editor + field::SceneEditor_formatAlpha) != 0 {
            color = (self.i32(editor + field::SceneEditor_formatAlpha) as u32).wrapping_shl(24)
                | 0xffffff;
            self.bindTexture(80);
            self.drawSprite(
                384,
                ((self.i32(editor + field::SceneEditor_option) * 24) + 12) as i16,
                0,
                80,
                24,
                0,
                128,
                80,
                24,
                color,
            );
            self.bindTexture(88);
            self.drawSprite(384, 12, 0, 80, 120, 384, 256, 80, 120, color);
            self.bindTexture(80);
            self.drawSprite(
                408,
                (-self.f32(data::sceneArrowOffset)) as i16,
                0,
                32,
                16,
                64,
                0,
                32,
                16,
                color,
            );
            self.drawSprite(
                408,
                (128.0f32 + self.f32(data::sceneArrowOffset)) as i16,
                0,
                32,
                16,
                64,
                16,
                32,
                16,
                color,
            );
            cursorY10 = (self.i32(editor + field::SceneEditor_option) * 24) - 12;
            cursorX10 = 451;
            cursorX10 = cursorX10
                + self.i32(data::sceneCursorX + self.i32(editor + field::SceneEditor_cursor) * 4);
            cursorY10 = cursorY10
                + self.i32(data::sceneCursorY + self.i32(editor + field::SceneEditor_cursor) * 4);
            self.bindTexture(80);
            self.drawSprite(
                cursorX10 as i16,
                cursorY10 as i16,
                0,
                32,
                48,
                80,
                96,
                32,
                48,
                0xffffffff,
            );
            if self.i32(editor + field::SceneEditor_cursor) != 0 {
                self.put_i32(
                    editor + field::SceneEditor_cursor,
                    self.i32(editor + field::SceneEditor_cursor).wrapping_sub(1),
                );
            }
            self.bindTexture(85);
            self.drawSprite(109, 62, 0, 256, 40, 0, 0, 256, 40, color);
            match self.i32(editor + field::SceneEditor_option) {
                0 => {
                    self.drawSprite(120, 80, 0, 240, 16, 0, 48, 240, 16, color);
                    self.drawSprite(128, 66, 0, 16, 16, 224, 68, 16, 16, color);
                    self.drawSprite(336, 66, 0, 16, 16, 240, 68, 16, 16, color);
                    self.bindTexture(80);
                    self.drawSprite(
                        (112.0f32 - self.f32(data::sceneArrowOffset)) as i16,
                        64,
                        0,
                        16,
                        32,
                        96,
                        0,
                        16,
                        32,
                        color,
                    );
                    self.drawSprite(
                        (352.0f32 + self.f32(data::sceneArrowOffset)) as i16,
                        64,
                        0,
                        16,
                        32,
                        112,
                        0,
                        16,
                        32,
                        color,
                    );
                    cursorY11 = 45;
                    cursorX11 = ((self.i8(line + field::SceneLine_speed) as i32) * 13) + 132;
                    cursorX11 = cursorX11
                        + self.i32(
                            data::sceneCursorX + self.i32(editor + field::SceneEditor_adjust) * 4,
                        );
                    cursorY11 = cursorY11
                        + self.i32(
                            data::sceneCursorY + self.i32(editor + field::SceneEditor_adjust) * 4,
                        );
                    self.bindTexture(80);
                    self.drawSprite(
                        cursorX11 as i16,
                        cursorY11 as i16,
                        0,
                        32,
                        48,
                        80,
                        96,
                        32,
                        48,
                        0xffffffff,
                    );
                    if self.i32(editor + field::SceneEditor_adjust) != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_adjust,
                            self.i32(editor + field::SceneEditor_adjust).wrapping_sub(1),
                        );
                    }
                }
                1 => {
                    self.bindTexture(80);
                    self.drawSprite(
                        (((self.i8(line + field::SceneLine_fontSize) as i32) * 60) + 164) as i16,
                        64,
                        0,
                        32,
                        32,
                        80,
                        144,
                        32,
                        32,
                        color,
                    );
                    self.bindTexture(85);
                    self.drawSprite(164, 64, 0, 32, 32, 0, 64, 32, 32, color);
                    self.drawSprite(224, 64, 0, 32, 32, 32, 64, 32, 32, color);
                    self.drawSprite(284, 64, 0, 32, 32, 64, 64, 32, 32, color);
                    self.bindTexture(80);
                    self.drawSprite(
                        (120.0f32 - self.f32(data::sceneArrowOffset)) as i16,
                        64,
                        0,
                        16,
                        32,
                        96,
                        0,
                        16,
                        32,
                        color,
                    );
                    self.drawSprite(
                        (344.0f32 + self.f32(data::sceneArrowOffset)) as i16,
                        64,
                        0,
                        16,
                        32,
                        112,
                        0,
                        16,
                        32,
                        color,
                    );
                    cursorY12 = 46;
                    cursorX12 = ((self.i8(line + field::SceneLine_fontSize) as i32) * 60) + 188;
                    cursorX12 = cursorX12
                        + self.i32(
                            data::sceneCursorX + self.i32(editor + field::SceneEditor_adjust) * 4,
                        );
                    cursorY12 = cursorY12
                        + self.i32(
                            data::sceneCursorY + self.i32(editor + field::SceneEditor_adjust) * 4,
                        );
                    self.bindTexture(80);
                    self.drawSprite(
                        cursorX12 as i16,
                        cursorY12 as i16,
                        0,
                        32,
                        48,
                        80,
                        96,
                        32,
                        48,
                        0xffffffff,
                    );
                    if self.i32(editor + field::SceneEditor_adjust) != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_adjust,
                            self.i32(editor + field::SceneEditor_adjust).wrapping_sub(1),
                        );
                    }
                }
                2 | 3 => {
                    if self.i32(editor + field::SceneEditor_option) == 2 {
                        i = self.i8(line + field::SceneLine_textColor) as i32;
                    }
                    if self.i32(editor + field::SceneEditor_option) == 3 {
                        i = self.i8(line + field::SceneLine_balloonColor) as i32;
                    }
                    self.bindTexture(80);
                    self.drawSprite(
                        ((i * 40) + 124) as i16,
                        64,
                        0,
                        32,
                        32,
                        80,
                        144,
                        32,
                        32,
                        color,
                    );
                    self.bindTexture(85);
                    self.drawSprite(124, 64, 0, 32, 32, 0, 96, 32, 32, color);
                    self.drawSprite(164, 64, 0, 32, 32, 32, 96, 32, 32, color);
                    self.drawSprite(204, 64, 0, 32, 32, 64, 96, 32, 32, color);
                    self.drawSprite(244, 64, 0, 32, 32, 96, 96, 32, 32, color);
                    self.drawSprite(284, 64, 0, 32, 32, 128, 96, 32, 32, color);
                    self.drawSprite(324, 64, 0, 32, 32, 160, 96, 32, 32, color);
                    self.bindTexture(80);
                    self.drawSprite(
                        (112.0f32 - self.f32(data::sceneArrowOffset)) as i16,
                        64,
                        0,
                        16,
                        32,
                        96,
                        0,
                        16,
                        32,
                        color,
                    );
                    self.drawSprite(
                        (352.0f32 + self.f32(data::sceneArrowOffset)) as i16,
                        64,
                        0,
                        16,
                        32,
                        112,
                        0,
                        16,
                        32,
                        color,
                    );
                    cursorY13 = 46;
                    cursorX13 = (i * 40) + 144;
                    cursorX13 = cursorX13
                        + self.i32(
                            data::sceneCursorX + self.i32(editor + field::SceneEditor_adjust) * 4,
                        );
                    cursorY13 = cursorY13
                        + self.i32(
                            data::sceneCursorY + self.i32(editor + field::SceneEditor_adjust) * 4,
                        );
                    self.bindTexture(80);
                    self.drawSprite(
                        cursorX13 as i16,
                        cursorY13 as i16,
                        0,
                        32,
                        48,
                        80,
                        96,
                        32,
                        48,
                        0xffffffff,
                    );
                    if self.i32(editor + field::SceneEditor_adjust) != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_adjust,
                            self.i32(editor + field::SceneEditor_adjust).wrapping_sub(1),
                        );
                    }
                }
                4 => {
                    self.bindTexture(85);
                    self.drawSprite(
                        144,
                        68,
                        0,
                        32,
                        32,
                        96,
                        64,
                        32,
                        32,
                        ((self.i32(editor + field::SceneEditor_formatAlpha) / 2) as u32)
                            .wrapping_shl(24),
                    );
                    self.drawSprite(
                        200,
                        68,
                        0,
                        32,
                        32,
                        128,
                        64,
                        32,
                        32,
                        ((self.i32(editor + field::SceneEditor_formatAlpha) / 2) as u32)
                            .wrapping_shl(24),
                    );
                    self.drawSprite(
                        256,
                        68,
                        0,
                        32,
                        32,
                        160,
                        64,
                        32,
                        32,
                        ((self.i32(editor + field::SceneEditor_formatAlpha) / 2) as u32)
                            .wrapping_shl(24),
                    );
                    self.drawSprite(
                        312,
                        68,
                        0,
                        32,
                        32,
                        192,
                        64,
                        32,
                        32,
                        ((self.i32(editor + field::SceneEditor_formatAlpha) / 2) as u32)
                            .wrapping_shl(24),
                    );
                    self.drawSprite(140, 64, 0, 32, 32, 96, 64, 32, 32, color);
                    self.drawSprite(196, 64, 0, 32, 32, 128, 64, 32, 32, color);
                    self.drawSprite(252, 64, 0, 32, 32, 160, 64, 32, 32, color);
                    self.drawSprite(308, 64, 0, 32, 32, 192, 64, 32, 32, color);
                    self.bindTexture(80);
                    self.drawSprite(
                        (((self.i8(line + field::SceneLine_balloonStyle) as i32) * 56) + 140)
                            as i16,
                        64,
                        0,
                        32,
                        32,
                        80,
                        144,
                        32,
                        32,
                        color,
                    );
                    self.drawSprite(
                        (112.0f32 - self.f32(data::sceneArrowOffset)) as i16,
                        64,
                        0,
                        16,
                        32,
                        96,
                        0,
                        16,
                        32,
                        color,
                    );
                    self.drawSprite(
                        (352.0f32 + self.f32(data::sceneArrowOffset)) as i16,
                        64,
                        0,
                        16,
                        32,
                        112,
                        0,
                        16,
                        32,
                        color,
                    );
                    cursorY14 = 48;
                    cursorX14 = ((self.i8(line + field::SceneLine_balloonStyle) as i32) * 56) + 164;
                    cursorX14 = cursorX14
                        + self.i32(
                            data::sceneCursorX + self.i32(editor + field::SceneEditor_adjust) * 4,
                        );
                    cursorY14 = cursorY14
                        + self.i32(
                            data::sceneCursorY + self.i32(editor + field::SceneEditor_adjust) * 4,
                        );
                    self.bindTexture(80);
                    self.drawSprite(
                        cursorX14 as i16,
                        cursorY14 as i16,
                        0,
                        32,
                        48,
                        80,
                        96,
                        32,
                        48,
                        0xffffffff,
                    );
                    if self.i32(editor + field::SceneEditor_adjust) != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_adjust,
                            self.i32(editor + field::SceneEditor_adjust).wrapping_sub(1),
                        );
                    }
                }
                _ => {}
            }
            if self.i32(editor + field::SceneEditor_portraitLoaded) != 0 {
                self.bindTexture(138);
                match self.i8(line + field::SceneLine_expression) as i32 {
                    0 => {
                        self.drawSprite(0, 112, 0, 128, 128, 0, 0, 96, 128, color);
                    }
                    1 => {
                        self.drawSprite(0, 112, 0, 128, 128, (0 + 96) as u16, 0, 96, 128, color);
                    }
                    2 => {
                        self.drawSprite(0, 112, 0, 128, 128, (0 + 192) as u16, 0, 96, 128, color);
                    }
                    3 => {
                        self.drawSprite(0, 112, 0, 128, 128, (0 + 288) as u16, 0, 96, 128, color);
                    }
                    4 => {
                        self.drawSprite(0, 112, 0, 128, 128, (0 + 384) as u16, 0, 96, 128, color);
                    }
                    5 => {
                        self.drawSprite(0, 112, 0, 128, 128, 0, 0, 96, 128, color & 0xff000000);
                    }
                    _ => {}
                }
            }
            self.bindTexture(88);
            match self.i8(line + field::SceneLine_balloonColor) as i32 {
                0 => {
                    color = (self.i32(editor + field::SceneEditor_formatAlpha) as u32)
                        .wrapping_shl(24)
                        | 0xffffff;
                }
                1 => {
                    color =
                        (self.i32(editor + field::SceneEditor_formatAlpha) as u32).wrapping_shl(24);
                }
                2 => {
                    color = (self.i32(editor + field::SceneEditor_formatAlpha) as u32)
                        .wrapping_shl(24)
                        | 0x1a1aff;
                }
                3 => {
                    color = (self.i32(editor + field::SceneEditor_formatAlpha) as u32)
                        .wrapping_shl(24)
                        | 0xff3c14;
                }
                4 => {
                    color = (self.i32(editor + field::SceneEditor_formatAlpha) as u32)
                        .wrapping_shl(24)
                        | 0x1ac9ff;
                }
                5 => {
                    color = (self.i32(editor + field::SceneEditor_formatAlpha) as u32)
                        .wrapping_shl(24)
                        | 0x29cc00;
                }
                _ => {}
            }
            match self.i8(line + field::SceneLine_balloonStyle) as i32 {
                0 => {
                    self.drawSprite(128, 136, 0, 368, 112, 0, 0, 368, 112, color);
                }
                1 => {
                    self.drawSprite(128, 120, 0, 368, 144, 0, 112, 368, 144, color);
                }
                2 => {
                    self.drawSprite(128, 136, 0, 368, 112, 0, 272, 368, 112, color);
                }
                3 => {
                    self.drawSprite(128, 136, 0, 368, 112, 0, 400, 368, 112, color);
                }
                _ => {}
            }
            match self.i8(line + field::SceneLine_fontSize) as i32 {
                0 => {
                    textX = 172;
                    textY = 171;
                    self.setFontSize(10, 10);
                    width = 28;
                }
                1 => {
                    textX = 168;
                    textY = 168;
                    self.setFontSize(16, 16);
                    width = 18;
                }
                2 => {
                    textX = 172;
                    textY = 166;
                    self.setFontSize(20, 20);
                    width = 14;
                }
                _ => {}
            }
            match (self.i8(line + field::SceneLine_textColor) as i32) % 6 {
                0 => {
                    blue = 255;
                    green = 255;
                    red = 255;
                    shadow = 0;
                }
                1 => {
                    blue = 0;
                    green = 0;
                    red = 0;
                    shadow = 255;
                }
                2 => {
                    blue = 26;
                    green = 26;
                    red = 255;
                    shadow = 0;
                }
                3 => {
                    blue = 255;
                    green = 60;
                    red = 20;
                    shadow = 0;
                }
                4 => {
                    blue = 26;
                    green = 201;
                    red = 255;
                    shadow = 0;
                }
                5 => {
                    blue = 41;
                    green = 204;
                    red = 0;
                    shadow = 0;
                }
                _ => {}
            }
            {
                let place = editor + field::SceneEditor_reveal;
                self.put_f32(
                    place,
                    self.f32(place)
                        + ((((self.i8(line + field::SceneLine_speed) as i32) + 1) as f32)
                            / 16.0f32),
                );
            };
            self.put_f32(
                editor + field::SceneEditor_reveal,
                if self.f32(editor + field::SceneEditor_reveal) < 0.0f32 {
                    (width * 2) as f32
                } else if self.f32(editor + field::SceneEditor_reveal) > ((width * 2) as f32) {
                    0.0f32
                } else {
                    self.f32(editor + field::SceneEditor_reveal)
                },
            );
            self.setFontColor(
                (self.i32(editor + field::SceneEditor_formatAlpha) as u8) as u32,
                (shadow as u8) as u32,
                (shadow as u8) as u32,
                (shadow as u8) as u32,
            );
            if (self.i8(line + field::SceneLine_textColor) as i32) >= 6 {
                count = if width < (self.f32(editor + field::SceneEditor_reveal) as i32) {
                    width
                } else {
                    self.f32(editor + field::SceneEditor_reveal) as i32
                };
                drawn = self.drawText(
                    (textX + 1) as f32,
                    (textY + 1) as f32,
                    line + field::SceneLine_text,
                    if count < (self.u16(line + field::SceneLine_length) as i32) {
                        count
                    } else {
                        self.u16(line + field::SceneLine_length) as i32
                    },
                    0,
                    0,
                );
                drawn = if 0 > (drawn - 1) { 0 } else { drawn - 1 };
                count = (self.f32(editor + field::SceneEditor_reveal) as i32) - width;
                if (count > 0)
                    && ((self.u16((line + field::SceneLine_text) + drawn * 2) as i32) != 598)
                {
                    self.drawText(
                        (textX + 1) as f32,
                        ((textY + 32) + 1) as f32,
                        (line + field::SceneLine_text) + width * 2,
                        if count < ((self.u16(line + field::SceneLine_length) as i32) - width) {
                            count
                        } else {
                            (self.u16(line + field::SceneLine_length) as i32) - width
                        },
                        0,
                        0,
                    );
                }
            }
            self.setFontColor(
                (self.i32(editor + field::SceneEditor_formatAlpha) as u8) as u32,
                (blue as u8) as u32,
                (green as u8) as u32,
                (red as u8) as u32,
            );
            count2 = if width < (self.f32(editor + field::SceneEditor_reveal) as i32) {
                width
            } else {
                self.f32(editor + field::SceneEditor_reveal) as i32
            };
            drawn2 = self.drawText(
                (textX + 0) as f32,
                (textY + 0) as f32,
                line + field::SceneLine_text,
                if count2 < (self.u16(line + field::SceneLine_length) as i32) {
                    count2
                } else {
                    self.u16(line + field::SceneLine_length) as i32
                },
                0,
                0,
            );
            drawn2 = if 0 > (drawn2 - 1) { 0 } else { drawn2 - 1 };
            count2 = (self.f32(editor + field::SceneEditor_reveal) as i32) - width;
            if (count2 > 0)
                && ((self.u16((line + field::SceneLine_text) + drawn2 * 2) as i32) != 598)
            {
                self.drawText(
                    (textX + 0) as f32,
                    ((textY + 32) + 0) as f32,
                    (line + field::SceneLine_text) + width * 2,
                    if count2 < ((self.u16(line + field::SceneLine_length) as i32) - width) {
                        count2
                    } else {
                        (self.u16(line + field::SceneLine_length) as i32) - width
                    },
                    0,
                    0,
                );
            }
            if (self.i8(line + field::SceneLine_expression) as i32) != 5 {
                self.setFontSize(16, 16);
                self.setFontColor(
                    (self.i32(editor + field::SceneEditor_formatAlpha) as u8) as u32,
                    255,
                    255,
                    255,
                );
                self.drawCenteredText(
                    (64 - 1) as f32,
                    232.0f32,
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
                    232.0f32,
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
                    (232 - 1) as f32,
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
                    (232 + 1) as f32,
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
                    (self.i32(editor + field::SceneEditor_formatAlpha) as u8) as u32,
                    32,
                    32,
                    32,
                );
                self.drawCenteredText(
                    64.0f32,
                    232.0f32,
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
        }
        if self.i32(editor + field::SceneEditor_menuOpen) != 0 {
            self.put_i32(
                editor + field::SceneEditor_menuAlpha,
                if (self.i32(editor + field::SceneEditor_menuAlpha) + 32) < 0 {
                    0
                } else if (self.i32(editor + field::SceneEditor_menuAlpha) + 32) > 255 {
                    255
                } else {
                    self.i32(editor + field::SceneEditor_menuAlpha) + 32
                },
            );
            self.drawRectangle(0, 0, 0, 480, 240, 0x20000000);
        } else {
            self.put_i32(
                editor + field::SceneEditor_menuAlpha,
                if (self.i32(editor + field::SceneEditor_menuAlpha) - 32) < 0 {
                    0
                } else if (self.i32(editor + field::SceneEditor_menuAlpha) - 32) > 255 {
                    255
                } else {
                    self.i32(editor + field::SceneEditor_menuAlpha) - 32
                },
            );
        }
        if self.i32(editor + field::SceneEditor_menuAlpha) != 0 {
            color = (self.i32(editor + field::SceneEditor_menuAlpha) as u32).wrapping_shl(24)
                | 0xffffff;
            self.bindTexture(82);
            self.setBlendMode(3);
            self.drawSprite(
                380,
                12,
                0,
                96,
                224,
                416,
                0,
                96,
                224,
                ((self.i32(editor + field::SceneEditor_menuAlpha) / 2) as u32).wrapping_shl(24)
                    | 0xffffff,
            );
            self.setBlendMode(1);
            self.drawSprite(376, 8, 0, 96, 224, 416, 0, 96, 224, color);
            self.bindTexture(80);
            self.drawSprite(
                384,
                ((self.i32(editor + field::SceneEditor_selection) + 1) * 24) as i16,
                0,
                80,
                24,
                0,
                128,
                80,
                24,
                color,
            );
            self.bindTexture(82);
            self.drawSprite(384, 24, 0, 80, 192, 336, 0, 80, 192, color);
            self.bindTexture(80);
            self.drawSprite(
                408,
                (8.0f32 - self.f32(data::sceneArrowOffset)) as i16,
                0,
                32,
                16,
                64,
                0,
                32,
                16,
                color,
            );
            self.drawSprite(
                408,
                (216.0f32 + self.f32(data::sceneArrowOffset)) as i16,
                0,
                32,
                16,
                64,
                16,
                32,
                16,
                color,
            );
            cursorY15 = self.i32(editor + field::SceneEditor_selection) * 24;
            cursorX15 = 455;
            cursorX15 = cursorX15
                + self.i32(data::sceneCursorX + self.i32(editor + field::SceneEditor_cursor) * 4);
            cursorY15 = cursorY15
                + self.i32(data::sceneCursorY + self.i32(editor + field::SceneEditor_cursor) * 4);
            self.bindTexture(80);
            self.drawSprite(
                cursorX15 as i16,
                cursorY15 as i16,
                0,
                32,
                48,
                80,
                96,
                32,
                48,
                0xffffffff,
            );
            if self.i32(editor + field::SceneEditor_cursor) != 0 {
                self.put_i32(
                    editor + field::SceneEditor_cursor,
                    self.i32(editor + field::SceneEditor_cursor).wrapping_sub(1),
                );
            }
        }
        if self.i32(editor + field::SceneEditor_step) == 21 {
            self.put_i32(
                editor + field::SceneEditor_helpAlpha,
                if (self.i32(editor + field::SceneEditor_helpAlpha) + 32) < 0 {
                    0
                } else if (self.i32(editor + field::SceneEditor_helpAlpha) + 32) > 255 {
                    255
                } else {
                    self.i32(editor + field::SceneEditor_helpAlpha) + 32
                },
            );
        } else {
            self.put_i32(
                editor + field::SceneEditor_helpAlpha,
                if (self.i32(editor + field::SceneEditor_helpAlpha) - 32) < 0 {
                    0
                } else if (self.i32(editor + field::SceneEditor_helpAlpha) - 32) > 255 {
                    255
                } else {
                    self.i32(editor + field::SceneEditor_helpAlpha) - 32
                },
            );
        }
        if self.i32(editor + field::SceneEditor_helpAlpha) != 0 {
            color = (self.i32(editor + field::SceneEditor_helpAlpha) as u32).wrapping_shl(24)
                | 0xffffff;
            self.bindTexture(86);
            self.drawSprite(
                64,
                48,
                0,
                416,
                192,
                0,
                self.i32(editor + field::SceneEditor_helpScroll) as u16,
                416,
                192,
                color,
            );
            self.bindTexture(80);
            self.drawSprite(
                224,
                (32.0f32 - self.f32(data::sceneArrowOffset)) as i16,
                0,
                32,
                16,
                64,
                0,
                32,
                16,
                color,
            );
            self.drawSprite(
                224,
                (240.0f32 + self.f32(data::sceneArrowOffset)) as i16,
                0,
                32,
                16,
                64,
                16,
                32,
                16,
                color,
            );
        }
        self.bindTexture(80);
        self.drawSprite(176, 0, 0, 128, 48, 0, 176, 128, 48, 0xffffffff);
        self.resetFont();
    }
}
