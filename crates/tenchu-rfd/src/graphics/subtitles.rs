use super::{Device, EffectLayer, Graphics, Layer};
use crate::{
    effects::screen::{ColorVertex, Tile},
    host::Memory,
};
use serde::{Deserialize, Serialize};
use tenchu_assets::Result;

#[derive(Default, Serialize, Deserialize)]
pub(crate) struct Subtitles {
    resource: u32,
    tick: Option<u64>,
    bounds: [u16; 4],
}

impl Subtitles {
    pub fn release(&mut self, graphics: &mut Graphics, ram: &mut Memory<'_>) -> Result<()> {
        graphics.release(ram, self.resource)?;
        self.resource = 0;
        self.tick = None;
        Ok(())
    }

    fn update(
        &mut self,
        graphics: &mut Graphics,
        ram: &mut Memory<'_>,
        game: &tenchu_core::game::Game,
    ) -> Result<()> {
        if self.tick == Some(game.tick) {
            return Ok(());
        }
        self.tick = Some(game.tick);
        let Some(caption) =
            crate::extra::captions::compose(&game.mission.vram, &game.cinematic.sprites)?
        else {
            graphics.release(ram, self.resource)?;
            self.resource = 0;
            return Ok(());
        };
        let [l, t, r, b] = caption.bounds.map(u32::from);
        let size = [r - l, b - t];
        self.bounds = caption.bounds;
        if self.resource != 0 {
            let id = ram.read::<u32>(self.resource + 4)?;
            let texture = graphics
                .textures
                .get_mut(&id)
                .ok_or("Missing source subtitle surface")?;
            if [texture.width, texture.height] == size {
                if texture.pixels.as_deref() != Some(&caption.pixels) {
                    texture.pixels = Some(caption.pixels.into());
                    texture.revision = texture.revision.wrapping_add(1);
                }
                return Ok(());
            }
            graphics.release(ram, self.resource)?;
        }
        self.resource = graphics.target(ram, size, 0x06, Some(caption.pixels.into()), None)?;
        Ok(())
    }

    pub fn draw(
        &mut self,
        graphics: &mut Graphics,
        ram: &mut Memory<'_>,
        game: &tenchu_core::game::Game,
        device: Device,
        paused: bool,
    ) -> Result<()> {
        self.update(graphics, ram, game)?;
        let (mut device, mut menu) = begin(graphics, device, paused);
        for &(_, color) in &game.effects.fades {
            rectangle(
                graphics,
                &mut device,
                [0., 0., 640., 480.],
                0xff000000
                    | (u32::from(color[0]) << 16)
                    | (u32::from(color[1]) << 8)
                    | u32::from(color[2]),
                true,
                false,
            );
        }
        for bounds in [[0., 0., 640., 60.], [0., 420., 640., 480.]] {
            rectangle(graphics, &mut device, bounds, 0xff000000, false, true);
        }
        if self.resource != 0 {
            let [l, t, r, b] = self.bounds.map(|v| f32::from(v) * 2.);
            device.shader = 0x144;
            device.textures[0] = ram.read(self.resource + 4)?;
            let vertices: [Tile; 4] = std::array::from_fn(|i| Tile {
                position: [[l, r][i % 2], [t, b][i / 2], 0., 1.],
                color: 0xffffffff,
                uv: [(i % 2) as f32, (i / 2) as f32],
            });
            graphics
                .frame
                .inline(&device, 6, &vertices, Layer::Glyph(-1));
        }
        graphics.frame.commands.append(&mut menu);
        Ok(())
    }
}

fn begin(
    graphics: &mut Graphics,
    mut device: Device,
    paused: bool,
) -> (Device, Vec<super::Command>) {
    device.viewport = [0, 0, 640, 480];
    device.target = 0;
    for (id, value) in [
        (64, 0),
        (143, 0),
        (59, 1),
        (60, 1),
        (147, 0),
        (62, 0x302),
        (63, 0x303),
        (74, 0x8006),
    ] {
        device.render[id] = value;
    }
    for (id, value) in [(16, 6), (18, 2), (19, 0), (12, 4), (14, 2), (15, 0)] {
        device.stage[0][id] = value;
    }
    // Keep pause UI above the held scene; gameplay gauges are not part of
    // the authored shot. Native drawing and its queue flush have finished.
    let ui = graphics
        .frame
        .commands
        .iter()
        .position(|c| matches!(c, super::Command::Draw(d) if d.queue_slot.is_some()))
        .unwrap_or(graphics.frame.commands.len());
    let mut menu = graphics.frame.commands.split_off(ui);
    if !paused {
        menu.retain(|c| !matches!(c, super::Command::Draw(d) if d.queue_slot.is_some()));
    }
    (device, menu)
}

pub(crate) fn tenchu2(
    graphics: &mut Graphics,
    device: Device,
    frame: &tenchu_core::tenchu2::story::PresentationFrame,
    paused: bool,
) {
    let (mut device, mut menu) = begin(graphics, device, paused);
    for overlay in frame.overlays.iter().rev() {
        let [r, g, b] = overlay.rgb.map(|v| v.clamp(0, 255) as u32);
        device.render[74] = if overlay.subtract { 0x800b } else { 0x8006 };
        rectangle(
            graphics,
            &mut device,
            [0., 0., 640., 480.],
            0xff000000 | (r << 16) | (g << 8) | b,
            true,
            false,
        );
    }
    device.render[74] = 0x8006;
    let edge = 104. + f32::from(frame.letterbox_offset);
    for centre in [-edge, edge] {
        let y = (120. + centre) * 2.;
        rectangle(
            graphics,
            &mut device,
            [0., y - 32., 640., y + 32.],
            0xff000000,
            false,
            true,
        );
    }
    graphics.frame.commands.append(&mut menu);
}

fn rectangle(
    graphics: &mut Graphics,
    device: &mut Device,
    [l, t, r, b]: [f32; 4],
    color: u32,
    additive: bool,
    bar: bool,
) {
    let vertices: [ColorVertex; 4] = std::array::from_fn(|i| ColorVertex {
        position: [[l, r][i % 2], [t, b][i / 2], 0., 1.],
        color,
    });
    device.shader = 0x44;
    device.textures[0] = 0;
    device.render[63] = if additive { 1 } else { 0x303 };
    device.stage[0][16] = 3;
    device.stage[0][12] = 3;
    graphics
        .frame
        .inline(device, 6, &vertices, Layer::Hud(-1, bar, EffectLayer::None));
    device.render[63] = 0x303;
    device.stage[0][16] = 6;
    device.stage[0][12] = 4;
}
