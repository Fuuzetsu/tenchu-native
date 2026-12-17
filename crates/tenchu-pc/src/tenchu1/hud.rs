use super::HudArt;
use crate::{
    render_effects::{self, Surface},
    visuals::models::Material,
};
use std::borrow::Cow;
use tenchu_core::{game::Game, hud::Sprite};

pub struct Hud {
    style: HudArt,
    materials: Vec<Material>,
    bindings: Vec<u32>,
}

impl Hud {
    pub fn configured(style: HudArt) -> Option<Self> {
        #[cfg(target_arch = "wasm32")]
        {
            let _ = style;
            None
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            super::discs::hud(style).map(|source| Self::new(style, &source))
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn new(style: HudArt, source: &tenchu_assets::tenchu1::Hud) -> Self {
        use crate::visuals::{catalog::Region, pixels::Image};
        use std::sync::Arc;
        let indices: &[_] = if style == HudArt::Rittai {
            &[20, 38, 39, 39, 6, 7, 19]
        } else {
            &[46, 47, 48, 49]
        };
        let materials = indices
            .iter()
            .map(|&index| {
                let image = source.images[index];
                let region = Region {
                    page: image.page,
                    palette: image.palette,
                    rect: [
                        u16::from(image.uv[0]),
                        u16::from(image.uv[1]),
                        image.size[0],
                        image.size[1],
                    ],
                };
                let rgba = region.original_pixels(&source.vram);
                Material {
                    id: format!(
                        "t1-hud/{}",
                        crate::visuals::catalog::image_id(image.size, &rgba)
                    ),
                    region: None,
                    image: Arc::new(Image {
                        size: image.size.map(u32::from),
                        rgba,
                    }),
                    animation: None,
                }
            })
            .collect::<Vec<_>>();
        Self {
            bindings: vec![0; materials.len()],
            materials,
            style,
        }
    }

    pub fn bind(&mut self, mut bind: impl FnMut(&Material) -> u32) {
        for (id, material) in self.bindings.iter_mut().zip(&self.materials) {
            *id = bind(material);
        }
    }

    pub fn number<'a>(&self, game: &Game, sprite: &'a Sprite) -> Option<Cow<'a, Sprite>> {
        if self.style == HudArt::Rittai && crate::fonts::digit(game, sprite).is_some() {
            let index = game
                .hud
                .sprites
                .iter()
                .position(|s| std::ptr::eq(s, sprite))?;
            if let Some(next) = game.hud.sprites[index + 1..]
                .iter()
                .find(|s| crate::fonts::digit(game, s).is_none())
            {
                if [16, 18]
                    .iter()
                    .any(|&i| next.image == game.mission.images[i])
                {
                    return None;
                }
                if next.image == game.mission.images[46] {
                    let mut moved = sprite.clone();
                    moved.xy[0] += 80;
                    return Some(Cow::Owned(moved));
                }
            }
        }
        Some(Cow::Borrowed(sprite))
    }

    pub(crate) fn replace(
        &self,
        surfaces: &mut Vec<Surface>,
        game: &Game,
        sprite: &Sprite,
    ) -> bool {
        if let Some(index) = (46..50).position(|i| sprite.image == game.mission.images[i]) {
            let mut xy = sprite.xy.map(f32::from);
            if self.style == HudArt::Rittai {
                xy = [-54.0, 100.0];
            }
            let size = self.materials[index].image.size.map(|n| n as f32);
            let size: [f32; 2] =
                std::array::from_fn(|i| size[i] * f32::from(sprite.scale[i]) / 4096.0);
            surfaces.push(self.image(
                index,
                [
                    xy[0] - size[0] / 2.0,
                    xy[1] - size[1] / 2.0,
                    size[0],
                    size[1],
                ],
                [0.0, 0.0, 1.0, 1.0],
                sprite.color.map(|v| f32::from(v) / 128.0),
                sprite.blend,
                f32::from(sprite.depth),
            ));
            return true;
        }
        if self.style != HudArt::Rittai {
            return false;
        }
        if sprite.image == game.mission.images[16] {
            self.life(
                surfaces,
                [-120.0, 100.0],
                game.player().health,
                game.player().max_health,
                false,
                game.clock,
            );
            return true;
        }
        if sprite.image == game.mission.images[18] {
            let slot = ((sprite.xy[0] + 140) / 60) as usize;
            if let Some(bar) = game.hud.bars.get(slot) {
                self.life(
                    surfaces,
                    [slot as f32 * 60.0 - 120.0, -90.0],
                    bar.health,
                    bar.maximum,
                    true,
                    game.clock,
                );
            }
            return true;
        }
        [17, 19].iter().any(|&i| {
            let original = game.mission.images[i];
            sprite.image.page == original.page
                && sprite.image.palette == original.palette
                && sprite.image.uv == original.uv
                && sprite.image.size[0] == original.size[0]
        })
    }

    fn life(
        &self,
        surfaces: &mut Vec<Surface>,
        xy: [f32; 2],
        health: i16,
        maximum: i16,
        enemy: bool,
        clock: i32,
    ) {
        let (image, offset, width, height, number) = if enemy {
            (5, [-27.0, -3.0], 54, 6.0, [25.0, -8.0])
        } else {
            (4, [-27.0, 2.0], 58, 4.0, [28.0, -2.0])
        };
        let size = self.materials[image].image.size.map(|v| v as f32);
        surfaces.push(self.image(
            image,
            [
                xy[0] - size[0] / 2.0,
                xy[1] - size[1] / 2.0,
                size[0],
                size[1],
            ],
            [0.0, 0.0, 1.0, 1.0],
            [1.0; 3],
            0,
            1.0,
        ));
        let filled = if health <= maximum / 7 && clock & 1 != 0 {
            0
        } else {
            width * i32::from(health.max(0)) / i32::from(maximum.max(1))
        };
        let x = xy[0] + offset[0];
        let y = xy[1] + offset[1];
        surfaces.push(Surface {
            depth: 0.0,
            blend: 0,
            vertices: render_effects::quad(
                [
                    [x + filled as f32, y, 0.0],
                    [x + width as f32, y, 0.0],
                    [x + filled as f32, y + height, 0.0],
                    [x + width as f32, y + height, 0.0],
                ],
                [[24.0 / 255.0, 20.0 / 255.0, 16.0 / 255.0]; 4],
                None,
                0,
            ),
        });
        let mut n = i32::from(health.max(0));
        let mut x = xy[0] + number[0] - 2.0;
        loop {
            surfaces.push(self.image(
                6,
                [x, xy[1] + number[1] - 2.0, 4.0, 5.0],
                [(n % 10) as f32 / 10.0, 0.0, 0.1, 1.0],
                [1.0; 3],
                0,
                0.0,
            ));
            n /= 10;
            if n == 0 {
                break;
            }
            x -= 6.0;
        }
    }

    fn image(
        &self,
        index: usize,
        rect: [f32; 4],
        uv: [f32; 4],
        color: [f32; 3],
        blend: u8,
        depth: f32,
    ) -> Surface {
        let [x, y, w, h] = rect;
        let z = depth * 0.000001;
        let mut vertices = render_effects::quad(
            [[x, y, z], [x + w, y, z], [x, y + h, z], [x + w, y + h, z]],
            [color; 4],
            None,
            blend,
        );
        for (vertex, corner) in vertices.iter_mut().zip([0, 1, 2, 1, 3, 2]) {
            vertex.flags |= crate::render_mesh::TEXTURED;
            vertex.material = self.bindings[index];
            vertex.uv = [
                uv[0] + (corner & 1) as f32 * uv[2] - 0.5,
                uv[1] + (corner >> 1) as f32 * uv[3] - 0.5,
            ];
        }
        Surface {
            depth,
            blend,
            vertices,
        }
    }
}
