use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn native_place_flames(&mut self, stage: u32) -> Result<()> {
        self.request(
            op::PlaceFlames,
            [
                stage,
                self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                0,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn native_equipment_flames(&mut self) -> Result<()> {
        self.request(op::EquipmentFlames, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn start_flame_contacts(&mut self) -> Result<()> {
        self.request(op::StartFlameContacts, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn setup_flames(
        &mut self,
        group: u16,
        count: i16,
        kind: i8,
        hit: i8,
        flags: i16,
    ) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let setup = frame_base;
            this.put(setup, [group as i16, count, kind as i16, hit as i16, flags])?;
            this.request(op::SetupFlames, [setup, 0, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn init_effect_frame(&mut self, object_ptr: u32) -> Result<()> {
        self.put(
            object_ptr,
            if self.ram.read::<u32>(data::STAGE_WIND)? != 0 {
                self.ram.read::<u32>(data::STAGE_WIND)? + 32
            } else {
                0
            },
        )?;
        self.put(
            object_ptr + 4,
            u32::from((self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) != 0),
        )?;
        let value1 = self.online_session_active()? as u32;
        self.put(object_ptr + 8, value1)?;
        self.put(object_ptr + 12, self.ram.read::<f32>(data::CAPTURE_WIDTH)?)?;
        self.put(object_ptr + 16, self.ram.read::<f32>(data::CAPTURE_HEIGHT)?)?;
        self.put(
            object_ptr + 20,
            [data::FIRST_VIEW_MATRIX, data::SECOND_VIEW_MATRIX],
        )?;
        self.put(
            object_ptr + 28,
            [data::FIRST_PROJECTION, data::SECOND_PROJECTION],
        )?;
        self.put(object_ptr + 36, data::EFFECT_WORDS)?;
        self.put(object_ptr + 40, data::EFFECT_OFFSETS)?;
        self.put(object_ptr + 44, data::EFFECT_WORD_COUNT)?;
        self.put(object_ptr + 48, data::EFFECT_COUNT)?;
        self.put(
            object_ptr + 52,
            [
                self.ram.read::<u32>(data::PRIMARY_CAMERA)?,
                self.ram.read::<u32>(data::SECONDARY_CAMERA)?,
            ],
        )?;
        Ok(())
    }

    pub(super) fn start_arrow_fire(&mut self, model: u32, seconds: f32, side: i16) -> Result<u32> {
        let flags: u32 = (((side as u16) as i32)
            | (if (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000) != 0 {
                0x10000
            } else {
                0
            })) as u32;
        self.request(op::StartArrowFire, [model, seconds.to_bits(), flags, 0])
    }

    pub(super) fn draw_screen_quad(
        &mut self,
        depth: i32,
        color: u32,
        blend: i32,
        _arg3: i32,
    ) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            this.request(op::ScreenQuad, [frame, depth as u32, color, blend as u32])?;
            Ok(())
        })
    }

    pub(super) fn create_stage6_fire(&mut self) -> Result<()> {
        self.request(op::StartCampfire, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn create_item_light(&mut self, position: u32) -> Result<()> {
        self.request(op::ItemLight, [position, 0, 0, 0])?;
        Ok(())
    }
}
