//! K2V mission playback. The command and actor clocks are separate.
//! A skipped cut can run the last command list while the actor tasks
//! still see the previous cut and frame.
mod camera;
mod captions;
mod commands;
mod draw;

use crate::{
    graphics::{
        overlay::{FROM_BLACK, FROM_HALF_BLACK, FROM_WHITE, TO_BLACK, TO_HALF_BLACK},
        packet::Sprite,
    },
    host::{Host, Memory, op},
    tasks::Spec,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

const PAL: u32 = 0x8000000;
const END_MISSION: u32 = 4;
const STARTING: u32 = 8;
const ENDING: u32 = 16;
const CHOICE: u32 = 32;
const CHANGE_CUT: u32 = 64;
const HOLD: u32 = 128;
const IMAGE: u32 = 256;
const WAIT: u32 = 0x800;
const SHOW_TEXT: u32 = 2;
const START_HELD: u32 = 8;

#[derive(Default)]
pub(crate) struct Film {
    captions: captions::Captions,
    positions: [[i32; 2]; 2],
    view: [f32; 6],
    image: commands::Image,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Scene {
    stage: u32,
    layout: u32,
    flags: u32,
    bank: u32,
    japanese: u32,
    subtitles: u32,
    held: u32,
    released: u32,
    keys: u32,
    data: u32,
    captions: u32,
    groups: u32,
    mission: u32,
    effects: u32,
    blend: u32,
    status: u32,
    step: u32,
    mask: u32,
    index: u32,
    count: u32,
    cut: u32,
    frame: u32,
    cuts: u32,
    previous: u32,
    force: u32,
    origin: u32,
    camera: u32,
    old: u32,
    view: u32,
    channels: u32,
    route: u32,
    options: u32,
    progress: u32,
    choice: u32,
    player: u32,
    time: u32,
    elapsed: u32,
    action: u32,
    music_step: u32,
    once: u32,
    queued: u32,
    queued_once: u32,
    queued_id: u32,
    song: u32,
    props: u32,
    prop: u32,
    prop_size: u32,
    finish: u32,
    exit: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SceneHeader {
    magic: [u8; 4],
    origin: [f32; 3],
    reserved: u32,
    cuts: i16,
    gap: i16,
    branching: u8,
    skip: u8,
    end_a: u8,
    end_b: u8,
    flags: u8,
    options: [u8; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Caption {
    x: i16,
    y: i16,
    address: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Manager {
    phase: u16,
    index: u16,
    cancel: u16,
    loads: u16,
    cuts: i16,
    cut: i16,
    duration: i32,
    rate: i32,
    elapsed: i32,
    frame: i32,
    next: i32,
    camera_data: u32,
    camera_duration: f32,
    camera_frame: f32,
    camera_rate: i32,
    camera_time: i32,
    keys: i32,
    flags: u32,
    commands: u32,
    delay: i16,
    reserved: i16,
    captions: [Caption; 2],
    lights: u32,
    trigger: u32,
    props: [u8; 4],
    focal: f32,
    cursor: Sprite,
    blackout: [u32; 19],
    unused: [u8; 8],
    last: u8,
    branching: u8,
    skip: u8,
    next_cut: u8,
    end_a: u8,
    end_b: u8,
    choices: [u8; 2],
    extra: [u8; 10],
    state: i16,
    padding: u32,
    ready: u32,
}

const _: () = assert!(size_of::<Scene>() == 49 * 4 && size_of::<Manager>() + 32 == 0x134);

struct Tick<'a, 'b, S> {
    ram: &'a mut Memory<'b>,
    host: &'a mut Host<S>,
    film: &'a mut Film,
    task: u32,
    s: Scene,
    m: Manager,
    flags: u32,
}

#[derive(Clone, Copy, PartialEq)]
enum Pass {
    First = 1,
    Play,
    Skip,
}

impl<S: ReadAt> Tick<'_, '_, S> {
    fn clear(&mut self) {
        self.m.flags &= !SHOW_TEXT;
        self.m.captions[0].address = 0;
        self.m.captions[1].address = 0;
        self.film.captions.clear();
    }

    fn first(&mut self) -> Result<()> {
        let s = self.s;
        let index = self.ram.read::<i8>(s.index)? as u32;
        self.film
            .captions
            .begin(self.ram, index, s.captions, s.groups)?;
        let header = self.ram.read::<SceneHeader>(s.data)?;
        self.ram.write(s.origin, bytes_of(&header.origin))?;
        self.ram.write(s.options, &header.options)?;
        let m = &mut self.m;
        m.end_a = header.end_a;
        m.end_b = header.end_b;
        m.last = m.end_a.max(m.end_b);
        m.branching = header.branching;
        m.skip = header.skip;
        m.state = 0;
        m.focal = 800.;
        m.cuts = header.cuts;
        m.cut = 0;
        m.flags = 0;
        m.props = [0; 4];
        m.camera_data = 0;
        m.captions[0].address = 0;
        m.captions[1].address = 0;
        self.ram.write(s.cuts, bytes_of(&m.cuts))?;
        self.ram.write(s.previous, bytes_of(&-1i32))?;
        m.begin(self.ram, s.data, 0)
    }

    fn update(&mut self) -> Result<Option<Pass>> {
        let s = self.s;
        self.flags &= !STARTING;
        if self.m.cut == i16::from(self.m.last) {
            self.blackout();
            if self.m.frame == 0 {
                self.host.graphics.overlay.fade.start(0, TO_BLACK);
            }
        }
        if self.flags & WAIT != 0 {
            self.blackout();
            if self.m.ready == 0 {
                return Ok(None);
            }
            self.flags &= !WAIT;
            self.m.frame = self.m.duration;
        }
        let cut = self.m.cut;
        self.ram.write(s.cut, bytes_of(&cut))?;
        self.ram.write(s.previous, bytes_of(&self.m.frame))?;
        self.choose()?;
        if self.flags & (CHOICE | HOLD) != 0 {
            self.camera()?;
            self.subtitles(true)?;
            return Ok(None);
        }
        let m = &mut self.m;
        m.advance(s.flags & PAL != 0);
        if m.frame >= m.duration {
            if self.flags & CHANGE_CUT != 0 {
                self.flags &= !CHANGE_CUT;
                m.cut = i16::from(m.next_cut);
            } else {
                m.cut += 1;
            }
            if m.cut > i16::from(m.last) {
                self.flags |= ENDING;
                self.blackout();
                self.m.phase += 1;
                return Ok(None);
            }
            m.begin(self.ram, s.data, m.cut)?;
        }
        let start = u32::from(crate::Pad::START);
        if s.released & start != 0 {
            self.m.flags &= !START_HELD;
        }
        if s.held & start != 0 && self.m.flags & START_HELD == 0 {
            self.m.flags |= START_HELD;
            self.blackout();
            if self.flags & IMAGE != 0 {
                self.hide_image()?;
                self.host.audio.stereo(39, Some(1), false, [0x3fff; 2]);
            }
            self.clear();
            let m = &mut self.m;
            if m.branching == 0 || cut > i16::from(m.skip) {
                self.flags |= ENDING;
                self.ram.write(s.cut, bytes_of(&i16::from(m.last)))?;
                m.begin(self.ram, s.data, m.last.into())?;
                self.ram.write(s.previous, &[0; 4])?;
                return Ok(Some(Pass::Skip));
            }
            m.cut = if cut < i16::from(m.skip) {
                m.skip.into()
            } else {
                m.last.into()
            };
            m.begin(self.ram, s.data, m.cut)?;
            let previous = if m.cut == i16::from(m.last) { 0i32 } else { -1 };
            self.ram.write(s.previous, bytes_of(&previous))?;
        }
        Ok(Some(Pass::Play))
    }

    fn finish(&mut self) -> Result<()> {
        self.ram.write(self.s.cut, bytes_of(&self.m.cut))?;
        let index = self.ram.read::<i8>(self.s.index)?.wrapping_add(1);
        self.ram.write(self.s.index, bytes_of(&index))?;
        self.m.phase = 0;
        if self.flags & END_MISSION != 0 {
            self.ram.write(self.task, bytes_of(&self.s.exit))?;
        } else {
            self.host.graphics.overlay.fade.start(0, TO_BLACK);
            self.ram.write(self.task, bytes_of(&[self.s.finish, 0]))?;
            self.ram.write(self.s.camera, &[0; 12])?;
            self.ram.write(self.s.old, &[0; 12])?;
        }
        self.blackout();
        Ok(())
    }

    fn run(&mut self, resume: u32) -> Result<u32> {
        let pass = match resume >> 8 {
            1 => Pass::First,
            2 => Pass::Play,
            3 => Pass::Skip,
            _ => match self.m.phase {
                0 => {
                    self.first()?;
                    Pass::First
                }
                1 => {
                    if let Some(pass) = self.update()? {
                        pass
                    } else {
                        return Ok(0);
                    }
                }
                2 => {
                    self.finish()?;
                    return Ok(0);
                }
                _ => return Ok(0),
            },
        };
        let action = self.commands()?;
        if action != 0 {
            return Ok(action | ((pass as u32) << 8));
        }
        if pass == Pass::Skip {
            self.host.graphics.overlay.fade.start(0, TO_BLACK);
            self.m.phase += 1;
            return Ok(0);
        }
        self.ram
            .write(self.s.frame, bytes_of(&(self.m.frame as i16)))?;
        if pass == Pass::Play {
            let step = self.ram.read::<u16>(self.s.step)?;
            if step == 0 {
                let offset = self.ram.read::<[f32; 3]>(self.s.camera)?;
                self.ram.write(self.s.old, bytes_of(&offset))?;
            } else {
                self.ram.write(self.s.step, bytes_of(&(step - 1)))?;
            }
        }
        self.camera()?;
        if pass == Pass::Play {
            self.subtitles(false)?;
        }
        self.image()?;
        if pass == Pass::First {
            self.m.phase += 1;
        }
        Ok(0)
    }
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    operation: u32,
    [task, addr, c, d]: [u32; 4],
) -> Result<u32> {
    match operation {
        op::SceneTrack => {
            let (track, duration) = camera::track(ram, task, c, d)?;
            ram.write(addr, bytes_of(&track))?;
            Ok(duration as u32)
        }
        op::StoryBlackout => {
            let mut packet = [0; 19];
            draw::blackout(&mut host.graphics.queue, &mut packet);
            ram.write(
                task + 32 + std::mem::offset_of!(Manager, blackout) as u32,
                bytes_of(&packet),
            )?;
            Ok(0)
        }
        op::PlayScene => {
            let s: Scene = ram.read(addr)?;
            let m = ram.read(task + 32)?;
            let flags = ram.read(s.mission)?;
            let mut film = std::mem::take(&mut host.events.film);
            let mut tick = Tick {
                ram,
                host,
                film: &mut film,
                task,
                s,
                m,
                flags,
            };
            let result = tick.run(c)?;
            tick.ram.write(task + 32, bytes_of(&tick.m))?;
            tick.ram.write(s.mission, bytes_of(&tick.flags))?;
            host.events.film = film;
            Ok(result)
        }
        _ => unreachable!(),
    }
}
