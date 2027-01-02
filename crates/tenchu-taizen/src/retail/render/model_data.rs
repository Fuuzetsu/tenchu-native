use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn getModelData(&self, index: i32) -> i32 {
        let mut data: i32 = 0;
        if self.modelAvailable(index) != 0 {
            data = self.i32((data::modelResources + index * 340) + field::ModelResource_motions);
            return if data == 0 {
                self.i32((data::modelResources + index * 340) + field::ModelResource_data)
            } else {
                data
            };
        }
        0
    }
    pub(crate) fn firstJointSet(&self, index: u32) -> i32 {
        let mut i: i32 = 0;
        let mut set: i32 = 0;
        if index >= 83 {
            return 0;
        }
        if (self.u32((data::modelResources + (index as i32) * 340) + field::ModelResource_flags)
            & 2048)
            != 0
        {
            return 0;
        }
        if !((self.u32((data::modelResources + (index as i32) * 340) + field::ModelResource_flags)
            & 4096)
            != 0)
        {
            return 0;
        }
        i = 0;
        'cycle1: while i < 4 {
            set = self.i32(
                ((data::modelResources + (index as i32) * 340) + field::ModelResource_sets) + i * 4,
            );
            if set != 0 {
                return set;
            }
            i = i.wrapping_add(1);
        }
        set
    }
    pub(crate) fn modelAvailable(&self, index: i32) -> i32 {
        if (self.u32((data::modelResources + index * 340) + field::ModelResource_flags) & 2048) == 0
        {
            return ((self.u32((data::modelResources + index * 340) + field::ModelResource_flags)
                & 4096)
                != 0) as i32;
        }
        0
    }
    pub(crate) fn markModelReady(&self, index: i32) {
        {
            let place = (data::modelResources + index * 340) + field::ModelResource_flags;
            self.put_u32(place, self.u32(place) & ((!2048) as u32));
        };
        {
            let place = (data::modelResources + index * 340) + field::ModelResource_flags;
            self.put_u32(place, self.u32(place) | 4096);
        };
    }
}
