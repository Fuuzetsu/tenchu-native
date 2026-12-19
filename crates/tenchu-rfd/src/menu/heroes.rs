//! Character selection has its own stage. The paper screens, shadow,
//! actors and weapon tasks run at different priorities on the same tick.
mod draw;
mod pose;
mod stage;
use super::*;
use crate::{
    audio::Song,
    campaign::process::bits,
    effects::Frame,
    graphics::overlay::{FROM_BLACK, FROM_WHITE, TO_BLACK},
    host::{Host, Memory, op},
    math::Matrix,
    model::{appearance::Model, motion},
    tasks::{Spec, Tasks},
};
use bytemuck::bytes_of;
use tenchu_assets::{ReadAt, Result};

const ORDER: [usize; 3] = [0, 2, 1];
const ENTRANCE: u32 = 1;
const ARRIVED: u32 = 2;
const SELECT: u32 = 4;
const CONFIRMED: u32 = 8;
const NAMES: u32 = 0x4000;
const SHADOW: u32 = 0x8000;

// The remaining portrait effect callbacks consume this request after the tick.
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Flame {
    origin: [f32; 4],
    width: f32,
    particles: u32,
    haze: u32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Input {
    update: u32,
    redraw: u32,
    read: u32,
    sizes: [u32; 9],
    offsets: [u32; 3],
    flags: u32,
    mode: u32,
    language: u32,
    region: u32,
    pressed: u32,
    confirm: u32,
    cancel: u32,
    time: u32,
    layout: u32,
    wind: u32,
    camera: u32,
    view: u32,
    projection: u32,
    bounds: u32,
    files: u32,
    device: u32,
    cloth: u32,
    effects: u32,
    sources: u32,
    motion: u32,
    world: u32,
    flame: Flame,
}

#[derive(Default)]
pub(crate) struct Menu {
    owner: u32,
    choice: u32,
    layout: u32,
    phase: u16,
    timer: i16,
    result: u32,
    archive: u32,
    motion: u32,
    closing: bool,
    cursor: usize,
    previous: Option<usize>,
    visible: u32,
    signals: u32,
    lights: [[u16; 5]; 5],
    pose: [usize; 3],
    armed: [bool; 3],
    parts: Vec<Part>,
}

struct Part {
    task: u32,
    phase: u16,
    kind: Kind,
}

enum Kind {
    Set(usize),
    Wave,
    Camera,
    Labels,
    Lights,
    Shadow(draw::Shadow),
    Figure(pose::Figure),
    Weapon {
        hero: usize,
        parent: u32,
        joint: u32,
    },
    Sound {
        id: u16,
        channel: u16,
        start: u32,
        delay: u32,
    },
}

struct Tick<'a, 'b, S> {
    menu: &'a mut Menu,
    host: &'a mut Host<S>,
    ram: &'a mut Memory<'b>,
    input: Input,
}

impl<S: ReadAt> Tick<'_, '_, S> {
    fn schedule(&mut self, kind: Kind) -> Result<u32> {
        let (id, priority, label) = match kind {
            Kind::Set(i) => (0, [16, 16, 22, 22, 22, 20][i], *b"BG3D"),
            Kind::Wave => (1, 18, *b"wave"),
            Kind::Camera => (2, 16, *b"came"),
            Kind::Labels => (3, 30000, *b"moji"),
            Kind::Lights => (4, 15, *b"fire"),
            Kind::Shadow(_) => (5, 2048, *b"kage"),
            Kind::Figure(_) => (6, 4096, *b"char"),
            Kind::Weapon { .. } => (7, 9300, *b"weap"),
            Kind::Sound { .. } => (8, 48, *b"wait"),
        };
        let task = self.host.tasks.schedule(
            self.ram,
            &mut self.host.pool,
            Spec {
                callback: self.input.update,
                alternate: 0,
                priority,
                group: 2,
                size: self.input.sizes[id],
                label,
            },
        )?;
        self.menu.parts.push(Part {
            task,
            phase: 0,
            kind,
        });
        Ok(task)
    }
    fn sound(&mut self, id: u16, channel: u16) {
        self.host
            .audio
            .stereo(id, Some(channel), false, [0x3fff; 2]);
    }

    fn run(&mut self, task: u32, redraw: bool) -> Result<()> {
        let pos = self
            .menu
            .parts
            .iter()
            .position(|p| p.task == task)
            .ok_or("Missing RFD character task")?;
        let mut part = self.menu.parts.swap_remove(pos);
        let phase = &mut part.phase;
        let keep = match &mut part.kind {
            Kind::Set(index) => self.set(task, phase, *index, redraw)?,
            // The Xbox creates the wave buffers empty and immediately releases them.
            Kind::Wave => false,
            Kind::Camera => {
                if *phase == 0 {
                    self.ram.write(
                        self.input.camera,
                        bytes_of(&[0f32, -134.22202, -230.57549, 1.]),
                    )?;
                    self.ram.write(
                        self.input.camera + 64,
                        bytes_of(&[0f32, -155.20221, -0.073035, 1.]),
                    )?;
                    self.ram.write(self.input.camera + 80, bytes_of(&800f32))?;
                    *phase = 1;
                    true
                } else {
                    false
                }
            }
            // The two flicker passes discard the computed colors on Xbox.
            Kind::Lights => !self.menu.closing,
            Kind::Labels => {
                if !self.menu.closing && self.menu.visible & NAMES != 0 {
                    self.labels()?;
                }
                !self.menu.closing
            }
            Kind::Shadow(shadow) => {
                if !self.menu.closing {
                    self.shadow(shadow)?;
                }
                !self.menu.closing
            }
            Kind::Figure(figure) => self.figure(task, phase, figure, redraw)?,
            Kind::Weapon {
                hero,
                parent,
                joint,
            } => self.weapon(task, phase, *hero, *parent, *joint)?,
            Kind::Sound {
                id,
                channel,
                start,
                delay,
            } => {
                let waiting = self.input.time.wrapping_sub(*start) < *delay;
                if !waiting {
                    self.sound(*id, *channel);
                }
                waiting
            }
        };
        if keep {
            self.menu.parts.push(part);
        } else {
            Tasks::destroy(self.ram, task)?;
        }
        Ok(())
    }

    fn load(&mut self) -> Result<()> {
        let s = self.input;
        let m = &mut self.menu;
        match m.phase {
            0 => {
                bits(self.ram, s.flags, 0, 0x1000000)?;
                let (path, size) = self
                    .host
                    .files
                    .hud
                    .characters
                    .archives
                    .get(s.language as usize)
                    .ok_or("Invalid RFD character language")?
                    .clone();
                m.archive = self.host.pool.buffer(self.ram, size)?;
                self.host.files.start_read(
                    self.ram,
                    &mut self.host.pool,
                    &mut self.host.tasks,
                    &path,
                    [m.archive, size, m.owner + 0x30],
                    s.read,
                )?;
                self.host.request(self.ram, op::ResetLights, [0; 4])?;
                self.host
                    .request(self.ram, op::LoadLighting, [31, 0, 0, 0])?;
                self.host.lights.ambient(1, [0.287, 0.319, 0.365, 1.]);
                m.phase = 1;
            }
            1 => {
                if self.ram.read::<u8>(m.owner + 0x30)? == 0 {
                    return Ok(());
                }
                self.host.load_group(self.ram, "charselect.con", true)?;
                bits(self.ram, s.flags, 0x1800000, 0)?;
                let entry = self.host.files.hud.characters.motion[s.language as usize];
                m.motion = crate::files::unpack(self.ram, &mut self.host.pool, m.archive, entry)?;
                bits(self.ram, m.motion, 0, 0x80000000)?;
                self.host.pool.release(m.archive);
                self.host.load_group(self.ram, "chr_sel_moji_E.con", true)?;
                m.phase = 2;
            }
            _ => {
                let wide = m.layout != 0;
                for i in 0..if wide { 5 } else { 6 } {
                    self.schedule(Kind::Set(i))?;
                }
                for _ in 0..if wide { 4 } else { 2 } {
                    self.schedule(Kind::Wave)?;
                }
                self.schedule(Kind::Camera)?;
                self.schedule(Kind::Labels)?;
                self.schedule(Kind::Lights)?;
                self.schedule(Kind::Shadow(draw::Shadow::default()))?;
                for hero in 0..if wide { 3 } else { 2 } {
                    self.schedule(Kind::Figure(pose::Figure::new(hero)))?;
                }
                self.menu.phase = 10;
            }
        }
        Ok(())
    }

    fn select(&mut self, address: u32) -> Result<u32> {
        let s = self.input;
        for (button, next) in [(Pad::LEFT, 0), (Pad::RIGHT, 2)] {
            let old = self.menu.cursor;
            if s.pressed & u32::from(button) != 0 && old != next {
                self.menu.cursor = if self.menu.layout != 1 {
                    next
                } else if next == 0 {
                    old - 1
                } else {
                    old + 1
                };
                self.sound(38, 1);
            }
        }
        if s.pressed & s.cancel != 0 {
            self.sound(52, 2);
            self.menu.result = 1;
            self.menu.phase = 800;
        }
        if s.pressed & s.confirm != 0 {
            self.sound(39, 2);
            self.host.graphics.overlay.fade.start(4, FROM_WHITE);
            self.menu.visible &= !SHADOW;
            self.menu.result = 2;
            self.menu.phase = 700;
        }
        let m = &mut self.menu;
        let hero = ORDER[m.cursor];
        m.lights = [
            [10 + hero as u16, 0, 0, 0, 1],
            [13 + hero as u16, 0, 0, 0, 1],
            [0, 2, 3, 0, 0],
            [0, 5, 6, 0, 0],
            [0, 8, 9, 0, 0],
        ];
        m.lights[hero + 2][0] = 1 + 3 * hero as u16;
        if m.previous == Some(m.cursor) {
            return Ok(0);
        }
        m.previous = Some(m.cursor);
        m.pose = [3; 3];
        m.pose[hero] = 2;
        let flame = Flame::for_hero(hero, s.region == 0);
        self.ram.write(
            address + std::mem::offset_of!(Input, flame) as u32,
            bytes_of(&flame),
        )?;
        self.host.graphics.overlay.fade.start(2, FROM_WHITE);
        Ok(1)
    }

    fn update(&mut self, address: u32) -> Result<u32> {
        let m = &mut self.menu;
        let s = self.input;
        match m.phase {
            0..=2 => self.load()?,
            10 => m.phase = 11,
            11 => {
                m.lights[0][4] = 1;
                m.lights[1][4] = 1;
                m.visible = 0x30;
                self.host.graphics.overlay.fade.start(50, FROM_BLACK);
                m.timer = 20;
                m.phase = 12;
            }
            12 => {
                m.timer -= 1;
                if m.timer < 0 {
                    m.signals |= ENTRANCE;
                    m.visible |= 0xc00;
                    m.phase = 13;
                }
            }
            13 => {
                if m.signals & ARRIVED != 0 {
                    m.phase = 14
                }
            }
            14 | 15 => {
                if m.phase == 14 {
                    self.host.graphics.overlay.fade.start(100, FROM_WHITE);
                    self.host.audio.stereo(39, Some(2), false, [0x3fff; 2]);
                    m.phase = 15;
                }
                if self.host.request(self.ram, op::PlaySong, [0; 4])? != 0 {
                    m.phase = 16;
                }
            }
            16 => {
                m.signals |= SELECT;
                m.visible = 0xffff;
                m.phase = 100;
            }
            100 => return self.select(address),
            700 | 701 | 800 => {
                if m.phase != 701 {
                    let pal = self.ram.read::<u32>(s.flags)? & 0x8000000;
                    if self.host.audio.song() == Song::Playing
                        && self
                            .host
                            .request(self.ram, op::FadeMusic, [550, s.mode, pal, 0])?
                            == 0
                    {
                        return Ok(0);
                    }
                    if m.phase == 800 {
                        self.host.graphics.overlay.fade.start(30, TO_BLACK);
                        m.phase = 801;
                        return Ok(0);
                    }
                    let hero = ORDER[m.cursor];
                    self.ram.write(s.layout, bytes_of(&(hero as u16)))?;
                    m.pose[hero] = 4;
                    m.phase = 701;
                }
                if m.signals & CONFIRMED != 0 {
                    m.timer = 10;
                    m.phase = 702;
                }
            }
            702 | 901 => {
                m.timer -= 1;
                if m.timer < 0 {
                    m.phase += 1;
                }
            }
            703 => {
                self.host.graphics.overlay.fade.start(1, TO_BLACK);
                m.phase = 900;
            }
            801 => {
                if self.host.graphics.overlay.fade.complete() {
                    m.phase = 900;
                }
            }
            900 => {
                Tasks::destroy(self.ram, self.ram.read(s.wind)?)?;
                self.ram.write(s.wind, &[0; 4])?;
                m.closing = true;
                m.timer = 4;
                m.phase = 901;
                return Ok(2);
            }
            902 => {
                self.host.pool.release(m.motion);
                self.host.release_group(self.ram, "charselect.con")?;
                self.host.release_group(self.ram, "chr_sel_effect_E.con")?;
                m.phase = 903;
            }
            _ => {
                self.ram.write(m.choice, bytes_of(&m.result))?;
                Tasks::destroy(self.ram, m.owner)?;
                m.owner = 0;
            }
        }
        Ok(0)
    }
}

pub(crate) fn request(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    if service == op::StartHeroes {
        let owner = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: a,
                alternate: 0,
                group: 2,
                priority: 16,
                size: c,
                label: *b"char",
            },
        )?;
        host.heroes = Some(Box::new(Menu {
            owner,
            choice: b,
            layout: d,
            ..Default::default()
        }));
        return Ok(owner);
    }
    let mut menu = host.heroes.take().ok_or("RFD character menu is closed")?;
    let input = ram.read(b)?;
    let owner = a == menu.owner;
    let mut tick = Tick {
        menu: &mut menu,
        host,
        ram,
        input,
    };
    let action = if owner {
        tick.update(b)?
    } else {
        tick.run(a, c != 0)?;
        0
    };
    if menu.owner != 0 || !menu.parts.is_empty() {
        host.heroes = Some(menu);
    }
    Ok(action)
}
