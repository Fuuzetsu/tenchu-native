use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn float_bits(&mut self, value: f32) -> Result<u32> {
        Ok(value.to_bits())
    }
}
