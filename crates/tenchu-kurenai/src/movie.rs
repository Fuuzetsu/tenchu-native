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
