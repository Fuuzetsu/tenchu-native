use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn registerModelPack(&self, pack: i32, index: u32) -> i32 {
        self.register_pack_at(pack, data::modelResources + index as i32 * 340)
    }
    pub(crate) fn register_pack_at(&self, pack: i32, resource: i32) -> i32 {
        let mut i: i32 = 0;
        let mut slot: i32 = 0;
        let mut present: i32 = 0;
        if (self.u32(pack + field::ModelPack_magic) & 0x7fffffff) != 0x444b3250 {
            return 0;
        }
        self.put_i32(resource + field::ModelResource_data, pack);
        i = 0;
        'cycle1: while i < 4 {
            slot = self.i32((pack + field::ModelPack_sets) + i * 4);
            if slot != -1 {
                slot = slot + pack;
                self.relocateJointSet(slot);
            }
            self.put_i32((resource + field::ModelResource_sets) + i * 4, slot);
            i = i.wrapping_add(1);
        }
        present = 0;
        i = 0;
        'cycle2: while i < 4 {
            slot = self.i32((resource + field::ModelResource_sets) + i * 4);
            if slot == -1 {
                match i {
                    0 => {
                        slot = self.i32((resource + field::ModelResource_sets) + 4);
                        if slot == -1 {
                            slot = self.i32((resource + field::ModelResource_sets) + 8);
                        }
                        if slot == -1 {
                            slot = self.i32((resource + field::ModelResource_sets) + 12);
                        }
                    }
                    1 => {
                        slot = self.i32((resource + field::ModelResource_sets) + 8);
                        if slot == -1 {
                            slot = self.i32((resource + field::ModelResource_sets) + 0);
                        }
                        if slot == -1 {
                            slot = self.i32((resource + field::ModelResource_sets) + 12);
                        }
                    }
                    2 => {
                        slot = self.i32((resource + field::ModelResource_sets) + 12);
                        if slot == -1 {
                            slot = self.i32((resource + field::ModelResource_sets) + 4);
                        }
                        if slot == -1 {
                            slot = self.i32((resource + field::ModelResource_sets) + 0);
                        }
                    }
                    3 => {
                        slot = self.i32((resource + field::ModelResource_sets) + 8);
                        if slot == -1 {
                            slot = self.i32((resource + field::ModelResource_sets) + 4);
                        }
                        if slot == -1 {
                            slot = self.i32((resource + field::ModelResource_sets) + 0);
                        }
                    }
                    _ => {}
                }
                self.put_i32((resource + field::ModelResource_sets) + i * 4, slot);
            } else {
                present = present | 1
            }
            present = (present as i32).wrapping_shl(1);
            i = i.wrapping_add(1);
        }
        {
            let place = resource + field::ModelResource_flags;
            self.put_u32(
                place,
                self.u32(place) | ((present as i32).wrapping_shl(8) as u32),
            );
        };
        self.put_i32(
            (resource + field::ModelResource_slots20) + 0,
            self.put_i32((resource + field::ModelResource_slots20) + 4, -1),
        );
        i = 0;
        'cycle4: while i < 8 {
            slot = self.i32((pack + field::ModelPack_variants) + i * 4);
            if slot != -1 {
                slot = slot + pack;
                self.relocateJointSet(slot);
            }
            self.put_i32((resource + field::ModelResource_variants) + i * 4, slot);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle5: while i < 4 {
            self.put_i32((resource + field::ModelResource_partSlots) + i * 4, -1);
            i = i.wrapping_add(1);
        }
        self.put_i32(resource + field::ModelResource_reserved28, -1);
        slot = 0;
        'cycle6: while slot < 2 {
            i = 0;
            'cycle7: while i < 9 {
                self.put_i32(
                    ((resource + field::ModelResource_slots38) + slot * 36) + i * 4,
                    -1,
                );
                self.put_i32(
                    ((resource + field::ModelResource_slots80) + slot * 36) + i * 4,
                    -1,
                );
                i = i.wrapping_add(1);
            }
            slot = slot.wrapping_add(1);
        }
        i = 0;
        'cycle8: while i < 2 {
            self.put_i32((resource + field::ModelResource_slotsC8) + i * 4, -1);
            self.put_i32((resource + field::ModelResource_slotsD0) + i * 4, -1);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle9: while i < 7 {
            self.put_i32((resource + field::ModelResource_slotsD8) + i * 4, -1);
            self.put_i32((resource + field::ModelResource_slotsF4) + i * 4, -1);
            i = i.wrapping_add(1);
        }
        self.put_i32(resource + field::ModelResource_reserved2C, -1);
        1
    }
    pub(crate) fn relocateModelArchive(&self, archive: i32) {
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        if !((self.u32(archive + field::ModelArchive_magic) & 0x80000000) != 0) {
            {
                let place = archive + field::ModelArchive_magic;
                self.put_u32(place, self.u32(place) | 0x80000000);
            };
            count = self.i32(archive + field::ModelArchive_count);
            i = 0;
            'cycle1: while i < count {
                {
                    let place = (archive + field::ModelArchive_entries) + i * 4;
                    self.put_i32(place, self.i32(place) + ((archive as u32) as i32) * 1);
                };
                i = i.wrapping_add(1);
            }
        }
    }
}
