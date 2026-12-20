use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn create_enchant(&mut self, source: u32) -> Result<u32> {
        self.request(op::CreateEnchant, [source, 0, 0, 0])
    }

    pub(super) fn end_enchant(&mut self, source: u32) -> Result<u32> {
        self.request(op::CreateEnchant, [source, 1, 0, 0])
    }

    pub(super) fn change_enchant(&mut self, effect: u32, _arg1: i16) -> Result<()> {
        self.request(op::ChangeEnchant, [effect, 0, 0, 0])?;
        Ok(())
    }
}
