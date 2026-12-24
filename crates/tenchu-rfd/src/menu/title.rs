//! Attract screen and title selection task.
use crate::{
    graphics::packet::Sprite,
    host::{Host, Memory},
};
use bytemuck::{Pod, Zeroable};
use tenchu_assets::{ReadAt, Result};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Title {
    choice: u32,
    reserved: u32,
    submenu: i32,
    result: i32,
    timeout: u32,
    start: u32,
    phase: u32,
    opacity: f32,
    unused: f32,
    music: u16,
    cursor: i16,
    pad: i16,
    frames: i16,
    glyph: i16,
    extra: [i16; 2],
    ready: u8,
    layers: u8,
    gap: i16,
    unknown: i8,
    display: i8,
    blink: i8,
    limit: i8,
    hidden: i8,
    spare: i8,
    scroll: i16,
    previous: i16,
    progress: u8,
    padding: [u8; 3],
    pages: [u32; 6],
    end: u32,
    sprites: [Sprite; 18],
}

pub(crate) fn start<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    callback: u32,
    choice: u32,
) -> Result<u32> {
    let menu = Title {
        choice,
        timeout: 30 * 60,
        ..Title::zeroed()
    };
    host.tasks
        .panel(ram, &mut host.pool, *b"Titl", 30000, [callback, 0], &menu)
}

mod draw;
mod flow;
mod logo;
use crate::{
    Pad,
    audio::Song,
    campaign::process::Clock,
    graphics::overlay::{FROM_BLACK, FROM_WHITE, TO_BLACK},
    host::op,
    tasks::Tasks,
};
use bytemuck::bytes_of;
use logo::Part;
include!(concat!(env!("OUT_DIR"), "/title.rs"));
const LOADING: u32 = 0x1000000;
const SPLIT: u32 = 0x4000000;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Input {
    clock: Clock,
    ports: u32,
    returning: u32,
    next: u32,
    stage: u32,
    record: u32,
    saving: u32,
    limit: u32,
    held: u32,
    pressed: u32,
    directions: u32,
    confirm: u32,
    cancel: u32,
    run: [u32; 2],
    draw: u32,
    layers: [u32; 6],
}

struct Tick<'a, 'b, S> {
    host: &'a mut Host<S>,
    ram: &'a mut Memory<'b>,
    task: u32,
    input: Input,
    menu: Title,
    japanese: bool,
    pair: bool,
    now: u32,
    pressed: u32,
    action: u32,
}

impl<S: ReadAt> Tick<'_, '_, S> {
    fn mode(&mut self, mode: u16) -> Result<()> {
        self.input.clock.change(self.ram, mode)?;
        Ok(())
    }
    fn set_flags(&mut self, bits: u32) -> Result<()> {
        let at = self.input.clock.flags;
        let flags = self.ram.read::<u32>(at)?;
        self.ram.write(at, bytes_of(&(flags | bits)))
    }
    fn returning(&self) -> Result<bool> {
        Ok(self.ram.read::<i32>(self.input.returning)? != 0)
    }
    fn unassign(&mut self) -> Result<()> {
        self.ram.write(self.input.ports, bytes_of(&[-2i32; 2]))
    }
    fn sound(&mut self, id: u16, channel: u16) {
        self.host
            .audio
            .stereo(id, Some(channel), false, [0x3fff; 2]);
    }
    fn music(&mut self, op: u32, args: [u32; 4]) -> Result<bool> {
        Ok(self.host.audio.request(
            &mut self.host.files,
            &mut self.host.pool,
            self.ram,
            op,
            args,
        )? != 0)
    }
    fn expired(&self) -> bool {
        self.now.wrapping_sub(self.menu.start) >= self.menu.timeout
    }
    fn timeout(&mut self) {
        self.menu.result = -2;
        self.menu.phase = 100;
    }
    fn initialize(&mut self) -> Result<()> {
        let returning = self.returning()?;
        if self.menu.phase == 0 {
            if !returning {
                self.host.graphics.overlay.fade.finish(if self.japanese {
                    TO_BLACK
                } else {
                    FROM_WHITE
                });
                self.action = TITLE_FOG;
            }
            self.menu.ready = 1;
            let title = &self.host.files.hud.title;
            let layouts = if self.japanese {
                &title.japanese[19..32]
            } else {
                &title.localized[..]
            };
            for (out, src) in self.menu.sprites.iter_mut().zip(layouts) {
                *out = Sprite::from_layout(src);
            }
            self.menu.phase = 1;
        }
        if self.menu.phase != 1 || self.menu.ready == 0 {
            return Ok(());
        }
        self.host.load_group(self.ram, "title_E.con", true)?;
        self.ram.write(self.input.record, &[0; 20])?;
        self.menu.phase = 0;
        self.menu.cursor = 0;
        self.menu.display = 0;
        if self.japanese {
            self.spawn(Part::Background, 0)?;
            self.menu.start = self.now;
            self.menu.result = 0;
            self.menu.hidden = 0;
            if returning {
                self.set_flags(LOADING)?;
                self.host.graphics.overlay.fade.finish(TO_BLACK);
                self.mode(15)?;
            }
        } else {
            if !returning {
                self.host.graphics.overlay.fade.start(100, FROM_WHITE);
            }
            self.menu.frames = 90;
            self.menu.unknown = 0;
            self.menu.blink = 0;
            self.menu.opacity = 128.;
        }
        self.ram
            .write(self.task, bytes_of(&self.input.run[self.japanese as usize]))
    }

    fn resume_tutorial(&mut self) -> Result<()> {
        self.ram.write(self.input.returning, &[0; 4])?;
        self.menu.cursor = 3;
        self.menu.previous = 3;
        self.menu.music = 26;
        self.menu.phase = if self.japanese { 70 } else { 40 };
        Ok(())
    }

    fn localized(&mut self) -> Result<bool> {
        match self.menu.phase {
            0 => {
                if self.returning()? {
                    self.resume_tutorial()?;
                    self.menu.sprites[0].rgba = 0x80181818;
                    for i in [6, 15, 16, 17] {
                        self.menu.sprites[i].rgba = 0x80808080;
                    }
                    for s in &mut self.menu.sprites[7..=12] {
                        s.rgba = 0x40808080;
                    }
                    self.menu.display = 2;
                    self.mode(15)?;
                    return Ok(false);
                }
                if self.host.graphics.overlay.fade.complete() {
                    self.menu.start = self.now;
                    self.menu.phase = 1;
                }
            }
            1 => {
                self.unassign()?;
                if self.expired() {
                    self.timeout();
                } else if self.pressed & u32::from(Pad::START) != 0 {
                    self.menu.progress = 0;
                    self.menu.previous = 0;
                    self.menu.scroll = 0;
                    self.menu.display = 1;
                    self.sound(39, 2);
                    self.menu.phase = 2;
                }
            }
            2 => {
                self.menu.sprites[0].rgba -= 0xd0d0d;
                for i in [6, 15, 16, 17] {
                    self.menu.sprites[i].rgba = self.menu.sprites[i].rgba.wrapping_add(0x10000000);
                }
                for s in &mut self.menu.sprites[7..=12] {
                    s.rgba = s.rgba.wrapping_add(0x08000000);
                }
                if self.menu.sprites[6].rgba == 0x80808080 {
                    self.menu.display = 2;
                    self.menu.phase = 3;
                    self.action = LOAD_WARNING;
                }
            }
            3 => self.wait_warning(4),
            _ => return self.flow(),
        }
        Ok(true)
    }

    fn wait_warning(&mut self, next: u32) {
        if self.input.saving == 0 {
            self.menu.phase = next;
        } else {
            self.menu.start = self.menu.start.wrapping_add(1);
        }
    }

    fn japanese(&mut self) -> Result<bool> {
        let before = self.menu.layers;
        self.menu.frames = self.menu.frames.wrapping_add(1);
        let returning = self.returning()?;
        if self.menu.display < 3 && returning {
            self.pressed |= u32::from(Pad::START);
            self.ram
                .write(self.input.pressed, bytes_of(&self.pressed))?;
            self.mode(15)?;
        }
        if self.menu.result == 0
            && self.ram.read::<u16>(self.input.clock.mode)? == 1
            && self.expired()
        {
            self.timeout();
        }
        if self.menu.display < 3 && self.pressed & u32::from(Pad::START) != 0 {
            if !returning {
                self.host.graphics.overlay.fade.finish(FROM_BLACK);
                self.sound(39, 1);
            }
            self.menu.layers |= 0x1e;
            self.menu.opacity = 0.;
            self.menu.display = 3;
            self.menu.glyph = 3;
            self.menu.phase = 20;
            self.menu.progress = 0;
            self.menu.previous = 0;
            self.menu.scroll = 0;
        }
        self.menu.limit = self.input.limit as i8;
        match self.menu.phase {
            0 => {
                self.unassign()?;
                self.menu.frames = 0;
                self.menu.layers = 0;
                self.menu.display = 0;
                self.host.graphics.overlay.fade.start(10, FROM_BLACK);
                self.ram.write(self.task + 4, bytes_of(&self.input.draw))?;
                self.menu.phase = 1;
            }
            1 if self.host.graphics.overlay.fade.complete() => self.menu.phase = 2,
            2..=7 | 9 => {
                let (frame, mask) = match self.menu.phase {
                    2 => (130, 1),
                    3 => (190, 2),
                    4 => (196, 4),
                    5 => (230, 0),
                    6 => (234, 8 | 16),
                    7 => (240, 0),
                    _ => (300, 32),
                };
                if self.menu.frames >= frame {
                    self.menu.layers |= mask;
                    if self.menu.phase == 5 {
                        self.menu.display = 1;
                    }
                    if self.menu.phase == 7 {
                        self.menu.display = 2;
                        self.menu.opacity = 0.;
                    }
                    self.menu.phase += 1;
                }
            }
            8 | 22 => {
                self.menu.opacity += if self.menu.phase == 8 { 0.2 } else { 0.05 };
                if self.menu.opacity > 1. {
                    self.menu.opacity = 1.;
                    self.menu.phase += 1;
                    if self.menu.phase == 23 {
                        if returning {
                            self.resume_tutorial()?;
                        }
                        self.action = LOAD_WARNING;
                    }
                }
            }
            20 => {
                self.spawn(Part::Glyph, self.menu.glyph)?;
                self.menu.frames = 1;
                self.menu.phase = 21;
            }
            21 if self.menu.frames >= 4 => {
                self.menu.frames = 1;
                self.menu.glyph += 1;
                self.menu.phase = if self.menu.glyph > 11 { 22 } else { 20 };
            }
            23 => self.wait_warning(30),
            _ => {
                if !self.flow()? {
                    return Ok(false);
                }
            }
        }
        let added = self.menu.layers & !before;
        if added & 1 != 0 {
            self.spawn(Part::Flash, 0)?;
        }
        for i in 0..3 {
            if added & (2 << i) != 0 {
                self.spawn(Part::Glyph, i)?;
            }
        }
        if added & 16 != 0 {
            self.spawn(Part::Lettering, 0)?;
            self.spawn(Part::Shadow, 0)?;
        }
        if added & 32 != 0 {
            self.spawn(Part::Prompt, 0)?;
        }
        Ok(true)
    }
}

pub(crate) fn step<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    args: [u32; 4],
) -> Result<u32> {
    if matches!(op, op::TickLogo | op::DrawLogo) {
        return logo::step(host, ram, op, args);
    }
    let [task, io, japanese, _] = args;
    let input: Input = ram.read(io)?;
    let now = ram.read(input.clock.frames + 12)?;
    let pressed = ram.read(input.pressed)?;
    let menu = ram.read(task + 32)?;
    let pair = host.input.has_pair() || host.tools.unlock_multiplayer;
    let mut tick = Tick {
        host,
        ram,
        input,
        japanese: japanese != 0,
        task,
        menu,
        pair,
        now,
        pressed,
        action: 0,
    };
    let draw = match op {
        op::InitTitle => {
            tick.initialize()?;
            false
        }
        op::RunTitle => {
            if input.held != 0 {
                tick.menu.start = now;
            }
            if tick.japanese {
                tick.japanese()?
            } else {
                tick.localized()?
            }
        }
        op::DrawTitle => true,
        _ => unreachable!(),
    };
    if draw {
        tick.draw()?;
    }
    tick.ram.write(task + 32, bytes_of(&tick.menu))?;
    Ok(tick.action)
}
