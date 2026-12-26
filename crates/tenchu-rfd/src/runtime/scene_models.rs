use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn actor_view(&mut self, return_value: u32) -> Result<()> {
        self.put(
            return_value,
            [
                data::ACTOR_LIGHTS,
                data::MODEL_VIEW_TRANSFORM,
                self.ram.read::<u16>(data::GAME_MODE)? as u32,
                self.ram.read::<u32>(data::DEMO_FLAGS)?,
            ],
        )?;
        Ok(())
    }

    pub(super) fn draw_mesh(&mut self, object_ptr: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let view = frame_base;
            this.actor_view(view)?;
            let value1 = this.device_address()?;
            this.request(op::DrawActorMesh, [object_ptr, value1, view, 0])?;
            Ok(())
        })
    }

    pub(super) fn camera_port(&mut self, return_value: u32, index: i32) -> Result<()> {
        self.put(
            return_value,
            [
                if index != 0 {
                    self.ram.read::<u32>(data::SECONDARY_CAMERA)?
                } else {
                    self.ram.read::<u32>(data::PRIMARY_CAMERA)?
                },
                if index != 0 {
                    data::SECOND_VIEW_MATRIX
                } else {
                    data::FIRST_VIEW_MATRIX
                },
                if index != 0 {
                    data::SECOND_PROJECTION
                } else {
                    data::FIRST_PROJECTION
                },
                if index != 0 {
                    data::SECOND_ORTHO
                } else {
                    data::FIRST_ORTHO
                },
                data::EFFECT_WORDS + (index as u32).wrapping_mul(262144),
                data::EFFECT_OFFSETS + (index as u32).wrapping_mul(4096),
            ],
        )?;
        self.put(
            return_value + 24,
            (self
                .ram
                .read::<u32>(data::EFFECT_COUNT + (index as u32) * 4)?) as i32,
        )?;
        Ok(())
    }

    pub(super) fn set_model_viewport(&mut self, view: i32) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let port = frame_base;
            this.camera_port(port, i32::from(view == 1))?;
            let value1 = this.device_address()?;
            this.request(op::ModelViewport, [value1, port, view as u32, 0])?;
            Ok(())
        })
    }

    pub(super) fn draw_model_frame(&mut self) -> Result<()> {
        self.sync_extra_views()?;
        self.with_frame(288, |this, frame_base| {
            if (this.ram.read::<u32>(data::DISPLAY_FLAGS)? & 64) != 0 {
                this.sprintf(
                    data::DEBUG_TEXT,
                    this.ram.read::<i32>(data::MODEL_DRAW_REQUESTS)?
                        - this.ram.read::<i32>(data::SKIPPED_MODELS)?,
                    this.ram.read::<i32>(data::MODEL_DRAW_REQUESTS)?,
                )?;
            }
            this.put(data::PREVIOUS_MODEL_ID, 2048u16)?;
            this.put(data::MODEL_VIEW, 0i32)?;
            this.put(
                data::MODEL_BUFFER_INDEX,
                this.ram.read::<i32>(data::MODEL_VIEW)?,
            )?;
            this.put(data::LAST_MODEL_ID, -1i16)?;
            this.put(data::ACTIVE_VIEW, data::PRIMARY_VIEW)?;
            this.clear(
                0,
                0,
                (240 | 1) as u32,
                ((((this.ram.read::<u8>(data::SAVED_FOG_COLOR + 3)? as u32) << 24)
                    | (((this.ram.read::<u8>(data::SAVED_FOG_COLOR)? as i32) << 16) as u32))
                    | (((this.ram.read::<u8>(data::SAVED_FOG_COLOR + 1)? as i32) << 8) as u32))
                    | (this.ram.read::<u8>(data::SAVED_FOG_COLOR + 2)? as u32),
                1.,
                0,
            )?;
            this.request(
                op::CaptureSize,
                [
                    this.ram.read::<f32>(data::CAPTURE_WIDTH)?.to_bits(),
                    this.ram.read::<f32>(data::CAPTURE_HEIGHT)?.to_bits(),
                    0,
                    0,
                ],
            )?;
            let frame = frame_base;
            this.put(
                frame,
                [
                    data::DRAW_HEAD,
                    data::DRAW_TAIL,
                    data::LAYER_MARKERS,
                    data::LAYER_ENDS,
                    data::LAYER_VECTORS,
                    data::MODEL_DRAW_REQUESTS,
                    data::SKIPPED_MODELS,
                    data::LAST_MODEL_ID,
                ],
            )?;
            this.actor_view(frame + 32)?;
            this.put(
                frame + 48,
                [
                    data::MODEL_RESOURCES,
                    data::BOUNDS_TRANSFORM,
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    0,
                    this.ram.read::<u32>(data::GAME_FLAGS)?,
                    this.ram.read::<u32>(data::MISSION_FLAGS)?,
                    this.ram.read::<i32>(data::MODEL_FADE)? as u32,
                    0,
                    this.ram.read::<u32>(data::HELD_BUTTONS)? & 0x2000,
                ],
            )?;
            let value1 = this.is_session_host()? as u32;
            this.put(
                frame + 84,
                [
                    value1,
                    u32::from(this.ram.read::<u32>(data::STAGE_WIND)? != 0),
                    u32::from(this.ram.read::<u32>(data::WEAPON_MASTER)? != 0),
                    data::SHADOW_DIRECTION,
                ],
            )?;
            let value2 = this.texture_id(this.ram.read::<u32>(data::CAPTURE_TEXTURE)?)?;
            this.put(
                frame + 100,
                [
                    value2,
                    this.ram.read::<f32>(data::CAPTURE_WIDTH)?.to_bits(),
                    this.ram.read::<f32>(data::CAPTURE_HEIGHT)?.to_bits(),
                    data::LEGACY_LIGHTS,
                    data::ACTOR_LIGHTS,
                    data::MODEL_VIEW_TRANSFORM,
                    this.ram.read::<u16>(data::GAME_MODE)? as u32,
                    this.ram.read::<i32>(data::MODEL_HIGHLIGHT)? as u32,
                    this.ram.read::<i32>(data::HIGHLIGHT_LEVEL)? as u32,
                    data::LEGACY_ITEMS,
                    data::LEGACY_EQUIPMENT,
                ],
            )?;
            this.camera_port(frame + 144, 0)?;
            this.camera_port(frame + 172, 1)?;
            let value3 = this.device_address()?;
            this.put(
                frame + 200,
                [
                    value3,
                    this.ram.read::<u32>(data::DISPLAY_FLAGS)?,
                    this.ram.read::<u16>(data::MODEL_DRAW_FLAGS)? as u32,
                ],
            )?;
            let value4 = this.is_session_connected()? as u32;
            this.put(frame + 212, value4)?;
            let value5 = this.online_session_active()? as u32;
            this.put(frame + 216, value5)?;
            let value6 = this.gameplay_suspended()? as u32;
            this.put(
                frame + 220,
                [
                    value6,
                    this.ram.read::<i32>(data::MOON_ACTIVE)? as u32,
                    this.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                    this.ram.read::<u32>(data::SCREEN_EFFECTS)?,
                    data::VIEWPORTS,
                    data::STAGE_CLOTH,
                    this.ram.read::<i32>(data::STAGE_CLOTH_COUNT)? as u32,
                    data::LEGACY_EQUIPMENT + 76728,
                    data::MODEL_BUFFER_INDEX,
                    this.ram.read::<u16>(data::PREVIOUS_MODEL_ID)? as u32,
                ],
            )?;
            this.zero_memory(frame + 260, 16)?;
            this.put(
                frame + 276,
                [
                    0,
                    this.ram.read::<i32>(data::EFFECT_VIEW_INDEX)? as u32,
                    this.ram.read::<u32>(data::DRAW_CAMERA)?,
                ],
            )?;
            let mut i: u32 = 0;
            while i < 2 {
                let player: u32 = this.ram.read::<u32>(data::PLAYER_ACTORS + i * 4)?;
                if player != 0 {
                    this.put(frame + 260 + i * 8, player + 160)?;
                    this.put(
                        frame + 260 + i * 8 + 4,
                        (if (this.ram.read::<u32>(player + 800)? & 8) != 0 {
                            2
                        } else {
                            1
                        }) as u32,
                    )?;
                }
                i += 1;
            }
            this.request(op::ModelFrame, [frame, 0, 0, 0])?;
            this.put(
                data::MODEL_DRAW_FLAGS,
                this.ram.read::<u16>(data::MODEL_DRAW_FLAGS)? & (!256u16),
            )?;
            this.put(data::MODEL_VIEW, this.ram.read::<u32>(frame + 60)? as i32)?;
            this.put(
                data::ACTIVE_VIEW,
                if this.ram.read::<u32>(frame + 276)? != 0 {
                    data::SECONDARY_VIEW
                } else {
                    data::PRIMARY_VIEW
                },
            )?;
            this.put(data::DRAW_CAMERA, this.ram.read::<u32>(frame + 284)?)?;
            this.put(
                data::MODEL_HIGHLIGHT,
                this.ram.read::<u32>(frame + 128)? as i32,
            )?;
            this.put(
                data::HIGHLIGHT_LEVEL,
                this.ram.read::<u32>(frame + 132)? as i32,
            )?;
            this.put(
                data::EFFECT_VIEW_INDEX,
                this.ram.read::<u32>(frame + 280)? as i32,
            )?;
            this.request(op::FinishModelFrame, [frame, 0, 0, 0])?;
            this.put(data::REMOTE_EFFECT_COUNT, 0i32)?;
            Ok(())
        })
    }
}
