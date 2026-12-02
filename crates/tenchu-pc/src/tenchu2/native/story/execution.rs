use super::*;
use std::sync::Arc;
use tenchu_assets::audio::stream::Clip;
use tenchu_assets::tenchu2::Edition;

fn european_disc() -> Option<Disc<crate::source::DiscSource>> {
    let (_, path) = crate::tenchu2::menu::known_discs()
        .into_iter()
        .find(|(edition, _)| *edition == Edition::Europe)?;
    let disc = crate::source::open_disc(&path).ok()?;
    (Edition::detect(&disc).ok()? == Edition::Europe).then_some(disc)
}

impl Story {
    pub(in crate::tenchu2::native) fn load_preferred(
        disc: &Disc<impl ReadAt>,
        sequence: usize,
        event: u16,
        seed: u32,
        execution: bool,
        english: bool,
    ) -> Result<Self> {
        if (english || execution && event == 113)
            && let Some(europe) = european_disc()
        {
            match Self::european_story(disc, &europe, sequence, event, seed) {
                Ok(story) => return Ok(story),
                Err(error) => {
                    eprintln!("European E{event} unavailable; using the Japanese scene: {error}")
                }
            }
        }
        Self::load(disc, sequence, event, seed)
    }

    fn european_story(
        japan: &Disc<impl ReadAt>,
        europe: &Disc<impl ReadAt>,
        sequence: usize,
        event: u16,
        seed: u32,
    ) -> Result<Self> {
        let resources = Resources::load(europe, event)?;
        if resources.edition != Edition::Europe {
            return Err("European story playback requires the European disc".into());
        }
        let level = Level::european_scene(europe, resources.area, sequence)?;
        Self::new(
            europe,
            sequence,
            event,
            seed,
            resources,
            level,
            // These particle tables are byte-identical in both retail executables.
            Rules::load(japan)?,
        )
    }

    pub(in crate::tenchu2::native) fn load_edition(
        disc: &Disc<impl ReadAt>,
        sequence: usize,
        event: u16,
        seed: u32,
        edition: Edition,
    ) -> Result<Self> {
        match edition {
            Edition::Japan => Self::load(disc, sequence, event, seed),
            Edition::Europe => Self::european_story(
                disc,
                &european_disc()
                    .ok_or("Reconnect the European Tenchu 2 disc to restore this cutscene")?,
                sequence,
                event,
                seed,
            ),
        }
    }

    pub(in crate::tenchu2::native) fn audio(
        &self,
        disc: &Disc<impl ReadAt>,
    ) -> Result<Option<Arc<Clip>>> {
        let Some(track) = &self.resources.audio else {
            return Ok(None);
        };
        let clip = match self.resources.edition {
            Edition::Japan => Clip::load(disc, track)?,
            Edition::Europe => Clip::load(
                &european_disc()
                    .ok_or("Reconnect the European Tenchu 2 disc for the cutscene audio")?,
                track,
            )?,
        };
        Ok(Some(Arc::new(clip)))
    }
}

#[cfg(test)]
mod regional_tests;
#[cfg(test)]
mod tests;
