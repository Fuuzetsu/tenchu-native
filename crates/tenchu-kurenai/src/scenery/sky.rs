use crate::{
    motion::{product, transform},
    player::View,
    projection::Projection,
};
use glam::{Mat4, Vec2, Vec3};
use tenchu_assets::kurenai::scenery::{Batch, Sky, Vertex};

/// Scale and offset of the GTEX page for the two accumulation draws.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkyLayers {
    pub base: [f32; 4],
    pub overlay: Option<[f32; 4]>,
}

#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct SkyState {
    pub scroll: [f32; 2],
    pub angle: u16,
    pub frame: u16,
}

impl SkyState {
    /// Priority 50 updates before drawing, including when the cave gates
    /// suppress drawing. A paused frame keeps both scroll positions.
    pub fn tick(&mut self, sky: &Sky) {
        self.angle = (self.angle + 1) % 360;
        for (offset, speed) in self.scroll.iter_mut().zip(sky.speed) {
            *offset += speed;
            if *offset > 1. {
                *offset -= 1.;
            }
        }
        self.frame += 1;
        if self.frame > 60000 {
            self.frame = 0;
        }
    }

    /// UV scale and offset of GTEX slot 0 in the accumulation buffer.
    /// A second layer uses ALPHA_1 = 4 over the first.
    pub fn layers(&self, sky: &Sky) -> SkyLayers {
        let [u, v] = self.scroll;
        let base = if sky.speed[0] > 0. {
            [1., 1., u, 0.]
        } else {
            [255. / 256., 255. / 256., 0., 0.]
        };
        SkyLayers {
            base,
            overlay: (sky.speed[1] > 0.).then_some([1., 1., v, 0.5]),
        }
    }
}

/// Project each sky strip to the GS 12.4 grid. The output uses native
/// framebuffer coordinates, affine UVs and fixed depth like the panorama.
pub fn project_sky(sky: &Sky, view: View, center: Vec2, roll: f32) -> Batch {
    let mut batch = Batch {
        texture: sky.mesh.texture,
        test: sky.mesh.test,
        translucent: sky.mesh.translucent,
        vertices: Vec::new(),
        indices: Vec::new(),
    };
    if !sky.visible(view.eye.to_array()) {
        return batch;
    }
    let matrix = product(
        Projection::camera(view, 500., center, roll).matrix,
        Mat4::from_translation(view.eye),
    );
    let direction = (view.target - view.eye).to_array();
    'strip: for face in sky.faces(direction) {
        let first = batch.vertices.len();
        let base = first as u32;
        // A 4-point strip is indexed 0 1 2 2 1 3.
        let corners = if face.len() == 6 { 4 } else { 3 };
        let start = face[0] as usize;
        for &vertex in &sky.mesh.vertices[start..start + corners] {
            let p = transform(matrix, Vec3::from(vertex.position).extend(1.));
            let reciprocal = 1. / p.w;
            let x = (p.x * reciprocal * 16.) as i32;
            let y = (p.y * reciprocal * 16.) as i32;
            if !(0x4e00..=0xb200).contains(&x)
                || !(0x5440..=0xabc0).contains(&y)
                || !(1..=0x489c4000).contains(&(p.w as i32))
            {
                batch.vertices.truncate(first);
                continue 'strip;
            }
            batch.vertices.push(Vertex {
                position: [x as f32 / 16. - 1792., y as f32 / 16. - 1936., 1.],
                ..vertex
            });
        }
        batch
            .indices
            .extend(face.iter().map(|i| base + (*i - face[0])));
    }
    batch
}
