use super::{
    SaveData, Slot,
    transfer::{Kind, Transfer},
};
use crate::host::{Memory, op};
use bytemuck::bytes_of;
use tenchu_assets::Result;

impl Slot {
    pub(crate) fn request(
        &mut self,
        ram: &mut Memory<'_>,
        op: u32,
        [a, b, c, _]: [u32; 4],
    ) -> Result<u32> {
        let transfer = match op {
            op::NewGame if b as usize == size_of::<SaveData>() => {
                ram.write(a, bytes_of(&SaveData::default()))?;
                return Ok(0);
            }
            op::BeginTransfer => {
                let kind = match a {
                    0 => Kind::Automatic,
                    1 => Kind::Load,
                    2 => Kind::Save,
                    3 => Kind::Warning,
                    4 => Kind::Space,
                    _ => return Err("Invalid RFD transfer type".into()),
                };
                Transfer::begin(kind, b != 0, self)
            }
            op::UpdateTransfer => {
                let mut active = self.active.take().ok_or("No active save task")?;
                let mut data = ram.read(b)?;
                active.tick(self, &mut data, a as u16);
                if matches!(active.kind, Kind::Automatic | Kind::Load) {
                    ram.write(b, bytes_of(&data))?;
                }
                active
            }
            _ => return Err("Invalid RFD save request".into()),
        };
        let display = [
            self.auto_load,
            transfer.phase,
            transfer.message as i32,
            transfer.buttons() as i32,
            transfer.height(),
            i32::from(transfer.finished),
        ];
        ram.write(c, bytes_of(&display))?;
        let loaded = transfer.loaded;
        self.active = (!transfer.finished).then_some(transfer);
        Ok(loaded.into())
    }
}
