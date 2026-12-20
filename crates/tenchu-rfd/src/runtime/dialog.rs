use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn open_message_window(&mut self, layout: u32, ready: u32) -> Result<u32> {
        self.request(op::OpenPrompt, [layout, ready, call::TICK_PROMPT, 0])
    }

    pub(super) fn dialog_open_message_window(&mut self, layout: u32, ready: u32) -> Result<u32> {
        self.request(op::OpenPrompt, [layout, ready, call::TICK_PROMPT, 1])
    }

    pub(super) fn init_warning_texture(&mut self) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let texture = frame_base;
            this.load_texture_memory(data::WARNING_DDS, 131200, texture)?;
            this.set_texture(
                data::DRAW_QUEUE,
                264,
                this.ram.read::<u32>(texture)?,
                512,
                256,
            )?;
            this.request(op::WarningLayouts, [data::WARNING_LAYOUTS, 0, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn open_dialog(
        &mut self,
        dialog: u32,
        art: u32,
        depth: u32,
        frames: i32,
    ) -> Result<()> {
        self.request(op::OpenDialog, [dialog, art, depth, frames as u32])?;
        Ok(())
    }

    pub(super) fn draw_dialog(&mut self, dialog: u32) -> Result<i32> {
        Ok(self.request(op::DrawDialog, [dialog, 0, 0, 0])? as i32)
    }

    pub(super) fn close_message_window(&mut self, window: u32) -> Result<()> {
        self.request(op::ClosePrompt, [window, 0, 0, 0])?;
        Ok(())
    }
}
