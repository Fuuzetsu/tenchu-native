use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn changePlacement(
        &self,
        layer: i32,
        z: i32,
        x: i32,
        character: u32,
        flags: u16,
    ) -> i32 {
        let mut placement: i32 = 0;
        let mut i: i32 = 0;
        let slot: i16 = self.tileIndex(layer, z, x) as i16;
        if ((flags as i32) & 32) != 0 {
            return 0;
        }
        i = 0;
        'cycle1: while i < self.i32(data::placementCount) {
            placement = (self.i32(data::mapData) + field::MapData_placements) + i * 432;
            if (self.u8(placement + field::Placement_active) != 0)
                && ((slot as i32) == (self.i16(placement + field::Placement_slot) as i32))
            {
                if ((self.u16(placement + field::Placement_flags) as i32) & 32) != 0 {
                    return 0;
                }
                self.put_u8(placement + field::Placement_active, character as u8);
                self.put_u16(placement + field::Placement_flags, flags);
                self.put_u8(
                    placement + field::Placement_index,
                    ((self.u8(placement + field::Placement_active) as i32) - 1) as u8,
                );
                if ((flags as i32) & 64) != 0 {
                    self.put_i8(placement + field::Placement_routeLength, 0);
                }
                return 1;
            }
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn removePlacement(&self, layer: i32, z: i32, x: i32) -> i32 {
        let mut placement: i32 = 0;
        let slot: i16 = self.tileIndex(layer, z, x) as i16;
        let mut i: i32 = 0;
        'cycle1: while i < self.i32(data::placementCount) {
            placement = (self.i32(data::mapData) + field::MapData_placements) + i * 432;
            if (slot as i32) == (self.i16(placement + field::Placement_slot) as i32) {
                if ((self.u16(placement + field::Placement_flags) as i32) & 128) != 0 {
                    if ((self.u16(placement + field::Placement_flags) as i32) & 128) != 0 {
                        self.put_i32(data::mapError, 8);
                        self.put_i32(data::mapErrorTimer, 30);
                        return 0;
                    }
                    break 'cycle1;
                }
                self.put_u8(placement + field::Placement_active, 0);
                self.put_i8(placement + field::Placement_routeLength, 0);
                self.put_u16(placement + field::Placement_flags, 0);
                self.put_i8(placement + field::Placement_linkedPlacement, -1);
                self.put_i8(placement + field::Placement_linkFlags, 0);
                self.put_i16(placement + field::Placement_slot, -1);
                {
                    let place = self.i32(data::mapData) + field::MapData_activePlacements;
                    self.put_i32(place, self.i32(place).wrapping_sub(1));
                };
                return 1;
            }
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn canEditPatrol(&self, layer: i32, z: i32, x: i32) -> i32 {
        let mut placement: i32 = 0;
        let slot: i16 = self.tileIndex(layer, z, x) as i16;
        let mut i: i32 = 0;
        'cycle1: while i < self.i32(data::placementCount) {
            placement = (self.i32(data::mapData) + field::MapData_placements) + i * 432;
            if ((self.u8(placement + field::Placement_active) != 0)
                && ((slot as i32) == (self.i16(placement + field::Placement_slot) as i32)))
                && !(((self.u16(placement + field::Placement_flags) as i32) & 64) != 0)
            {
                return 1;
            }
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn adjacentPlacement(&self, layer: i32, z: i32, x: i32, direction: i32) -> i32 {
        let mut placement: i32 = 0;
        let slot: i16 = self.tileIndex(layer, z, x) as i16;
        let mut best: i32 = -1;
        let mut limit: i32 = if direction > 0 { 4096 } else { 0 };
        let mut i: i32 = 0;
        'cycle1: while i < self.i32(data::placementCount) {
            placement = (self.i32(data::mapData) + field::MapData_placements) + i * 432;
            if self.u8(placement + field::Placement_active) != 0 {
                if direction > 0 {
                    if ((self.i16(placement + field::Placement_slot) as i32) > (slot as i32))
                        && ((self.i16(placement + field::Placement_slot) as i32) < limit)
                    {
                        limit = self.i16(placement + field::Placement_slot) as i32;
                        best = i;
                    }
                } else if ((self.i16(placement + field::Placement_slot) as i32) < (slot as i32))
                    && ((self.i16(placement + field::Placement_slot) as i32) > limit)
                {
                    limit = self.i16(placement + field::Placement_slot) as i32;
                    best = i;
                }
            }
            i = i.wrapping_add(1);
        }
        best
    }
}
