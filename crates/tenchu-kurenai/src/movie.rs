//! The game suspends its normal task loop for StrMovieOpenNum. Two fields
//! present one decoded picture. PCM runs on the same nominal 48 kHz clock
//! as game sound, without mixing the suspended effects into the stream.
use crate::{
    Assets,
    audio::{FRAMES, config_volume},
    input::START,
};
use tenchu_assets::{ReadAt, Result, kurenai::movie::Stream, pixels::Image};

pub struct Movie {
    source: Stream,
    volume: u16,
    held: u16,
    decoded: u32,
    fields: u32,
    image: Option<Image>,
    queued: Option<Image>,
    finished: bool,
    skipped: bool,
}

impl Movie {
    pub fn open(assets: &Assets<impl ReadAt>, number: u8, music_volume: u8) -> Result<Self> {
        let mut source = assets.movie(number)?;
        source.prime(assets)?;
        let image = source
            .next_image(assets)?
            .ok_or("Kurenai movie has no pictures")?;
        let queued = source.next_image(assets)?;
        Ok(Self {
            source,
            volume: config_volume(music_volume) << 1,
            held: 0,
            decoded: 1 + u32::from(queued.is_some()),
            fields: 0,
            image: Some(image),
            queued,
            finished: false,
            skipped: false,
        })
    }

    pub fn image(&self) -> Option<&Image> {
        self.image.as_ref()
    }

    pub fn display_size(&self) -> [u16; 2] {
        self.source.display_size
    }

    pub fn frame(&self) -> u32 {
        self.fields.saturating_sub(1) / 2
    }

    pub fn finished(&self) -> bool {
        self.finished
    }

    pub fn skipped(&self) -> bool {
        self.skipped
    }

    pub fn tick(&mut self, assets: &Assets<impl ReadAt>, held: u16) -> Result<[[i16; 2]; FRAMES]> {
        let mut pcm = [[0; 2]; FRAMES];
        if self.finished {
            return Ok(pcm);
        }
        let start = held & !self.held & START != 0;
        self.held = held;
        if start && self.decoded > 10 {
            self.skipped = true;
            self.finished = true;
            self.image = None;
            return Ok(pcm);
        }
        if self.fields != 0 && self.fields.is_multiple_of(2) {
            self.image = self.queued.take();
            if self.image.is_none() {
                self.finished = true;
                return Ok(pcm);
            }
            self.queued = self.source.next_image(assets)?;
            self.decoded += u32::from(self.queued.is_some());
        }
        self.fields += 1;
        self.source.samples(assets, &mut pcm)?;
        for channel in pcm.iter_mut().flatten() {
            *channel = ((i32::from(*channel) * i32::from(self.volume)) >> 15) as i16;
        }
        Ok(pcm)
    }
}

// ProcessCompanyLogo and ProcessTitleMovie use separate skip decisions.
// Likewise, skipping NextTime still enters ProcessNarration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Company,
    Publisher,
    Title,
    Preview(u8),
    Narration(u8),
    Introduction(u8),
    StaffRoll,
    Gallery(u8),
}

impl Part {
    pub fn number(self) -> u8 {
        match self {
            Self::Company => 3,
            Self::Publisher => 2,
            Self::Title => 1,
            Self::Preview(episode) => episode.saturating_add(3),
            Self::Narration(episode) => episode.saturating_add(21),
            Self::Introduction(episode) => episode.saturating_add(39),
            Self::StaffRoll => 55,
            Self::Gallery(number) => number,
        }
    }

    fn delay(self) -> u8 {
        // Count the process updates before glbMPEGReq is issued, assuming
        // the sound driver is idle on the first status poll.
        match self {
            Self::Company => 31,
            Self::Publisher => 1,
            Self::Title => 19,
            Self::Preview(_) | Self::StaffRoll => 4,
            Self::Narration(_) => 28,
            Self::Introduction(_) => 13,
            Self::Gallery(_) => 0,
        }
    }

    fn next(self, skip: bool) -> Option<Self> {
        match self {
            Self::Company if !skip => Some(Self::Publisher),
            Self::Company | Self::Publisher => Some(Self::Title),
            Self::Preview(episode) => Some(Self::Narration(episode)),
            Self::Narration(episode) if !skip && episode < 16 => Some(Self::Introduction(episode)),
            _ => None,
        }
    }
}

pub struct Sequence {
    pub part: Part,
    delay: u8,
    pub movie: Option<Box<Movie>>,
    finished: bool,
}

impl Sequence {
    pub fn new(part: Part) -> Self {
        Self {
            part,
            delay: part.delay(),
            movie: None,
            finished: false,
        }
    }

    pub fn finished(&self) -> bool {
        self.finished
    }

    pub fn tick(
        &mut self,
        assets: &Assets<impl ReadAt>,
        held: u16,
        save: &mut crate::save::Save,
    ) -> Result<[[i16; 2]; FRAMES]> {
        if self.finished || self.delay != 0 {
            self.delay = self.delay.saturating_sub(1);
            return Ok([[0; 2]; FRAMES]);
        }
        if self.movie.is_none() {
            self.movie = Some(Box::new(Movie::open(
                assets,
                self.part.number(),
                save.settings.music_volume,
            )?));
            if let Part::Narration(episode) = self.part {
                save.game.narration(episode);
            }
        }
        let movie = self.movie.as_mut().unwrap();
        let pcm = movie.tick(assets, held)?;
        if movie.finished() {
            match self.part {
                Part::Preview(episode) => save.game.preview(episode),
                Part::StaffRoll => save.game.staff_roll(),
                _ => (),
            }
            if let Some(part) = self.part.next(movie.skipped()) {
                *self = Self::new(part);
            } else {
                self.finished = true;
                self.movie = None;
            }
        }
        Ok(pcm)
    }
}

#[cfg(test)]
mod tests {
    use super::Part::*;

    #[test]
    fn process_boundaries_and_skip() {
        assert_eq!(Company.next(false), Some(Publisher));
        assert_eq!(Company.next(true), Some(Title));
        assert_eq!(Publisher.next(false), Some(Title));
        assert_eq!(Preview(15).next(true), Some(Narration(15)));
        assert_eq!(Narration(15).next(true), None);
        assert_eq!(Narration(15).next(false), Some(Introduction(15)));
        assert_eq!(Narration(16).next(false), None);
        assert_eq!(Gallery(21).next(false), None);
    }
}
