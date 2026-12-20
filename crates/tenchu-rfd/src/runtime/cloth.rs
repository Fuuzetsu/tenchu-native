use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn draw_camouflage_cloth(&mut self) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let active: u32 = this.request(
                op::PrepareCamouflage,
                [
                    data::ACTIVE_CLOTH,
                    data::MODEL_VIEW_TRANSFORM,
                    data::ACTOR_LIGHTS + 152,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x80000000,
                ],
            )?;
            let split: bool = ((this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) != 0)
                && (this.is_session_connected()? == 0);
            let mut view: i32 = 0;
            while view < (if split { 2 } else { 1 }) {
                let mut i: i32 = 0;
                while i < 2 {
                    if (active & (1 << i)) == 0 {
                        i += 1;
                        continue;
                    }
                    let part = data::ACTIVE_CLOTH + (i as u32) * 12992;
                    if split {
                        this.set_model_viewport(view)?;
                    }
                    this.put(part + 12945, (if split { 2 } else { 0 }) as i8)?;
                    this.put(part + 12946, view as i8)?;
                    this.draw_mesh(this.ram.read::<u32>(part + 12948)?)?;
                    let size = frame_base;
                    this.put(
                        size,
                        [
                            this.ram.read::<f32>(data::CAPTURE_WIDTH)?,
                            this.ram.read::<f32>(data::CAPTURE_HEIGHT)?,
                        ],
                    )?;
                    let value1 = this.device_address()?;
                    let value2 = this.texture_id(this.ram.read::<u32>(data::CAPTURE_TEXTURE)?)?;
                    this.request(op::DrawCamouflage, [part, value1, value2, size])?;
                    if split {
                        this.set_model_viewport(-1)?;
                    }
                    i += 1;
                }
                view += 1;
            }
            Ok(())
        })
    }
}
