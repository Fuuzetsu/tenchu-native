//! Two ends of a kumihimo. One contracts towards the moving hand, while
//! the vertical strand stays at full length for the entire release delay.
use super::Frame;
use crate::{
    host::Memory,
    model,
    pool::Pool,
    tasks::{Spec, Tasks},
    terrain::normalize,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::Result;

const CORD: u32 = 1392;
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Cord {
    anchor: [f32; 4],
    step: [f32; 4],
    actor: u32,
    action: i32,
    phase: i16,
    vertical: i16,
    joint: i16,
    release: i16,
    points: i32,
    timer: i32,
}

pub(crate) fn start(
    ram: &mut Memory<'_>,
    tasks: &mut Tasks,
    pool: &mut Pool,
    actor: u32,
    callback: u32,
    vertical: bool,
) -> Result<()> {
    let task = tasks.schedule(
        ram,
        pool,
        Spec {
            callback,
            alternate: 0,
            priority: 20000,
            size: 32 + size_of::<Cord>() as u32,
            label: *b"KUMI",
            group: 2,
        },
    )?;
    let cord = Cord {
        actor,
        action: ram.read(actor + 808)?,
        vertical: i16::from(vertical),
        points: 16,
        ..Cord::zeroed()
    };
    ram.write(task + 32, bytes_of(&cord))?;
    ram.write(actor + CORD, bytes_of(&task))
}

pub(crate) fn release(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    let task = ram.read::<u32>(actor + CORD)?;
    ram.write(
        task + 32 + std::mem::offset_of!(Cord, release) as u32,
        bytes_of(&1i16),
    )
}

impl Cord {
    fn shorten(&mut self) -> bool {
        if self.vertical != 0 {
            self.timer += 1;
            self.timer >= 16
        } else {
            self.points -= 1;
            self.points <= 1
        }
    }

    fn advance(&mut self, ram: &mut Memory<'_>, task: u32, redraw: u32, ended: bool) -> Result<()> {
        let model = self.actor + 160;
        if ended || self.action != ram.read::<i32>(self.actor + 808)? {
            self.phase = 100;
        } else if self.release != 0 {
            self.phase = 50;
        }
        if self.phase == 0 {
            if self.vertical != 0 {
                self.joint = 10;
                self.step = [0., -20., 0., 0.];
            } else {
                let heading = ram.read::<f32>(model + 132)?;
                self.anchor = model::joint_point(ram, model, 24)?;
                self.anchor[0] -= heading.sin() * 25.;
                self.anchor[2] -= heading.cos() * 25.;
                self.anchor[1] -= 800.;
                self.joint = 7;
            }
            ram.write(task + 4, bytes_of(&redraw))?;
            self.phase = 1;
        }
        if self.phase == 1 && self.vertical == 0 {
            let p = model::joint_point(ram, model, self.joint as u32)?;
            let delta = Vec3::from_slice(&self.anchor) - Vec3::from_slice(&p);
            self.step = (normalize(delta) * 20.)
                .extend(self.anchor[3] - p[3])
                .to_array();
        } else if self.phase == 50 && self.shorten() {
            self.phase = 100;
        }
        ram.write(task + 32, bytes_of(self))
    }

    fn draw(&self, ram: &mut Memory<'_>, frame: &Frame) -> Result<()> {
        let mut point = model::joint(ram, self.actor + 160, self.joint as u32)?;
        let n = self.points as usize;
        let mut path = [Vec3::ZERO; 16];
        for p in &mut path[..n] {
            *p = point;
            point += Vec3::from_slice(&self.step);
        }
        for half in (0..=frame.split as usize).rev() {
            let mut view = frame.view(ram, half)?;
            view.fading_trail(&path[..n], n as u32, 128 / n as u32);
            frame.append(ram, &view)?;
        }
        Ok(())
    }
}

pub(crate) fn run(ram: &mut Memory<'_>, [task, context, redraw, ended]: [u32; 4]) -> Result<()> {
    let mut cord: Cord = ram.read(task + 32)?;
    if redraw != 0 {
        cord.advance(ram, task, redraw, ended != 0)?;
        if cord.phase == 100 {
            return Tasks::destroy(ram, task);
        }
    }
    cord.draw(ram, &ram.read(context)?)
}

#[test]
fn the_hand_end_retracts_while_the_vertical_end_keeps_its_length() {
    for vertical in [0, 1] {
        let mut cord = Cord {
            points: 16,
            vertical,
            ..Cord::zeroed()
        };
        let mut drawn = 0;
        while !cord.shorten() {
            drawn += 1;
        }
        assert_eq!(
            (drawn, cord.points),
            if vertical == 0 { (14, 1) } else { (15, 16) }
        );
    }
}
