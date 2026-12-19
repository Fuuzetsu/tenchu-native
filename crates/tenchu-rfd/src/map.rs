//! Back opens a separate map for each player. Paused tasks redraw at the
//! last expansion width without advancing the pulse or rechecking markers.
mod area;
mod checkpoint;
mod draw;
use crate::{
    Pad,
    host::{Host, Memory, op},
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::{
    ReadAt, Result,
    darkness::{map::Maps, snow::Snow},
};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Input {
    stage: u32,
    hero: u32,
    event: i32,
    mode: u32,
    mission: u32,
    freeze: u32,
    end: u32,
    split: u32,
    players: [u32; 2],
    pressed: [u32; 2],
    scale: [f32; 3],
    items: u32,
    checkpoint: u32,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Local {
    views: [Option<Display>; 2],
    saved: checkpoint::Saved,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
enum Phase {
    #[default]
    Closed,
    Opening,
    Open,
    Closing,
}
#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Display {
    task: u32,
    phase: Phase,
    player: usize,
    viewport: usize,
    area: u16,
    slide: i32,
    pulse: u32,
    markers: [u32; 30],
}
struct Map<'a> {
    stage: u32,
    layout: usize,
    visible: bool,
    data: &'a Maps,
    snow: &'a Snow,
}

impl Display {
    fn update(&mut self, ram: &mut Memory<'_>, map: &Map<'_>, s: &Input) -> Result<()> {
        if s.mission != 0 || s.freeze != 0 {
            self.slide = 0;
            self.phase = Phase::Closed;
        }
        let player = s.players[self.player];
        let area = map.area(Vec3::from_array(ram.read(player + 600)?));
        if area != self.area && s.stage != 3 && s.split == 0 {
            ram.write(s.checkpoint, bytes_of(&1i32))?;
        }
        self.area = area;
        let back = s.pressed[self.player] & u32::from(Pad::BACK) != 0;
        match self.phase {
            Phase::Closed => {
                if s.mission == 0 && back {
                    self.phase = Phase::Opening;
                }
            }
            Phase::Opening => {
                self.slide += 1;
                if self.slide >= 10 {
                    self.phase = Phase::Open;
                }
            }
            Phase::Open => {
                self.pulse = if self.pulse <= 1 { 60 } else { self.pulse - 1 };
                if back {
                    self.phase = Phase::Closing;
                }
                let mut previous = 0;
                for item in &mut self.markers {
                    *item = crate::items::attachment::marker(ram, s.items, previous)?;
                    if *item == 0 {
                        break;
                    }
                    previous = *item;
                }
            }
            Phase::Closing => {
                self.slide -= 1;
                if self.slide <= 0 {
                    self.phase = Phase::Closed;
                }
            }
        }
        Ok(())
    }
}

pub(crate) fn request(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    service: u32,
    args: [u32; 4],
) -> Result<u32> {
    let [context, a, b, c] = args;
    if service == op::RememberCheckpoint {
        return host.maps.saved.remember(ram, args);
    }
    let s: Input = ram.read(context)?;
    let first = s.players[0];
    let map = Map {
        stage: s.stage,
        layout: match s.stage {
            20..=25 | 28..=30 => s.stage as usize - 10,
            n => n as usize,
        },
        // Even the second map and item filtering test player one's concealment.
        visible: first != 0
            && ram.read::<u32>(first + 372)? & 0x80000000 != 0
            && ram.read::<u16>(first + 1246)? == 0,
        data: &host.files.hud.maps,
        snow: &host.files.snow,
    };
    let views = &mut host.maps.views;
    if service == op::StartMaps {
        *views = Default::default();
        let split = match s.stage {
            10..=15 | 20..=25 => 1,
            0..=9 | 16 | 17 | 28..=30 => 0,
            _ => return Ok(0),
        };
        let mut task = 0;
        for (player, view) in views.iter_mut().enumerate().take(split + 1) {
            task = host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback: a,
                    alternate: b,
                    priority: 24000,
                    group: 17,
                    size: c,
                    label: *b"mnMa",
                },
            )?;
            if task != 0 {
                *view = Some(Display {
                    task,
                    player,
                    viewport: split + player,
                    area: map.area(Vec3::from_array(ram.read(first + 600)?)),
                    pulse: 60,
                    ..Default::default()
                });
            }
        }
        return Ok(task);
    }
    debug_assert_eq!(service, op::StepMap);
    let slot = views
        .iter_mut()
        .find(|v| v.as_ref().is_some_and(|d| d.task == a))
        .ok_or("Missing RFD map task")?;
    if s.end != 0 && b == 0 {
        Tasks::destroy(ram, a)?;
        *slot = None;
        return Ok(0);
    }
    let display = slot.as_mut().unwrap();
    if s.mode == 3 && s.players[display.player] != 0 && !host.tasks.gameplay_suspended() {
        if b == 0 {
            display.update(ram, &map, &s)?;
        }
        map.draw(&mut host.graphics.queue, ram, display, &s)?;
    }
    Ok(0)
}
