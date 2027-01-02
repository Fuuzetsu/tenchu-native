use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn loadMapAssets(&self, index: i32, done: i32) {
        let load: i32 = self.createTask(data::loadMapStep, 4096, 108, 0, 2, 0x1fdfb8, 0, 0, 0);
        self.put_i32(load + field::MapLoad_step, 0);
        self.put_i32(load + field::MapLoad_done, done);
        self.put_i32(load + field::MapLoad_index, index);
        self.put_i32(load + field::MapLoad_files, data::mapFiles + index * 64);
        self.put_i32(load + field::MapLoad_terrainSize, 0);
        self.put_i32(load + field::MapLoad_objectSize, 0);
    }
    pub(crate) fn loadMapStep(&self, task: i32) {
        let mut i: i32 = 0;
        let mut dest: i32 = 0;
        let mut dest2: i32 = 0;
        let load: i32 = task;
        let vram: i32 = self.sceGeEdramGetAddr();
        let mut choice1 = self.i32(load + field::MapLoad_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    if self.i32(data::terrainModelCount) != 0 {
                        self.gameFree(self.i32(data::terrainModels));
                        self.put_i32(data::terrainModelCount, 0);
                    }
                    if self.i32(data::objectModelCount) != 0 {
                        self.gameFree(self.i32(data::tileModels));
                        self.put_i32(data::objectModelCount, 0);
                    }
                    if self.i32(data::mapTextureCount) != 0 {
                        self.freeTextureGroup(self.i32(
                            (data::mapFiles + self.i32(data::loadedMap) * 64)
                                + field::MapFiles_textures,
                        ));
                        self.put_i32(data::mapTextureCount, 0);
                    }
                    if self.i32(data::hasExtraData) != 0 {
                        self.gameFree(self.i32(data::extraData));
                        self.put_i32(data::hasExtraData, 0);
                    }
                    self.put_i32(
                        data::terrainModels,
                        self.gameAlloc(
                            ((self.i32(
                                (self.i32(load + field::MapLoad_files) + field::MapFiles_terrain)
                                    + field::ModelFile_count,
                            ) + 1) as u32)
                                .wrapping_mul(12) as i32,
                            0,
                        ),
                    );
                    self.put_i32(
                        data::tileModels,
                        self.gameAlloc(
                            ((self.i32(
                                (self.i32(load + field::MapLoad_files) + field::MapFiles_objects)
                                    + field::ModelFile_count,
                            ) + 1) as u32)
                                .wrapping_mul(12) as i32,
                            0,
                        ),
                    );
                    self.put_i32(load + field::MapLoad_step, 1);
                    break 'cases1;
                }
                1 => {
                    self.put_i32(
                        load + field::MapLoad_data,
                        self.gameAlloc(
                            self.i32(
                                (self.i32(load + field::MapLoad_files) + field::MapFiles_terrain)
                                    + field::ModelFile_size,
                            ),
                            2,
                        ),
                    );
                    self.put_i32(
                        load + field::MapLoad_terrainSize,
                        self.i32(
                            (self.i32(load + field::MapLoad_files) + field::MapFiles_terrain)
                                + field::ModelFile_size,
                        ),
                    );
                    self.put_i32(load + field::MapLoad_ready, 0);
                    self.put_i32(load + field::MapLoad_step, 2);
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if 0 < self.requestRead(
                        self.i32(
                            (self.i32(load + field::MapLoad_files) + field::MapFiles_terrain)
                                + field::ModelFile_path,
                        ),
                        self.i32(load + field::MapLoad_data),
                        0,
                        self.i32(
                            (self.i32(load + field::MapLoad_files) + field::MapFiles_terrain)
                                + field::ModelFile_size,
                        ),
                        load + field::MapLoad_ready,
                    ) {
                        self.put_i32(load + field::MapLoad_step, 3);
                    }
                    break 'cases1;
                }
                3 => {
                    if self.i32(load + field::MapLoad_ready) != 0 {
                        if self.i32(
                            (self.i32(load + field::MapLoad_files) + field::MapFiles_terrain)
                                + field::ModelFile_size,
                        ) <= 0x90000
                        {
                            dest = vram + 0x154000 * 1;
                            self.sceKernelDcacheWritebackAll();
                            self.memcpy(
                                dest,
                                self.i32(load + field::MapLoad_data),
                                self.i32(
                                    (self.i32(load + field::MapLoad_files)
                                        + field::MapFiles_terrain)
                                        + field::ModelFile_size,
                                ) as u32,
                            );
                            self.gameFree(self.i32(load + field::MapLoad_data));
                            self.put_i32(load + field::MapLoad_data, dest);
                        } else {
                            self.put_i32(data::terrainData, self.i32(load + field::MapLoad_data));
                            self.put_i32(load + field::MapLoad_terrainSize, 0);
                        }
                        i = 0;
                        'cycle2: while i < self.i32(
                            (self.i32(load + field::MapLoad_files) + field::MapFiles_terrain)
                                + field::ModelFile_count,
                        ) {
                            self.linkModel(
                                self.i32(data::terrainModels) + (i + 1) * 12,
                                self.i32(load + field::MapLoad_data)
                                    + self.i32(
                                        (self.i32(
                                            (self.i32(load + field::MapLoad_files)
                                                + field::MapFiles_terrain)
                                                + field::ModelFile_entries,
                                        ) + i * 8)
                                            + field::ModelEntry_offset,
                                    ) * 1,
                            );
                            i = i.wrapping_add(1);
                        }
                        self.put_i32(
                            data::terrainModelCount,
                            self.i32(
                                (self.i32(load + field::MapLoad_files) + field::MapFiles_terrain)
                                    + field::ModelFile_count,
                            ),
                        );
                        self.put_i32(load + field::MapLoad_step, 4);
                    }
                    break 'cases1;
                }
                4 => {
                    self.put_i32(
                        load + field::MapLoad_data,
                        self.gameAlloc(
                            self.i32(
                                (self.i32(load + field::MapLoad_files) + field::MapFiles_objects)
                                    + field::ModelFile_size,
                            ),
                            2,
                        ),
                    );
                    self.put_i32(
                        load + field::MapLoad_objectSize,
                        self.i32(
                            (self.i32(load + field::MapLoad_files) + field::MapFiles_objects)
                                + field::ModelFile_size,
                        ),
                    );
                    self.put_i32(load + field::MapLoad_ready, 0);
                    self.put_i32(load + field::MapLoad_step, 5);
                    break 'cases1;
                }
                5 => {
                    if 0 < self.requestRead(
                        self.i32(
                            (self.i32(load + field::MapLoad_files) + field::MapFiles_objects)
                                + field::ModelFile_path,
                        ),
                        self.i32(load + field::MapLoad_data),
                        0,
                        self.i32(
                            (self.i32(load + field::MapLoad_files) + field::MapFiles_objects)
                                + field::ModelFile_size,
                        ),
                        load + field::MapLoad_ready,
                    ) {
                        self.put_i32(load + field::MapLoad_step, 6);
                    }
                    break 'cases1;
                }
                6 => {
                    if self.i32(load + field::MapLoad_ready) != 0 {
                        if self.i32(
                            (self.i32(load + field::MapLoad_files) + field::MapFiles_objects)
                                + field::ModelFile_size,
                        ) <= (0x90000 - self.i32(load + field::MapLoad_terrainSize))
                        {
                            dest2 = (vram + self.i32(load + field::MapLoad_terrainSize) * 1)
                                + 0x154000 * 1;
                            self.sceKernelDcacheWritebackAll();
                            self.memcpy(
                                dest2,
                                self.i32(load + field::MapLoad_data),
                                self.i32(
                                    (self.i32(load + field::MapLoad_files)
                                        + field::MapFiles_objects)
                                        + field::ModelFile_size,
                                ) as u32,
                            );
                            self.gameFree(self.i32(load + field::MapLoad_data));
                            self.put_i32(load + field::MapLoad_data, dest2);
                        } else {
                            self.put_i32(data::objectData, self.i32(load + field::MapLoad_data));
                        }
                        i = 0;
                        'cycle3: while i < self.i32(
                            (self.i32(load + field::MapLoad_files) + field::MapFiles_objects)
                                + field::ModelFile_count,
                        ) {
                            self.linkModel(
                                self.i32(data::tileModels) + (i + 1) * 12,
                                self.i32(load + field::MapLoad_data)
                                    + self.i32(
                                        (self.i32(
                                            (self.i32(load + field::MapLoad_files)
                                                + field::MapFiles_objects)
                                                + field::ModelFile_entries,
                                        ) + i * 8)
                                            + field::ModelEntry_offset,
                                    ) * 1,
                            );
                            i = i.wrapping_add(1);
                        }
                        self.put_i32(
                            data::objectModelCount,
                            self.i32(
                                (self.i32(load + field::MapLoad_files) + field::MapFiles_objects)
                                    + field::ModelFile_count,
                            ),
                        );
                        self.put_i32(load + field::MapLoad_step, 7);
                    }
                    break 'cases1;
                }
                7 => {
                    self.put_i32(load + field::MapLoad_ready, 0);
                    self.put_i32(load + field::MapLoad_step, 8);
                    break 'cases1;
                }
                8 => {
                    self.loadTextureGroup(
                        self.i32(self.i32(load + field::MapLoad_files) + field::MapFiles_textures),
                        self.i32(
                            self.i32(load + field::MapLoad_files) + field::MapFiles_texturePath,
                        ),
                        load + field::MapLoad_ready,
                    );
                    self.put_i32(load + field::MapLoad_step, 9);
                    break 'cases1;
                }
                9 => {
                    if self.i32(load + field::MapLoad_ready) != 0 {
                        self.put_i32(
                            data::mapTextureCount,
                            self.i32(
                                self.i32(load + field::MapLoad_files)
                                    + field::MapFiles_textureCount,
                            ),
                        );
                        self.put_i32(data::loadedMap, self.i32(load + field::MapLoad_index));
                        self.put_i32(load + field::MapLoad_step, 10);
                    }
                    break 'cases1;
                }
                10 => {
                    if self.i32(
                        (self.i32(load + field::MapLoad_files) + field::MapFiles_extra)
                            + field::ModelFile_path,
                    ) == 0
                    {
                        self.put_i32(load + field::MapLoad_step, 13);
                    } else {
                        self.put_i32(
                            load + field::MapLoad_data,
                            self.gameAlloc(
                                self.i32(
                                    (self.i32(load + field::MapLoad_files) + field::MapFiles_extra)
                                        + field::ModelFile_size,
                                ),
                                2,
                            ),
                        );
                        self.put_i32(load + field::MapLoad_ready, 0);
                        self.put_i32(load + field::MapLoad_step, 11);
                    }
                    break 'cases1;
                }
                11 => {
                    if 0 < self.requestRead(
                        self.i32(
                            (self.i32(load + field::MapLoad_files) + field::MapFiles_extra)
                                + field::ModelFile_path,
                        ),
                        self.i32(load + field::MapLoad_data),
                        0,
                        self.i32(
                            (self.i32(load + field::MapLoad_files) + field::MapFiles_extra)
                                + field::ModelFile_size,
                        ),
                        load + field::MapLoad_ready,
                    ) {
                        self.put_i32(load + field::MapLoad_step, 12);
                    }
                    break 'cases1;
                }
                12 => {
                    if self.i32(load + field::MapLoad_ready) != 0 {
                        self.put_i32(data::extraData, self.i32(load + field::MapLoad_data));
                        self.put_i32(data::hasExtraData, 1);
                        self.put_i32(load + field::MapLoad_step, 13);
                    }
                    break 'cases1;
                }
                13 => {
                    self.buildTextureLists();
                    self.put_i32(self.i32(load + field::MapLoad_done), 1);
                    self.endTask(task);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn freeMapAssets(&self) {
        if self.i32(data::terrainModelCount) != 0 {
            self.gameFree(self.i32(data::terrainModels));
            if self.i32(data::terrainData) != 0 {
                self.gameFree(self.i32(data::terrainData));
                self.put_i32(data::terrainData, 0);
            }
            self.put_i32(data::terrainModelCount, 0);
        }
        if self.i32(data::objectModelCount) != 0 {
            self.gameFree(self.i32(data::tileModels));
            if self.i32(data::objectData) != 0 {
                self.gameFree(self.i32(data::objectData));
                self.put_i32(data::objectData, 0);
            }
            self.put_i32(data::objectModelCount, 0);
        }
        if self.i32(data::mapTextureCount) != 0 {
            self.freeTextureGroup(
                self.i32(
                    (data::mapFiles + self.i32(data::loadedMap) * 64) + field::MapFiles_textures,
                ),
            );
            self.put_i32(data::mapTextureCount, 0);
        }
        if self.i32(data::hasExtraData) != 0 {
            self.gameFree(self.i32(data::extraData));
            self.put_i32(data::hasExtraData, 0);
        }
        self.put_i32(data::loadedMap, -1);
    }
}
