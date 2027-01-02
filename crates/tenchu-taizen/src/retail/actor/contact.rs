use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn recordPlayerContact(&self, actor: i32, other: i32) {
        let mut i: u32 = 0;
        let mut contact: i32 = 0;
        let index: i32 = self.isPlayer(other);
        if index != 0 {
            {
                let place = ((actor + field::Actor_awareness) + index * 16)
                    + field::PlayerAwareness_targetScore;
                self.put_i16(place, ((self.i16(place) as i32) + 5) as i16);
            };
            self.put_i8(
                ((actor + field::Actor_awareness) + index * 16) + field::PlayerAwareness_touched,
                1,
            );
            {
                i = 0;
                contact = actor + field::Actor_awareness;
            };
            'cycle1: while i < self.u32(data::playerCount) {
                if ((self.i32(contact + field::PlayerAwareness_player) != 0)
                    && (self.f32(
                        self.i32(contact + field::PlayerAwareness_player) + field::Actor_health,
                    ) >= 1.0f32))
                    && (self.i8(contact + field::PlayerAwareness_touched) != 0)
                {
                    {
                        let place = ((actor + field::Actor_awareness)
                            + (self.i16(
                                self.i32(contact + field::PlayerAwareness_player)
                                    + field::Actor_slot,
                            ) as i32)
                                * 16)
                            + field::PlayerAwareness_targetScore;
                        self.put_i16(place, self.i16(place).wrapping_add(1));
                    };
                }
                {
                    i = i.wrapping_add(1);
                    {
                        let prior_value = contact;
                        contact = prior_value.wrapping_add(16);
                    }
                };
            }
        }
    }
    pub(crate) fn clearPlayerContacts(&self, actor: i32) {
        let mut i: i32 = 0;
        'cycle1: while i < 2 {
            self.put_i8(
                ((actor + field::Actor_awareness) + i * 16) + field::PlayerAwareness_touched,
                0,
            );
            i = i.wrapping_add(1);
        }
    }
}
