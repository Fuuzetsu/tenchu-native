use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn dispatchItemAction(&self, actor: i32) {
        let locals = self.locals(368);
        let actions = locals.at(0);
        self.memset(actions, 0, 368);
        self.put_i32(actions + 0, data::useGrapplingHook);
        self.put_i32(actions + 4, data::useItem10001);
        self.put_i32(actions + 8, data::useItem10002);
        self.put_i32(actions + 12, data::useItem10003);
        self.put_i32(actions + 16, data::useItem10004);
        self.put_i32(actions + 20, data::useItem10005);
        self.put_i32(actions + 24, data::useItem10006);
        self.put_i32(actions + 28, data::useItem10006);
        self.put_i32(actions + 32, data::useItem10008);
        self.put_i32(actions + 36, data::useItem10009);
        self.put_i32(actions + 40, data::useItem10010);
        self.put_i32(actions + 44, data::useItem10010);
        self.put_i32(actions + 48, data::useItem10012);
        self.put_i32(actions + 52, 0);
        self.put_i32(actions + 56, 0);
        self.put_i32(actions + 60, data::useItem10015);
        self.put_i32(actions + 64, data::useItem10016);
        self.put_i32(actions + 68, data::useItem10017);
        self.put_i32(actions + 72, data::useItem10018);
        self.put_i32(actions + 76, data::useItem10019);
        self.put_i32(actions + 80, data::useItem10020);
        self.put_i32(actions + 84, 0);
        self.put_i32(actions + 88, 0);
        self.put_i32(actions + 92, 0);
        self.put_i32(actions + 96, 0);
        self.put_i32(actions + 100, 0);
        self.put_i32(actions + 104, 0);
        self.put_i32(actions + 108, 0);
        self.put_i32(actions + 112, 0);
        self.put_i32(actions + 116, 0);
        self.put_i32(actions + 120, 0);
        self.put_i32(actions + 124, data::useItem10031);
        self.put_i32(actions + 128, data::useItem10032);
        self.put_i32(actions + 132, data::useItem10033);
        self.put_i32(actions + 136, 0);
        self.put_i32(actions + 140, 0);
        self.put_i32(actions + 144, 0);
        self.put_i32(actions + 148, 0);
        self.put_i32(actions + 152, data::useItem10038);
        self.put_i32(actions + 156, data::useItem10039);
        self.put_i32(actions + 160, data::useItem10040);
        self.put_i32(actions + 164, 0);
        self.put_i32(actions + 168, data::useItem10042);
        self.put_i32(actions + 172, 0);
        self.put_i32(actions + 176, 0);
        self.put_i32(actions + 180, 0);
        self.put_i32(actions + 184, 0);
        self.put_i32(actions + 188, 0);
        self.put_i32(actions + 192, 0);
        self.put_i32(actions + 196, 0);
        self.put_i32(actions + 200, data::useItem10050);
        self.put_i32(actions + 204, 0);
        self.put_i32(actions + 208, data::useItem10052);
        self.put_i32(actions + 212, data::useItem10053);
        self.put_i32(actions + 216, data::useItem10054);
        self.put_i32(actions + 220, 0);
        self.put_i32(actions + 224, data::useItem10056);
        self.put_i32(actions + 228, data::useItem10057);
        self.put_i32(actions + 232, 0);
        self.put_i32(actions + 236, data::useItem10059);
        self.put_i32(actions + 240, 0);
        self.put_i32(actions + 244, data::useItem10061);
        self.put_i32(actions + 248, data::useWallItem);
        self.put_i32(actions + 252, data::useItem10063);
        self.put_i32(actions + 256, data::useItem10064);
        self.put_i32(actions + 260, 0);
        self.put_i32(actions + 264, 0);
        self.put_i32(actions + 268, 0);
        self.put_i32(actions + 272, 0);
        self.put_i32(actions + 276, 0);
        self.put_i32(actions + 280, 0);
        self.put_i32(actions + 284, 0);
        self.put_i32(actions + 288, 0);
        self.put_i32(actions + 292, 0);
        self.put_i32(actions + 296, 0);
        self.put_i32(actions + 300, 0);
        self.put_i32(actions + 304, 0);
        self.put_i32(actions + 308, 0);
        self.put_i32(actions + 312, 0);
        self.put_i32(actions + 316, 0);
        self.put_i32(actions + 320, 0);
        self.put_i32(actions + 324, data::restoreDefaultWeapon);
        self.put_i32(actions + 328, data::restoreDefaultWeapon);
        self.put_i32(actions + 332, data::restoreDefaultWeapon);
        self.put_i32(actions + 336, 0);
        self.put_i32(actions + 340, data::useItem10085);
        self.put_i32(actions + 344, data::useAlternateWeapon);
        self.put_i32(actions + 348, data::useAlternateWeapon);
        self.put_i32(actions + 352, 0);
        self.put_i32(actions + 356, 0);
        self.put_i32(actions + 360, 0);
        self.put_i32(actions + 364, data::useItem10091);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 8);
        };
        self.put_i32(
            actor + field::Actor_updateAction,
            self.i32(actions + ((self.i16(actor + field::Actor_throwItem) as i32) - 10000) * 4),
        );
        self.dispatch(self.i32(actor + field::Actor_updateAction), &[actor as i32]);
    }
}
