use super::*;

impl<S: ReadAt> Session<'_, S> {
    pub(super) fn sync_extra_views(&mut self) -> Result<()> {
        let Some(extra) = &self.host.extra else {
            return Ok(());
        };
        let view = extra
            .tenchu2
            .as_ref()
            .filter(|d| d.state.frame >= 0)
            .map(|d| d.state.view)
            .or_else(|| {
                extra
                    .gaisen
                    .as_ref()
                    .filter(|d| d.presenting)
                    .map(|d| d.source.camera.view)
            });
        let Some(view) = view else {
            return Ok(());
        };
        self.update_primary_view(self.ram.read(data::PRIMARY_CAMERA)?)?;
        self.update_secondary_view(self.ram.read(data::SECONDARY_CAMERA)?)?;
        self.save_model_projection()?;
        let split = self.ram.read::<u32>(data::GAME_FLAGS)? & 0x04000000 != 0;
        crate::application::extra_view(
            &mut self.ram,
            data::VIEWPORTS,
            [
                [data::FIRST_VIEW_MATRIX, data::FIRST_PROJECTION],
                [data::SECOND_VIEW_MATRIX, data::SECOND_PROJECTION],
            ],
            view,
            split,
        )
    }
}

impl Runtime {
    pub(crate) fn extra_presentation<S: ReadAt>(&mut self, host: &mut Host<S>) -> Result<()> {
        let Some(extra) = &mut host.extra else {
            return Ok(());
        };
        let mut ram = self.memory();
        let device = ram.read(data::DEVICE)?;
        let paused = ram.read::<u32>(data::GAME_FLAGS)? & 0x80000000 != 0;
        if let Some(director) = &extra.tenchu2 {
            crate::graphics::subtitles::tenchu2(
                &mut host.graphics,
                device,
                &director.state.overlay,
                paused,
            );
            return Ok(());
        }
        let Some(director) = &extra.gaisen else {
            return Ok(());
        };
        if !director.presenting {
            return extra.subtitles.release(&mut host.graphics, &mut ram);
        }
        extra.subtitles.draw(
            &mut host.graphics,
            &mut ram,
            &director.source,
            device,
            paused,
        )
    }
}
