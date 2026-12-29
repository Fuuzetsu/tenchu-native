//! LensFlareDraw and the scheduled particle lists emitted by menu tasks.
use super::{Blend, Draw, Primitive, Projection, Texture, Vec3, Vec4, quad};
use crate::{math::normalized, particles::Particle};
use tenchu_assets::kurenai::menu::Art;

pub(crate) enum Layer<'a> {
    Sun(Vec3, f32),
    Samples(u16, Vec3, &'a [Particle]),
}

pub(crate) fn draw(
    art: &Art,
    view: Projection,
    layers: &[Layer],
    mut emit: impl FnMut(usize, Blend, Primitive),
) {
    let mut draw = Draw {
        view,
        emit: &mut |texture, blend, mut primitive| {
            let Texture::Page(page) = texture else { return };
            let page = art.page(page);
            if art.screen == tenchu_assets::kurenai::menu::Screen::Options
                && let Primitive::Quad(vertices) = &mut primitive
            {
                // tnDispPolyGT4_Norm_Rot2 uses normalized ST over a 256-unit
                // sheet, even for the 64x64 texture on page 28.
                let size = art.pages[page].size;
                for vertex in vertices {
                    vertex.uv = std::array::from_fn(|i| vertex.uv[i] * (size[i] as f32 / 256.));
                }
            }
            emit(page, blend, primitive)
        },
    };
    for layer in layers {
        match *layer {
            Layer::Sun(position, alpha) => draw.sun(art, position, alpha),
            Layer::Samples(kind, origin, samples) => {
                let recipe = &art.effects[usize::from(kind)];
                let texture = Texture::Page(usize::from(recipe.environment));
                draw.batch(kind, origin, samples, recipe, texture);
            }
        }
    }
}

impl Draw<'_> {
    fn sun(&mut self, art: &Art, position: Vec3, alpha: f32) {
        let eye = self.view.eye;
        let center = eye + normalized(self.view.target - eye) * 100.;
        let direction = normalized(center - position);
        let origin = center + direction * -450.;
        for f in &art.flares {
            let Some(point) = self.project(origin + direction * f.distance) else {
                continue;
            };
            let xy = Vec4::new(point.x, point.y, 0xffc00 as f32, 1.);
            let x = Vec4::X * f.radius;
            let y = Vec4::Y * (f.radius * 0.5);
            let [u, v, end_u, end_v] = f.uv;
            let mut color = f.color;
            color[3] = (f32::from(color[3]) * (alpha * f.scale)) as u8;
            let blend = if f.subtract {
                Blend::Subtract
            } else {
                Blend::Add
            };
            let shape = quad(
                [xy - x - y, xy + x - y, xy - x + y, xy + x + y],
                [u, v],
                [end_u - u, end_v - v],
                color,
            );
            (self.emit)(Texture::Page(4), blend, shape);
        }
    }
}
