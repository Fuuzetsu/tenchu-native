use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn hideCloseModels(&self, actor: i32, victim: i32) {
        {
            let place = (actor + field::Actor_model) + field::ActorModel_state;
            self.put_u32(place, self.u32(place) | 4096);
        };
        if (self.u64(actor + field::Actor_actionFlags) & 0x40000000) != 0 {
            {
                let place = (victim + field::Actor_model) + field::ActorModel_state;
                self.put_u32(place, self.u32(place) | 4096);
            };
            if self.i32(victim + field::Actor_equipment) != 0 {
                {
                    let place = (self.i32(victim + field::Actor_equipment)
                        + field::ActorEquipment_model)
                        + field::ItemModel_flags;
                    self.put_u32(place, self.u32(place) | 4096);
                };
            }
            if self.i32(victim + field::Actor_otherEquipment) != 0 {
                {
                    let place = (self.i32(victim + field::Actor_otherEquipment)
                        + field::ActorEquipment_model)
                        + field::ItemModel_flags;
                    self.put_u32(place, self.u32(place) | 4096);
                };
            }
        }
        if self.i32(actor + field::Actor_equipment) != 0 {
            {
                let place = (self.i32(actor + field::Actor_equipment)
                    + field::ActorEquipment_model)
                    + field::ItemModel_flags;
                self.put_u32(place, self.u32(place) | 4096);
            };
        }
        if self.i32(actor + field::Actor_otherEquipment) != 0 {
            {
                let place = (self.i32(actor + field::Actor_otherEquipment)
                    + field::ActorEquipment_model)
                    + field::ItemModel_flags;
                self.put_u32(place, self.u32(place) | 4096);
            };
        }
    }
}
