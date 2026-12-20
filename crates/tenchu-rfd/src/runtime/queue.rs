use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn queue_movie(&mut self) -> Result<()> {
        self.request(
            op::PacketMovie,
            [
                self.ram.read::<i32>(data::MOVIE_FRAME_INDEX)? as u32,
                self.ram.read::<i32>(data::MOVIE_FULL_SCREEN)? as u32,
                0,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn flush(&mut self, _object_ptr: u32) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let picture = frame_base;
            this.copy(picture, data::MOVIE_RECT, 16)?;
            this.put(
                picture + 16,
                [
                    this.ram.read::<u32>(data::MOVIE_INFO)?,
                    this.ram.read::<u32>(data::MOVIE_INFO + 4)?,
                ],
            )?;
            let value1 = this.texture_id(this.ram.read::<u32>(
                data::MOVIE_TEXTURES + (this.ram.read::<i32>(data::MOVIE_TARGET)? as u32) * 4,
            )?)?;
            this.put(picture + 24, value1)?;
            let value2 = this.device_address()?;
            this.request(op::PacketFlush, [value2, picture, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn init_text(&mut self) -> Result<i32> {
        self.put(data::GLYPH_HEIGHT, 12u16)?;
        self.put(data::GLYPH_WIDTH, self.ram.read::<u16>(data::GLYPH_HEIGHT)?)?;
        Ok(self.request(op::TextReset, [0, 0, 0, 0])? as i32)
    }

    pub(super) fn reset_text(&mut self) -> Result<i32> {
        self.init_text()
    }

    pub(super) fn print(
        &mut self,
        command: u32,
        text: u32,
        x: i32,
        y: i32,
        size: i32,
        color: u32,
    ) -> Result<i32> {
        self.with_frame(16, |this, frame_base| {
            let style = frame_base;
            this.put(style, [x, y, size])?;
            this.put(style + 12, color)?;
            Ok((this.request(
                command,
                [
                    text,
                    style,
                    u32::from((this.ram.read::<u16>(data::GAME_LANGUAGE)? as i32) == 0),
                    0,
                ],
            )?) as i32)
        })
    }

    pub(super) fn draw_colored_text(
        &mut self,
        x: i32,
        y: i32,
        text: u32,
        size: i32,
        color: u32,
    ) -> Result<i32> {
        self.print(op::ColoredText, text, x, y, size, color)
    }

    pub(super) fn setup_queue(&mut self) -> Result<()> {
        self.put(data::GLYPH_WIDTH, 12u16)?;
        self.put(data::GLYPH_HEIGHT, 12u16)?;
        Ok(())
    }
}
