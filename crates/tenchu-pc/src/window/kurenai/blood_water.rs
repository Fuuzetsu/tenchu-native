//! Project shallow-water contacts onto the same SMP surfaces as the waves.
use super::StageDraw;
use crate::{
    render_mesh,
    visuals::{
        surfaces::{GridFace, Surfaces},
        water::Kind,
    },
    window::kurenai::graphics::weather::UNITS,
};
use glam::{Vec2, Vec3};

impl StageDraw<'_> {
    pub(in crate::window::kurenai::graphics) fn water_steps(
        scene: &super::scenery::Scenery,
    ) -> Vec<Option<f32>> {
        // Save normalized motion before upload releases the SMP images.
        // Animation::quads shifts V by -speed texels each JP field.
        // The shared effect integrates two fields at a time.
        scene
            .chunks
            .iter()
            .map(|chunk| {
                let page = chunk.animated_texture?;
                ((8..=11).contains(&chunk.material) && chunk.flags & 0xc000_0000 == 0)
                    .then(|| 2. * chunk.speed / scene.textures[page].size[1] as f32)
            })
            .collect()
    }

    pub(in crate::window::kurenai::graphics) fn water_surfaces(&self) -> Surfaces {
        let mut vertices = Vec::new();
        let mut currents = Vec::new();
        for &index in self.visible {
            let speed = self.water_steps[index];
            for batch in &self.batches[self.chunks[index].clone()] {
                if batch.water != Kind::Surface {
                    continue;
                }
                let range = batch.indices.start as usize..batch.indices.end as usize;
                for tri in self.source.indices[range].chunks_exact(3) {
                    let source = [0, 1, 2].map(|i| &self.source.vertices[tri[i] as usize]);
                    let [a, b, c] = source.map(|v| {
                        let [x, y, z, _] = v.position;
                        Vec3::new(x, y, z) * UNITS
                    });
                    let normal = (b - a).cross(c - a).normalize_or_zero();
                    if normal.y.abs() <= 0.55 {
                        continue;
                    }
                    let mut face = GridFace {
                        positions: [a, b, c],
                        flags: render_mesh::WATER,
                    }
                    .vertices();
                    if let Some(v) = speed {
                        for (point, original) in face.iter_mut().zip(source) {
                            point.uv = original.uv;
                        }
                        currents.push((vertices.len(), v));
                    }
                    vertices.extend(face);
                }
            }
        }
        let mut water = Surfaces::new(&vertices);
        for (first, v) in currents {
            water.add_water_current(&vertices[first..first + 3], Vec2::Y * v);
        }
        water
    }
}
