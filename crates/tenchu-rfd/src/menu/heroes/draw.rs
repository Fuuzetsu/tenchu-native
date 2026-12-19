use super::*;
use crate::{
    effects::{screen::Tile, tag},
    graphics::{packet::Sprite, queue::Blend},
};

impl Flame {
    pub(super) fn for_hero(hero: usize, japanese: bool) -> Self {
        let (x, y, z, width, particles) = if japanese {
            [
                (-13.899725, -130.09927, -166.59427, 9.420902, 205),
                (14.999948, -129.69951, -162.69699, 9.99886, 205),
                (0.99996, -132.59898, -161.19707, 9.954864, 200),
            ][hero]
        } else {
            [
                (-18.249_82, -127.59951, -147.49823, 20.611055, 300),
                (19.149961, -127.59951, -146.4993, 14.839509, 260),
                (1.79996, -131.1993, -146.19937, 15.129906, 240),
            ][hero]
        };
        Self {
            origin: [x, y, z, 1.],
            width,
            particles,
            haze: if japanese { 15 } else { 20 },
        }
    }
}

fn tile([u, v, right, bottom, x, y, texture, depth]: [i16; 8]) -> Sprite {
    let mut sprite = Sprite {
        texture: texture.into(),
        flags: 0x40,
        ..Default::default()
    };
    sprite.region([u, v, right, bottom].map(|x| x * 16 + 8));
    let x = (i32::from(x) + 1728) << 4;
    let y = (i32::from(y) / 2 + 1936) << 4;
    let depth = i32::from(depth as u16) << 4;
    sprite.corners = [
        [x, y, depth, 0],
        [
            x + (i32::from(right - u) + 1) * 16,
            y + (i32::from(bottom - v) + 1) * 8,
            depth,
            0,
        ],
    ];
    sprite
}

fn region([[u, v, w, h, tex], dest]: [[i16; 5]; 2]) -> Sprite {
    let [x, y, width, height, depth] = dest.map(i32::from);
    let mut sprite = Sprite {
        texture: tex.into(),
        flags: 0x40,
        ..Default::default()
    };
    sprite.region([u, v, u + w - 1, v + h - 1].map(|x| x * 16 + 8));
    sprite.corners = [
        [(x + 1728) << 4, (y / 2 + 1936) << 4, depth << 4, 0],
        [
            ((x + width + 1727) << 4) + 8,
            (((y + height) / 2 + 1936) << 4) + 8,
            depth << 4,
            0,
        ],
    ];
    sprite
}

pub(super) struct Shadow {
    odd: bool,
    scale: [f32; 2],
    target: [f32; 2],
}
impl Default for Shadow {
    fn default() -> Self {
        Self {
            odd: false,
            scale: [1.; 2],
            target: [1.; 2],
        }
    }
}

impl<S: ReadAt> Tick<'_, '_, S> {
    pub(super) fn shadow(&mut self, state: &mut Shadow) -> Result<()> {
        let art = &self.host.files.hud.characters;
        for side in 0..2 {
            if state.odd {
                state.target[side] = (self.host.rng.unit() - 0.5) * 0.1 + 1.;
                state.scale[side] += (state.target[side] - state.scale[side]) / 2.;
            } else {
                state.scale[side] = state.target[side];
            }
        }
        state.odd = !state.odd;
        if self.menu.visible & SHADOW == 0 || self.menu.cursor == 1 {
            return Ok(());
        }
        let side = self.menu.cursor / 2;
        let [center, bottom, w, h] = art.sizes[side];
        let w = (w as f32 * state.scale[side]) as i32;
        let h = (h as f32 * state.scale[side]) as i32;
        let bounds = [center - w / 2, bottom - h, w, h, 0xff5].map(|x| x as i16);
        let sprite = region([art.shadows[side], bounds]);
        let vertices = std::array::from_fn(|i| {
            let (a, b) = (i % 2, i / 2);
            let x = (sprite.corners[a][0] >> 4) as f32 - 1728.;
            let y = ((sprite.corners[b][1] >> 4) as f32 - 1936.) * 2.;
            let z = sprite.corners[0][2] as f32 / 65535.;
            let uv = [sprite.uv[a][0], sprite.uv[b][1]].map(|x| f32::from(x) / 4096.);
            Tile {
                position: [x, y, z, 1.],
                color: 0xd0766b67,
                uv,
            }
        });
        let frame: Frame = self.ram.read(self.input.effects)?;
        frame.primary(self.ram, |view| {
            view.ortho_texture(tag::QUAD_SUB, sprite.texture as u32, vertices)
        })
    }

    pub(super) fn labels(&mut self) -> Result<()> {
        let art = &self.host.files.hud.characters;
        let mut labels = art.tiles.map(tile);
        if self.input.region == 0 {
            labels[1..4].copy_from_slice(&art.names.map(tile));
        }
        labels[0] = region(art.heading);
        labels[6] = region(art.glow);
        let projection: Matrix = self.ram.read(self.input.view)?;
        self.ram
            .write(self.input.projection, bytes_of(&projection))?;
        // projectHomogeneous uses a row of ones for w, independent of the point.
        let [a, b, c, d] = projection[2];
        let [x, y, z, w] = art.anchor;
        let [e, f, g, h] = projection[3];
        let depth = ((a * x + b * y + c * z + d * w) * (1. / (e + f + g + h))) as i32;
        labels[0].corners[0][2] = depth;
        labels[6].corners[0][2] = depth;
        let q = &mut self.host.graphics.queue;
        q.blend = Blend::Translucent;
        for (i, s) in labels.iter_mut().enumerate().rev() {
            if i == 3 && self.menu.layout != 1 {
                continue;
            }
            s.rgba = if i == ORDER[self.menu.cursor] + 1 {
                art.selected[i]
            } else {
                art.colors[i]
            };
            q.select(s.texture as u32)?;
            q.sprite(s);
        }
        Ok(())
    }
}
