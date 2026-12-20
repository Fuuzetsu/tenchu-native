use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn create_ripple_source(&mut self, model: u32) -> Result<u32> {
        self.request(op::RippleEmitter, [model, 0, 0, 0])
    }

    pub(super) fn create_stage_ripple(&mut self, p: u32) -> Result<u32> {
        self.request(
            op::StageRipple,
            [p, self.ram.read::<i16>(data::CURRENT_STAGE)? as u32, 0, 0],
        )
    }

    pub(super) fn create_breath(&mut self, model: u32, health: u32) -> Result<u32> {
        self.request(op::ColdBreath, [model, health, 0, 0])
    }

    pub(super) fn create_bubbles(&mut self, model: u32, health: u32) -> Result<u32> {
        self.request(
            op::Bubbles,
            [
                model,
                health,
                self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                0,
            ],
        )
    }
}
