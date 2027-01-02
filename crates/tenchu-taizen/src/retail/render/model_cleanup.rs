use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initModelResources(&self) {
        let mut i: i32 = 0;
        let mut slot: i32 = 0;
        self.put_i32(data::pendingModelLoads, 0);
        i = 0;
        'cycle1: while i < 83 {
            self.put_i32(
                (data::modelResources + i * 340) + field::ModelResource_data,
                0,
            );
            self.put_u32(
                (data::modelResources + i * 340) + field::ModelResource_modelParam,
                0,
            );
            self.put_i32(
                (data::modelResources + i * 340) + field::ModelResource_motions,
                0,
            );
            self.put_i32(
                (data::modelResources + i * 340) + field::ModelResource_eventOffsets,
                0,
            );
            self.put_u32(
                (data::modelResources + i * 340) + field::ModelResource_flags,
                0,
            );
            self.put_i32(
                (data::modelResources + i * 340) + field::ModelResource_reserved14C,
                0,
            );
            self.put_i32(
                (data::modelResources + i * 340) + field::ModelResource_reserved2C,
                -1,
            );
            'cycle2: loop {
                slot = 0;
                'cycle3: while slot < 4 {
                    self.put_i32(
                        ((data::modelResources + i * 340) + field::ModelResource_sets) + slot * 4,
                        -1,
                    );
                    slot = slot.wrapping_add(1);
                }
                slot = 0;
                'cycle4: while slot < 2 {
                    self.put_i32(
                        ((data::modelResources + i * 340) + field::ModelResource_slots20)
                            + slot * 4,
                        -1,
                    );
                    slot = slot.wrapping_add(1);
                }
                self.put_i32(
                    (data::modelResources + i * 340) + field::ModelResource_reserved28,
                    -1,
                );
                slot = 0;
                'cycle5: while slot < 9 {
                    self.put_i32(
                        (((data::modelResources + i * 340) + field::ModelResource_slots38) + 0)
                            + slot * 4,
                        self.put_i32(
                            (((data::modelResources + i * 340) + field::ModelResource_slots38)
                                + 36)
                                + slot * 4,
                            -1,
                        ),
                    );
                    self.put_i32(
                        (((data::modelResources + i * 340) + field::ModelResource_slots80) + 0)
                            + slot * 4,
                        self.put_i32(
                            (((data::modelResources + i * 340) + field::ModelResource_slots80)
                                + 36)
                                + slot * 4,
                            -1,
                        ),
                    );
                    slot = slot.wrapping_add(1);
                }
                slot = 0;
                'cycle6: while slot < 2 {
                    self.put_i32(
                        ((data::modelResources + i * 340) + field::ModelResource_slotsC8)
                            + slot * 4,
                        self.put_i32(
                            ((data::modelResources + i * 340) + field::ModelResource_slotsD0)
                                + slot * 4,
                            -1,
                        ),
                    );
                    slot = slot.wrapping_add(1);
                }
                slot = 0;
                'cycle7: while slot < 7 {
                    self.put_i32(
                        ((data::modelResources + i * 340) + field::ModelResource_slotsD8)
                            + slot * 4,
                        self.put_i32(
                            ((data::modelResources + i * 340) + field::ModelResource_slotsF4)
                                + slot * 4,
                            -1,
                        ),
                    );
                    slot = slot.wrapping_add(1);
                }
                slot = 0;
                'cycle8: while slot < 8 {
                    self.put_i32(
                        ((data::modelResources + i * 340) + field::ModelResource_variants)
                            + slot * 4,
                        -1,
                    );
                    slot = slot.wrapping_add(1);
                }
                slot = 0;
                'cycle9: while slot < 4 {
                    self.put_i32(
                        ((data::modelResources + i * 340) + field::ModelResource_partSlots)
                            + slot * 4,
                        -1,
                    );
                    slot = slot.wrapping_add(1);
                }
                if !(0 != 0) {
                    break 'cycle2;
                }
            }
            self.put_u32(
                (data::modelResources + i * 340) + field::ModelResource_textureBase,
                0xffffffff,
            );
            self.put_i32(
                (data::modelResources + i * 340) + field::ModelResource_textureCount,
                -1,
            );
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn releaseModelResources(&self) -> i32 {
        let mut released: i32 = 1;
        let mut i: i32 = 0;
        'cycle1: while i < 83 {
            released = released * self.releaseModelResource(i);
            i = i.wrapping_add(1);
        }
        released
    }
    pub(crate) fn releaseModelResource(&self, index: i32) -> i32 {
        let mut i: i32 = 0;
        let mut base: i32 = 0;
        let mut count: i32 = 0;
        if (self.u32((data::modelResources + index * 340) + field::ModelResource_flags) & 8192) != 0
        {
            self.put_i32(
                (data::modelResources + index * 340) + field::ModelResource_data,
                0,
            );
            self.put_u32(
                (data::modelResources + index * 340) + field::ModelResource_modelParam,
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
            self.put_u32(
                (data::modelResources + index * 340) + field::ModelResource_flags,
                0,
            );
            'cycle1: loop {
                i = 0;
                'cycle2: while i < 4 {
                    self.put_i32(
                        ((data::modelResources + index * 340) + field::ModelResource_sets) + i * 4,
                        -1,
                    );
                    i = i.wrapping_add(1);
                }
                i = 0;
                'cycle3: while i < 2 {
                    self.put_i32(
                        ((data::modelResources + index * 340) + field::ModelResource_slots20)
                            + i * 4,
                        -1,
                    );
                    i = i.wrapping_add(1);
                }
                self.put_i32(
                    (data::modelResources + index * 340) + field::ModelResource_reserved28,
                    -1,
                );
                i = 0;
                'cycle4: while i < 9 {
                    self.put_i32(
                        (((data::modelResources + index * 340) + field::ModelResource_slots38) + 0)
                            + i * 4,
                        self.put_i32(
                            (((data::modelResources + index * 340) + field::ModelResource_slots38)
                                + 36)
                                + i * 4,
                            -1,
                        ),
                    );
                    self.put_i32(
                        (((data::modelResources + index * 340) + field::ModelResource_slots80) + 0)
                            + i * 4,
                        self.put_i32(
                            (((data::modelResources + index * 340) + field::ModelResource_slots80)
                                + 36)
                                + i * 4,
                            -1,
                        ),
                    );
                    i = i.wrapping_add(1);
                }
                i = 0;
                'cycle5: while i < 2 {
                    self.put_i32(
                        ((data::modelResources + index * 340) + field::ModelResource_slotsC8)
                            + i * 4,
                        self.put_i32(
                            ((data::modelResources + index * 340) + field::ModelResource_slotsD0)
                                + i * 4,
                            -1,
                        ),
                    );
                    i = i.wrapping_add(1);
                }
                i = 0;
                'cycle6: while i < 7 {
                    self.put_i32(
                        ((data::modelResources + index * 340) + field::ModelResource_slotsD8)
                            + i * 4,
                        self.put_i32(
                            ((data::modelResources + index * 340) + field::ModelResource_slotsF4)
                                + i * 4,
                            -1,
                        ),
                    );
                    i = i.wrapping_add(1);
                }
                i = 0;
                'cycle7: while i < 8 {
                    self.put_i32(
                        ((data::modelResources + index * 340) + field::ModelResource_variants)
                            + i * 4,
                        -1,
                    );
                    i = i.wrapping_add(1);
                }
                i = 0;
                'cycle8: while i < 4 {
                    self.put_i32(
                        ((data::modelResources + index * 340) + field::ModelResource_partSlots)
                            + i * 4,
                        -1,
                    );
                    i = i.wrapping_add(1);
                }
                if !(0 != 0) {
                    break 'cycle1;
                }
            }
            return 0;
        }
        if ((self.i32((data::modelResources + index * 340) + field::ModelResource_data) != 0)
            && (index != 69))
            && (index != 70)
        {
            count =
                self.i32((data::modelResources + index * 340) + field::ModelResource_textureCount);
            base = self.u32((data::modelResources + index * 340) + field::ModelResource_textureBase)
                as i32;
            i = 0;
            'cycle9: while i < count {
                self.put_i32(
                    (data::modelTextureGroup + i * 16) + field::TextureEntry_id,
                    base + i,
                );
                self.put_i32(
                    (data::modelTextureGroup + i * 16) + field::TextureEntry_type,
                    0,
                );
                i = i.wrapping_add(1);
            }
            self.put_i32(
                (data::modelTextureGroup + i * 16) + field::TextureEntry_id,
                0,
            );
            self.put_i32(
                (data::modelTextureGroup + i * 16) + field::TextureEntry_type,
                -1,
            );
            if count > 0 {
                self.freeTextureGroup(data::modelTextureGroup);
            }
        }
        if self.i32((data::modelResources + index * 340) + field::ModelResource_buffer) != 0 {
            self.gameFree(
                self.i32((data::modelResources + index * 340) + field::ModelResource_buffer),
            );
        }
        self.put_u32(
            (data::modelResources + index * 340) + field::ModelResource_flags,
            0,
        );
        self.put_i32(
            (data::modelResources + index * 340) + field::ModelResource_data,
            0,
        );
        self.put_u32(
            (data::modelResources + index * 340) + field::ModelResource_modelParam,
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
            (data::modelResources + index * 340) + field::ModelResource_buffer,
            0,
        );
        'cycle10: loop {
            i = 0;
            'cycle11: while i < 4 {
                self.put_i32(
                    ((data::modelResources + index * 340) + field::ModelResource_sets) + i * 4,
                    -1,
                );
                i = i.wrapping_add(1);
            }
            i = 0;
            'cycle12: while i < 2 {
                self.put_i32(
                    ((data::modelResources + index * 340) + field::ModelResource_slots20) + i * 4,
                    -1,
                );
                i = i.wrapping_add(1);
            }
            self.put_i32(
                (data::modelResources + index * 340) + field::ModelResource_reserved28,
                -1,
            );
            i = 0;
            'cycle13: while i < 9 {
                self.put_i32(
                    (((data::modelResources + index * 340) + field::ModelResource_slots38) + 0)
                        + i * 4,
                    self.put_i32(
                        (((data::modelResources + index * 340) + field::ModelResource_slots38)
                            + 36)
                            + i * 4,
                        -1,
                    ),
                );
                self.put_i32(
                    (((data::modelResources + index * 340) + field::ModelResource_slots80) + 0)
                        + i * 4,
                    self.put_i32(
                        (((data::modelResources + index * 340) + field::ModelResource_slots80)
                            + 36)
                            + i * 4,
                        -1,
                    ),
                );
                i = i.wrapping_add(1);
            }
            i = 0;
            'cycle14: while i < 2 {
                self.put_i32(
                    ((data::modelResources + index * 340) + field::ModelResource_slotsC8) + i * 4,
                    self.put_i32(
                        ((data::modelResources + index * 340) + field::ModelResource_slotsD0)
                            + i * 4,
                        -1,
                    ),
                );
                i = i.wrapping_add(1);
            }
            i = 0;
            'cycle15: while i < 7 {
                self.put_i32(
                    ((data::modelResources + index * 340) + field::ModelResource_slotsD8) + i * 4,
                    self.put_i32(
                        ((data::modelResources + index * 340) + field::ModelResource_slotsF4)
                            + i * 4,
                        -1,
                    ),
                );
                i = i.wrapping_add(1);
            }
            i = 0;
            'cycle16: while i < 8 {
                self.put_i32(
                    ((data::modelResources + index * 340) + field::ModelResource_variants) + i * 4,
                    -1,
                );
                i = i.wrapping_add(1);
            }
            i = 0;
            'cycle17: while i < 4 {
                self.put_i32(
                    ((data::modelResources + index * 340) + field::ModelResource_partSlots) + i * 4,
                    -1,
                );
                i = i.wrapping_add(1);
            }
            if !(0 != 0) {
                break 'cycle10;
            }
        }
        1
    }
}
