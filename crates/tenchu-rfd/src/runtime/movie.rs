use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn movie_open(&mut self, path: u32, flags: u32) -> Result<i32> {
        let result: u32 = self.request(
            op::MovieOpen,
            [
                path,
                flags,
                self.ram.read::<i8>(data::GAME_SAVE + 30)? as u32,
                data::MOVIE_INFO,
            ],
        )?;
        if (result & 2) != 0 {
            for entry in 0..2 {
                let texture = data::MOVIE_TEXTURES + entry * 4;
                if (self.create_texture(
                    self.ram.read::<u32>(data::MOVIE_INFO)?,
                    self.ram.read::<u32>(data::MOVIE_INFO + 4)?,
                    36,
                    texture,
                )?) != 0
                {
                    return Err(self.failure(text::MOVIE_TARGET_CREATION_FAILED, 0));
                }
            }
        }
        if (result & 1) != 0 {
            self.put(data::MOVIE_STOP_REQUESTED, 0i8)?;
        }
        Ok((result & 1) as i32)
    }

    pub(super) fn reset_movie(&mut self) -> Result<()> {
        if self.ram.read::<u32>(data::STORY_MOVIES)? == 0 {
            self.request(op::MoviePaths, [data::PATHS, 0, 0, 0])?;
            let mut i: i32 = 0;
            for entry in 0..6 {
                let path = data::STORY_MOVIES + entry * 4;
                let value1 = i;
                i = value1 + 1;
                self.put(path, data::PATHS + (value1 as u32) * 64)?;
            }
            for entry_2 in 0..31 {
                let path_2 = data::MAP_PREVIEW_MOVIES + entry_2 * 4;
                let value2 = i;
                i = value2 + 1;
                self.put(path_2, data::PATHS + (value2 as u32) * 64)?;
            }
            for entry_3 in 0..3 {
                let category = data::TUTORIAL_MOVIES + entry_3 * 36;
                for entry_4 in 0..9 {
                    let path_3 = category + entry_4 * 4;
                    let value3 = i;
                    i = value3 + 1;
                    self.put(path_3, data::PATHS + (value3 as u32) * 64)?;
                }
            }
        }
        self.put(data::MOVIE_TARGET, 1i32)?;
        self.put(data::MOVIE_FRAME_INDEX, -1i32)?;
        Ok(())
    }

    pub(super) fn close_movie(&mut self) -> Result<()> {
        self.request(op::MovieClose, [0, 0, 0, 0])?;
        let mut i: i32 = 1;
        while i >= 0 {
            if (self
                .ram
                .read::<u32>(data::MOVIE_TEXTURES + (i as u32) * 4)?)
                != 0
            {
                self.release_graphics_resource(
                    self.ram
                        .read::<u32>(data::MOVIE_TEXTURES + (i as u32) * 4)?,
                )?;
            }
            self.put(data::MOVIE_TEXTURES + (i as u32) * 4, 0u32)?;
            i -= 1;
        }
        self.reset_movie()?;
        Ok(())
    }

    pub(super) fn open_movie(&mut self, path: u32, repeat: i32) -> Result<i32> {
        self.movie_open(path, (if repeat != 0 { 2 } else { 0 }) as u32)
    }

    pub(super) fn open_streamed_movie(&mut self, path: u32) -> Result<i32> {
        self.movie_open(path, 1)
    }

    pub(super) fn set_movie_rate(&mut self, rate: u32) -> Result<()> {
        self.request(op::MovieRate, [rate, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn advance_movie(&mut self) -> Result<i32> {
        self.with_frame(16, |this, frame_base| {
            let flags: u32 = ((if (this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000) != 0 {
                1
            } else {
                0
            }) | (if this.ram.read::<i8>(data::MOVIE_STOP_REQUESTED)? != 0 {
                2
            } else {
                0
            })) as u32;
            let display = frame_base;
            let targets = frame_base + 8;
            let mut i: i32 = 0;
            while i < 2 {
                this.put(
                    targets + (i as u32) * 4,
                    if (this
                        .ram
                        .read::<u32>(data::MOVIE_TEXTURES + (i as u32) * 4)?)
                        != 0
                    {
                        this.ram.read::<u32>(
                            this.ram
                                .read::<u32>(data::MOVIE_TEXTURES + (i as u32) * 4)?
                                + 4,
                        )?
                    } else {
                        0
                    },
                )?;
                i += 1;
            }
            let playing: i32 = (this.request(
                op::MovieFrame,
                [
                    this.ram.read::<u32>(targets)?,
                    this.ram.read::<u32>(targets + 4)?,
                    flags,
                    display,
                ],
            )?) as i32;
            this.put(data::MOVIE_FRAME_INDEX, this.ram.read::<i32>(display)?)?;
            this.put(data::MOVIE_TARGET, this.ram.read::<i32>(display + 4)?)?;
            Ok(playing)
        })
    }
}
