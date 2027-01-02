use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn transposeMatrix(&self, dst: i32, src: i32) {
        let locals = self.locals(64);
        let result = locals.at(0);
        let mut j: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < 4 {
            j = 0;
            'cycle2: while j < 4 {
                self.put_f32(
                    ((result + field::Matrix_element) + i * 16) + j * 4,
                    self.f32(((src + field::Matrix_element) + j * 16) + i * 4),
                );
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        self.copyMatrix(dst, result);
    }
}
