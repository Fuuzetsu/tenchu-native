use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn restoreFontDefaults(&self) {
        self.put_i32(data::fontWidth, 16);
        self.put_i32(data::fontHeight, 16);
        self.put_u32(data::fontColor, 0xffeeeeee);
        self.put_f32(data::fontScale, 1.0f32);
    }
}
