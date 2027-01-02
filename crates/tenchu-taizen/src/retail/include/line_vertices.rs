use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn putLineVertex(&self, vertex: i32, x: f32, y: f32, z: f32, color: u32) {
        self.put_u32(vertex + field::ColorVertex_color, color);
        self.put_f32(vertex + field::ColorVertex_x, x);
        self.put_f32(vertex + field::ColorVertex_y, y);
        self.put_f32(vertex + field::ColorVertex_z, z);
    }
}
