use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn spawn_change_effect(&mut self, position: u32, _arg1: i32) -> Result<u32> {
        self.request(op::ChangeCloud, [position, 0, 0, 0])
    }

    pub(super) fn start_timed_flash(&mut self, hold: i16, fade: i16) -> Result<u32> {
        self.request(op::TimedFlash, [hold as u32, fade as u32, 0, 0])?;
        Ok(0)
    }

    pub(super) fn create_charge(&mut self, player: i32) -> Result<u32> {
        self.request(op::StartCharge, [player as u32, 0, 0, 0])
    }

    pub(super) fn release_charge(&mut self, player: i32) -> Result<()> {
        self.request(op::ReleaseCharge, [player as u32, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn create_gatotu(&mut self, actor: u32, slot: i32) -> Result<u32> {
        self.request(op::StartGatotu, [slot as u32, actor, 0, 0])
    }

    pub(super) fn release_gatotu(&mut self, slot: i32) -> Result<()> {
        self.request(op::ReleaseGatotu, [slot as u32, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn create_muramasa(&mut self, item: u32) -> Result<u32> {
        self.request(op::StartMuramasa, [item, 0, 0, 0])
    }

    pub(super) fn create_kim_to(&mut self, model: u32) -> Result<u32> {
        self.request(op::StartKimTo, [model, 0, 0, 0])
    }

    pub(super) fn create_oni_effects(&mut self, model: u32, health: u32) -> Result<()> {
        self.request(op::StartOni, [model, health, 0, 0])?;
        Ok(())
    }

    pub(super) fn create_oni_aura(&mut self, model: u32) -> Result<u32> {
        self.request(op::StartOniAura, [model, 0, 0, 0])
    }

    pub(super) fn set_model_effect(&mut self, model: u32, first: i16, second: i16) -> Result<()> {
        self.request(op::SetOniAura, [model, first as u32, second as u32, 0])?;
        Ok(())
    }

    pub(super) fn create_stage9_boss_effect(&mut self) -> Result<()> {
        self.request(op::StartStageNine, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn create_poem(&mut self) -> Result<u32> {
        self.request(op::StartPoem, [0, 0, 0, 0])
    }

    pub(super) fn bind_cues(&mut self) -> Result<()> {
        self.with_frame(176, |this, frame_base| {
            let bindings = frame_base;
            this.init_effect_frame(bindings)?;
            this.put(
                bindings + 60,
                [
                    data::STAGE_WIND,
                    data::PRIMARY_CAMERA,
                    data::SECONDARY_CAMERA,
                    data::CAPTURE_WIDTH,
                    data::CAPTURE_HEIGHT,
                    data::GAME_LANGUAGE,
                    data::PROGRESS,
                    data::STAGE_PORTAL,
                    data::REGIONAL_EFFECT_MODE,
                    data::SPRITE_BUFFER,
                    1656,
                    data::MODEL_FADE,
                    data::EFFECT_VIEW_INDEX,
                    data::ACTIVE_VIEW,
                    data::RENDER_FRAME,
                ],
            )?;
            this.put(
                bindings + 120,
                [call::UPDATE_SKULL_AURA, call::DRAW_SKULL_AURA],
            )?;
            this.put(bindings + 128, [call::UPDATE_FUSE, call::DRAW_FUSE])?;
            this.put(
                bindings + 136,
                [call::UPDATE_SPECIAL_DAMAGE, call::DRAW_SPECIAL_DAMAGE],
            )?;
            this.put(
                bindings + 144,
                [
                    data::CHARGE_RELEASED,
                    data::GATOTU_SLOTS,
                    data::ONI_AURAS,
                    data::STAGE_SWAP_COUNT,
                    data::CLEAR_EVENT,
                ],
            )?;
            this.request(op::BindCues, [bindings, 0, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn setup_transitions(&mut self) -> Result<()> {
        self.zero_memory(data::CHARGE_RELEASED, 4)?;
        self.zero_memory(data::GATOTU_SLOTS, 8)?;
        self.zero_memory(data::ONI_AURAS, 8)?;
        Ok(())
    }
}
