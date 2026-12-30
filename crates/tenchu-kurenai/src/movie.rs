//! The game suspends its normal task loop for StrMovieOpenNum. Two fields
//! present one decoded picture. PCM runs on the same nominal 48 kHz clock
//! as game sound. The IOP voice clocks keep running while tasks are suspended.
use crate::{
    Assets,
    audio::{Audio, FRAMES, Music, Status, config_volume},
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

    fn skip_requested(&self, held: u16) -> bool {
        held & !self.held & START != 0 && self.decoded > 10
    }

    fn advance_picture(&self) -> bool {
        self.fields != 0 && self.fields.is_multiple_of(2)
    }

    pub fn tick(&mut self, assets: &Assets<impl ReadAt>, held: u16) -> Result<[[i16; 2]; FRAMES]> {
        let mut pcm = [[0; 2]; FRAMES];
        if self.finished {
            return Ok(pcm);
        }
        let skip = self.skip_requested(held);
        self.held = held;
        if skip {
            self.skipped = true;
            self.finished = true;
            self.image = None;
            return Ok(pcm);
        }
        if self.advance_picture() {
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
        // Include the field that sets glbMPEGReq. main2 checks it at
        // the beginning of the following field, before dispatching tasks.
        match self {
            Self::Company => 32,
            Self::Publisher => 1,
            Self::Title => 20,
            Self::Preview(_) | Self::StaffRoll => 4,
            Self::Narration(_) => 29,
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

/// A task at a later priority than ProcessInit posted this request.
pub enum Launch {
    Startup,
    Title,
    Narration(u8),
    Result(Part),
}

// main2 continues its current field after StrMovieClose. Each remaining
// callback, including the process exit, occupies another game field.
enum ReturnStep {
    PollTask,
    CheckLogoList,
    ReadSound,
    RestoreVolume,
    ReadResults,
    WaitResults,
    StopMusic,
    Exit,
    SetupMenu,
}

struct Handoff {
    step: ReturnStep,
    next: Option<Part>,
}

pub struct Sequence {
    pub part: Part,
    delay: u8,
    pub movie: Option<Box<Movie>>,
    handoff: Option<Handoff>,
    controller: Option<u16>,
    finished: bool,
}

impl Sequence {
    /// The process at -32766 first sees a title, selector, result or
    /// card word on the following field. Startup and Result have one
    /// more callback after that poll before entering the new process.
    pub fn after_task(launch: Launch) -> Self {
        use ReturnStep::{Exit, PollTask};
        let (part, step) = match launch {
            Launch::Startup => (Part::Company, PollTask),
            Launch::Title => (Part::Title, Exit),
            Launch::Narration(episode) => (Part::Narration(episode), Exit),
            Launch::Result(part) => (part, PollTask),
        };
        Self {
            handoff: Some(Handoff {
                step,
                next: Some(part),
            }),
            ..Self::new(part)
        }
    }

    pub fn new(part: Part) -> Self {
        Self {
            part,
            delay: part.delay(),
            movie: None,
            handoff: None,
            controller: None,
            finished: false,
        }
    }

    pub fn finished(&self) -> bool {
        self.finished
    }

    /// readMpeg samples the primary controller outside the game task loop.
    /// Return true while it owns this field. On skip or the last picture
    /// main2 resumes both ordinary pads before continuing the process.
    pub fn read_controller(&mut self, held: u16) -> bool {
        if self.finished || self.delay != 0 || self.handoff.is_some() {
            return false;
        }
        self.controller = Some(held);
        !self
            .movie
            .as_ref()
            .is_some_and(|m| m.skip_requested(held) || m.advance_picture() && m.queued.is_none())
    }

    pub fn rearm_after_suppression(&mut self) {
        if let Some(movie) = &mut self.movie {
            movie.held = 0;
        }
    }

    fn advance(&mut self, next: Option<Part>) {
        if let Some(part) = next {
            *self = Self::new(part);
        } else {
            self.finished = true;
        }
    }

    fn close(&mut self, skipped: bool, save: &mut crate::save::Save) {
        use ReturnStep::*;
        self.movie = None;
        let next = self.part.next(skipped);
        let step = match self.part {
            Part::Company if skipped => Exit,
            Part::Publisher if !skipped => CheckLogoList,
            Part::Publisher => Exit,
            // Title and Introduction submit the common sound bank on
            // this field. Narration case 4 first switches to case 10.
            Part::Title | Part::Introduction(_) => RestoreVolume,
            Part::Narration(_) if next.is_none() => ReadSound,
            Part::Preview(episode) => {
                save.game.preview(episode);
                RestoreVolume
            }
            Part::StaffRoll => {
                save.game.staff_roll();
                RestoreVolume
            }
            // The next logo and introduction continue the same process.
            // Gallery runs its own return timer in extraMovie.
            _ => return self.advance(next),
        };
        self.handoff = Some(Handoff { step, next });
    }

    fn resume(&mut self, mut handoff: Handoff, audio: &mut Audio) {
        use ReturnStep::*;
        handoff.step = match handoff.step {
            PollTask | CheckLogoList => Exit,
            ReadSound => RestoreVolume,
            RestoreVolume => {
                // The common bank remains resident. nexttimeMain and
                // staffRollMain poll it in the field that submits the read.
                audio.restore_music_volume();
                match self.part {
                    Part::Preview(_) => StopMusic,
                    Part::StaffRoll => ReadResults,
                    _ => Exit,
                }
            }
            ReadResults => WaitResults,
            WaitResults => StopMusic,
            StopMusic => {
                audio.music(Music::Stop);
                Exit
            }
            // ProcessTitle, ProcessItemSelect and ProcessResult set up
            // the screen one field before creating their menu task.
            Exit if handoff.next.is_none() => SetupMenu,
            Exit | SetupMenu => return self.advance(handoff.next),
        };
        self.handoff = Some(handoff);
    }

    pub fn tick(
        &mut self,
        assets: &Assets<impl ReadAt>,
        held: u16,
        save: &mut crate::save::Save,
        audio: &mut Audio,
    ) -> Result<[[i16; 2]; FRAMES]> {
        if self.finished {
            return Ok([[0; 2]; FRAMES]);
        }
        if let Some(handoff) = self.handoff.take() {
            self.resume(handoff, audio);
            return audio.tick(assets, false);
        }
        if self.delay != 0 {
            // ProcessNarration issues its own stop. The preview and
            // credits tasks run the same field that creates them.
            match (self.part, self.delay) {
                (Part::Narration(_), 29) | (Part::Preview(_) | Part::StaffRoll, 3) => {
                    audio.music(Music::Stop);
                }
                _ => (),
            }
            let poll = match self.part {
                Part::Company => self.delay > 1,
                Part::Title | Part::Preview(_) | Part::StaffRoll => self.delay == 2,
                Part::Narration(_) => self.delay == 11,
                _ => false,
            };
            if !poll || audio.music_status() == Status::Idle {
                self.delay -= 1;
                // ProcessNarration stores the unlock with glbMPEGReq.
                if self.delay == 0
                    && let Part::Narration(episode) = self.part
                {
                    save.game.narration(episode);
                }
            }
            return audio.tick(assets, false);
        }
        if self.movie.is_none() {
            self.movie = Some(Box::new(Movie::open(
                assets,
                self.part.number(),
                save.settings.music_volume,
            )?));
        }
        let movie = self.movie.as_mut().unwrap();
        let pcm = movie.tick(assets, self.controller.take().unwrap_or(held))?;
        if !movie.finished() {
            audio.movie_field();
            return Ok(pcm);
        }
        let skipped = movie.skipped();
        self.close(skipped, save);
        audio.tick(assets, false)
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
