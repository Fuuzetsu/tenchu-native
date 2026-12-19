use super::{Mark, Prayer, Spark, dash};
use crate::{
    effects::Frame,
    host::{Host, Memory, op},
    model,
    tasks::Spec,
};
use glam::Vec3;
use std::collections::HashMap;
use tenchu_assets::Result;

#[derive(Default)]
pub(crate) struct Wrath(HashMap<u32, Cast>);

struct Cast {
    model: u32,
    life: u8,
    effect: Effect,
}

enum Effect {
    Charge(Box<[Spark; 10]>),
    Dash(dash::Dash),
    Dust(dash::Dust),
    Prayer(Prayer, [Vec3; 2]),
    Symbols(Prayer, [Mark; 9]),
}

fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [code, model, action, callbacks]: [u32; 4],
) -> Result<u32> {
    let [tick, draw, empty] = ram.read::<[u32; 3]>(callbacks)?;
    let mut add = |ram: &mut Memory<'_>, label, size, life, effect: Option<Effect>| {
        let redraw = !matches!(effect, None | Some(Effect::Prayer(..)));
        let id = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: if effect.is_none() { empty } else { tick },
                alternate: if redraw { draw } else { 0 },
                priority: 23000,
                group: 3,
                size,
                label,
            },
        )?;
        if let Some(effect) = effect {
            host.wrath.0.insert(
                id,
                Cast {
                    model,
                    life,
                    effect,
                },
            );
        }
        Ok::<_, String>(id)
    };
    match code {
        0 => add(
            ram,
            *b"RFSg",
            228,
            60,
            Some(Effect::Dust(dash::Dust::default())),
        ),
        41 => add(
            ram,
            *b"RFSd",
            388,
            30,
            Some(Effect::Dash(dash::Dash::default())),
        ),
        42 => add(
            ram,
            *b"RFSc",
            568,
            120,
            Some(Effect::Charge(Box::default())),
        ),
        43 | 44 => {
            let ayame = code == 44;
            let prayer = Prayer {
                action,
                initial: ram.read(action)?,
                ayame,
            };
            let label = if ayame { *b"AFSp" } else { *b"RFSp" };
            // Rikimaru installs the empty callback. Only Ayame's task observes the action.
            let id = add(
                ram,
                label,
                2004,
                121,
                ayame.then_some(Effect::Prayer(prayer, [Vec3::ZERO; 2])),
            )?;
            add(
                ram,
                label,
                276,
                151,
                Some(Effect::Symbols(prayer, Default::default())),
            )?;
            Ok(id)
        }
        _ => Err("Unknown RFD Wrath effect".into()),
    }
}

fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [id, addr, flags, callbacks]: [u32; 4],
) -> Result<u32> {
    let Some(cast) = host.wrath.0.get_mut(&id) else {
        return Ok(1);
    };
    let advance = flags & 1 != 0;
    let frame: Frame = ram.read(addr)?;
    let model = cast.model;
    if advance {
        if flags & 2 != 0
            || cast.life == 0
            || match &cast.effect {
                Effect::Prayer(prayer, _) | Effect::Symbols(prayer, _) => {
                    prayer.interrupted(ram)?
                }
                _ => false,
            }
        {
            host.wrath.0.remove(&id);
            return Ok(1);
        }
        match &mut cast.effect {
            Effect::Charge(sparks) => {
                let mut p = model::joint_point(ram, model, 4)?;
                for spark in sparks.iter_mut() {
                    spark.advance(&mut p, 120 - cast.life, &mut host.rng);
                }
                cast.life -= 1;
            }
            Effect::Dash(dash) => dash.advance(ram, model, &mut cast.life)?,
            Effect::Dust(dust) => {
                dust.advance(ram, model, cast.life, frame.wind(ram)?, &mut host.rng)?;
                cast.life -= 1;
            }
            Effect::Prayer(_, joints) => {
                *joints = [model::joint(ram, model, 4)?, model::joint(ram, model, 14)?];
                cast.life -= 1;
                return Ok(0);
            }
            Effect::Symbols(prayer, marks) => {
                prayer.advance(ram, model, 151 - cast.life, marks)?;
                cast.life -= 1;
            }
        }
    }
    for half in 0..=usize::from(frame.split != 0) {
        let mut view = frame.view(ram, half)?;
        match &cast.effect {
            Effect::Charge(sparks) => {
                for spark in sparks.iter() {
                    spark.draw(&mut view);
                }
            }
            Effect::Dash(dash) => dash.draw(&mut view),
            Effect::Dust(dust) if cast.life <= 48 => dust.draw(&mut view, flags & 4 != 0),
            Effect::Dust(_) | Effect::Prayer(..) => return Ok(0),
            Effect::Symbols(_, marks) => {
                for (i, mark) in marks.iter().enumerate() {
                    mark.draw(&mut view, i);
                }
            }
        }
        frame.append(ram, &view)?;
    }
    if matches!(cast.effect, Effect::Dash(_)) {
        if advance {
            start(host, ram, [0, model, 0, callbacks])?;
        }
        return Ok(2);
    }
    Ok(0)
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    args: [u32; 4],
) -> Result<u32> {
    if op == op::StartWrath {
        start(host, ram, args)
    } else {
        step(host, ram, args)
    }
}
