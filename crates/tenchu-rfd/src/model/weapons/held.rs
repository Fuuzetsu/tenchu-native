//! Hand attachments use the owner's current view flags and frame stamps.
//! The main update tests requestedFrame. The redraw tests submittedFrame.
use super::{MODEL, OWNER, PHASE, Profile, appearance, segment};
use crate::{
    host::{Host, Memory, op},
    math::{self, Matrix},
    model::submit,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const ID: u32 = 164;
pub(super) const INDEX: u32 = 166;
const PARENT: u32 = 580;
const FRAME: u32 = 584;
const MODE: u32 = 586;
const CAPTURE: u32 = 588;
const SWEEP: u32 = 596;
const INTENSITY: u32 = 660;
pub(super) const TRAIL: u32 = 664;
const RENDER: u32 = 212;
const PAIR: u32 = 1;
const EMPTY: u32 = 2;

const DONE: u32 = 0;
const INIT: u32 = 1;
const ANIMATE: u32 = 2;
const CONTINUE: u32 = 3;
const FREE: u32 = 4;
const RELEASE: u32 = 5;
const DESTROY: u32 = 6;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Held {
    frame: u32,
    shutdown: u32,
    demo: u32,
    region: u32,
    projection: u32,
    kind: u32,
    remote: u32,
    mesh: u32,
    redraw: u32,
    visible: u32,
    active: u32,
    ribbon: u32,
    blood: u32,
    flash: u32,
    count: i32,
    sparks: u32,
    point: [f32; 4],
}

fn profile<'a, S>(host: &'a Host<S>, ram: &Memory<'_>, item: u32) -> Result<&'a Profile> {
    let index = usize::from(ram.read::<u16>(item + ID)?);
    host.files
        .weapons
        .get(index)
        .ok_or_else(|| "Invalid RFD attachment profile".into())
}

fn show(ram: &Memory<'_>, parent: u32, frame: u32) -> Result<bool> {
    Ok(parent == 0
        || ram.read::<u32>(parent + RENDER)? & 0x80000000 == 0
            && ram.read::<u32>(parent + 76)? & 0x300 != 0
            && ram.read::<u32>(parent + 376)? == frame)
}

fn lights(ram: &mut Memory<'_>, model: u32, parent: u32) -> Result<()> {
    let ambient = ram.read::<u16>(parent + 382)?;
    let nearest = ram.read::<u32>(parent + 352)?;
    ram.write(model + 382, bytes_of(&ambient))?;
    ram.write(model + 352, bytes_of(&nearest))
}

fn increment(ram: &mut Memory<'_>, address: u32) -> Result<()> {
    let value = ram.read::<u16>(address)?;
    ram.write(address, bytes_of(&value.wrapping_add(1)))
}

fn sample(ram: &Memory<'_>, item: u32) -> Result<u32> {
    let index = ram.read::<i16>(item + INDEX)?;
    Ok((item + TRAIL).wrapping_add_signed(i32::from(index) * 32))
}

fn ribbon(ram: &Memory<'_>, item: u32, redraw: bool) -> Result<u32> {
    if ram.read::<f32>(item + INTENSITY)? == 0. {
        return Ok(0);
    }
    Ok(match ram.read::<u16>(item + ID)? {
        4..=7 => {
            if redraw {
                4
            } else {
                2
            }
        }
        15 | 34 | 35 => {
            if ram.read::<u32>(item + CAPTURE)? != 0 {
                2
            } else {
                1
            }
        }
        _ => {
            if redraw {
                3
            } else {
                1
            }
        }
    })
}

impl Held {
    fn start(&self, ram: &mut Memory<'_>, item: u32, profile: &Profile) -> Result<()> {
        let model = item + MODEL;
        ram.write(model + 112, bytes_of(&[0f32, 0., 0., 1.]))?;
        ram.write(model + 354, bytes_of(&[1u16, 2, 30]))?;
        ram.write(model + 380, &[128, 128])?;
        if self.kind == PAIR {
            ram.write(model + 128, &[0; 16])?;
        } else {
            ram.write(item + INTENSITY, &[0; 4])?;
            ram.write(item + TRAIL, bytes_of(&[[profile.start, profile.end]; 8]))?;
        }
        ram.write(item + 4, bytes_of(&self.redraw))
    }

    fn empty(&self, ram: &mut Memory<'_>, item: u32, phase: u16) -> Result<u32> {
        let model = item + MODEL;
        match phase {
            0 => {
                for field in [16, 176, 196] {
                    ram.write(model + field, &[0; 16])?;
                }
                ram.write(model + 56, &[0; 4])?;
                ram.write(model + 40, &[0; 4])?;
                ram.write(model + 372, &[0; 8])?;
                increment(ram, item + PHASE)?;
            }
            1 => increment(ram, item + PHASE)?,
            2 if self.shutdown != 0 => {
                increment(ram, item + PHASE)?;
                return Ok(DONE);
            }
            3 => return Ok(DESTROY),
            _ => {}
        }
        Ok(CONTINUE)
    }

    fn prepare<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        item: u32,
        resume: bool,
    ) -> Result<u32> {
        let model = item + MODEL;
        let phase = ram.read::<u16>(item + PHASE)?;
        let parent = ram.read::<u32>(item + PARENT)?;
        let pair = self.kind == PAIR;
        if self.kind == 0 && self.demo & 1 != 0 {
            return Ok(DONE);
        }
        if !pair && !resume {
            let points = ram.read::<[u8; 32]>(item + SWEEP)?;
            ram.write(item + SWEEP + 32, &points)?;
        }
        if self.kind == EMPTY {
            let action = self.empty(ram, item, phase)?;
            if action != CONTINUE {
                return Ok(action);
            }
        } else {
            match phase {
                0 | 1 => {
                    if phase == 0 {
                        if !resume && self.remote == 0 {
                            let rotation = ram.read::<[f32; 4]>(model + 128)?;
                            appearance::request(
                                ram,
                                &mut host.pool,
                                op::InitProp,
                                [model, self.mesh, 1, 1],
                            )?;
                            if !pair {
                                ram.write(model + 128, bytes_of(&rotation))?;
                            }
                            return Ok(INIT);
                        }
                        self.start(ram, item, profile(host, ram, item)?)?;
                    }
                    if parent != 0 {
                        submit::attach(
                            ram,
                            model,
                            parent,
                            ram.read(item + MODE)?,
                            u16::from(pair),
                        )?;
                        increment(ram, item + PHASE)?;
                    }
                }
                3 => return Ok(if self.remote == 0 { RELEASE } else { DESTROY }),
                100 if !pair => {
                    ram.write(item + 4, &[0; 4])?;
                    increment(ram, item + PHASE)?;
                    return Ok(DONE);
                }
                101 if !pair => {
                    ram.write(item + PHASE, &[0; 2])?;
                    return Ok(FREE);
                }
                _ => {}
            }
            if self.shutdown != 0 && (phase == 2 || pair && phase < 2) {
                ram.write(item + 4, &[0; 4])?;
                increment(ram, item + PHASE)?;
                return Ok(DONE);
            }
        }
        let flags = ram.read::<u32>(parent + RENDER)?;
        if pair {
            if flags & 0x80000000 == 0 && ram.read::<u32>(parent + 76)? & 0x300 != 0 {
                lights(ram, model, parent)?;
                if self.remote == 0 && ram.read::<u32>(parent + 376)? == self.frame {
                    return Ok(ANIMATE);
                }
            }
            return Ok(DONE);
        }
        self.active = u32::from(flags & 0xf0000 == 0x60000);
        if self.active == 0 {
            let owner = ram.read::<u32>(item + OWNER)?;
            ram.write(owner + 137, &[0])?;
        }
        if self.kind == EMPTY {
            return Ok(CONTINUE);
        }
        self.visible =
            u32::from(flags & 0x100000 == 0 || profile(host, ram, item)?.flags & 0x80000000 != 0);
        Ok(if self.remote == 0 { ANIMATE } else { CONTINUE })
    }

    fn project(&self, ram: &mut Memory<'_>, item: u32, profile: &Profile) -> Result<()> {
        let transform: Matrix = if self.remote == 0 {
            let m = ram.read(item + MODEL + 288)?;
            ram.write(self.projection, bytes_of(&m))?;
            m
        } else {
            ram.read(self.projection)?
        };
        let pair = [profile.start, profile.end].map(|p| math::transform(&transform, p));
        ram.write(sample(ram, item)?, bytes_of(&pair))
    }

    fn place<S>(&mut self, host: &Host<S>, ram: &mut Memory<'_>, item: u32) -> Result<u32> {
        if self.kind == EMPTY {
            return Ok(0);
        }
        if self.kind == PAIR {
            let matrix = ram.read::<Matrix>(item + MODEL + 288)?;
            ram.write(self.projection, bytes_of(&matrix))?;
            return Ok(1);
        }
        self.project(ram, item, profile(host, ram, item)?)?;
        let parent = ram.read::<u32>(item + PARENT)?;
        let flags = ram.read::<u32>(parent + RENDER)?;
        let mut draw = false;
        if self.visible != 0 {
            lights(ram, item + MODEL, parent)?;
            if ram.read::<u32>(parent + 76)? & 0x300 != 0
                && (self.remote != 0
                    || flags & 0x80000000 == 0 && ram.read::<u32>(parent + 372)? == self.frame)
            {
                draw = self.remote == 0;
                self.active = 1;
            }
        }
        if matches!(ram.read::<u16>(item + ID)?, 30 | 32) {
            self.active = 1;
        }
        if self.active != 0 {
            let alpha = if flags & 0x200000 != 0 {
                if self.frame & 1 != 0 {
                    increment(ram, item + FRAME)?;
                }
                220.
            } else {
                ram.read::<f32>(item + INTENSITY)? * 0.85
            };
            ram.write(item + INTENSITY, bytes_of(&alpha))?;
            self.ribbon = ribbon(ram, item, false)?;
            if self.ribbon == 0 {
                ram.write(item + FRAME, &[0; 2])?;
            }
            self.blood = u32::from(self.region <= 2);
        }
        Ok(u32::from(draw))
    }

    fn finish(&mut self, ram: &mut Memory<'_>, item: u32) -> Result<u32> {
        if self.kind == PAIR {
            return Ok(0);
        }
        let parent = ram.read::<u32>(item + PARENT)?;
        let flags = ram.read::<u32>(parent + RENDER)?;
        if self.remote == 0 && flags & 0x400000 != 0 && (self.active != 0 || self.kind == EMPTY) {
            let twin = self.kind == 0 && matches!(ram.read::<u16>(item + ID)?, 34 | 35);
            segment::update(ram, item, self.frame, twin)?;
        }
        if self.kind == 0 {
            let index = ram.read::<u16>(item + INDEX)?.wrapping_add(1) & 7;
            ram.write(item + INDEX, bytes_of(&index))?;
        }
        if flags & 0x800000 != 0 {
            let owner = ram.read::<u32>(item + OWNER)?;
            let source = ram.read::<u32>(owner + 144)?;
            // A visible blade uses the oldest sample, after advancing the ring.
            let points = if self.visible != 0 {
                self.flash = 1;
                sample(ram, item)?
            } else {
                self.flash = 2;
                source + 96
            };
            let [a, b] = ram.read::<[[f32; 4]; 2]>(points)?;
            self.point = std::array::from_fn(|i| if i == 3 { b[3] } else { (a[i] + b[i]) * 0.5 });
            self.count = (ram.read::<f32>(source + 76)? as i32).wrapping_shl(2);
        }
        self.sparks = u32::from(self.kind == 0 && flags & 0x8000000 != 0);
        if self.flash == 0 && self.sparks == 0 {
            return Ok(0);
        }
        let clear = if self.kind == 0 { 0x8800000 } else { 0x800000 };
        let flags = ram.read::<u32>(parent + RENDER)?;
        ram.write(parent + RENDER, bytes_of(&(flags & !clear)))?;
        Ok(1)
    }

    fn redraw(
        &self,
        ram: &mut Memory<'_>,
        item: u32,
        profile: &Profile,
        drawn: bool,
    ) -> Result<u32> {
        if drawn {
            self.project(ram, item, profile)?;
            return ribbon(ram, item, true);
        }
        let parent = ram.read::<u32>(item + PARENT)?;
        let flags = ram.read::<u32>(parent + RENDER)?;
        if flags & 0x80000000 != 0 || flags & 0x100000 != 0 && profile.flags & 0x80000000 == 0 {
            return Ok(0);
        }
        let nearest = ram.read::<u16>(parent + 352)?;
        ram.write(item + MODEL + 352, bytes_of(&nearest))?;
        Ok(1)
    }
}

pub(super) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [item, address, resume, _]: [u32; 4],
) -> Result<u32> {
    if service == op::ShowPair {
        return Ok(u32::from(show(ram, ram.read(item + PARENT)?, address)?));
    }
    let mut scene: Held = ram.read(address)?;
    let result = match service {
        op::PrepareHeld => scene.prepare(host, ram, item, resume != 0)?,
        op::PlaceHeld => scene.place(host, ram, item)?,
        op::FinishHeld => scene.finish(ram, item)?,
        op::RedrawHeld => return scene.redraw(ram, item, profile(host, ram, item)?, resume != 0),
        _ => unreachable!(),
    };
    if service == op::FinishHeld && scene.flash != 0 {
        host.impacts.push(glam::Vec3::from_slice(&scene.point));
    }
    ram.write(address, bytes_of(&scene))?;
    Ok(result)
}
