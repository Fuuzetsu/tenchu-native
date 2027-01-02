use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initMapLighting(&self, shortRange: u8) {
        let locals = self.locals(16);
        let direction = locals.at(0);
        self.memset(direction, 0, 12);
        self.put_f32(direction + 0, 0.0f32);
        self.put_f32(direction + 0, self.f32(data::mapLightDirection));
        self.put_f32(direction + 4, self.f32(data::mapLightDirection + 4));
        self.put_f32(direction + 8, self.f32(data::mapLightDirection + 8));
        self.sceGuEnable(11);
        self.sceGuLight(0, 0, 2, direction);
        self.sceGuLightColor(0, 2, 0xffffffff);
        if (shortRange as i32) == 0 {
            self.geFogRange(
                self.f32(data::longFogRange),
                self.f32(data::longFogRange + 4),
                0xff000000,
            );
            self.put_f32(data::mapDrawDistance, self.f32(data::longFogRange + 4));
        } else {
            self.geFogRange(
                self.f32(data::shortFogRange),
                self.f32(data::shortFogRange + 4),
                0xff000000,
            );
            self.put_f32(data::mapDrawDistance, self.f32(data::shortFogRange + 4));
        }
        self.clearObjectGroups();
    }
}
