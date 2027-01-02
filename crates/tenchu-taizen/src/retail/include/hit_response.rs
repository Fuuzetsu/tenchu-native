use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn rememberHit(&self, actor: i32, serial: u16) {
        if (serial as i32) < 0xc350 {
            self.put_u16(
                (actor + field::Actor_recentHits)
                    + (self.i16(actor + field::Actor_nextRecentHit) as i32) * 2,
                serial,
            );
            if ({
                let place = actor + field::Actor_nextRecentHit;
                let prior_value = self.i16(place);
                let changed = self.put_i16(place, prior_value.wrapping_add(1));
                changed
            } as i32)
                >= 3
            {
                self.put_i16(actor + field::Actor_nextRecentHit, 0);
            }
        }
    }
}
