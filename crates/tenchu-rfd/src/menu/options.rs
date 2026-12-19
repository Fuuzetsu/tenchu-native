//! The page number changes before the old sprites leave. Keep the source
//! layout until the last outgoing frame and use the destination's moves.
mod controls;
mod front;
mod ranks;
mod skills;
mod sound;
mod transition;

use super::{Keys, PAL, Pad, paper};
use crate::{
    Pulse, State,
    graphics::{
        overlay::{FROM_BLACK, TO_BLACK},
        packet::Sprite,
        queue::{Blend, Queue},
    },
    host::{Host, Memory, op},
    save::{Progress, SaveData},
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result, darkness::hud::SpriteLayout};

const ARCHIVE: &str = "option_E.con";
const SAVE: u32 = 1;
const LOAD: u32 = 2;
const APPLY: u32 = 4;
const REGION: u32 = 8;
const VOICES: u32 = 16;
const STOP: u32 = 32;
const HORIZONTAL: u32 = (Pad::LEFT | Pad::RIGHT) as u32;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Input {
    shared: Keys,
    primary: Keys,
    held: u32,
    edge: u32,
    stick: u32,
    flags: u32,
    ports: u32,
    save: u32,
    progress: u32,
    mode: u32,
    language: u32,
    region: u32,
    saving: u32,
    background: [u32; 2],
    repeat: [u32; 2],
}

#[derive(Default, PartialEq, Eq, Clone, Copy)]
enum Screen {
    #[default]
    Open,
    Read,
    Enter,
    Leave,
    Home,
    Ranks,
    Volume,
    Controls,
    Save,
    Skills,
    Transfer,
    Brightness,
}

#[derive(Default)]
pub(crate) struct Menu {
    task: u32,
    result: u32,
    archive: u32,
    screen: Screen,
    phase: i32,
    page: usize,
    layout: usize,
    frames: i16,
    cursor: usize,
    row: usize,
    column: i32,
    count: usize,
    alpha: u32,
    sprites: Vec<Sprite>,
    difficulty: i8,
    stealth: i8,
    regional: i8,
    auto_save: i8,
    voice: i8,
    previous: u32,
    record_count: usize,
    slide: i32,
    scroll: i32,
    scroll_delay: i32,
    showing: bool,
    focus: bool,
    controls: controls::Controls,
    sounds: Vec<sound::Repeat>,
}

struct Tick<'a, 'b, S> {
    host: &'a mut Host<S>,
    ram: &'a mut Memory<'b>,
    input: Input,
    progress: Progress,
    save: SaveData,
    action: u32,
}

fn cancel(pad: Keys) -> bool {
    pad.cancel() || pad.pressed & (Pad::BACK | Pad::B) != 0
}

fn show(q: &mut Queue, tile: &Sprite) -> Result<()> {
    q.select(tile.texture as u32)?;
    q.sprite(tile);
    Ok(())
}

fn draw(q: &mut Queue, sprites: &[Sprite]) -> Result<()> {
    for tile in sprites {
        show(q, tile)?;
    }
    Ok(())
}

fn help(q: &mut Queue, layouts: &[SpriteLayout]) -> Result<()> {
    for l in layouts {
        show(q, &Sprite::from_layout(l))?;
    }
    Ok(())
}

fn alpha(tile: &mut Sprite, amount: u32) {
    tile.rgba = (tile.rgba & 0xffffff) | (amount << 24);
}

fn top(tile: &mut Sprite, y: i32) {
    tile.corners[0][1] = ((y >> 1) + 1936) << 4;
    tile.corners[1][1] = tile.corners[0][1] + tile.height;
}

fn left(tile: &mut Sprite, x: i32) {
    tile.corners[0][0] = x;
    tile.corners[1][0] = x + tile.width;
}

fn highlight(sprites: &mut [Sprite], row: usize) {
    for (i, tile) in sprites.iter_mut().enumerate() {
        alpha(tile, if i == row { 128 } else { 64 });
    }
}

impl<S> Tick<'_, '_, S> {
    fn jp(&self) -> bool {
        self.input.region == 0
    }
    fn sound(&mut self, id: u16) {
        self.host.audio.stereo(id, Some(1), false, [0x3fff; 2]);
    }
    fn navigate(&mut self, index: &mut usize, len: usize, pad: Keys) {
        for (key, step) in [(Pad::UP, len - 1), (Pad::DOWN, 1)] {
            if pad.directions & key != 0 {
                *index = (*index + step) % len;
                self.sound(38);
            }
        }
    }
    fn cycle(&mut self, value: &mut i8, len: i8) {
        for (key, step) in [(Pad::LEFT, -1), (Pad::RIGHT, 1)] {
            if self.input.edge & u32::from(key) != 0 {
                *value = (*value + step).rem_euclid(len);
                self.sound(22);
            }
        }
    }
}

impl Menu {
    pub(crate) fn snapshot(&self, state: &mut State) {
        if matches!(self.screen, Screen::Home | Screen::Save | Screen::Transfer) {
            state.option_page = self.page as i32;
            state.option_phase = self.phase;
            state.option_cursor = self.cursor as i32;
            state.option_row = self.row as i32;
        }
    }

    fn screen(&mut self, screen: Screen) {
        self.screen = screen;
        self.phase = 0;
    }

    fn leave(&mut self, page: usize) {
        self.page = page;
        self.screen(Screen::Leave);
    }

    fn fade_in(&mut self) {
        self.alpha += 32;
        if self.alpha == 128 {
            self.phase += 1;
        }
    }

    fn update(&mut self, t: &mut Tick<'_, '_, impl ReadAt>) -> Result<()> {
        use Screen::*;
        let s = t.input;
        if self.screen == Open {
            let size = t.host.files.hud.options.sizes[s.language as usize];
            self.archive = paper::begin(t.host, t.ram, s.ports, s.flags, size)?;
            self.screen = Read;
        }
        match self.screen {
            Read => {
                if t.host.load_group(t.ram, ARCHIVE, false)? {
                    t.host.pool.release(self.archive);
                    paper::show(
                        t.host,
                        t.ram,
                        s.flags,
                        self.result,
                        s.background,
                        t.host.files.hud.options.backdrop,
                    )?;
                    self.column = -1;
                    self.screen(Enter);
                }
                Ok(())
            }
            Enter | Leave => self.transition(t),
            Home => self.home(t),
            Save => self.save_menu(t),
            Transfer => self.transfer(t),
            Brightness => self.brightness(t),
            Ranks => self.ranks(t),
            Volume => self.volume(t),
            Controls => self.controls(t),
            Skills => self.skills(t),
            Open => unreachable!(),
        }
    }
}

pub(crate) fn request(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, _]: [u32; 4],
) -> Result<u32> {
    if service == op::StartOptions {
        let task = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: a,
                alternate: 0,
                group: 2,
                size: c,
                priority: 30000,
                label: *b"Opti",
            },
        )?;
        host.options = Some(Box::new(Menu {
            task,
            result: b,
            sprites: vec![Sprite::default(); 45],
            ..Default::default()
        }));
        return Ok(task);
    }
    let mut menu = host.options.take().ok_or("Missing RFD options menu")?;
    let action = if service == op::StepOptionSound {
        menu.repeat(host, ram, a, b)?;
        0
    } else {
        let input: Input = ram.read(b)?;
        let save = ram.read(input.save)?;
        let progress = ram.read(input.progress)?;
        let mut tick = Tick {
            host,
            ram,
            input,
            save,
            progress,
            action: 0,
        };
        menu.update(&mut tick)?;
        if save != tick.save {
            tick.ram.write(input.save, bytes_of(&tick.save))?;
        }
        tick.action
    };
    if menu.task != 0 || !menu.sounds.is_empty() {
        host.options = Some(menu);
    }
    Ok(action)
}
