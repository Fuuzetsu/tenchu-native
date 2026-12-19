//! Game-side movie timing. The decoder supplies RGBA frames and PCM, while
//! the game alternates the two video targets and schedules every advance.
use super::Movies;
use crate::{
    audio::volume_setting,
    files::{self, Files},
    graphics::Graphics,
    host::{Memory, op},
    pool::Pool,
};
use tenchu_assets::{ReadAt, Result};

#[derive(Default)]
enum Opening {
    #[default]
    Begin,
    Header,
    Decoder(String),
}

pub(crate) struct Controller {
    decoder: Box<dyn Movies>,
    opening: Opening,
    header: Option<u32>,
    active: bool,
    stopped: bool,
    elapsed: f32,
    rate: u32,
    pub frames: u32,
    pub skip: bool,
}

fn levels(percent: i8) -> [i32; 2] {
    let volume = f32::from(volume_setting(percent)) / 16383.;
    let db = if volume == 0. {
        -6400
    } else {
        ((volume.log10() * 2000.) as i32).clamp(-10000, 0)
    };
    [db; 2]
}

impl Controller {
    pub fn new(decoder: Box<dyn Movies>) -> Self {
        Self {
            decoder,
            opening: Opening::Begin,
            header: None,
            active: false,
            stopped: true,
            elapsed: 1000.,
            rate: 30,
            frames: 0,
            skip: false,
        }
    }

    pub fn mix(&mut self, output: &mut [[f32; 2]]) {
        self.decoder.mix(output);
    }

    pub(crate) fn idle(&self) -> bool {
        !self.active && matches!(self.opening, Opening::Begin) && self.header.is_none()
    }

    pub(crate) fn close(&mut self, pool: &mut Pool) {
        if self.active {
            self.decoder.close();
            self.active = false;
        }
        if let Some(address) = self.header.take() {
            pool.release(address);
        }
        self.opening = Opening::Begin;
        self.stopped = true;
        self.elapsed = 1000.;
    }

    fn streamed(
        &mut self,
        files: &mut Files<impl ReadAt>,
        pool: &mut Pool,
        ram: &mut Memory<'_>,
        path: u32,
    ) -> Result<Option<String>> {
        match &self.opening {
            Opening::Begin => self.opening = Opening::Header,
            Opening::Header => {
                let name = files::path(&ram.string(path)?)?;
                let address = pool.buffer(ram, 4096)?;
                files.read_into(ram, &name, 0, address, 4096)?;
                self.header = Some(address);
                self.opening = Opening::Decoder(name);
            }
            Opening::Decoder(name) => return Ok(Some(name.clone())),
        }
        Ok(None)
    }

    fn open(
        &mut self,
        files: &mut Files<impl ReadAt>,
        ram: &mut Memory<'_>,
        name: &str,
        flags: u32,
        percent: i8,
        info: u32,
    ) -> Result<u32> {
        let data = files.movie(name)?;
        let (width, height, audio) = super::format(&data)?;
        if !self.skip {
            self.decoder.open(name, data, flags & 2 != 0)?;
        }
        self.frames = 0;
        self.active = true;
        self.rate = 30;
        ram.write(info, bytemuck::bytes_of(&[width, height, self.rate, audio]))?;
        if audio != 0 {
            self.decoder.levels(levels(percent));
            // The direct open returns from its audio loop before clearing
            // the stop flag, but has already created both texture targets.
            if flags & 1 == 0 {
                return Ok(2);
            }
        }
        self.stopped = false;
        Ok(3)
    }

    fn advance(
        &mut self,
        graphics: &mut Graphics,
        targets: [u32; 2],
        timing50: bool,
        stop: bool,
    ) -> Result<()> {
        if self.stopped {
            return Ok(());
        }
        if stop {
            self.elapsed = 1000.;
        }
        self.elapsed += if timing50 { 20. } else { 16.7 };
        if self.elapsed > 1000. / self.rate as f32 {
            self.elapsed = 0.;
            if !stop
                && !self.skip
                && let Some(frame) = self.decoder.frame(self.frames)?
            {
                graphics.movie(targets[self.target() as usize], frame)?;
                self.frames += 1;
            } else {
                self.stopped = true;
            }
        } else {
            // A tick without a decoded frame forces a retry on the next tick.
            self.elapsed = 1000.;
        }
        Ok(())
    }

    fn target(&self) -> u32 {
        1 ^ (self.frames & 1)
    }

    pub fn request(
        &mut self,
        files: &mut Files<impl ReadAt>,
        pool: &mut Pool,
        graphics: &mut Graphics,
        ram: &mut Memory<'_>,
        command: u32,
        [a, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        match command {
            op::MoviePaths => ram.write(a, bytemuck::cast_slice(&files.movie_names))?,
            op::MovieOpen => {
                let name = if b & 1 != 0 {
                    let Some(name) = self.streamed(files, pool, ram, a)? else {
                        return Ok(0);
                    };
                    name
                } else {
                    files::path(&ram.string(a)?)?
                };
                return self.open(files, ram, &name, b, c as i8, d);
            }
            op::MovieRate => self.rate = a,
            op::MovieFrame => {
                self.advance(graphics, [a, b], c & 1 != 0, c & 2 != 0)?;
                // The tutorial advances once more after closing its clip. The
                // decoder counter survives that close, the displayed frame does not.
                let display = if self.active {
                    [self.frames as i32 - 1, self.target() as i32]
                } else {
                    [-1, 1]
                };
                ram.write(d, bytemuck::bytes_of(&display))?;
                return Ok((!self.stopped).into());
            }
            op::MovieClose => self.close(pool),
            _ => unreachable!(),
        }
        Ok(0)
    }
}
