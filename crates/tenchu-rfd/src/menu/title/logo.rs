//! Independently scheduled layers of the Japanese title. Start advances
//! existing glyphs to their final positions and starts any missing layers.
use super::draw::{alpha, submit};
use super::*;
use crate::{
    audio::Audio,
    graphics::{
        packet::{SMOOTH, TexturedPacket, fixed},
        queue::{Blend, Queue},
    },
};
use tenchu_assets::darkness::hud::SpriteLayout;
type Art = [SpriteLayout; 33];

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Part {
    Background,
    Flash,
    Glyph,
    Lettering,
    Shadow,
    Prompt,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Layer {
    menu: u32,
    choice: u32,
    phase: u32,
    alpha: f32,
    brightness: f32,
    offset: f32,
    index: i16,
    delay: i16,
    display: i8,
    brightening: i8,
    unused: i16,
    sprites: [Sprite; 2],
}

impl<S: ReadAt> Tick<'_, '_, S> {
    pub(super) fn spawn(&mut self, part: Part, index: i16) -> Result<()> {
        let (label, priority) = match part {
            Part::Background => (*b"TBac", 29950),
            Part::Flash => (*b"TFls", 29960),
            Part::Glyph if index < 3 => (*b"TMoj", 29979 - index),
            Part::Glyph => (*b"TKuj", 29960),
            Part::Lettering | Part::Shadow => (*b"TEij", 29970),
            Part::Prompt => (*b"TSta", 29990),
        };
        let layer = Layer {
            menu: self.task,
            choice: self.menu.choice,
            index,
            display: if index > 2 { 3 } else { 0 },
            ..Layer::zeroed()
        };
        self.host.tasks.display(
            self.ram,
            &mut self.host.pool,
            label,
            priority,
            [self.input.layers[part as usize], 0],
            &layer,
        )
    }
}

fn shift(sprite: &mut Sprite, dx: i32) {
    for p in &mut sprite.corners {
        p[0] += dx;
    }
}
fn reveal(sprite: &mut Sprite, amount: f32) {
    let width = (sprite.width as f32 * amount) as i32;
    sprite.corners[1][0] = sprite.corners[0][0] + width;
    sprite.uv[1][0] = sprite.uv[0][0].wrapping_add(width as i16);
}
impl Layer {
    fn background(&mut self, art: &Art, display: i8) {
        if self.phase == 0 {
            self.sprites = [Sprite::from_layout(&art[0]), Sprite::from_layout(&art[1])];
            self.alpha = 1.;
            self.brightness = 1.;
            self.offset = 0.;
            self.phase = 1;
        }
        match self.phase {
            1 => {
                if display == 3 && self.display != display {
                    self.phase = 2;
                }
                self.display = display;
            }
            2 => {
                self.brightness -= 0.04;
                if self.brightness < 0. {
                    self.brightness = 0.;
                    self.alpha = 0.;
                    self.phase = 3;
                }
            }
            3 => {
                self.brightness += 0.04;
                if self.brightness > 1. {
                    self.brightness = 1.;
                    self.phase = 4;
                }
            }
            _ => {}
        }
    }
    fn flash(&mut self, art: &Art, audio: &mut Audio) -> bool {
        if self.phase == 0 {
            self.sprites = [Sprite::from_layout(&art[2]), Sprite::from_layout(&art[3])];
            self.alpha = 0.5;
            self.offset = 0.;
            audio.stereo(46, Some(2), false, [0x3fff; 2]);
            self.phase = 1;
        }
        if self.phase == 1 {
            reveal(&mut self.sprites[0], self.offset);
            self.offset += 0.13;
            if self.offset > 1. {
                self.offset = 1.;
                self.sprites[0] = Sprite::from_layout(&art[2]);
            }
            shift(&mut self.sprites[1], 84 << 4);
            if self.sprites[1].corners[0][0] > (1728 + 640) << 4 {
                self.phase = 2;
            }
        } else {
            self.alpha -= 0.03;
            if self.alpha < 0. {
                self.alpha = 0.;
                return false;
            }
        }
        true
    }
    fn glyph(&mut self, art: &Art, display: i8, returning: bool, audio: &mut Audio) {
        let src = &art[4 + self.index as usize];
        let s = &mut self.sprites[0];
        let span = match self.index {
            0 => 64.,
            1 => 87.,
            _ => 0.,
        };
        if display == 3 && self.display != display && self.index <= 2 {
            *s = Sprite::from_layout(src);
            shift(s, -fixed(span));
            self.alpha = 1.;
            self.brightness = 0.9;
            self.phase = 20;
        }
        self.display = display;
        if self.phase == 0 {
            self.alpha = 0.1;
            self.brightness = 0.9;
            if !returning {
                let cue = match self.index {
                    0..=2 => Some((63, self.index as u16 + 2)),
                    11 => Some((47, 2)),
                    i if i & 1 != 0 => Some((52, 2)),
                    _ => None,
                };
                if let Some((sound, channel)) = cue {
                    audio.stereo(sound, Some(channel), false, [0x3fff; 2]);
                }
            }
            self.phase = 1;
        }
        match self.phase {
            1 => {
                let (padding, rate) = if self.index > 2 {
                    (0.5, 0.19)
                } else {
                    (1.3, 0.1125)
                };
                *s = Sprite::from_layout(src);
                for (axis, size) in [s.width, s.height].into_iter().enumerate() {
                    let pad = ((1. - self.alpha) * padding * size as f32) as i32;
                    s.corners[0][axis] -= pad;
                    s.corners[1][axis] += pad;
                }
                self.alpha += rate;
                if self.alpha > 1. {
                    self.alpha = 1.;
                    *s = Sprite::from_layout(src);
                    self.phase = match self.index {
                        0 | 1 => 2,
                        2 => 10,
                        _ => 20,
                    };
                }
            }
            2 if display != 0 => {
                self.offset = 0.;
                self.phase = 3;
            }
            3 => {
                *s = Sprite::from_layout(src);
                let before = self.offset;
                self.offset += span / 11.;
                let x = if self.offset >= span {
                    self.phase = 10;
                    span
                } else {
                    before
                };
                shift(s, -fixed(x));
            }
            10 | 11 => {
                if self.phase == 10 {
                    if self.index == 2 {
                        audio.stereo(39, Some(5), false, [0x3fff; 2]);
                    }
                    self.brightness = 1.8;
                    self.phase = 11;
                }
                self.brightness -= 0.05;
                if self.brightness < 0.9 {
                    self.brightness = 0.9;
                    self.phase = 20;
                }
            }
            _ => {}
        }
    }
    fn lettering(&mut self, art: &Art, display: i8, shadow: bool) {
        let snap = display == 3 && self.display != display;
        let index = if shadow { 32 } else { 17 };
        if self.phase == 0 || snap {
            self.sprites = [
                Sprite::from_layout(&art[if shadow { 32 } else { 16 }]),
                Sprite::from_layout(&art[index]),
            ];
            self.alpha = if snap { 1. } else { 0. };
            self.brightness = if snap || shadow { 0. } else { 1. };
            self.phase = if snap { 4 } else { 1 };
        }
        self.display = display;
        match self.phase {
            1 => {
                if shadow {
                    self.brightness += 0.08;
                } else {
                    reveal(&mut self.sprites[1], self.alpha);
                }
                self.alpha += 0.08;
                if self.alpha > 1. {
                    self.alpha = 1.;
                    self.brightness = 1.;
                    self.sprites[1] = Sprite::from_layout(&art[index]);
                    self.delay = 30;
                    self.phase = 2;
                }
            }
            2 => {
                self.delay -= 1;
                if self.delay <= 0 {
                    self.phase = 3;
                }
            }
            3 => {
                self.brightness -= 0.03;
                if self.brightness < 0. {
                    self.brightness = 0.;
                    self.phase = 4;
                }
            }
            _ => {}
        }
    }
    fn prompt(&mut self, art: &Art, display: i8) -> bool {
        if display == 3 && self.display != display {
            self.alpha = 1.2;
            self.brightness = 1.;
            self.phase = 3;
        }
        self.display = display;
        match self.phase {
            0 => {
                self.sprites[0] = Sprite::from_layout(&art[18]);
                self.alpha = 0.;
                self.brightness = 1.;
                self.phase = 1;
            }
            1 => {
                self.alpha += 0.015;
                if self.alpha > 0.6 {
                    self.alpha = 0.6;
                    self.brightening = 0;
                    self.phase = 2;
                }
            }
            2 if self.brightening != 0 => {
                self.brightness += 0.03;
                if self.brightness > 1. {
                    self.brightness = 1.;
                    self.brightening = 0;
                }
            }
            2 => {
                self.brightness -= 0.12;
                if self.brightness < 0. {
                    self.brightness = 0.;
                    self.brightening = 1;
                }
            }
            3 => {
                self.alpha -= 0.03;
                return self.alpha >= 0.;
            }
            _ => {}
        }
        true
    }
    fn draw(&mut self, q: &mut Queue, part: Part, display: i8) -> Result<()> {
        q.blend = Blend::Translucent;
        let level = (self.brightness * 128.) as u32;
        let color = level * 0x010101;
        let [a, b] = &mut self.sprites;
        match part {
            Part::Background => {
                let mut quad = TexturedPacket::rectangle(
                    [1728 << 4, 1936 << 4, 2368 << 4, 2160 << 4],
                    [0; 4],
                    0xfff000,
                    color | 0x80000000,
                );
                quad.flags = SMOOTH;
                quad.coordinates([0., self.offset, 0.625, self.offset + 0.875]);
                q.select(if display < 3 { 23 } else { 24 })?;
                q.textured(&quad, true);
                a.rgba = 0x80000000 | color;
                b.rgba = alpha(self.alpha) | color;
            }
            Part::Flash => a.rgba = alpha(self.alpha) | 0x808080,
            Part::Lettering | Part::Shadow => {
                a.rgba = alpha(self.alpha) | 0x808080;
                b.rgba = alpha(self.brightness) | if part == Part::Shadow { 0 } else { 0x808080 };
            }
            Part::Glyph => a.rgba = alpha(self.alpha) | color,
            Part::Prompt => a.rgba = alpha(self.alpha) | (color & 0xffff00) | 96,
        }
        submit(q, a)?;
        if part == Part::Flash {
            q.blend = Blend::Additive;
        }
        if !matches!(part, Part::Glyph | Part::Prompt) {
            submit(q, b)?;
        }
        Ok(())
    }
}

pub(super) fn step<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    [task, id, alternate, returning]: [u32; 4],
) -> Result<u32> {
    let part = match id {
        0 => Part::Background,
        1 => Part::Flash,
        2 => Part::Glyph,
        3 => Part::Lettering,
        4 => Part::Shadow,
        5 => Part::Prompt,
        _ => unreachable!(),
    };
    let mut layer: Layer = ram.read(task + 32)?;
    let update = op == op::TickLogo;
    if update && ram.read::<u32>(layer.choice)? != 0 {
        Tasks::destroy(ram, task)?;
        return Ok(0);
    }
    let menu: Title = ram.read(layer.menu + 32)?;
    let display = menu.display;
    if update
        && match part {
            Part::Background => false,
            Part::Flash => display != 0,
            _ => display < 0,
        }
    {
        Tasks::destroy(ram, task)?;
        return Ok(0);
    }
    if menu.hidden != 0 {
        return Ok(0);
    }
    if update {
        if layer.phase == 0 {
            ram.write(task + 4, bytes_of(&alternate))?;
        }
        let art = &host.files.hud.title.japanese;
        match part {
            Part::Background => layer.background(art, display),
            Part::Glyph => layer.glyph(art, display, returning != 0, &mut host.audio),
            Part::Lettering | Part::Shadow => layer.lettering(art, display, part == Part::Shadow),
            Part::Flash if layer.flash(art, &mut host.audio) => {}
            Part::Prompt if layer.prompt(art, display) => {}
            _ => {
                Tasks::destroy(ram, task)?;
                return Ok(0);
            }
        }
    }
    layer.draw(&mut host.graphics.queue, part, display)?;
    if update && part == Part::Background {
        layer.offset -= 0.0005;
        if layer.offset <= 0. {
            layer.offset += 1.;
        }
    }
    ram.write(task + 32, bytes_of(&layer))?;
    Ok(0)
}
