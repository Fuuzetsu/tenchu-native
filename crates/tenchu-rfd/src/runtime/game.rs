use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn boot(&mut self) -> Result<()> {
        self.with_frame(320, |this, frame_base| {
            this.request(op::HeapInit, [data::HEAP, 128 << 20, 0, 0])?;
            this.initialize_data()?;
            if (this.request(
                op::Read,
                [
                    text::D_DEFAULT_XBE,
                    0x434d28 - 0xfba0,
                    data::WARNING_DDS,
                    131200,
                ],
            )?) != 131200
            {
                return Err(this.failure(text::MISSING_XBOX_WARNING_TEXTURE, 0));
            }
            this.initialize_items()?;
            this.initialize_model_sounds()?;
            this.initialize_lighting()?;
            this.initialize_jump_events()?;
            this.initialize_stride_events()?;
            this.initialize_weapon_profiles()?;
            let value1 = this.device_address()?;
            this.put(data::GRAPHICS_DEVICE, value1)?;
            this.initialize_application()?;
            this.bind_sky()?;
            this.bind_cues()?;
            this.bind_models()?;
            let bindings = frame_base;
            this.put(
                bindings,
                [
                    data::FRAME_TIMERS,
                    data::GAME_MODE,
                    data::PREVIOUS_GAME_MODE,
                    data::CURRENT_STAGE,
                    data::GAME_FLAGS,
                    data::MISSION_FLAGS,
                    data::MISSION,
                    data::STAGE_ACTORS,
                    data::PLAYER_PORT,
                    data::STORY_MOVIE,
                    data::MOVIE_FRAME_INDEX,
                    data::MISSION_STATS + 16,
                    data::HELD_BUTTONS,
                    data::SHARED_BUTTONS,
                    data::SHARED_PRESSED,
                    data::AUTO_LOAD_RESULT,
                    data::ACTIVE_SAVE_TASK,
                    data::GAME_SAVE + 28,
                    data::PLAYER_ACTORS,
                    data::RENDER_FRAME,
                    data::MISSION_STATS + 16,
                    data::EVENT_STATE,
                    data::STAGE_EVENT_FLAGS,
                    data::EVENT_REQUESTS,
                    data::EVENT_DELAY,
                    data::EVENT_FRAME,
                    data::STAGE_EVENT_INDEX,
                    data::STAGE_EVENT_COUNT,
                    data::CURRENT_AREA,
                    data::STAGE5_AREA_LAYER,
                    call::RUN_ENEMY,
                    call::UPDATE_LOCALIZED_TITLE,
                    call::UPDATE_JAPANESE_TITLE,
                    call::RUN_LOCALIZED_TITLE,
                    call::RUN_JAPANESE_TITLE,
                    data::ENEMY_LAYOUT,
                    data::ACTOR_TYPES,
                    call::UPDATE_ENEMY,
                    call::DRAW_ENEMY,
                    data::DEBUG_TEXT,
                    data::ACTIVE_SKILLS,
                ],
            )?;
            this.init_damage_scene(bindings + 164)?;
            this.init_native_health_queue(bindings + 264)?;
            this.request(op::BindState, [bindings, 0, 0, 0])?;
            Ok(())
        })
    }
}
