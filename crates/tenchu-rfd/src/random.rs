//! VC7.1 rand() and math/random.cpp, one seed per running game.
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Random(pub u32);

impl Random {
    pub fn next(&mut self) -> i32 {
        self.0 = self.0.wrapping_mul(214013).wrapping_add(2531011);
        ((self.0 >> 16) & 0x7fff) as i32
    }

    pub fn unit(&mut self) -> f32 {
        self.next() as f32 * (1.0 / 32768.0)
    }

    pub fn below(&mut self, limit: i32) -> i32 {
        (self.next().wrapping_mul(limit) as f32 * (1.0 / 32768.0)) as i32
    }
}
