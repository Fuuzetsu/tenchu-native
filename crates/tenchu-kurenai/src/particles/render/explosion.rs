use super::{Blend, Draw, Primitive, Texture, quad, vertices};
use crate::particles::{Blast, Explosion, explosion::Spark};
use glam::{Vec3, Vec4};

fn transposed(points: [Vec4; 4], uv: [f32; 2], width: f32, color: [u8; 4]) -> Primitive {
    let mut quad = vertices(points, uv, [width; 2], color);
    let b = quad[1].uv;
    quad[1].uv = quad[2].uv;
    quad[2].uv = b;
    Primitive::Quad(quad)
}
impl Draw<'_> {
    pub(super) fn explosion(&mut self, task: &Explosion) {
        let page = Texture::Page(5);
        for line in task.lines.iter().filter(|p| p.draw) {
            let Some(points) = self.blast_quad(line.position) else {
                continue;
            };
            let green = if task.layer == Blast::Lines { 146 } else { 67 };
            let points = points.map(|p| p.with_w(1.));
            let primitive = quad(
                points,
                [128.5, 31.5],
                [31., -31.],
                [214, green, 8, line.alpha],
            );
            (self.emit)(page, Blend::Alpha, primitive);
        }
        for p in task.particles.iter().filter(|p| p.draw) {
            if let Some((blend, primitive)) = self.blast_particle(task.layer, p) {
                (self.emit)(page, blend, primitive);
            }
        }
    }

    fn blast_quad(&self, p: [Vec3; 4]) -> Option<[Vec4; 4]> {
        let [a, b, c, d] = p.map(|x| self.project(x));
        Some([a?, b?, c?, d?])
    }

    fn blast_particle(&self, layer: Blast, p: &Spark) -> Option<(Blend, Primitive)> {
        if matches!(
            layer,
            Blast::Reflection | Blast::Wave | Blast::Ground | Blast::Shadow
        ) {
            let center = p.position - Vec3::Y * if layer == Blast::Wave { 3. } else { 1. };
            let x = Vec3::X * p.size;
            let z = Vec3::Z * p.size;
            let points = self.blast_quad([center + x, center + z, center - z, center - x])?;
            return Some(match layer {
                Blast::Wave => (Blend::Add, quad(points, [128., 32.], [32.; 2], p.color)),
                Blast::Reflection => (Blend::Add, quad(points, [128., 64.], [64.; 2], p.color)),
                Blast::Shadow => (
                    Blend::Subtract,
                    quad(points, [224., 64.], [32.; 2], p.color),
                ),
                _ => (
                    Blend::Add,
                    transposed(points.map(|q| q.with_w(1.)), [192.5; 2], 63., p.color),
                ),
            });
        }
        let projected = self.project(p.position)?;
        let extent = (self.view.focal_length * (p.size * projected.w) * 16.) as i32;
        let x = Vec4::X * (extent as f32 / 16.);
        let y = Vec4::Y * ((extent >> 1) as f32 / 16.);
        let center = projected.with_w(1.);
        if layer == Blast::Flare {
            let points = [
                center - x - y,
                center + x - y,
                center - x + y,
                center + x + y,
            ];
            return Some((Blend::Add, quad(points, [128.5, 64.5], [63.; 2], p.color)));
        }
        let points = [center + x, center + y, center - y, center - x];
        if layer == Blast::Smoke {
            if extent > 8192 {
                return None;
            }
            let uv = [f32::from(p.picture) * 32. + 0.5, 224.5];
            let mut color = p.color;
            color[3] >>= 1;
            Some((Blend::Alpha, transposed(points, uv, 31., color)))
        } else {
            let uv = [p.picture % 2, p.picture / 2].map(|n| f32::from(n) * 64. + 128.5);
            Some((Blend::Add, transposed(points, uv, 63., p.color)))
        }
    }
}
