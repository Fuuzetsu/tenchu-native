use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn blood_effect_mode(&mut self) -> Result<i32> {
        Ok((self.request(
            op::BloodMode,
            [
                self.ram.read::<u16>(data::REGIONAL_EFFECT_MODE)? as u32,
                0,
                0,
                0,
            ],
        )?) as i32)
    }

    pub(super) fn create_blood_marks(&mut self) -> Result<()> {
        self.request(op::StartBlood, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn create_death_effect(&mut self, position: u32) -> Result<u32> {
        let flags: u32 = (self.blood_effect_mode()? as u32)
            | (if (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) != 0 {
                4
            } else {
                0
            });
        self.request(op::StartBlood, [position, flags, 0, 0])
    }

    pub(super) fn start_death_effect(&mut self, position: u32) -> Result<()> {
        self.create_death_effect(position)?;
        Ok(())
    }

    pub(super) fn add_blood_mark(
        &mut self,
        point: u32,
        normal: u32,
        ground: f32,
        surface: i16,
    ) -> Result<()> {
        if self.blood_effect_mode()? == 1 {
            self.request(
                op::AddBlood,
                [point, normal, ground.to_bits(), surface as u32],
            )?;
        }
        Ok(())
    }

    pub(super) fn cut(
        &mut self,
        model: u32,
        joint: u16,
        direction: u32,
        flags: i16,
        streams: bool,
    ) -> Result<u32> {
        self.with_frame(32, |this, frame_base| {
            let input = frame_base;
            this.put(
                input,
                [
                    model,
                    joint as u32,
                    direction,
                    (flags as u16) as u32,
                    this.ram.read::<u16>(data::REGIONAL_EFFECT_MODE)? as u32,
                ],
            )?;
            this.request(op::StartCut, [input, u32::from(streams), 0, 0])
        })
    }

    pub(super) fn create_cut_effect(
        &mut self,
        _arg0: u32,
        model: u32,
        joint: u16,
        direction: u32,
        flags: i16,
    ) -> Result<()> {
        self.cut(model, joint, direction, flags, false)?;
        Ok(())
    }

    pub(super) fn create_forward_cut(
        &mut self,
        _arg0: u32,
        model: u32,
        joint: u16,
        flags: i16,
    ) -> Result<()> {
        self.cut(model, joint, 0, flags, false)?;
        Ok(())
    }

    pub(super) fn create_bo_blood(&mut self, model: u32) -> Result<u32> {
        self.request(op::StartBurst, [model, 0, 0, 0])
    }

    pub(super) fn blade(&mut self, item: u32, advance: bool) -> Result<()> {
        self.with_frame(80, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            let args = frame_base + 64;
            this.put(
                args,
                [
                    u32::from(advance),
                    this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                    item + 664 + (((this.ram.read::<i16>(item + 166)? as i32) & 7) as u32) * 32,
                ],
            )?;
            this.request(
                op::AttachmentBlood,
                [frame, item + 1180, this.ram.read::<u32>(item + 580)?, args],
            )?;
            Ok(())
        })
    }

    pub(super) fn update_attachment_blood(&mut self, item: u32) -> Result<()> {
        self.blade(item, true)?;
        Ok(())
    }

    pub(super) fn draw_attachment_blood(&mut self, item: u32) -> Result<()> {
        self.blade(item, false)?;
        Ok(())
    }

    pub(super) fn create_gero_spray(&mut self, model: u32) -> Result<u32> {
        self.request(op::StartPoison, [model, 0, 0, 0])
    }
}
