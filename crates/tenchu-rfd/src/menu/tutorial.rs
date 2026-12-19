//! The tutorial uses shared menu input until a player accepts training.
//! A movie advances on the frame it opens and on the frame it closes.
use super::{ADVANCE, CLOSE, Keys, OPEN, PAL, Pad, paper};
use crate::{
    State,
    graphics::{
        overlay::TO_BLACK,
        packet::Sprite,
        queue::{Blend, Queue},
    },
    host::{Host, Memory, op},
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result, darkness::hud::Tutorial as Art};

const ARCHIVE: &str = "tutorial_E.con";

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Input {
    keys: Keys,
    flags: u32,
    ports: u32,
    stage: u32,
    rect: u32,
    mode: u32,
    language: u32,
    backdrop: [u32; 2],
}

#[derive(Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Open,
    Read,
    Start,
    Categories,
    Lessons,
    OpenClip,
    ViewClip,
    Leave,
    Fade,
}

#[derive(Default)]
pub(crate) struct Tutorial {
    task: u32,
    result: u32,
    archive: u32,
    phase: Phase,
    category: usize,
    lesson: usize,
    training: bool,
    labels: [Sprite; 9],
    lessons: [Sprite; 9],
}

fn cursor<S>(host: &mut Host<S>, keys: Keys, index: &mut usize, len: usize) {
    for (direction, step) in [(Pad::UP, len - 1), (Pad::DOWN, 1)] {
        if keys.directions & direction != 0 {
            *index = (*index + step) % len;
            host.audio.stereo(38, Some(1), false, [0x3fff; 2]);
        }
    }
}
fn highlight(tile: &mut Sprite, selected: bool) {
    tile.rgba = (tile.rgba & 0xffffff) | if selected { 0x80000000 } else { 0x30000000 };
}

fn submit(q: &mut Queue, tile: &Sprite) -> Result<()> {
    q.select(tile.texture as u32)?;
    q.sprite(tile);
    Ok(())
}

impl Tutorial {
    pub(crate) fn snapshot(&self, state: &mut State) {
        use Phase::*;
        state.tutorial_phase = match self.phase {
            Open | Read | Start => return,
            Categories | OpenClip => 0,
            Lessons => 1,
            ViewClip => 2,
            Leave => 100,
            Fade => 101,
        };
        state.tutorial_category = self.category as i32;
        state.tutorial_lesson = self.lesson as i32;
        state.tutorial_clip = i32::from(matches!(self.phase, OpenClip | ViewClip));
    }

    fn dim(&mut self, count: usize, lessons: bool) {
        for tile in &mut self.labels[2..6] {
            tile.rgba = (tile.rgba & 0xff000000) | if lessons { 0x404040 } else { 0x808080 };
        }
        for tile in &mut self.lessons[..count] {
            tile.rgba = (tile.rgba & 0xff000000) | if lessons { 0x808080 } else { 0x404040 };
        }
    }

    fn draw(&mut self, art: &Art, q: &mut Queue) -> Result<()> {
        let place = |tile: &mut Sprite, y: usize| {
            tile.corners[0][1] = ((y as i32 >> 1) + 1936) << 4;
            tile.corners[1][1] = tile.corners[0][1] + tile.height;
        };
        place(&mut self.labels[0], self.category * 53 + 63);
        if matches!(self.phase, Phase::Lessons | Phase::OpenClip) {
            place(&mut self.labels[6], self.lesson * 33 + 46);
            self.labels[6].rgba = 0x80808080;
            self.labels[0].rgba = 0x80404040;
        } else {
            self.labels[6].rgba = 0x808080;
            self.labels[0].rgba = 0x80808080;
        }
        for tile in self.labels[..7]
            .iter()
            .chain(&self.lessons[..art.counts[self.category] as usize])
        {
            submit(q, tile)?;
        }
        q.select(7)?;
        for tile in &self.labels[7..] {
            q.sprite(tile);
        }
        Ok(())
    }

    fn clip<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        s: &Input,
        cancel: bool,
    ) -> Result<u32> {
        let index = self.category * 9 + self.lesson;
        let mut action = ADVANCE;
        if self.phase == Phase::OpenClip {
            self.phase = Phase::ViewClip;
            action |= OPEN | ((index as u32) << 8);
        } else if cancel {
            action |= CLOSE;
            host.audio.stereo(52, Some(1), false, [0x3fff; 2]);
            self.phase = Phase::Lessons;
        }
        let art = &host.files.hud.tutorial;
        let q = &mut host.graphics.queue;
        for layout in art.frame[..5].iter().chain([&art.captions[index]]) {
            submit(q, &Sprite::from_layout(layout))?;
        }
        q.blend = Blend::Clamped;
        q.select(art.diagrams[index])?;
        q.sprite(&Sprite::from_layout(&art.diagram));
        q.blend = Blend::Translucent;
        q.select(7)?;
        q.sprite(&Sprite::from_layout(&art.frame[5]));
        let viewport = Sprite::from_layout(&art.viewport);
        let rect = viewport.corners.map(|[x, y, _, _]| {
            [
                ((x >> 4) - 1728) as f32,
                (((y >> 4) - 1936) * 2 + 16) as f32,
            ]
        });
        ram.write(s.rect, bytes_of(&rect))?;
        Ok(action)
    }

    fn update(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        s: Input,
    ) -> Result<u32> {
        use Phase::*;
        let pad = s.keys;
        let cancel = pad.cancel() || pad.pressed & (Pad::B | Pad::BACK) != 0;
        if self.phase == Open {
            let art = &host.files.hud.tutorial;
            self.labels = art.categories.each_ref().map(Sprite::from_layout);
            let bytes = art.sizes[s.language as usize];
            self.archive = paper::begin(host, ram, s.ports, s.flags, bytes)?;
            self.phase = Read;
        }
        match self.phase {
            Read => {
                if host.load_group(ram, ARCHIVE, false)? {
                    self.phase = Start;
                }
                return Ok(0);
            }
            Start => {
                host.pool.release(self.archive);
                paper::show(
                    host,
                    ram,
                    s.flags,
                    self.result,
                    s.backdrop,
                    host.files.hud.tutorial.backdrop,
                )?;
                self.phase = Categories;
                return Ok(0);
            }
            Categories => {
                cursor(host, pad, &mut self.category, 4);
                for (i, tile) in self.labels[2..6].iter_mut().enumerate() {
                    highlight(tile, i == self.category);
                }
                let art = &host.files.hud.tutorial;
                let count = art.counts[self.category] as usize;
                for (i, tile) in self.lessons[..count].iter_mut().enumerate() {
                    *tile = Sprite::from_layout(&art.lessons[self.category * 9 + i]);
                }
                if pad.confirm() {
                    host.audio.stereo(39, Some(1), false, [0x3fff; 2]);
                    if self.category == 3 {
                        host.input.choose_port(ram, s.ports)?;
                        self.training = true;
                        self.phase = Leave;
                    } else {
                        self.dim(count, true);
                        self.lesson = 0;
                        self.phase = Lessons;
                    }
                } else if cancel {
                    host.audio.stereo(52, Some(1), false, [0x3fff; 2]);
                    self.phase = Leave;
                    ram.write(s.stage, &[0; 2])?;
                }
            }
            Lessons => {
                let count = host.files.hud.tutorial.counts[self.category] as usize;
                cursor(host, pad, &mut self.lesson, count);
                for tile in &mut self.lessons[..count] {
                    highlight(tile, false);
                }
                if pad.confirm() {
                    host.audio.stereo(39, Some(1), false, [0x3fff; 2]);
                    self.phase = OpenClip;
                } else if cancel {
                    self.dim(count, false);
                    host.audio.stereo(52, Some(1), false, [0x3fff; 2]);
                    self.phase = Categories;
                } else {
                    highlight(&mut self.lessons[self.lesson], true);
                }
            }
            OpenClip | ViewClip => return self.clip(host, ram, &s, cancel),
            Leave | Fade => {
                if self.phase == Leave {
                    let pal = ram.read::<u32>(s.flags)? & PAL;
                    if host.request(ram, op::FadeMusic, [1100, s.mode, pal, 0])? != 0 {
                        host.graphics.overlay.fade.start(30, TO_BLACK);
                        self.phase = Fade;
                    }
                }
                if self.phase == Fade && host.graphics.overlay.fade.complete() {
                    host.release_group(ram, ARCHIVE)?;
                    ram.write(self.result, bytes_of(&(1 + u32::from(self.training))))?;
                    Tasks::destroy(ram, self.task)?;
                    self.task = 0;
                    return Ok(0);
                }
            }
            Open => unreachable!(),
        }
        self.draw(&host.files.hud.tutorial, &mut host.graphics.queue)?;
        Ok(0)
    }
}

pub(crate) fn request(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, _]: [u32; 4],
) -> Result<u32> {
    if service == op::StartTutorial {
        let task = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: a,
                alternate: 0,
                group: 2,
                size: c,
                priority: 30000,
                label: *b"Tuto",
            },
        )?;
        host.tutorial = Some(Box::new(Tutorial {
            task,
            result: b,
            ..Default::default()
        }));
        return Ok(task);
    }
    let mut menu = host
        .tutorial
        .take()
        .filter(|m| m.task == a)
        .ok_or("Missing RFD tutorial menu")?;
    let input = ram.read(b)?;
    let movie = menu.update(host, ram, input)?;
    if menu.task != 0 {
        host.tutorial = Some(menu);
    }
    Ok(movie)
}
