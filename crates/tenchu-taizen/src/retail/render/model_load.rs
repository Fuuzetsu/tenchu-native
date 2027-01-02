use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn readCharacterModel(&self, task: i32) {
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        let mut base: i32 = 0;
        let load: i32 = task;
        let mut choice1 = self.u16(load + field::ModelLoad_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if 0 < self.requestRead(
                        data::characterArchivePath,
                        self.i32(
                            (data::modelResources + self.i32(load + field::ModelLoad_slot) * 340)
                                + field::ModelResource_buffer,
                        ),
                        self.u32(load + field::ModelLoad_offset) as i32,
                        self.u32(load + field::ModelLoad_size) as i32,
                        load + field::ModelLoad_ready,
                    ) {
                        self.put_u16(
                            load + field::ModelLoad_step,
                            self.u16(load + field::ModelLoad_step).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                1 => {
                    if self.u8(load + field::ModelLoad_ready) != 0 {
                        if self.i32(
                            ((data::modelFiles
                                + (self.u16(load + field::ModelLoad_index) as i32) * 24)
                                + field::ModelFiles_model)
                                + field::ArchiveRange_size,
                        ) != 0
                        {
                            self.put_i32(
                                (data::modelResources
                                    + self.i32(load + field::ModelLoad_slot) * 340)
                                    + field::ModelResource_data,
                                self.i32(
                                    (data::modelResources
                                        + self.i32(load + field::ModelLoad_slot) * 340)
                                        + field::ModelResource_buffer,
                                ) + ((self.i32(
                                    ((data::modelFiles
                                        + (self.u16(load + field::ModelLoad_index) as i32) * 24)
                                        + field::ModelFiles_model)
                                        + field::ArchiveRange_offset,
                                ) as u32)
                                    .wrapping_sub(self.u32(load + field::ModelLoad_offset))
                                    as i32)
                                    * 1,
                            );
                        }
                        if self.i32(
                            ((data::modelFiles
                                + (self.u16(load + field::ModelLoad_index) as i32) * 24)
                                + field::ModelFiles_motion)
                                + field::ArchiveRange_size,
                        ) != 0
                        {
                            self.put_i32(
                                (data::modelResources
                                    + self.i32(load + field::ModelLoad_slot) * 340)
                                    + field::ModelResource_motions,
                                self.i32(
                                    (data::modelResources
                                        + self.i32(load + field::ModelLoad_slot) * 340)
                                        + field::ModelResource_buffer,
                                ) + ((self.i32(
                                    ((data::modelFiles
                                        + (self.u16(load + field::ModelLoad_index) as i32) * 24)
                                        + field::ModelFiles_motion)
                                        + field::ArchiveRange_offset,
                                ) as u32)
                                    .wrapping_sub(self.u32(load + field::ModelLoad_offset))
                                    as i32)
                                    * 1,
                            );
                        }
                        if self.i32(
                            ((data::modelFiles
                                + (self.u16(load + field::ModelLoad_index) as i32) * 24)
                                + field::ModelFiles_events)
                                + field::ArchiveRange_size,
                        ) != 0
                        {
                            self.put_i32(
                                (data::modelResources
                                    + self.i32(load + field::ModelLoad_slot) * 340)
                                    + field::ModelResource_eventOffsets,
                                self.i32(
                                    (data::modelResources
                                        + self.i32(load + field::ModelLoad_slot) * 340)
                                        + field::ModelResource_buffer,
                                ) + ((self.i32(
                                    ((data::modelFiles
                                        + (self.u16(load + field::ModelLoad_index) as i32) * 24)
                                        + field::ModelFiles_events)
                                        + field::ArchiveRange_offset,
                                ) as u32)
                                    .wrapping_sub(self.u32(load + field::ModelLoad_offset))
                                    as i32)
                                    * 1,
                            );
                        }
                        self.put_u16(load + field::ModelLoad_step, 6);
                    }
                    break 'cases1;
                }
                6 => {
                    count = 0;
                    base = self.i32(load + field::ModelLoad_slot) * 4;
                    i = 0;
                    'cycle2: while i < 4 {
                        if self
                            .i32((data::modelTextures + (base + i) * 8) + field::ArchiveRange_size)
                            != 0
                        {
                            self.put_i32(
                                (data::modelTextureGroup + i * 16) + field::TextureEntry_id,
                                (base + 287) + i,
                            );
                            self.put_i32(
                                (data::modelTextureGroup + i * 16) + field::TextureEntry_offset,
                                self.i32(
                                    (data::modelTextures + (base + i) * 8)
                                        + field::ArchiveRange_offset,
                                ),
                            );
                            self.put_i32(
                                (data::modelTextureGroup + i * 16) + field::TextureEntry_size,
                                self.i32(
                                    (data::modelTextures + (base + i) * 8)
                                        + field::ArchiveRange_size,
                                ),
                            );
                            self.put_i32(
                                (data::modelTextureGroup + i * 16) + field::TextureEntry_type,
                                0,
                            );
                            count = count.wrapping_add(1);
                        } else {
                            self.put_i32(
                                (data::modelTextureGroup + i * 16) + field::TextureEntry_id,
                                0,
                            );
                            self.put_i32(
                                (data::modelTextureGroup + i * 16) + field::TextureEntry_offset,
                                0,
                            );
                            self.put_i32(
                                (data::modelTextureGroup + i * 16) + field::TextureEntry_size,
                                0,
                            );
                            self.put_i32(
                                (data::modelTextureGroup + i * 16) + field::TextureEntry_type,
                                -1,
                            );
                        }
                        i = i.wrapping_add(1);
                    }
                    self.put_i32(
                        (data::modelTextureGroup + i * 16) + field::TextureEntry_id,
                        0,
                    );
                    self.put_i32(
                        (data::modelTextureGroup + i * 16) + field::TextureEntry_offset,
                        0,
                    );
                    self.put_i32(
                        (data::modelTextureGroup + i * 16) + field::TextureEntry_size,
                        0,
                    );
                    self.put_i32(
                        (data::modelTextureGroup + i * 16) + field::TextureEntry_type,
                        -1,
                    );
                    self.put_u32(
                        (data::modelResources + self.i32(load + field::ModelLoad_slot) * 340)
                            + field::ModelResource_textureBase,
                        (base + 287) as u32,
                    );
                    self.put_i32(
                        (data::modelResources + self.i32(load + field::ModelLoad_slot) * 340)
                            + field::ModelResource_textureCount,
                        count,
                    );
                    if count > 0 {
                        self.loadTextureGroup(
                            data::modelTextureGroup,
                            data::characterTexturePath,
                            load + field::ModelLoad_texturesReady,
                        );
                    } else {
                        self.put_i32(load + field::ModelLoad_texturesReady, 1);
                    }
                    self.put_u16(
                        load + field::ModelLoad_step,
                        self.u16(load + field::ModelLoad_step).wrapping_add(1),
                    );
                    break 'cases1;
                    choice1 = 7;
                    continue 'cases1;
                }
                7 => {
                    if !(self.i32(load + field::ModelLoad_texturesReady) != 0) {
                        break 'cases1;
                    }
                    self.put_u16(
                        load + field::ModelLoad_step,
                        self.u16(load + field::ModelLoad_step).wrapping_add(1),
                    );
                    choice1 = 8;
                    continue 'cases1;
                }
                8 => {
                    self.put_u32(
                        (data::modelResources + self.i32(load + field::ModelLoad_slot) * 340)
                            + field::ModelResource_modelParam,
                        0,
                    );
                    if self.i32(
                        (data::modelResources + self.i32(load + field::ModelLoad_slot) * 340)
                            + field::ModelResource_data,
                    ) != 0
                    {
                        self.registerModelPack(
                            self.i32(
                                (data::modelResources
                                    + self.i32(load + field::ModelLoad_slot) * 340)
                                    + field::ModelResource_data,
                            ),
                            self.i32(load + field::ModelLoad_slot) as u32,
                        );
                    }
                    if self.i32(
                        (data::modelResources + self.i32(load + field::ModelLoad_slot) * 340)
                            + field::ModelResource_motions,
                    ) != 0
                    {
                        self.relocateModelArchive(self.i32(
                            (data::modelResources + self.i32(load + field::ModelLoad_slot) * 340)
                                + field::ModelResource_motions,
                        ));
                    }
                    self.markModelReady(self.i32(load + field::ModelLoad_slot));
                    {
                        let place = (data::modelResources
                            + self.i32(load + field::ModelLoad_slot) * 340)
                            + field::ModelResource_flags;
                        self.put_u32(place, self.u32(place) | 0x8000);
                    };
                    self.endTask(task);
                    self.put_i32(
                        data::pendingModelLoads,
                        self.i32(data::pendingModelLoads).wrapping_sub(1),
                    );
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn cancelModelLoad(&self, task: i32) -> i32 {
        let load: i32 = task;
        match self.u16(load + field::ModelLoad_step) as i32 {
            0 | 2 | 4 => {
                self.put_u16(load + field::ModelLoad_step, 10);
            }
            1 => {
                if self.u8(load + field::ModelLoad_cancelReady) != 0 {
                    self.put_u16(load + field::ModelLoad_step, 10);
                }
            }
            3 => {
                if self.u8(load + field::ModelLoad_motionReady) != 0 {
                    self.put_u16(load + field::ModelLoad_step, 10);
                }
            }
            5 => {
                if self.u8(load + field::ModelLoad_eventsReady) != 0 {
                    self.put_u16(load + field::ModelLoad_step, 10);
                }
            }
            10 => {
                if self.i32(
                    (data::modelResources + self.i32(load + field::ModelLoad_slot) * 340)
                        + field::ModelResource_data,
                ) != 0
                {
                    self.registerModelPack(
                        self.i32(
                            (data::modelResources + self.i32(load + field::ModelLoad_slot) * 340)
                                + field::ModelResource_data,
                        ),
                        self.i32(load + field::ModelLoad_slot) as u32,
                    );
                }
                if self.i32(
                    (data::modelResources + self.i32(load + field::ModelLoad_slot) * 340)
                        + field::ModelResource_motions,
                ) != 0
                {
                    self.relocateModelArchive(self.i32(
                        (data::modelResources + self.i32(load + field::ModelLoad_slot) * 340)
                            + field::ModelResource_motions,
                    ));
                }
                self.markModelReady(self.i32(load + field::ModelLoad_slot));
                {
                    let place = (data::modelResources
                        + self.i32(load + field::ModelLoad_slot) * 340)
                        + field::ModelResource_flags;
                    self.put_u32(place, self.u32(place) | 0x8000);
                };
                self.endTask(task);
                self.put_i32(
                    data::pendingModelLoads,
                    self.i32(data::pendingModelLoads).wrapping_sub(1),
                );
                return 1;
            }
            _ => {}
        }
        0
    }
    pub(crate) fn requestModelResource(&self, index: i32) -> i32 {
        let mut size: i32 = 0;
        let mut load: i32 = 0;
        if (self.u32((data::modelResources + index * 340) + field::ModelResource_flags) & 6144) != 0
        {
            return 1;
        }
        self.put_u32(
            (data::modelResources + index * 340) + field::ModelResource_modelParam,
            0,
        );
        size = self.i32(
            ((data::modelFiles + index * 24) + field::ModelFiles_events) + field::ArchiveRange_size,
        ) + (self.i32(
            ((data::modelFiles + index * 24) + field::ModelFiles_model) + field::ArchiveRange_size,
        ) + self.i32(
            ((data::modelFiles + index * 24) + field::ModelFiles_motion) + field::ArchiveRange_size,
        ));
        self.put_i32(
            (data::modelResources + index * 340) + field::ModelResource_data,
            0,
        );
        self.put_i32(
            (data::modelResources + index * 340) + field::ModelResource_motions,
            0,
        );
        self.put_i32(
            (data::modelResources + index * 340) + field::ModelResource_eventOffsets,
            0,
        );
        self.put_i32(
            data::pendingModelLoads,
            self.i32(data::pendingModelLoads).wrapping_add(1),
        );
        load = self.createTask(
            data::readCharacterModel,
            4097,
            104,
            0,
            2,
            data::modelLoadName,
            data::cancelModelLoad,
            data::cancelModelLoad,
            0,
        );
        self.put_u16(load + field::ModelLoad_step, 0);
        self.put_u16(load + field::ModelLoad_index, index as u16);
        self.put_i32(load + field::ModelLoad_slot, index);
        self.put_u8(
            load + field::ModelLoad_cancelReady,
            self.put_u8(
                load + field::ModelLoad_ready,
                self.put_u8(
                    load + field::ModelLoad_motionReady,
                    self.put_u8(load + field::ModelLoad_eventsReady, 0),
                ),
            ),
        );
        self.put_i16(
            load + field::ModelLoad_order,
            self.i32(data::pendingModelLoads) as i16,
        );
        if self.i32(
            ((data::modelFiles + (self.u16(load + field::ModelLoad_index) as i32) * 24)
                + field::ModelFiles_model)
                + field::ArchiveRange_size,
        ) != 0
        {
            self.put_u32(
                load + field::ModelLoad_offset,
                self.i32(
                    ((data::modelFiles + (self.u16(load + field::ModelLoad_index) as i32) * 24)
                        + field::ModelFiles_model)
                        + field::ArchiveRange_offset,
                ) as u32,
            );
        } else if self.i32(
            ((data::modelFiles + (self.u16(load + field::ModelLoad_index) as i32) * 24)
                + field::ModelFiles_motion)
                + field::ArchiveRange_size,
        ) != 0
        {
            self.put_u32(
                load + field::ModelLoad_offset,
                self.i32(
                    ((data::modelFiles + (self.u16(load + field::ModelLoad_index) as i32) * 24)
                        + field::ModelFiles_motion)
                        + field::ArchiveRange_offset,
                ) as u32,
            );
        } else if self.i32(
            ((data::modelFiles + (self.u16(load + field::ModelLoad_index) as i32) * 24)
                + field::ModelFiles_events)
                + field::ArchiveRange_size,
        ) != 0
        {
            self.put_u32(
                load + field::ModelLoad_offset,
                self.i32(
                    ((data::modelFiles + (self.u16(load + field::ModelLoad_index) as i32) * 24)
                        + field::ModelFiles_events)
                        + field::ArchiveRange_offset,
                ) as u32,
            );
        }
        if size != 0 {
            self.put_i32(
                (data::modelResources + index * 340) + field::ModelResource_buffer,
                self.gameAlloc(size, 0),
            );
        } else {
            self.put_i32(
                (data::modelResources + index * 340) + field::ModelResource_buffer,
                0,
            );
        }
        self.put_u32(load + field::ModelLoad_size, size as u32);
        {
            let place = (data::modelResources + index * 340) + field::ModelResource_flags;
            self.put_u32(place, self.u32(place) | 2048);
        };
        1
    }
}
