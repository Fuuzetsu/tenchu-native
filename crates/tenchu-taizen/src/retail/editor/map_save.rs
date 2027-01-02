use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn saveStageMap(&self, map: i32) -> i32 {
        let mut i: i32 = 0;
        let save: i32 = data::currentStage + field::MissionStage_map;
        if !(map != 0) || !(save != 0) {
            return 0;
        }
        self.put_u32(save + field::SavedMap_version, 0x80000001);
        i = 0;
        'cycle1: while i < 4096 {
            self.memcpy(
                (save + field::SavedMap_tiles) + i * 4,
                (map + field::MapData_tiles) + i * 44,
                4,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < 256 {
            self.memcpy(
                (save + field::SavedMap_objects) + i * 8,
                ((map + field::MapData_objects) + i * 112) + field::MapObject_type,
                8,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle3: while i < 30 {
            self.memcpy(
                (save + field::SavedMap_placements) + i * 412,
                (map + field::MapData_placements) + i * 432,
                412,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle4: while i < 40 {
            self.memcpy(
                (save + field::SavedMap_items) + i * 8,
                (map + field::MapData_items) + i * 12,
                8,
            );
            i = i.wrapping_add(1);
        }
        save
    }
    pub(crate) fn restoreStageMap(&self, map: i32, save: i32) {
        let mut i: i32 = 0;
        if !(map != 0) || !(save != 0) {
            return;
        }
        i = 0;
        'cycle1: while i < 4096 {
            self.memcpy(
                (map + field::MapData_tiles) + i * 44,
                (save + field::SavedMap_tiles) + i * 4,
                4,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < 256 {
            self.memcpy(
                ((map + field::MapData_objects) + i * 112) + field::MapObject_type,
                (save + field::SavedMap_objects) + i * 8,
                8,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle3: while i < 30 {
            self.memcpy(
                (map + field::MapData_placements) + i * 432,
                (save + field::SavedMap_placements) + i * 412,
                412,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle4: while i < 40 {
            self.memcpy(
                (map + field::MapData_items) + i * 12,
                (save + field::SavedMap_items) + i * 8,
                8,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle5: while i < 40 {
            if !(self.u8(((map + field::MapData_items) + i * 12) + field::ItemPlacement_count) != 0)
            {
                {
                    let place =
                        ((map + field::MapData_items) + i * 12) + field::ItemPlacement_count;
                    self.put_u8(place, self.u8(place).wrapping_add(1));
                };
            }
            i = i.wrapping_add(1);
        }
    }
}
