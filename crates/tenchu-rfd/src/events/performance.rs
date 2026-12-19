//! Per-character scene control. A normal update reads the actor script
//! at the preceding camera frame. While a choice is up, only a change
//! of cut can load another script. The redraw pass never advances it.
mod commands;
mod speech;

use crate::{
    campaign::process::bits,
    host::{Host, Memory, op},
    model::submit,
    tasks::Spec,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

const RUNNING: u32 = 1;
const END_MISSION: u32 = 4;
const STARTING: u32 = 8;
const ENDING: u32 = 16;
const HELD: u32 = 32 | 128;
const WAITING: u32 = 0x800;
const READY: u32 = 1;
const FREEZE: u32 = 4;
const VISIBLE: u32 = 8;
const NO_SHADOW: u32 = 16;
const RESUME: u32 = 0x100;
const STANDING: u32 = 0x800;
const MODEL: u32 = 160;
const TRACK: u32 = 1896;
const DRAW: u32 = 6;
const ANIMATE: u32 = 5;
const STAGE: u32 = 1;
const TIMERS: u32 = 2;
const SCRIPT: u32 = 0x100;
const DRAW_POSE: u32 = 0x200;
const NEXT_ACTION: u32 = 0x300;
const CHECKPOINT: u32 = 0x400;
const NORMAL: u32 = 0x500;
const AFTER_STAGE: u32 = 0x600;
const AFTER_TIMERS: u32 = 0x700;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Bindings {
    stage: u32,
    layout: u32,
    mission: u32,
    pal: u32,
    shutdown: u32,
    data: u32,
    frame: i32,
    cut: i32,
    cuts: i32,
    bank: u32,
    origin: u32,
    camera: u32,
    hit: u32,
    play: u32,
    draw: u32,
    wait: u32,
    resume: u32,
    equipped: u32,
    attached: u32,
    layered: u32,
    placed: u32,
    light: u32,
    weapons: u32,
    offset: [f32; 4],
    arg: u32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Track {
    flags: u32,
    cut: i16,
    group: i16,
    phase: i16,
    delay: i16,
    script: u32,
    next: i32,
    props: [u8; 4],
    normal: [u32; 2],
    items: [u32; 2],
    light: u32,
    reserved: [u32; 3],
    key: i16,
    count: i16,
    path: u32,
    position: [f32; 4],
    rotation: [f32; 4],
    speech: u16,
    keyframe: u16,
    frame: i16,
    speech_cut: i16,
    voice: u32,
    disguised: u16,
    equipment: u16,
}

const _: () = assert!(size_of::<Track>() == 112 && size_of::<Bindings>() == 112);

struct Performer<'a, 'b, S> {
    host: &'a mut Host<S>,
    ram: &'a mut Memory<'b>,
    actor: u32,
    model: u32,
    bindings: Bindings,
    t: Track,
    mission: u32,
}

impl<S: ReadAt> Performer<'_, '_, S> {
    fn call(&mut self, operation: u32, arg: u32) -> u32 {
        self.bindings.arg = arg;
        operation
    }

    fn load(&mut self) -> Result<()> {
        self.t.delay = 0;
        self.t.next = 0;
        self.t.script = super::playback::camera::track(
            self.ram,
            self.bindings.data,
            self.t.cut as u32,
            self.t.group as u32,
        )?
        .0;
        Ok(())
    }
    fn start(&mut self) -> Result<()> {
        self.t.disguised = u16::from(self.disguised()?);
        self.t.equipment = u16::from(self.t.group == 1);
        self.t.flags = 0;
        self.ram
            .write(self.actor + 4, bytes_of(&self.bindings.draw))?;
        self.ram.write(self.model + 380, &[0x80])?;
        self.t.cut = 0;
        self.t.items = [0; 2];
        self.t.light = 0;
        self.t.speech = 0;
        self.t.keyframe = 0;
        self.t.voice = 0;
        submit::lights(self.ram, self.model, [0, 0, 1, 0, 0])?;
        self.load()?;
        self.t.position = self.ram.read(self.model + 112)?;
        self.t.rotation = self.ram.read(self.model + 128)?;
        self.t.phase = 1;
        Ok(())
    }
    fn disguised(&self) -> Result<bool> {
        Ok(self.ram.read::<u8>(self.actor + 914)? & 32 != 0)
    }
    fn show_gear(&mut self, show: bool) -> Result<()> {
        if show {
            self.host
                .request(self.ram, op::AttachmentVisibility, [self.model, 1, 0, 0])?;
        }
        bits(
            self.ram,
            self.model + 212,
            0x80000000,
            if show { 0 } else { 0x80000000 },
        )
    }
    fn update_disguise(&mut self) -> Result<()> {
        if self.t.group == 1 && self.t.disguised == 1 && !self.disguised()? {
            self.t.disguised = 0;
            self.show_gear(self.t.equipment & 1 != 0)?;
            bits(
                self.ram,
                self.model + 212,
                0x1000,
                if self.t.equipment & 2 != 0 { 0x1000 } else { 0 },
            )?;
        }
        Ok(())
    }
    fn begin(&mut self) -> Result<bool> {
        if self.mission & STARTING != 0 {
            return Ok(false);
        }
        if self.mission & RUNNING == 0 {
            self.ram
                .write(self.actor, bytes_of(&[self.bindings.wait; 2]))?;
            return Ok(false);
        }
        if self.t.phase == 0 {
            self.start()?;
        }
        if self.t.phase != 1 {
            return Ok(false);
        }
        self.update_disguise()?;
        if self.mission & WAITING != 0 {
            return Ok(false);
        }
        Ok(true)
    }
    fn cut(&mut self, held: bool) -> Result<bool> {
        let b = self.bindings;
        if self.t.cut as i32 == b.cut {
            return Ok(!held);
        }
        self.t.cut = b.cut as i16;
        if held {
            self.host.request(
                self.ram,
                op::StopChannel,
                [self.t.group as u8 as u32, 0, 0, 0],
            )?;
            if self.t.speech & 1 != 0 {
                self.t.speech = 0;
            }
            self.channel(1, 2, 0)?;
        }
        if !held && b.cut >= b.cuts {
            self.t.phase += 1;
        } else {
            self.load()?;
        }
        Ok(true)
    }
    fn update(&mut self, step: u32) -> Result<u32> {
        let held = self.mission & HELD != 0;
        if step != DRAW_POSE {
            let commands = if step == SCRIPT {
                true
            } else {
                if !self.begin()? {
                    return Ok(0);
                }
                self.cut(held)? && self.bindings.frame == self.t.next
            };
            if commands {
                let action = self.commands()?;
                if action != 0 {
                    return Ok(SCRIPT | action);
                }
            }
            if !held {
                self.speak()?;
            }
            if self.t.flags & (READY | FREEZE) == READY {
                return Ok(DRAW_POSE | ANIMATE);
            }
        }
        if self.t.flags & (READY | VISIBLE) != (READY | VISIBLE) {
            return Ok(0);
        }
        bits(
            self.ram,
            self.model + 76,
            0x80,
            if self.t.flags & NO_SHADOW == 0 {
                0
            } else {
                0x80
            },
        )?;
        Ok(self.call(DRAW, if held { 2 } else { 0x802 }))
    }

    fn resume(&mut self, step: u32) -> Result<u32> {
        let a = self.actor;
        let standing = self.t.flags & STANDING != 0;
        match step {
            0 => {
                if self.mission & ENDING != 0 {
                    return Ok(0);
                }
                if self.t.flags & RESUME == 0 {
                    self.ram.write(a, bytes_of(&[self.bindings.wait; 2]))?;
                    return Ok(0);
                }
                let pos: [f32; 4] = self.ram.read(self.model + 112)?;
                for p in [self.model + 144, a + 616, a + 600, a + 32] {
                    self.ram.write(p, bytes_of(&pos))?;
                }
                self.ram.write(a + 792, bytes_of(&10000u32))?;
                self.ram.write(a + 780, bytes_of(&10000u32))?;
                bits(
                    self.ram,
                    a + 1228,
                    0x8000,
                    if standing { 0 } else { 0x8000 },
                )?;
                return Ok(self.call(NEXT_ACTION | 7, if standing { 12 } else { 0 }));
            }
            NEXT_ACTION => {
                self.host.request(
                    self.ram,
                    op::SetAction,
                    [a, if standing { 3 } else { 0 }, 0, 0],
                )?;
                if self.t.group == 1 {
                    let yaw = self.ram.read::<f32>(self.model + 132)?;
                    self.ram.write(a + 1188, bytes_of(&yaw))?;
                    return Ok(CHECKPOINT | 8);
                }
            }
            CHECKPOINT => return Ok(NORMAL | 9),
            NORMAL => {}
            _ => unreachable!(),
        }
        self.ram.write(a, bytes_of(&self.t.normal))?;
        Ok(0)
    }
    fn run(&mut self, operation: u32, step: u32) -> Result<u32> {
        if operation == op::ResumeRole {
            return self.resume(step);
        }
        if operation == op::WaitRole && self.bindings.shutdown != 0 {
            return Ok(3);
        }
        if self.t.group == 1 {
            if step == 0 {
                return Ok(AFTER_STAGE | STAGE);
            }
            if step == AFTER_STAGE && operation == op::PlayRole {
                return Ok(AFTER_TIMERS | TIMERS);
            }
        }
        match operation {
            op::DrawRole if self.t.flags & (READY | VISIBLE) == (READY | VISIBLE) => {
                Ok(self.call(DRAW, 2))
            }
            op::DrawRole => Ok(0),
            op::WaitRole => {
                if self.mission & RUNNING != 0 {
                    self.ram.write(self.actor, bytes_of(&self.bindings.play))?;
                    self.t.phase = 0;
                }
                Ok(0)
            }
            op::PlayRole => self.update(step),
            _ => unreachable!(),
        }
    }
}

pub(crate) fn request(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    operation: u32,
    [actor, addr, step, _]: [u32; 4],
) -> Result<u32> {
    let bindings: Bindings = ram.read(addr)?;
    let t = ram.read(actor + TRACK)?;
    let mission = ram.read(bindings.mission)?;
    let mut role = Performer {
        host,
        ram,
        actor,
        model: actor + MODEL,
        bindings,
        t,
        mission,
    };
    let result = role.run(operation, step & !255)?;
    role.ram.write(actor + TRACK, bytes_of(&role.t))?;
    role.ram.write(addr + 92, bytes_of(&role.bindings.offset))?;
    role.ram.write(addr + 108, bytes_of(&role.bindings.arg))?;
    Ok(result)
}
