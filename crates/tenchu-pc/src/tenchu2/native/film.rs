use std::sync::Arc;
use tenchu_assets::{
    ReadAt, Result,
    audio::stream::Clip,
    disc::Disc,
    tenchu2::{Edition, frontend},
};
use tenchu_core::tenchu2::introduction::{Introduction as State, Phase};

pub struct Introduction {
    pub resources: frontend::Introduction,
    pub state: State,
    pub audio: Option<Arc<Clip>>,
    clock: u32,
}

impl Introduction {
    pub fn load(disc: &Disc<impl ReadAt>, resource: u16) -> Result<Self> {
        let resources = frontend::Introduction::load(disc, resource)?;
        let audio = resources
            .narration
            .as_ref()
            .map(|n| Clip::load(disc, &n.audio).map(Arc::new))
            .transpose()?;
        let state = State::new(audio.is_some());
        Ok(Self {
            resources,
            state,
            audio,
            clock: 0,
        })
    }

    pub fn load_preferred(disc: &Disc<impl ReadAt>, resource: u16, english: bool) -> Result<Self> {
        if english && let Some(europe) = crate::tenchu2::discs::open(Edition::Europe) {
            match Self::load(&europe, resource) {
                Ok(intro) => return Ok(intro),
                Err(error) => eprintln!(
                    "European introduction {resource} unavailable; using Japanese: {error}"
                ),
            }
        }
        Self::load(disc, resource)
    }

    pub fn seconds(&self) -> f64 {
        f64::from(self.state.tick) * f64::from(self.narration_vblanks())
            / f64::from(self.resources.edition.ticks_per_second() * 2)
    }

    fn narration_vblanks(&self) -> u32 {
        if self.resources.edition == Edition::Europe {
            3
        } else {
            4
        }
    }

    pub fn step(&mut self, buttons: u16) -> bool {
        let mut start_audio = false;
        let edition = self.resources.edition;
        let rate = edition.ticks_per_second() * 2;
        self.clock += rate;
        while self.state.phase != Phase::Finished
            && self.clock >= u32::from(self.state.regional_vblanks(edition)) * 30
        {
            self.clock -= u32::from(self.state.regional_vblanks(edition)) * 30;
            let previous = self.state.phase;
            let finished = self.audio.as_ref().is_none_or(|a| {
                u64::from(self.state.tick) * u64::from(self.narration_vblanks()) * u64::from(a.rate)
                    >= a.frames.len() as u64 * u64::from(rate)
            });
            self.state
                .step_regional(edition, regional_buttons(edition, buttons), finished);
            start_audio |= previous == Phase::Title && self.state.phase == Phase::Narration;
        }
        start_audio
    }
}

pub struct Movie {
    pub frame: Option<Arc<tenchu_assets::movie::Frame>>,
    pub audio: Option<Arc<Clip>>,
    pub finished: bool,
    pub quit: bool,
    stream: Option<tenchu_assets::movie::Stream>,
    source: Option<Disc<crate::source::DiscSource>>,
    last_frame: u32,
    sectors_per_frame: u32,
    clock: u32,
    ticks: u32,
    previous: u16,
}

impl Movie {
    pub fn seconds(&self) -> f64 {
        f64::from(self.ticks) / 30.0
    }

    pub fn load(disc: &Disc<impl ReadAt>, resource: u16) -> Result<Self> {
        let descriptor = frontend::Movie::load(disc, resource)?.map(|mut descriptor| {
            descriptor.last_frame -= 3;
            descriptor
        });
        Self::open(disc, descriptor)
    }

    pub fn load_preferred(disc: &Disc<impl ReadAt>, resource: u16, english: bool) -> Result<Self> {
        if english
            && let Some(europe) =
                crate::tenchu2::discs::open(tenchu_assets::tenchu2::Edition::Europe)
        {
            match Self::load(&europe, resource) {
                Ok(mut movie) => {
                    movie.source = Some(europe);
                    return Ok(movie);
                }
                Err(error) => {
                    eprintln!("European movie {resource} unavailable; using Japanese: {error}");
                }
            }
        }
        Self::load(disc, resource)
    }

    pub fn title(disc: &Disc<impl ReadAt>, opening: bool) -> Result<Self> {
        let mut movie = Self::open(disc, Some(frontend::Movie::title(disc, opening)?))?;
        movie.previous = u16::MAX;
        Ok(movie)
    }

    pub fn title_preferred(disc: &Disc<impl ReadAt>, opening: bool, english: bool) -> Result<Self> {
        if english && let Some(europe) = crate::tenchu2::discs::open(Edition::Europe) {
            match Self::title(&europe, opening) {
                Ok(mut movie) => {
                    movie.source = Some(europe);
                    return Ok(movie);
                }
                Err(error) => {
                    eprintln!("European title movie unavailable; using Japanese: {error}")
                }
            }
        }
        Self::title(disc, opening)
    }

    fn open(disc: &Disc<impl ReadAt>, descriptor: Option<frontend::Movie>) -> Result<Self> {
        let mut movie = Self {
            frame: None,
            audio: None,
            finished: descriptor.is_none(),
            quit: false,
            stream: None,
            source: None,
            last_frame: 0,
            sectors_per_frame: 10,
            clock: 0,
            ticks: 0,
            previous: 0,
        };
        if let Some(descriptor) = descriptor {
            let mut stream = tenchu_assets::movie::Stream::open(disc, &descriptor.audio.path)?;
            movie.frame = Some(Arc::new(stream.next(disc)?.ok_or("Empty Tenchu 2 movie")?));
            movie.audio = Some(Arc::new(Clip::load(disc, &descriptor.audio)?));
            movie.stream = Some(stream);
            movie.last_frame = descriptor.last_frame;
            movie.sectors_per_frame = descriptor.sectors_per_frame;
        }
        Ok(movie)
    }

    pub fn step(&mut self, disc: &Disc<impl ReadAt>, buttons: u16) -> Result<()> {
        self.quit = buttons == 9;
        self.advance(disc, buttons)
    }

    pub fn step_title(&mut self, disc: &Disc<impl ReadAt>, buttons: u16) -> Result<()> {
        self.advance(disc, buttons)
    }

    fn advance(&mut self, disc: &Disc<impl ReadAt>, buttons: u16) -> Result<()> {
        self.finished |= self.quit || (self.previous == 0 && matches!(buttons, 8 | 0x2000));
        self.previous = buttons;
        self.ticks += 1;
        // STR interleaving carries 150 sectors/second, independently of game-region ticks.
        self.clock += 150;
        if !self.finished && self.clock >= self.sectors_per_frame * 30 {
            self.clock -= self.sectors_per_frame * 30;
            let stream = self.stream.as_mut().unwrap();
            let frame = if let Some(source) = &self.source {
                stream.next(source)
            } else {
                stream.next(disc)
            }?
            .ok_or("Tenchu 2 movie ended before its final frame")?;
            self.finished = frame.number >= self.last_frame;
            self.frame = Some(Arc::new(frame));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;

pub struct Prologue {
    pub resources: frontend::Prologue,
    pub state: tenchu_core::tenchu2::introduction::Prologue,
    pub audio: Arc<Clip>,
    clock: u32,
    skip: bool,
}

impl Prologue {
    pub fn load(disc: &Disc<impl ReadAt>) -> Result<Self> {
        let resources = frontend::Prologue::load(disc)?;
        let audio = Arc::new(Clip::load(disc, &resources.audio)?);
        Ok(Self {
            resources,
            state: Default::default(),
            audio,
            clock: 0,
            skip: false,
        })
    }

    pub fn load_preferred(disc: &Disc<impl ReadAt>, english: bool) -> Result<Self> {
        if english && let Some(europe) = crate::tenchu2::discs::open(Edition::Europe) {
            match Self::load(&europe) {
                Ok(prologue) => return Ok(prologue),
                Err(error) => eprintln!("European prologue unavailable; using Japanese: {error}"),
            }
        }
        Self::load(disc)
    }

    fn vblanks(&self) -> u32 {
        if self.resources.edition == Edition::Europe {
            2
        } else {
            4
        }
    }

    pub fn seconds(&self) -> f64 {
        f64::from(self.state.tick) * f64::from(self.vblanks())
            / f64::from(self.resources.edition.ticks_per_second() * 2)
    }

    pub fn step(&mut self, buttons: u16, skip: bool) {
        self.skip |= skip;
        let edition = self.resources.edition;
        let rate = edition.ticks_per_second() * 2;
        self.clock += rate;
        if self.clock >= self.vblanks() * 30 {
            self.clock -= self.vblanks() * 30;
            let finished =
                u64::from(self.state.tick) * u64::from(self.vblanks()) * u64::from(self.audio.rate)
                    >= self.audio.frames.len() as u64 * u64::from(rate);
            let buttons = if std::mem::take(&mut self.skip) {
                8
            } else {
                buttons
            };
            self.state
                .step_regional(edition, regional_buttons(edition, buttons), finished);
        }
    }
}

fn regional_buttons(edition: Edition, buttons: u16) -> u16 {
    // Presentation follows the selected disc; controls still belong to the JP campaign.
    if edition == Edition::Europe {
        (buttons & !0x6000) | ((buttons & 0x2000) << 1) | ((buttons & 0x4000) >> 1)
    } else {
        buttons
    }
}
