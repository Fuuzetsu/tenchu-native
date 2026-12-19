mod change;
mod flash;

use super::{Frame, Material, Point, View, tag};
use crate::{
    host::{Host, Memory, op},
    tasks::Spec,
};
use glam::Vec3;
use std::collections::HashMap;
use tenchu_assets::Result;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Transitions(HashMap<u32, Effect>);

#[derive(serde::Serialize, serde::Deserialize)]
enum Effect {
    Cloud(Box<change::Cloud>),
    Timed(flash::Timed),
    Cut(flash::Cut),
}

fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    [addr, a, b, scene]: [u32; 4],
) -> Result<u32> {
    let [callback, alternate] = ram.read::<[u32; 2]>(addr)?;
    let (label, priority, group, size, effect) = match op {
        op::ChangeCloud => {
            let p = Vec3::from_array(ram.read(a)?);
            (
                *b"ef_u",
                23000,
                17,
                1344,
                Effect::Cloud(Box::new(change::Cloud::new(p))),
            )
        }
        op::CutFlash => {
            let p = Vec3::from_array(ram.read(a)?);
            (
                *b"flas",
                24000,
                2,
                60,
                Effect::Cut(flash::Cut::new(p, b as i16)),
            )
        }
        op::TimedFlash => (
            *b"T-FA",
            23000,
            2,
            48,
            Effect::Timed(flash::Timed::new(a as i16, b as i16)),
        ),
        _ => unreachable!(),
    };
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate,
            priority,
            group,
            size,
            label,
        },
    )?;
    if let Effect::Timed(flash) = &effect {
        let frame: Frame = ram.read(scene)?;
        frame.primary(ram, |view| flash.draw(view))?;
    }
    host.transitions.0.insert(task, effect);
    Ok(if op == op::TimedFlash { 0 } else { task })
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    args: [u32; 4],
) -> Result<u32> {
    if op != op::StepTransition {
        return start(host, ram, op, args);
    }
    let [task, scene, flags, _] = args;
    let Some(effect) = host.transitions.0.get_mut(&task) else {
        return Ok(1);
    };
    let advance = flags & 1 != 0;
    let ending = flags & 2 != 0;
    let expired = match effect {
        Effect::Cloud(cloud) => advance && (ending || cloud.life == 0),
        Effect::Timed(flash) => ending || flash.done(),
        Effect::Cut(flash) => advance && (ending || flash.life == 0),
    };
    if expired {
        host.transitions.0.remove(&task);
        return Ok(1);
    }
    let frame: Frame = ram.read(scene)?;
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
                flash.advance(flags & 4 != 0);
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
    Ok(0)
}
