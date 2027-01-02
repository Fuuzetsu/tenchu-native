use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn readStageItems(&self) {
        let mut item: i32 = 0;
        let mut entry: i32 = 0;
        let mut marker: i32 = 0;
        let mut tile: i32 = 0;
        let mut height: i32 = 0;
        let mut i: i32 = 0;
        if (self.i8(data::currentStage + field::MissionStage_missionType) as i32) == 6 {
            self.put_i16(
                data::stageItems + field::StageItemList_count,
                (self.i32(self.i32(data::mapData) + field::MapData_itemCount) + 3) as i16,
            );
        } else if ((self.i8(data::currentStage + field::MissionStage_missionType) as i32) == 5)
            || ((self.i8(data::currentStage + field::MissionStage_missionType) as i32) == 12)
        {
            self.put_i16(
                data::stageItems + field::StageItemList_count,
                (self.i32(self.i32(data::mapData) + field::MapData_itemCount) + 1) as i16,
            );
        } else {
            self.put_i16(
                data::stageItems + field::StageItemList_count,
                self.i32(self.i32(data::mapData) + field::MapData_itemCount) as i16,
            );
        }
        if !(self.i16(data::stageItems + field::StageItemList_count) != 0) {
            self.put_i32(data::stageItems + field::StageItemList_items, 0);
            return;
        }
        self.put_i32(
            data::stageItems + field::StageItemList_items,
            self.gameAlloc(
                (self.i16(data::stageItems + field::StageItemList_count) as u32).wrapping_mul(20)
                    as i32,
                0,
            ),
        );
        item = self.i32(data::stageItems + field::StageItemList_items);
        i = 0;
        'cycle1: while i < self.i32(data::itemPlacementCount) {
            entry = (self.i32(data::mapData) + field::MapData_items) + i * 12;
            tile = self.getStageTile(
                self.u8(entry + field::ItemPlacement_layer) as i32,
                self.u8(entry + field::ItemPlacement_z) as i32,
                self.u8(entry + field::ItemPlacement_x) as i32,
            );
            height =
                self.i32(data::tileHeights) + (self.u8(tile + field::MapTile_model) as i32) * 8;
            if ((self.i16(entry + field::ItemPlacement_slot) as i32) != -1)
                && (self.u8(entry + field::ItemPlacement_type) != 0)
            {
                self.put_i16(item + field::StageItem_id, 0x2774);
                self.put_i16(
                    item + field::StageItem_item,
                    self.u16(entry + field::ItemPlacement_item) as i16,
                );
                self.put_i16(item + field::StageItem_direction, 0);
                self.put_f32(
                    item + field::StageItem_x,
                    ((self.u8(entry + field::ItemPlacement_x) as u32) as f32) * 200.0f32,
                );
                self.put_f32(
                    item + field::StageItem_y,
                    (-((self.i16(
                        (data::stageMap + field::MapData_layerHeights)
                            + (self.u8(entry + field::ItemPlacement_layer) as i32) * 2,
                    ) as i32)
                        + (self.i16(height + field::TileHeight_height) as i32)))
                        as f32,
                );
                self.put_f32(
                    item + field::StageItem_z,
                    -(((self.u8(entry + field::ItemPlacement_z) as u32) as f32) * -200.0f32),
                );
                self.put_i8(
                    item + field::StageItem_minimum,
                    self.u8(entry + field::ItemPlacement_count) as i8,
                );
                self.put_i8(
                    item + field::StageItem_maximum,
                    self.u8(entry + field::ItemPlacement_count) as i8,
                );
                {
                    let prior_value = item;
                    item = prior_value.wrapping_add(20);
                };
            }
            i = i.wrapping_add(1);
        }
        if (((self.i8(data::currentStage + field::MissionStage_missionType) as i32) == 6)
            || ((self.i8(data::currentStage + field::MissionStage_missionType) as i32) == 5))
            || ((self.i8(data::currentStage + field::MissionStage_missionType) as i32) == 12)
        {
            i = 0;
            'cycle2: while i < self.i32(data::placementCount) {
                marker = (self.i32(data::mapData) + field::MapData_placements) + i * 432;
                if ((self.i16(marker + field::Placement_slot) as i32) != -1)
                    && (((self.u16(marker + field::Placement_flags) as i32) & 512) != 0)
                {
                    tile = self.getStageTile(
                        self.u8(marker + field::Placement_layer) as i32,
                        self.u8(marker + field::Placement_z) as i32,
                        self.u8(marker + field::Placement_x) as i32,
                    );
                    height = self.i32(data::tileHeights)
                        + (self.u8(tile + field::MapTile_model) as i32) * 8;
                    if (self.i8(data::currentStage + field::MissionStage_missionType) as i32) == 6 {
                        self.put_i16(item + field::StageItem_id, 0x2777);
                    } else if (self.i8(data::currentStage + field::MissionStage_missionType) as i32)
                        == 5
                    {
                        self.put_i16(item + field::StageItem_id, 0x2777);
                    } else if (self.i8(data::currentStage + field::MissionStage_missionType) as i32)
                        == 12
                    {
                        self.put_i16(item + field::StageItem_id, 0x2782);
                    }
                    self.put_i16(item + field::StageItem_item, 0);
                    self.put_i16(item + field::StageItem_direction, 0);
                    self.put_f32(
                        item + field::StageItem_x,
                        ((self.u8(marker + field::Placement_x) as u32) as f32) * 200.0f32,
                    );
                    self.put_f32(
                        item + field::StageItem_y,
                        (-((self.i16(
                            (data::stageMap + field::MapData_layerHeights)
                                + (self.u8(marker + field::Placement_layer) as i32) * 2,
                        ) as i32)
                            + (self.i16(height + field::TileHeight_height) as i32)))
                            as f32,
                    );
                    self.put_f32(
                        item + field::StageItem_z,
                        -(((self.u8(marker + field::Placement_z) as u32) as f32) * -200.0f32),
                    );
                    self.put_i8(item + field::StageItem_minimum, 1);
                    self.put_i8(item + field::StageItem_maximum, 1);
                    {
                        let prior_value = item;
                        item = prior_value.wrapping_add(20);
                    };
                }
                i = i.wrapping_add(1);
            }
        }
    }
}
