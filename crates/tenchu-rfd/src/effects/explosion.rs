//! Item explosions read the owner's position again on each of four ticks.
//! The replay path starts the same batches immediately.
mod lines;
mod particles;
use super::{Material, Vertex, View, story::Scene};
use crate::{
    host::{Host, Memory, op},
    tasks::{Spec, Tasks, callback},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::Result;
type Vector = [f32; 4];

#[derive(Clone, Copy, PartialEq)]
enum Layer {
    Wave,
    Flare,
    Reflection,
    Sparks,
    Embers,
    Lines,
    Late,
    Smoke,
    Ground,
}
use Layer::*;

impl Layer {
    fn spec(self) -> Spec {
        let (label, priority, size, step, draw) = match self {
            Wave => (*b"xplW", 20000, 116, op::StepBlastWave, op::DrawBlastWave),
            Flare => (*b"xplF", 23000, 116, op::StepBlastFlare, op::DrawBlastFlare),
            Reflection => (
                *b"xplR",
                20000,
                116,
                op::StepBlastReflection,
                op::DrawBlastReflection,
            ),
            Sparks => (
                *b"xplS",
                23000,
                60 * 116,
                op::StepBlastSparks,
                op::DrawBlastSparks,
            ),
            Embers => (
                *b"xplG",
                20000,
                7 * 116,
                op::StepBlastEmbers,
                op::DrawBlastEmbers,
            ),
            Lines => (
                *b"xplL",
                23000,
                20 * 200,
                op::StepBlastLines,
                op::DrawBlastLines,
            ),
            Late => (
                *b"xplL",
                23000,
                20 * 200,
                op::StepBlastLate,
                op::DrawBlastLate,
            ),
            Smoke => (
                *b"xplS",
                23000,
                10 * 116,
                op::StepBlastSmoke,
                op::DrawBlastSmoke,
            ),
            Ground => (
                *b"xplS",
                20000,
                116,
                op::StepBlastGround,
                op::DrawBlastGround,
            ),
        };
        Spec {
            label,
            priority,
            size,
            callback: callback(step),
            alternate: callback(draw),
            group: 17,
        }
    }
}
const BATCHES: [&[Layer]; 4] = [
    &[Wave, Flare, Reflection],
    &[Sparks],
    &[Embers, Lines, Late],
    &[Smoke, Ground],
];

fn batch<S>(host: &mut Host<S>, ram: &mut Memory<'_>, source: u32, layers: &[Layer]) -> Result<()> {
    for &layer in layers {
        let id = host.tasks.schedule(ram, &mut host.pool, layer.spec())?;
        let center: Vector = ram.read(source)?;
        ram.write(id + 32, bytes_of(&center))?;
        if layer == Flare {
            ram.write(id + 110, bytes_of(&40i16))?;
        }
    }
    Ok(())
}
pub(crate) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    source: u32,
    instant: bool,
) -> Result<()> {
    if instant {
        for layers in BATCHES {
            batch(host, ram, source, layers)?;
        }
        return Ok(());
    }
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            label: *b"xplC",
            priority: 0,
            size: 40,
            callback: callback(op::StepExplosionSequence),
            alternate: 0,
            group: 2,
        },
    )?;
    ram.write(id + 32, bytes_of(&source))
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    service: u32,
) -> Result<bool> {
    if service == op::StepExplosionSequence {
        if !scene.end {
            let phase = ram.read::<i16>(id + 36)?;
            let source = ram.read(id + 32)?;
            batch(host, ram, source, BATCHES[phase as usize])?;
            ram.write(id + 36, bytes_of(&(phase + 1)))?;
            if phase < 3 {
                return Ok(false);
            }
        }
        Tasks::destroy(ram, id)?;
        return Ok(false);
    }
    let mut layers = BATCHES.iter().flat_map(|s| s.iter().copied());
    let layer = layers
        .find(|layer| {
            let spec = layer.spec();
            [spec.callback, spec.alternate].contains(&callback(service))
        })
        .unwrap();
    let update = layer.spec().callback == callback(service);
    if update && scene.end {
        Tasks::destroy(ram, id)?;
        return Ok(false);
    }
    let blast = Blast {
        layer,
        update,
        scene,
        id,
        selected: ram.read::<u32>(host.cues.roles.view)? as usize,
    };
    match layer {
        Lines | Late => lines::step(host, ram, &blast),
        Sparks => particles::step::<60, _>(host, ram, &blast),
        Smoke => particles::step::<10, _>(host, ram, &blast),
        Embers => particles::step::<7, _>(host, ram, &blast),
        _ => particles::step::<1, _>(host, ram, &blast),
    }
}

struct Blast<'a> {
    layer: Layer,
    update: bool,
    scene: &'a Scene,
    id: u32,
    selected: usize,
}
impl Blast<'_> {
    fn draw(&self, ram: &mut Memory<'_>, mut emit: impl FnMut(&mut View)) -> Result<bool> {
        let frame = &self.scene.frame;
        // The wave uses the current viewport once. The late lines repeat
        // that same viewport for each player, even in split screen.
        if matches!(self.layer, Wave | Late) {
            let mut view = frame.view(ram, self.selected)?;
            emit(&mut view);
            if self.layer == Late && frame.split != 0 {
                emit(&mut view);
            }
            frame.append(ram, &view)?;
        } else {
            frame.draw_views(ram, emit)?;
        }
        Ok(matches!(self.layer, Reflection | Ground | Embers | Lines))
    }
}
