use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawPreviewModel(&self, model: i32) {
        let mut vertices: i32 = 0;
        let mut batch: i32 = self.i32(model + field::TileModel_batches);
        let mut i: i32 = 0;
        'cycle1: while i < 6 {
            if self.u16(batch + field::DrawBatch_count) != 0 {
                self.bindTexture((self.u8(batch + field::DrawBatch_texture) as i32) + 843);
                vertices = self.i32(batch + field::DrawBatch_data);
                vertices = vertices + 16;
                self.sceGuDrawArray(
                    3,
                    449,
                    self.u16(batch + field::DrawBatch_count) as i32,
                    0,
                    vertices,
                );
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = batch;
                    batch = prior_value.wrapping_add(8);
                }
            };
        }
    }
    pub(crate) fn drawOutlinedLabel(&self, mut x: f32, y: f32, text: i32) {
        let mut i: i32 = 0;
        let mut glyph: i32 = 0;
        let length: i32 = self.textLength(text);
        x = x - (((length * 14) / 2) as f32);
        i = 0;
        'cycle1: while i < length {
            glyph = text + i * 2;
            self.setFontColor(255, 0, 0, 0);
            self.drawText(x - 1.0f32, y, glyph, 1, 0, 0);
            self.drawText(1.0f32 + x, y, glyph, 1, 0, 0);
            self.drawText(x, y - 1.0f32, glyph, 1, 0, 0);
            self.drawText(x, 1.0f32 + y, glyph, 1, 0, 0);
            self.setFontColor(255, 238, 238, 238);
            self.drawText(x, y, glyph, 1, 0, 0);
            {
                i = i.wrapping_add(1);
                x = x + 14.0f32;
            };
        }
    }
}
