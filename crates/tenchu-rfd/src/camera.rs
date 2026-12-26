//! Player bindings and tracking. The camera is a separate task from
//! the actor. A borrowed shot follows the subject's original action
//! until that action changes, even if the owner has moved on.
mod banks;
pub(crate) use banks::{Banks, load};
mod orbit;
mod projection;
pub(crate) use projection::moon_lens;
mod tracking;
use crate::{
    host::{Host, Memory, op},
    tasks::Spec,
};
use bytemuck::{Pod, Zeroable, bytes_of};
pub(crate) use orbit::Navigation;
pub use orbit::OrbitView;
use tenchu_assets::{ReadAt, Result};

type Point = [f32; 4];
const WHITE: u32 = 0x2000;
const LOCK: u16 = 2;
const LOOK: u16 = 4;
const WAIT: u16 = 8;
const HOLD: u16 = 16;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Binding {
    owner: u32,
    subject: u32,
    flags: u16,
    action: i16,
    mode: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Change {
    controllers: u32,
    stage: u32,
    kind: u32,
    player: u32,
    mode: i32,
    shot: i32,
    view: u32,
    heading: f32,
    start: Point,
    first: u32,
    second: u32,
    first_heading: u32,
    second_heading: u32,
    alternate: u32,
    flags: u32,
}

impl Change {
    fn shot(&mut self, ram: &Memory<'_>, subject: u32) -> Result<()> {
        let (first, second) = if matches!(self.shot, 8 | 9) {
            (subject, subject)
        } else {
            (ram.read(subject + 1164)?, ram.read(subject + 1160)?)
        };
        let offset = if self.shot == 13 { 272 } else { 32 };
        self.first = first + offset;
        self.second = second + offset;
        self.first_heading = first + 52;
        self.second_heading = second + 52;
        self.alternate = first + 272;
        Ok(())
    }
    fn follow(&mut self, ram: &mut Memory<'_>, actor: u32) -> Result<()> {
        if ram.read::<u32>(actor + 796)? & 0x2000000 != 0 {
            self.start[1] = ram.read(actor + 872)?;
        }
        if ram.read::<u32>(actor + 800)? & 0x20000000 != 0 {
            let heading = ram.read::<f32>(actor + 292)?;
            let distance = ram.read::<f32>(actor + 1768)?;
            self.start[0] -= heading.sin() * distance;
            self.start[2] -= heading.cos() * distance;
            ram.write(actor + 1760, bytes_of(&[self.start[0], self.start[2]]))?;
        }
        Ok(())
    }
}

impl Binding {
    fn look(&mut self, ram: &mut Memory<'_>, controller: u32, next: i32) -> Result<()> {
        if self.mode != next {
            ram.write(controller + 547, &[0])?;
            self.flags &= !(LOCK | LOOK | WAIT);
        }
        let held = ram.read::<u32>(self.owner + 824)? & WHITE != 0;
        if self.flags & LOOK != 0 {
            let axis = ram.read::<i8>(self.owner + 840)?;
            if held || !(1..7).contains(&axis) {
                ram.write(controller + 547, &[0])?;
                self.flags &= !(LOCK | LOOK);
                if held {
                    self.flags |= WAIT;
                } else {
                    ram.write(self.subject + 768, &[0; 4])?;
                }
            }
        }
        if self.flags & WAIT != 0 && !held {
            self.flags &= !WAIT;
            ram.write(self.subject + 768, &[0; 4])?;
        }
        Ok(())
    }

    fn update(
        &mut self,
        host: &Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        c: &mut Change,
    ) -> Result<u32> {
        if self.owner != self.subject
            && ram.read::<i32>(self.subject + 808)? != i32::from(self.action)
        {
            self.subject = self.owner;
            self.mode = -1;
        }
        let actor = self.subject;
        let view = if c.kind == 2 {
            4
        } else if host.files.stage(c.stage)?.material(ram.read(actor + 912)?) >= 13 {
            3u16
        } else if c.kind == 1 {
            2
        } else {
            0
        };
        ram.write(actor + 910, bytes_of(&view))?;
        c.view = view.into();
        c.player = ram.read::<u8>(self.owner + 915)?.into();
        c.shot = ram.read(actor + 772)?;
        c.heading = ram.read(actor + 1188)?;
        // Sample the requested mode before a White release changes it.
        c.mode = if self.flags & HOLD != 0 {
            self.mode
        } else {
            ram.read(actor + 768)?
        };
        let controller = ram.read(c.controllers + 4 * c.player)?;
        self.look(ram, controller, c.mode)?;
        c.start = ram.read(actor + 600)?;
        if self.flags & LOCK == 0 {
            if ram.read::<i32>(actor + 768)? == 49 {
                if self.mode != c.mode {
                    c.shot(ram, actor)?;
                    return Ok(3);
                }
            } else {
                c.follow(ram, actor)?;
                if self.mode != c.mode {
                    return Ok(2);
                }
            }
        }
        Ok(1)
    }
}

pub(crate) fn request(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    operation: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    match operation {
        op::NewPlayerCamera => {
            let task = host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback: b,
                    priority: 110,
                    size: 48,
                    label: *b"PLCA",
                    alternate: c,
                    group: 17,
                },
            )?;
            ram.write(
                task + 32,
                bytes_of(&Binding {
                    owner: a,
                    subject: a,
                    flags: 0,
                    action: 0,
                    mode: -1,
                }),
            )?;
            return Ok(task);
        }
        op::PlayerCamera => {
            if c & 1 != 0 {
                return Ok(0);
            }
            let mut binding: Binding = ram.read(a + 32)?;
            let mut change = ram.read(b)?;
            let result = binding.update(host, ram, &mut change)?;
            if change.player == 0 {
                host.navigation.prepare(ram, &binding, &mut change)?;
            }
            ram.write(a + 32, bytes_of(&binding))?;
            ram.write(b, bytes_of(&change))?;
            return Ok(result);
        }
        op::RefreshView => {
            if b >= 2 {
                return Ok(0);
            }
            let binding = ram.read::<u32>(a + b * 4)?;
            if binding != 0 {
                ram.write(binding + 44, bytes_of(&-1i32))?;
            }
        }
        op::InitViews..=op::ScreenProjection => return projection::run(ram, operation, a, b),
        op::ReleaseCameras => host.camera_banks.release(&mut host.pool),
        op::ClearCameras => host.camera_banks = Banks::default(),
        op::CameraTracking..=op::RunCameraSequence => {
            return tracking::run(host, ram, operation, [a, b, c, d]);
        }
        _ => unreachable!(),
    }
    Ok(0)
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct PlayerView {
    pub eye: [f32; 3],
    pub target: [f32; 3],
    pub stealth: bool,
}

impl<S: ReadAt> crate::Game<S> {
    /// Display coordinates after shot selection, clipping and orbit controls.
    pub fn player_view(&self) -> Option<PlayerView> {
        if self.host.extra.as_ref().is_some_and(|extra| {
            extra.tenchu2.is_some() || extra.gaisen.as_ref().is_some_and(|d| d.presenting)
        }) {
            return None;
        }
        let view = self.host.camera_banks.view?;
        if !self.state.playing()
            || self.state.flags & 0x0400_0000 != 0
            || self.state.mission_flags & 1 != 0
            || view.stealth && !matches!(self.state.players[0].action, 38 | 40 | 42 | 44 | 46 | 48)
        {
            return None;
        }
        Some(view)
    }
    /// Clip a presentation-only camera without updating simulation scratch.
    pub fn clip_view(&self, eye: [f32; 3], target: [f32; 3]) -> [f32; 3] {
        self.host
            .collision
            .display_eye(&self.host.terrain, eye, target)
    }
}
