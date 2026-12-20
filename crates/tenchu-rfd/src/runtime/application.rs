use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn launch_dashboard(&mut self, _arg0: i32) -> Result<i32> {
        self.release_startup_resources()?;
        self.close_movie()?;
        self.shutdown(data::FILE_QUEUE)?;
        self.request(op::Exit, [0, 0, 0, 0])?;
        Ok(-2147467259)
    }

    pub(super) fn initialize_application(&mut self) -> Result<()> {
        self.clear(0, 0, (240 | 1) as u32, 0, 1., 0)?;
        let value1 = self.device_address()?;
        self.request(
            op::BootVideo,
            [
                value1,
                data::NORMAL_RAMP,
                data::INVERTED_RAMP,
                data::PLAYER_PORT,
            ],
        )?;
        self.init_warning_texture()?;
        self.put(data::SPRITE_BUFFER, data::SPRITE_PACKETS)?;
        self.pool_init(
            data::RESOURCE_POOL,
            data::RESOURCE_MEMORY,
            16777216,
            256,
            8192,
        )?;
        self.init(data::FILE_QUEUE, data::RESOURCE_POOL)?;
        let value2 = self.request(op::InitTargets, [0, 0, 0, 0])?;
        self.put(data::CAPTURE_TEXTURE, value2)?;
        self.open(
            data::TEXTURE_CACHE,
            self.ram.read::<u32>(data::GRAPHICS_DEVICE)?,
            text::D_MEDIA_T_CON,
        )?;
        self.load_index(
            data::STAGE_ARCHIVE,
            text::D_MEDIA_G_CON,
            data::RESOURCE_POOL,
        )?;
        self.initialize_save_state()?;
        self.init_languages()?;
        self.set_game_mode(0)?;
        self.init_timers()?;
        self.init_tasks()?;
        self.reset_text()?;
        self.init_cameras()?;
        self.init_input()?;
        self.init_audio()?;
        self.init_music()?;
        self.init_model_draw_list()?;
        self.bind_model_paths()?;
        self.reset_model_resources()?;
        self.put(data::SCREEN_EFFECTS, 0u32)?;
        self.put(data::FRAME_BLEND, 64u32)?;
        self.request(op::PauseTask, [call::UPDATE_PAUSE_TASK, 0, 0, 0])?;
        self.create_mission(0, 0)?;
        self.clear_camera_controllers()?;
        self.reset_movie()?;
        self.init_resource_reads(0, 0, 0)?;
        Ok(())
    }

    pub(super) fn poll_application(&mut self) -> Result<u32> {
        self.poll_resource_reads()?;
        self.put(
            data::STATE,
            [
                self.ram.read::<u32>(data::GAME_FLAGS)?,
                self.ram.read::<i32>(data::CHECK_BOTH_PADS)? as u32,
                data::PLAYER_PORT,
                data::LEFT_MOTOR,
                data::RIGHT_MOTOR,
            ],
        )?;
        let value1 = self.device_address()?;
        self.put(data::STATE + 20, [value1, data::VIEWPORTS])?;
        self.put(
            data::STATE + 28,
            [
                self.ram.read::<u32>(data::PRIMARY_CAMERA)?,
                self.ram.read::<u32>(data::SECONDARY_CAMERA)?,
            ],
        )?;
        self.put(
            data::STATE + 36,
            [data::FIRST_VIEW_MATRIX, data::SECOND_VIEW_MATRIX],
        )?;
        self.put(
            data::STATE + 44,
            [data::FIRST_PROJECTION, data::SECOND_PROJECTION],
        )?;
        self.put(data::STATE + 52, [data::FIRST_ORTHO, data::SECOND_ORTHO])?;
        self.put(
            data::STATE + 60,
            [
                data::STORY_MOVIE,
                data::STORY_MOVIE_PLAYING,
                data::MOVIE_STOP_REQUESTED,
                data::MOVIE_TIME,
                data::MOVIE_FULL_SCREEN,
                data::MOVIE_RECT,
                data::GAME_FLAGS,
                data::NORMAL_RAMP,
            ],
        )?;
        Ok(data::STATE)
    }

    pub(super) fn movie_command(&mut self, action: u32) -> Result<u32> {
        match action {
            1 => {
                return Ok((self.open_streamed_movie(self.ram.read::<u32>(
                    data::STORY_MOVIES
                        + (((self.ram.read::<i8>(data::STORY_MOVIE)? as i32) - 1) as u32) * 4,
                )?)?) as u32);
            }
            2 => {
                self.set_capture_size(640., 240.)?;
                self.set_movie_rate(25)?;
            }
            3 => {
                self.set_capture_size(640., 240.)?;
                self.set_movie_rate(30)?;
            }
            4 => {
                return Ok(self.advance_movie()? as u32);
            }
            5 => {
                self.set_capture_size(1280., 480.)?;
                self.close_movie()?;
            }
            _ => {
                return Err(self.failure(text::INVALID_MOVIE_COMMAND, action));
            }
        }
        Ok(0)
    }
}
