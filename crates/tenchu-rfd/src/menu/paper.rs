//! The tutorial and options menus use the same four-layer backdrop.
use crate::{
    campaign::process::bits,
    graphics::{
        overlay::{FROM_BLACK, TO_BLACK},
        packet::Sprite,
        queue::Blend,
    },
    host::{Host, Memory},
    tasks::{Spec, Tasks},
};
use bytemuck::bytes_of;
use tenchu_assets::{Result, darkness::hud::SpriteLayout};

pub(crate) struct Background {
    task: u32,
    result: u32,
    layers: [Sprite; 4],
    scroll: i16,
}

pub(super) fn begin<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    ports: u32,
    flags: u32,
    size: u32,
) -> Result<u32> {
    ram.write(ports, bytes_of(&[-2i32; 2]))?;
    bits(ram, flags, 0, 0x1000000)?;
    host.graphics.overlay.fade.finish(TO_BLACK);
    host.pool.buffer(ram, size)
}

pub(super) fn show<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    flags: u32,
    result: u32,
    [callback, size]: [u32; 2],
    art: [SpriteLayout; 4],
) -> Result<()> {
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate: 0,
            group: 2,
            size,
            priority: 29900,
            label: *b"Scre",
        },
    )?;
    host.paper = Some(Background {
        task,
        result,
        layers: art.each_ref().map(Sprite::from_layout),
        scroll: 0,
    });
    host.graphics.queue.blend = Blend::Translucent;
    host.graphics.overlay.fade.start(15, FROM_BLACK);
    bits(ram, flags, 0x1800000, 0)
}

pub(crate) fn step<S>(host: &mut Host<S>, ram: &mut Memory<'_>, task: u32) -> Result<u32> {
    let paper = host
        .paper
        .as_mut()
        .filter(|p| p.task == task)
        .ok_or("Missing RFD menu background")?;
    if ram.read::<u32>(paper.result)? != 0 {
        host.paper = None;
        Tasks::destroy(ram, task)?;
        return Ok(0);
    }
    paper.layers[1].uv[0][0] = paper.scroll;
    paper.layers[1].uv[1][0] = paper.scroll + 0x1010;
    paper.scroll = (paper.scroll - 1) & 0xfff;
    let q = &mut host.graphics.queue;
    for (i, sprite) in paper.layers.iter().enumerate() {
        q.select(sprite.texture as u32)?;
        q.blend = if i == 1 {
            Blend::Subtractive
        } else {
            Blend::Translucent
        };
        q.sprite(sprite);
    }
    Ok(0)
}
