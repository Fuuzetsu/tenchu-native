use super::*;
use crate::render_mesh;
use glam::Vec2;

pub(super) struct Flow {
    triangle: [Vertex; 3],
    velocity: Vec3,
}

impl Surfaces {
    /// Scroll velocity is in VRAM words/tick horizontally, texels/tick vertically.
    pub(crate) fn add_water_flow(
        &mut self,
        original: &[Vertex],
        rect: [u16; 4],
        velocity: [f32; 2],
    ) {
        for t in original
            .chunks_exact(3)
            .filter(|t| t[0].flags & render_mesh::TEXTURED != 0 && t[0].page < 256)
        {
            let pixels = (4 >> ((t[0].page >> 7) & 3)).max(1) as f32;
            let origin = Vec2::new(
                ((t[0].page & 15) * 64) as f32,
                (((t[0].page >> 4) & 1) * 256) as f32,
            );
            if !t.iter().all(|v| {
                let uv = Vec2::from(v.uv) / Vec2::new(pixels, 1.0) + origin;
                uv.x >= f32::from(rect[0])
                    && uv.x < f32::from(rect[0] + rect[2])
                    && uv.y >= f32::from(rect[1])
                    && uv.y < f32::from(rect[1] + rect[3])
            }) {
                continue;
            }
            self.add_water_current(t, -Vec2::from(velocity) * Vec2::new(pixels, 1.0));
        }
    }

    /// Map one tick of texture motion to the triangle's plane.
    pub(crate) fn add_water_current(&mut self, t: &[Vertex], step: Vec2) {
        let du = Vec2::from(t[1].uv) - Vec2::from(t[0].uv);
        let dv = Vec2::from(t[2].uv) - Vec2::from(t[0].uv);
        let determinant = du.perp_dot(dv);
        if determinant.abs() < 0.001 {
            return;
        }
        let a = step.perp_dot(dv) / determinant;
        let b = du.perp_dot(step) / determinant;
        let p: [Vec3; 3] = std::array::from_fn(|i| Vec3::from(t[i].position));
        let drift = ((p[1] - p[0]) * a + (p[2] - p[0]) * b).clamp_length_max(12.0);
        self.flows.push(Flow {
            triangle: [t[0], t[1], t[2]],
            velocity: drift,
        });
    }

    pub(crate) fn water_flow(&self, position: Vec3) -> Vec3 {
        self.flows
            .iter()
            .find(|f| {
                intersect(
                    &f.triangle,
                    position - Vec3::Y * 100.0,
                    position + Vec3::Y * 100.0,
                )
                .is_some()
            })
            .map_or(Vec3::ZERO, |f| f.velocity)
    }

    pub(crate) fn water_at(&self, position: Vec3) -> Option<Hit> {
        self.cast(position - Vec3::Y * 1200.0, position + Vec3::Y * 80.0)
            .filter(|h| h.flags & render_mesh::WATER != 0 && h.normal.y < -0.55)
    }

    pub(crate) fn project_water(&self, stamp: &Stamp) -> Vec<Vertex> {
        let projection = stamp.prepare();
        let bounds = Bounds {
            min: stamp.center - Vec3::splat(stamp.radius + stamp.depth),
            max: stamp.center + Vec3::splat(stamp.radius + stamp.depth),
        };
        let mut vertices = Vec::new();
        let _ = self.visit(
            |node| node.overlaps(bounds),
            |_, triangle| {
                if triangle[0].flags & (render_mesh::WATER | render_mesh::WATERFALL)
                    == render_mesh::WATER
                {
                    let mut receiver = *triangle;
                    for v in &mut receiver {
                        v.flags &= !render_mesh::WATER;
                    }
                    projection.project(&receiver, &mut vertices);
                }
                ControlFlow::Continue(())
            },
        );
        vertices
    }
}
