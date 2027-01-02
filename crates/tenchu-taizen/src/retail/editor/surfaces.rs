use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resetSurfaces(&self) {
        let mut i: i32 = 0;
        'cycle1: while i < 4096 {
            self.put_i32(data::surfaces + i * 4, 0);
            i = i.wrapping_add(1);
        }
        self.put_i32(data::surfaceCount, 0);
    }
    pub(crate) fn registerSurface(&self, surface: i32) -> i32 {
        let slot: i32 = self.i32(data::surfaceCount);
        self.put_i32(data::surfaces + slot * 4, surface);
        self.put_i32(
            data::surfaceCount,
            self.i32(data::surfaceCount).wrapping_add(1),
        );
        slot
    }
    pub(crate) fn touchSurface(&self, index: i32, position: i32) {
        let mut surface: i32 = 0;
        if index == 255 {
            return;
        }
        surface = self.i32(data::surfaces + index * 4);
        {
            let place = surface + field::SurfaceTask_flags;
            self.put_i32(place, self.i32(place) | 1);
        };
        if self.distanceSquaredXZ(position, surface + field::SurfaceTask_center)
            < self.distanceSquaredXZ(
                surface + field::SurfaceTask_contact,
                surface + field::SurfaceTask_center,
            )
        {
            self.storeVector(surface + field::SurfaceTask_contact, position);
        }
    }
    pub(crate) fn surfaceFlags(&self, index: i32, mask: i32) -> i32 {
        let mut flags: i32 = 0;
        if index != 255 {
            flags = self.i32(self.i32(data::surfaces + index * 4) + field::SurfaceTask_flags);
            return flags & mask;
        }
        0
    }
}
