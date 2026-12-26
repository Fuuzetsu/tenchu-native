use super::*;

impl Runtime {
    pub(crate) fn extra_presentation<S: ReadAt>(&mut self, host: &mut Host<S>) -> Result<()> {
        let Some(extra) = &mut host.extra else {
            return Ok(());
        };
        let Some(director) = &extra.gaisen else {
            return Ok(());
        };
        let mut ram = self.memory();
        if !director.presenting {
            return extra.subtitles.release(&mut host.graphics, &mut ram);
        }
        let device = ram.read(data::DEVICE)?;
        let paused = ram.read::<u32>(data::GAME_FLAGS)? & 0x80000000 != 0;
        extra.subtitles.draw(
            &mut host.graphics,
            &mut ram,
            &director.source,
            device,
            paused,
        )
    }
}
