use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn getActorPosition(&self, actor: i32, dst: i32) {
        let out: i32 = dst;
        self.storeVector(out, actor + field::Actor_position);
    }
    pub(crate) fn hasPlayerSlot(&self, actor: i32) -> i32 {
        if actor != 0 {
            return (((self.i16(actor + field::Actor_slot) as i32) < 2)
                && ((self.i16(actor + field::Actor_slot) as i32) >= 0)) as i32;
        }
        0
    }
    pub(crate) fn rememberDamageSource(&self, actor: i32, mut source: i32) -> i32 {
        self.put_i32(actor + field::Actor_damageSource, source);
        if source != 0 {
            self.put_i16(
                actor + field::Actor_damageSourceId,
                self.i16(source + field::Actor_id),
            );
            if (self.i16(source + field::Actor_id) as i32) >= 10000 {
                source = self.i32((source + 80) + field::Actor_owner);
            }
        } else {
            self.put_i16(actor + field::Actor_damageSourceId, -1);
        }
        source
    }
}
