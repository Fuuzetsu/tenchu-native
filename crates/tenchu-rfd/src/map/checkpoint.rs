use super::*;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Saved {
    layer: i32,
    position: [f32; 3],
    heading: f32,
}
impl Saved {
    pub(super) fn remember(
        &mut self,
        ram: &mut Memory<'_>,
        [actor, pending, flags, locks]: [u32; 4],
    ) -> Result<u32> {
        if flags & 0x4000000 != 0 || actor == 0 {
            return Ok(0);
        }

        if locks & 1 != 0
            || ram.read::<u32>(pending)? == 0
            || ram.read::<u32>(actor + 800)? & 0x808620 != 0
        {
            return Ok(0);
        }
        self.layer = ram.read(actor + 1348)?;
        self.position = ram.read(actor + 272)?;
        self.heading = ram.read(actor + 292)?;
        ram.write(pending, &[0; 4])?;
        Ok(0)
    }
}
impl Local {
    pub(crate) fn restore(&self, ram: &mut Memory<'_>, actor: u32) -> Result<()> {
        ram.write(actor + 1348, bytes_of(&self.saved.layer))?;
        ram.write(actor + 272, bytes_of(&self.saved.position))?;
        ram.write(actor + 292, bytes_of(&self.saved.heading))?;
        let position = ram.read::<[f32; 4]>(actor + 272)?;
        for offset in [304, 616, 600, 32] {
            ram.write(actor + offset, bytes_of(&position))?;
        }
        Ok(())
    }
}
