use super::*;
use glam::{Mat4, Vec4};
use std::collections::BTreeSet;

/// A displayed triangle and its coordinates on the original face.
pub struct SurfaceTriangle {
    pub face: usize,
    pub coordinates: [[f32; 2]; 3],
    pub clips: [Vec4; 3],
}

impl Renderer {
    pub fn prepare_models(&mut self, game: &Game<impl ReadAt>) {
        self.batch
            .models
            .begin(self.options.models, game.characters());
        self.models_ready = true;
    }

    pub fn weapon_transform(&self, transform: Mat4) -> Mat4 {
        self.pose
            .as_ref()
            .map_or(transform, |p| p.weapon(transform))
    }

    pub fn body_surfaces(&mut self, draw: &Draw, faces: &BTreeSet<usize>) -> Vec<SurfaceTriangle> {
        let resting = draw.resting_eyes(self.options.recover_eyes);
        let draw = resting.as_ref().unwrap_or(draw);
        let Some(skin) = draw.skin() else {
            return Vec::new();
        };
        if !skin.faces().any(|face| faces.contains(&face)) {
            return Vec::new();
        }
        let motion = self.motion.as_deref();
        let (constants, _, _) = data::geometry(draw, self.options, self.pose.as_ref());
        if let Some(mesh) = self.batch.models.get(draw) {
            mesh.origins
                .iter()
                .zip(mesh.indices.chunks_exact(3))
                .filter(|((face, _), _)| faces.contains(face))
                .filter_map(|((face, coordinates), indices)| {
                    Some(SurfaceTriangle {
                        face: *face,
                        coordinates: *coordinates,
                        clips: skin.display_points(
                            indices.try_into().ok()?,
                            &mesh.streams,
                            motion,
                            &constants,
                        )?,
                    })
                })
                .collect()
        } else {
            skin.faces()
                .filter(|face| faces.contains(face))
                .filter_map(|face| {
                    let index = (face - skin.key().1) / 2;
                    let mut indices = [
                        draw.indices[index],
                        draw.indices[index + 1],
                        draw.indices[index + 2],
                    ];
                    if indices[0] == indices[1]
                        || indices[1] == indices[2]
                        || indices[2] == indices[0]
                    {
                        return None;
                    }
                    if draw.primitive == 6 && !index.is_multiple_of(2) {
                        indices.swap(0, 1);
                    }
                    Some(SurfaceTriangle {
                        face,
                        coordinates: [[0., 0.], [1., 0.], [0., 1.]],
                        clips: skin.display_points(indices, &draw.streams, motion, &constants)?,
                    })
                })
                .collect()
        }
    }
}
