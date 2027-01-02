use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn addMapItem(&self, layer: i32, z: i32, x: i32, type_: u32, id: i32) -> i32 {
        let mut item: i32 = 0;
        let slot: i16 = self.tileIndex(layer, z, x) as i16;
        let mut stack: i32 = 0;
        let mut index: i32 = -1;
        let mut i: i32 = 0;
        'cycle1: while i < self.i32(data::itemPlacementCount) {
            item = (self.i32(data::mapData) + field::MapData_items) + i * 12;
            if (slot as i32) == (self.i16(item + field::ItemPlacement_slot) as i32) {
                if type_ == (self.u8(item + field::ItemPlacement_type) as u32) {
                    index = i;
                    stack = 1;
                    break 'cycle1;
                }
                if index != -1 {
                    break 'cycle1;
                }
            }
            if (index == -1) && !(self.u8(item + field::ItemPlacement_type) != 0) {
                index = i;
            }
            i = i.wrapping_add(1);
        }
        if (index == -1) || (index >= self.i32(data::itemPlacementCount)) {
            self.put_i32(data::mapError, 7);
            self.put_i32(data::mapErrorTimer, 30);
            return 0;
        }
        if self.i32(data::mapItemLimits + (type_ as i32) * 4)
            <= self.i32((self.i32(data::mapData) + field::MapData_itemTotals) + (type_ as i32) * 4)
        {
            self.put_i32(data::mapError, 7);
            self.put_i32(data::mapErrorTimer, 30);
            return 0;
        }
        if stack != 0 {
            item = (self.i32(data::mapData) + field::MapData_items) + index * 12;
            if (self.u8(item + field::ItemPlacement_count) as i32) >= 32 {
                return 0;
            }
            self.put_u8(
                item + field::ItemPlacement_count,
                self.u8(item + field::ItemPlacement_count).wrapping_add(1),
            );
            {
                let place =
                    (self.i32(data::mapData) + field::MapData_itemTotals) + (type_ as i32) * 4;
                self.put_i32(place, self.i32(place).wrapping_add(1));
            };
        } else {
            if self.checkItemTile(layer, z, x, type_ as i32) != 2 {
                self.put_i32(data::mapError, 3);
                self.put_i32(data::mapErrorTimer, 30);
                return 0;
            }
            item = (self.i32(data::mapData) + field::MapData_items) + index * 12;
            self.put_u8(item + field::ItemPlacement_type, type_ as u8);
            self.put_u16(item + field::ItemPlacement_item, id as u16);
            self.put_i16(item + field::ItemPlacement_slot, slot);
            self.put_u8(item + field::ItemPlacement_layer, layer as u8);
            self.put_u8(item + field::ItemPlacement_z, z as u8);
            self.put_u8(item + field::ItemPlacement_x, x as u8);
            self.put_u8(item + field::ItemPlacement_count, 1);
            {
                let place = self.i32(data::mapData) + field::MapData_itemCount;
                self.put_i32(place, self.i32(place).wrapping_add(1));
            };
            {
                let place =
                    (self.i32(data::mapData) + field::MapData_itemTotals) + (type_ as i32) * 4;
                self.put_i32(place, self.i32(place).wrapping_add(1));
            };
        }
        if stack != 0 {
            return 2;
        }
        1
    }
    pub(crate) fn removeMapItem(&self, layer: i32, z: i32, x: i32) {
        let mut item: i32 = 0;
        let slot: i16 = self.tileIndex(layer, z, x) as i16;
        let mut i: i32 = 0;
        'cycle1: while i < self.i32(data::itemPlacementCount) {
            item = (self.i32(data::mapData) + field::MapData_items) + i * 12;
            if (slot as i32) == (self.i16(item + field::ItemPlacement_slot) as i32) {
                {
                    let place = self.i32(data::mapData) + field::MapData_itemCount;
                    self.put_i32(place, self.i32(place).wrapping_sub(1));
                };
                {
                    let place = (self.i32(data::mapData) + field::MapData_itemTotals)
                        + (self.u8(item + field::ItemPlacement_type) as i32) * 4;
                    self.put_i32(
                        place,
                        self.i32(place) - (self.u8(item + field::ItemPlacement_count) as i32),
                    );
                };
                self.put_u8(item + field::ItemPlacement_type, 0);
                self.put_i16(item + field::ItemPlacement_slot, -1);
                break 'cycle1;
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn decrementMapItem(&self, layer: i32, z: i32, x: i32, type_: u32) -> i32 {
        let mut item: i32 = 0;
        let slot: i16 = self.tileIndex(layer, z, x) as i16;
        let mut i: i32 = 0;
        'cycle1: while i < self.i32(data::itemPlacementCount) {
            item = (self.i32(data::mapData) + field::MapData_items) + i * 12;
            if ((slot as i32) == (self.i16(item + field::ItemPlacement_slot) as i32))
                && (type_ == (self.u8(item + field::ItemPlacement_type) as u32))
            {
                if (self.u8(item + field::ItemPlacement_count) as i32) > 1 {
                    self.put_u8(
                        item + field::ItemPlacement_count,
                        self.u8(item + field::ItemPlacement_count).wrapping_sub(1),
                    );
                    {
                        let place = (self.i32(data::mapData) + field::MapData_itemTotals)
                            + (self.u8(item + field::ItemPlacement_type) as i32) * 4;
                        self.put_i32(place, self.i32(place).wrapping_sub(1));
                    };
                    return 1;
                }
                {
                    let place = (self.i32(data::mapData) + field::MapData_itemTotals)
                        + (self.u8(item + field::ItemPlacement_type) as i32) * 4;
                    self.put_i32(
                        place,
                        self.i32(place) - (self.u8(item + field::ItemPlacement_count) as i32),
                    );
                };
                {
                    let place = self.i32(data::mapData) + field::MapData_itemCount;
                    self.put_i32(place, self.i32(place).wrapping_sub(1));
                };
                self.put_u8(item + field::ItemPlacement_type, 0);
                self.put_i16(item + field::ItemPlacement_slot, -1);
                return 2;
            }
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn findMapItem(&self, layer: i32, z: i32, x: i32) -> i32 {
        let mut item: i32 = 0;
        let slot: i16 = self.tileIndex(layer, z, x) as i16;
        let mut i: i32 = 0;
        'cycle1: while i < self.i32(data::itemPlacementCount) {
            item = (self.i32(data::mapData) + field::MapData_items) + i * 12;
            if (self.u8(item + field::ItemPlacement_type) != 0)
                && ((slot as i32) == (self.i16(item + field::ItemPlacement_slot) as i32))
            {
                return i;
            }
            i = i.wrapping_add(1);
        }
        -1
    }
}
