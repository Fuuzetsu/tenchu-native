//! The screen copy happens before camouflage and the two history draws.
//! The HUD is submitted after both and never enters the accumulated image.
use super::{Command, Device, Graphics, Layer};
use crate::{effects::screen::Tile, host::Memory};
use bytemuck::bytes_of;
use tenchu_assets::Result;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct History {
    screen: u32,
    previous: u32,
    size: [f32; 2],
    alpha: Option<u8>,
    inverted: bool,
}

impl Graphics {
    pub(super) fn init_targets(&mut self, ram: &mut Memory<'_>) -> Result<u32> {
        let screen = self.empty_texture(ram, [1280, 480], 0x12)?;
        let previous = self.empty_texture(ram, [640, 480], 0x12)?;
        self.history = History {
            screen: Device::texture(ram, screen)?,
            previous: Device::texture(ram, previous)?,
            size: [1280., 480.],
            ..History::default()
        };
        Ok(screen)
    }

    pub(super) fn capture_size(&mut self, width: f32, height: f32) {
        self.history.size = [width, height];
        self.capture = Some((self.history.screen, [width / 1280., height / 480.]));
    }

    pub(super) fn capture_screen(&mut self, demo: u32, frame: i32, full: bool) {
        if demo & 1 == 0 && !(frame > 0 && full) {
            self.frame.commands.push(Command::Copy {
                source: 0,
                target: self.history.screen,
            });
        }
    }

    pub(super) fn frame_settings(
        &mut self,
        ram: &Memory<'_>,
        effects: u32,
        blend: u32,
        ramps: [u32; 2],
    ) -> Result<()> {
        let inverted = effects & 0x308 != 0;
        if self.history.inverted != inverted {
            self.frame.gamma = Some(Box::new(ram.read(ramps[usize::from(inverted)])?));
            self.history.inverted = inverted;
        }
        if effects & 1 != 0 {
            if self.history.alpha.is_none() {
                self.frame.commands.push(Command::Clear {
                    target: self.history.previous,
                    flags: 0xf0,
                    color: 0,
                    depth: 1.,
                });
            }
            self.history.alpha = Some(128u8.wrapping_sub((blend >> 2) as u8));
        } else {
            self.history.alpha = None;
        }
        Ok(())
    }

    pub(super) fn blend_history(&mut self, ram: &mut Memory<'_>, address: u32) -> Result<()> {
        let Some(alpha) = self.history.alpha else {
            return Ok(());
        };
        let mut device: Device = ram.read(address)?;
        let strip = |[width, height]: [f32; 2]| -> [Tile; 4] {
            std::array::from_fn(|i| Tile {
                position: [
                    if i & 1 != 0 { 640. } else { 0. },
                    if i & 2 != 0 { 480. } else { 0. },
                    0.,
                    1.,
                ],
                color: (u32::from(alpha) << 24) | 0xffffff,
                uv: [
                    if i & 1 != 0 { width } else { 0. },
                    if i & 2 != 0 { height } else { 0. },
                ],
            })
        };
        device.stage[0][..2].fill(3);
        device.target = self.history.previous;
        device.render[102] = 0;
        device.render[147] = 0x901;
        device.render[143] = 0;
        device.render[64] = 0;
        device.textures[0] = self.history.screen;
        device.shader = 0x144;
        device.stage[0][16] = 3;
        device.render[59] = 1;
        device.render[62] = 0x302;
        device.render[63] = 0x303;
        self.frame
            .inline(&device, 6, &strip(self.history.size), Layer::World);

        device.stage[0][16] = 5;
        device.target = 0;
        device.textures[0] = self.history.previous;
        device.render[59] = 0;
        // Tag only the final composite. Keep the screen copy and history
        // update intact when the renderer hides a stealth kill's trails.
        let start = self.frame.commands.len();
        self.frame
            .inline(&device, 6, &strip([640., 480.]), Layer::World);
        self.frame.tag(start, super::EffectLayer::FrameHistory);
        device.textures[0] = 0;
        device.stage[0][..2].fill(1);
        ram.write(address, bytes_of(&device))
    }
}
