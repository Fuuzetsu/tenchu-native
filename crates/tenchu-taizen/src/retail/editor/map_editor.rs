use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startMapEditor(&self, next: i32) {
        let editor: i32 = self.createTask(
            data::loadMapEditor,
            0x61a8,
            0x3950,
            0,
            2,
            data::mapEditorName,
            0,
            0,
            0,
        );
        self.put_i32(editor + field::MapEditor_step, 31);
        self.put_i32(editor + field::MapEditor_next, next);
        self.put_i32(editor + field::MapEditor_nextIcon, 0);
    }
    pub(crate) fn loadMapEditor(&self, task: i32) {
        let mut i: i32 = 0;
        let mut data: i32 = 0;
        let mut model: i32 = 0;
        let mut icon: i32 = 0;
        let editor: i32 = task;
        let mut choice1 = self.i32(editor + field::MapEditor_step);
        'cases1: loop {
            match choice1 {
                31 => {
                    self.setupMapCharacters();
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) | 0x1000000);
                    };
                    self.initStageMap(
                        0,
                        0,
                        self.i8(data::currentStage + field::MissionStage_mapMode) as i32,
                        10000.0f32,
                    );
                    self.put_i32(editor + field::MapEditor_step, 32);
                    break 'cases1;
                }
                32 => {
                    self.put_i32(editor + field::MapEditor_result, 0);
                    self.loadMapAssets(
                        self.i8(data::currentStage + field::MissionStage_mapMode) as i32,
                        editor + field::MapEditor_result,
                    );
                    self.put_i32(editor + field::MapEditor_step, 33);
                    break 'cases1;
                }
                33 => {
                    if self.i32(editor + field::MapEditor_result) != 0 {
                        self.put_i32(editor + field::MapEditor_step, 46);
                    }
                    break 'cases1;
                }
                46 => {
                    self.put_i32(editor + field::MapEditor_step, 47);
                    break 'cases1;
                }
                47 => {
                    i = 0;
                    'cycle2: while i < self.i32(data::itemPlacementCount) {
                        self.initItemModel((editor + field::MapEditor_items) + i * 304, 70, 1);
                        i = i.wrapping_add(1);
                    }
                    self.buildMapLists();
                    self.put_i32(editor + field::MapEditor_step, 39);
                    break 'cases1;
                }
                39 => {
                    self.put_i32(editor + field::MapEditor_result, 0);
                    self.put_i32(
                        editor + field::MapEditor_modelData,
                        self.gameAlloc(0x8000, 1),
                    );
                    self.put_i32(editor + field::MapEditor_step, 40);
                    break 'cases1;
                }
                40 => {
                    if 0 < self.requestRead(
                        data::editorModelFile,
                        self.i32(editor + field::MapEditor_modelData),
                        0,
                        0x8000,
                        editor + field::MapEditor_result,
                    ) {
                        self.put_i32(editor + field::MapEditor_step, 41);
                    }
                    break 'cases1;
                }
                41 => {
                    if self.i32(editor + field::MapEditor_result) != 0 {
                        i = 0;
                        'cycle3: while i < 18 {
                            data = self.i32(editor + field::MapEditor_modelData)
                                + self.i32(
                                    (data::editorModelEntries + i * 8) + field::ModelEntry_offset,
                                ) * 1;
                            model = (editor + field::MapEditor_models) + i * 12;
                            self.linkModel(model, data);
                            i = i.wrapping_add(1);
                        }
                        self.put_i32(editor + field::MapEditor_step, 48);
                    }
                    break 'cases1;
                }
                48 => {
                    self.put_i32(editor + field::MapEditor_result, 0);
                    self.loadTextureGroup(
                        data::mapEditorTextures,
                        data::mapEditorArchive,
                        editor + field::MapEditor_result,
                    );
                    self.put_i32(editor + field::MapEditor_step, 49);
                    break 'cases1;
                }
                49 => {
                    if self.i32(editor + field::MapEditor_result) != 0 {
                        if (((self.i8(data::currentStage + field::MissionStage_missionType)
                            as i32)
                            == 4)
                            || ((self.i8(data::currentStage + field::MissionStage_missionType)
                                as i32)
                                == 14))
                            || ((self.i8(data::currentStage + field::MissionStage_missionType)
                                as i32)
                                == 13)
                        {
                            self.put_i32(
                                editor + field::MapEditor_iconCount,
                                (self.i8((self.i32(data::mapData) + 278200)
                                    + field::MapData_characterCount)
                                    as i32)
                                    + 1,
                            );
                        } else {
                            self.put_i32(
                                editor + field::MapEditor_iconCount,
                                self.i8((self.i32(data::mapData) + 278200)
                                    + field::MapData_characterCount)
                                    as i32,
                            );
                        }
                        self.put_i32(editor + field::MapEditor_step, 50);
                    }
                    break 'cases1;
                }
                50 => {
                    self.put_i32(editor + field::MapEditor_result, 0);
                    i = self.i32(
                        data::specialCharacters + self.i32(editor + field::MapEditor_nextIcon) * 4,
                    );
                    if i == -1 {
                        if self.i32(editor + field::MapEditor_nextIcon) == 0 {
                            i = 2;
                        } else {
                            i = 1
                        }
                    }
                    i = self.i32(data::editorCharacterIndex + i * 4);
                    icon = data::editorCharacterIcons + i * 16;
                    self.loadTexture(
                        853 + self.i32(editor + field::MapEditor_nextIcon),
                        data::mapEditorArchive,
                        self.i32(icon + field::TextureEntry_offset),
                        self.i32(icon + field::TextureEntry_size),
                        0,
                        editor + field::MapEditor_result,
                    );
                    self.put_i32(editor + field::MapEditor_step, 51);
                    break 'cases1;
                    choice1 = 51;
                    continue 'cases1;
                }
                51 => {
                    if self.i32(editor + field::MapEditor_result) != 0 {
                        self.put_i32(
                            editor + field::MapEditor_nextIcon,
                            self.i32(editor + field::MapEditor_nextIcon).wrapping_add(1),
                        );
                        if self.i32(editor + field::MapEditor_nextIcon)
                            < self.i32(editor + field::MapEditor_iconCount)
                        {
                            self.put_i32(editor + field::MapEditor_step, 50);
                        } else {
                            self.put_i32(editor + field::MapEditor_step, 56);
                        }
                    }
                    break 'cases1;
                }
                56 => {
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                    };
                    self.startMusic(data::mapEditorTrack, 0);
                    self.requestFade(5, 0x20000000);
                    self.put_i32(editor + field::MapEditor_step, 57);
                    break 'cases1;
                }
                57 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(editor + field::MapEditor_step, 58);
                    }
                    break 'cases1;
                }
                58 => {
                    self.put_i32(editor + field::MapEditor_step, 0);
                    self.put_i32(
                        (editor + field::MapEditor_task) + field::Task_update,
                        data::updateMapEditor,
                    );
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
