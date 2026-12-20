use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn blend_model_channel(
        &mut self,
        model: u32,
        channel: i32,
        key: i32,
        duration: f32,
    ) -> Result<i32> {
        Ok((self.request(
            op::BlendChannel,
            [model, channel as u32, key as u32, duration.to_bits()],
        )?) as i32)
    }
}
