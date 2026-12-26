mod change;
mod flash;

use super::{Material, Point, View, tag};
use crate::{
    host::{Host, Memory, op},
    tasks::{Spec, Tasks, callback},
};
use glam::Vec3;
use std::collections::HashMap;
use tenchu_assets::Result;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Transitions(
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")] HashMap<u32, Effect>,
);

#[derive(serde::Serialize, serde::Deserialize)]
enum Effect {
    Cloud(Box<change::Cloud>),
    Timed(flash::Timed),
    Cut(flash::Cut),
}

pub(crate) fn cloud<S>(host: &mut Host<S>, ram: &mut Memory<'_>, p: Vec3) -> Result<u32> {
    start(host, ram, Effect::Cloud(Box::new(change::Cloud::new(p))))
}
pub(crate) fn cut<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    p: Vec3,
    duration: i16,
) -> Result<()> {
    start(host, ram, Effect::Cut(flash::Cut::new(p, duration)))?;
    Ok(())
}
pub(crate) fn timed<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    hold: i16,
    fade: i16,
) -> Result<()> {
    start(host, ram, Effect::Timed(flash::Timed::new(hold, fade)))?;
    Ok(())
}
fn start<S>(host: &mut Host<S>, ram: &mut Memory<'_>, effect: Effect) -> Result<u32> {
    let (label, priority, group, size) = match &effect {
        Effect::Cloud(_) => (*b"ef_u", 23000, 17, 1344),
        Effect::Cut(_) => (*b"flas", 24000, 2, 60),
        Effect::Timed(_) => (*b"T-FA", 23000, 2, 48),
    };
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(op::StepTransition),
            alternate: callback(op::DrawTransition),
            priority,
            group,
            size,
            label,
        },
    )?;
    if let Effect::Timed(flash) = &effect {
        let frame = host.cues.effects(ram, host.layout.flags)?;
        frame.primary(ram, |view| flash.draw(view))?;
    }
    host.transitions.0.insert(task, effect);
    Ok(task)
}
pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    task: u32,
    scene: &super::story::Scene,
    advance: bool,
) -> Result<()> {
    let Some(effect) = host.transitions.0.get_mut(&task) else {
        return Tasks::destroy(ram, task);
    };
    let ending = scene.end;
    let expired = match effect {
        Effect::Cloud(cloud) => advance && (ending || cloud.life == 0),
        Effect::Timed(flash) => ending || flash.done(),
        Effect::Cut(flash) => advance && (ending || flash.life == 0),
    };
    if expired {
        host.transitions.0.remove(&task);
        return Tasks::destroy(ram, task);
    }
    let frame = scene.frame;
    match effect {
        Effect::Cloud(cloud) => {
            if advance {
                cloud.advance(&mut host.rng);
            }
            frame.draw_views(ram, |view| cloud.draw(view))?;
            if advance {
                cloud.life -= 1;
                if cloud.life.is_multiple_of(13) {
                    host.audio.stereo(10, None, false, [0x3fff; 2]);
                }
            }
        }
        Effect::Timed(flash) => {
            if advance {
                flash.advance(ram.read::<u32>(host.layout.flags)? & 0x0800_0000 != 0);
            }
            frame.primary(ram, |view| flash.draw(view))?;
        }
        Effect::Cut(flash) => {
            if advance && flash.advance() {
                ram.write(task + 26, &[17])?;
            }
            frame.primary(ram, |view| flash.draw(view, &mut host.graphics.queue))?;
            if advance {
                flash.life = flash.life.wrapping_sub(1);
            }
        }
    }
    Ok(())
}
