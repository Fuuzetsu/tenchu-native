//! The priority-10 owner consumes each player's nearest-enemy sample once.
//! It schedules the live and redraw callbacks in the original creation order.
pub(crate) mod alert;
use super::{
    bars::{Display, Funds},
    player::Gauge,
};
use crate::{
    graphics::queue::{Blend, Queue},
    host::{Memory, op},
    items,
    pool::Pool,
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Owner {
    phase: u16,
    unused: [u8; 7],
    closing: i8,
    moving: u16,
    alert: u16,
    reserved: [u16; 2],
    player: u16,
    scale: f32,
    proximity: f32,
    pad: u32,
    bag: u32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Alert {
    owner: u32,
    level: u16,
    player: u16,
    x: i32,
    y: i32,
    size: f32,
    pulse: f32,
    color: u32,
    alpha: u8,
    pad: u8,
    frames: i16,
    phase: i16,
    tail: u16,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Scene {
    distance: u32,
    alert: u32,
    hidden: u32,
    end: u32,
    pending: u32,
    targets: u32,
    body: u32,
    label: u32,
    health: f32,
    character: u32,
    first: u32,
    split: u32,
    background: u32,
    symbol: [u32; 2],
    bar: [u32; 2],
    trail: [u32; 2],
    opponents: [u32; 2],
    inventory: [u32; 4],
    funds: u32,
}

impl Owner {
    fn create(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        task: u32,
        scene: &Scene,
    ) -> Result<()> {
        let player = self.player;
        let split = scene.split != 0;
        if player > 2 {
            if scene.character != 100 {
                self.bag = scene.body + 1840;
                items::controls::create(ram, pool, tasks, player, task, split, scene.inventory)?;
            }
            return Ok(());
        }
        let offset = if split && player != 0 { 320 } else { 0 };
        let mut frame = Funds::new(task);
        frame.sprite.bounds(1744 + offset, 2117, 174, 32);
        tasks.display(ram, pool, *b"G_BO", 16, [scene.background; 2], &frame)?;
        let symbol = Alert {
            owner: task,
            level: 99,
            player,
            x: 48 + offset,
            y: 197,
            ..Alert::zeroed()
        };
        tasks.display(ram, pool, *b"G1\0\0", 23000, scene.symbol, &symbol)?;
        let health = Gauge::new(task, player, scene.health, 92 + offset, 193);
        tasks.display(ram, pool, *b"G_LI", 41, scene.bar, &health)?;
        let trail = Gauge::new(task, player, scene.health, 1819 + offset, 2129);
        tasks.display(ram, pool, *b"GLIF", 36, scene.trail, &trail)?;
        ram.write(
            scene.label,
            &[b'E', b'_', b'L', b'F', b'0' + player as u8, 0],
        )?;
        let targets = Display::new(task, player);
        tasks.display(
            ram,
            pool,
            *b"E_LF",
            32 + player as i16,
            scene.opponents,
            &targets,
        )?;
        ram.write(scene.pending, &[0; 4])?;
        ram.write(scene.targets, &[0; 4])?;
        if scene.character != 100 {
            self.bag = scene.body + 1840;
            items::controls::create(ram, pool, tasks, player, task, split, scene.inventory)?;
        }
        if scene.first == 2 && !split {
            tasks.display(ram, pool, *b"MONE", 16, [scene.funds; 2], &Funds::new(task))?;
        }
        Ok(())
    }

    fn sample(&mut self, distance: f32, alert: u16) {
        self.proximity = distance;
        if distance <= 2000. {
            self.proximity = 100. - self.proximity * 0.05;
            self.scale = (self.proximity / 100.).max(0.2);
            self.proximity = self.proximity.max(1.);
            self.alert = alert;
        } else {
            // The original overwrites its range cap with the raw distance.
            self.alert = 0;
        }
    }
}

fn background(ram: &mut Memory<'_>, queue: &mut Queue, task: u32, visible: bool) -> Result<()> {
    let mut frame: Funds = ram.read(task + 32)?;
    if ram.read::<i8>(frame.owner + 41)? != 0 {
        return Tasks::destroy(ram, task);
    }
    if frame.phase == 0 {
        frame.sprite.flags = 0x158;
        frame.sprite.region([0, 0, 0xad0, 0x3f0]);
        frame.sprite.rgba = 0x80808080;
        ram.write(task + 32, bytes_of(&frame))?;
    }
    if visible {
        queue.select(1)?;
        queue.blend = Blend::Translucent;
        queue.sprite(&frame.sprite);
    }
    Ok(())
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    pool: &mut Pool,
    tasks: &mut Tasks,
    queue: &mut Queue,
    op: u32,
    [task, data, inputs, _]: [u32; 4],
) -> Result<()> {
    match op {
        op::StartInfo => {
            let player = task as u16;
            let [distance, alert, status] = ram.read::<[u32; 3]>(inputs)?;
            ram.write(distance, bytes_of(&100000f32))?;
            ram.write(alert, &[0; 4])?;
            ram.write(status, &[0; 2])?;
            let owner = Owner {
                player,
                proximity: 2000.,
                ..Owner::zeroed()
            };
            tasks.display(ram, pool, *b"INFO", 10, [data, 0], &owner)
        }
        op::StageHud => {
            let mut owner: Owner = ram.read(task + 32)?;
            if owner.phase == 3 {
                return Tasks::destroy(ram, task);
            }
            let scene: Scene = ram.read(data)?;
            if owner.phase == 0 {
                ram.write(scene.hidden, &[0])?;
                owner.phase = 1;
            }
            if owner.phase == 1 {
                owner.create(ram, pool, tasks, task, &scene)?;
                owner.phase = 2;
            }
            if owner.phase == 2 {
                owner.sample(
                    ram.read(scene.distance)?,
                    ram.read::<u32>(scene.alert)? as u16,
                );
                ram.write(scene.distance, bytes_of(&100000f32))?;
                ram.write(scene.alert, &[0; 4])?;
                if scene.end != 0 {
                    owner.closing = 1;
                    owner.phase = 3;
                }
            }
            ram.write(task + 32, bytes_of(&owner))
        }
        op::HudFrame => background(ram, queue, task, data != 0),
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detection_edge_preserves_scale_and_raw_out_of_range_distance() {
        let mut owner = Owner::zeroed();
        owner.sample(2000., 1);
        assert_eq!((owner.alert, owner.proximity, owner.scale), (1, 1., 0.2));
        owner.sample(2000.25, 8);
        assert_eq!(
            (owner.alert, owner.proximity, owner.scale),
            (0, 2000.25, 0.2)
        );
    }
}
