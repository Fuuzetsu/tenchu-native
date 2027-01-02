use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn readItemPack(&self, task: i32) {
        let mut i: i32 = 0;
        let mut base: i32 = 0;
        let mut count: i32 = 0;
        let load: i32 = task;
        let mut choice1 = self.u16(load + field::ModelLoad_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if 0 < self.requestRead(
                        data::itemArchivePath,
                        self.i32(
                            (data::modelResources
                                + (self.u16(load + field::ModelLoad_index) as i32) * 340)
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
                                    + (self.u16(load + field::ModelLoad_index) as i32) * 340)
                                    + field::ModelResource_data,
                                self.i32(
                                    (data::modelResources
                                        + (self.u16(load + field::ModelLoad_index) as i32) * 340)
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
                        self.put_u16(load + field::ModelLoad_step, 2);
                    }
                    break 'cases1;
                }
                2 => {
                    count = 0;
                    base = (self.u16(load + field::ModelLoad_index) as i32) * 4;
                    i = 0;
                    'cycle2: while i < 4 {
                        if self
                            .i32((data::modelTextures + (base + i) * 8) + field::ArchiveRange_size)
                            != 0
                        {
                            count = count.wrapping_add(1);
                        }
                        i = i.wrapping_add(1);
                    }
                    self.put_u32(
                        (data::modelResources
                            + (self.u16(load + field::ModelLoad_index) as i32) * 340)
                            + field::ModelResource_textureBase,
                        (base + 287) as u32,
                    );
                    self.put_i32(
                        (data::modelResources
                            + (self.u16(load + field::ModelLoad_index) as i32) * 340)
                            + field::ModelResource_textureCount,
                        count,
                    );
                    self.put_u16(
                        load + field::ModelLoad_step,
                        self.u16(load + field::ModelLoad_step).wrapping_add(1),
                    );
                    break 'cases1;
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.put_u16(
                        load + field::ModelLoad_step,
                        self.u16(load + field::ModelLoad_step).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if self.i32(
                        (data::modelResources
                            + (self.u16(load + field::ModelLoad_index) as i32) * 340)
                            + field::ModelResource_data,
                    ) != 0
                    {
                        self.relocateItemPack(self.i32(
                            (data::modelResources
                                + (self.u16(load + field::ModelLoad_index) as i32) * 340)
                                + field::ModelResource_data,
                        ));
                    }
                    self.markModelReady(self.u16(load + field::ModelLoad_index) as i32);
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
    pub(crate) fn cancelItemLoad(&self, task: i32) -> i32 {
        let load: i32 = task;
        match self.u16(load + field::ModelLoad_step) as i32 {
            0 => {
                self.put_u16(load + field::ModelLoad_step, 4);
            }
            1 => {
                if self.u8(load + field::ModelLoad_cancelReady) != 0 {
                    self.put_u16(load + field::ModelLoad_step, 4);
                }
            }
            2 => {
                self.put_u16(load + field::ModelLoad_step, 4);
            }
            4 => {
                if self.i32(
                    (data::modelResources + (self.u16(load + field::ModelLoad_index) as i32) * 340)
                        + field::ModelResource_data,
                ) != 0
                {
                    self.relocateItemPack(self.i32(
                        (data::modelResources
                            + (self.u16(load + field::ModelLoad_index) as i32) * 340)
                            + field::ModelResource_data,
                    ));
                    self.markModelReady(self.u16(load + field::ModelLoad_index) as i32);
                    {
                        let place = (data::modelResources
                            + (self.u16(load + field::ModelLoad_index) as i32) * 340)
                            + field::ModelResource_flags;
                        self.put_u32(place, self.u32(place) | 0x8000);
                    };
                }
                {
                    let place = (data::modelResources
                        + (self.u16(load + field::ModelLoad_index) as i32) * 340)
                        + field::ModelResource_flags;
                    self.put_u32(place, self.u32(place) & ((!2048) as u32));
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
    pub(crate) fn loadItemPack(&self, index: i32) -> i32 {
        let mut load: i32 = 0;
        self.put_i32(
            (data::modelResources + index * 340) + field::ModelResource_data,
            0,
        );
        self.put_u32(
            (data::modelResources + index * 340) + field::ModelResource_modelParam,
            0,
        );
        self.put_i32(
            (data::modelResources + index * 340) + field::ModelResource_eventOffsets,
            0,
        );
        self.put_i32(
            (data::modelResources + index * 340) + field::ModelResource_motions,
            0,
        );
        self.put_i32(
            data::pendingModelLoads,
            self.i32(data::pendingModelLoads).wrapping_add(1),
        );
        load = self.createTask(
            data::readItemPack,
            4097,
            104,
            0,
            2,
            data::itemLoadName,
            data::cancelItemLoad,
            data::cancelItemLoad,
            0,
        );
        self.put_u16(load + field::ModelLoad_step, 0);
        self.put_u16(load + field::ModelLoad_index, index as u16);
        self.put_u8(load + field::ModelLoad_ready, 0);
        self.put_u8(load + field::ModelLoad_cancelReady, 0);
        self.put_i16(
            load + field::ModelLoad_order,
            self.i32(data::pendingModelLoads) as i16,
        );
        if self.i32(
            ((data::modelFiles + index * 24) + field::ModelFiles_model) + field::ArchiveRange_size,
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
        }
        if self.i32(
            ((data::modelFiles + index * 24) + field::ModelFiles_model) + field::ArchiveRange_size,
        ) != 0
        {
            self.put_i32(
                (data::modelResources + index * 340) + field::ModelResource_buffer,
                self.gameAlloc(
                    self.i32(
                        ((data::modelFiles + index * 24) + field::ModelFiles_model)
                            + field::ArchiveRange_size,
                    ),
                    0,
                ),
            );
        } else {
            self.put_i32(
                (data::modelResources + index * 340) + field::ModelResource_buffer,
                0,
            );
        }
        self.put_u32(
            load + field::ModelLoad_size,
            self.i32(
                ((data::modelFiles + index * 24) + field::ModelFiles_model)
                    + field::ArchiveRange_size,
            ) as u32,
        );
        {
            let place = (data::modelResources + index * 340) + field::ModelResource_flags;
            self.put_u32(place, self.u32(place) | 2048);
        };
        1
    }
}
