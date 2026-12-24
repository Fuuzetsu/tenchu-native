use super::*;
use glam::Mat4;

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

    /// Emit at most one overlay per displayed triangle, even for multi-pass
    /// materials. Each camera supplies its own pose and clip coordinates.
    pub fn append_body_stains(
        &mut self,
        draw: &Draw,
        faces: &mut BTreeMap<usize, usize>,
        pigment: [f32; 3],
        particles: &mut Vec<Particle>,
    ) {
        let Some(atlas) = &self.stains else { return };
        let resting = draw.resting_eyes(self.options.recover_eyes);
        let draw = resting.as_ref().unwrap_or(draw);
        let Some(skin) = draw.skin() else { return };
        if !skin.faces().any(|face| faces.contains_key(&face)) {
            return;
        }
        let motion = self.motion.as_deref();
        let (constants, _, _) = data::geometry(draw, self.options, self.pose.as_ref());
        let mesh = self.batch.models.get(draw);
        let streams = mesh.as_ref().map_or(&draw.streams, |m| &m.streams);

        // Refined neighbours share most of their vertices. Skin and project
        // each distinct vertex once, with the same palette as the model.
        let mut points = Vec::new();
        let mut project = |index: u16| {
            let i = usize::from(index);
            if points.len() <= i {
                points.resize(i + 1, None);
            }
            if points[i].is_none() {
                points[i] = skin.display_point(index, streams, motion, &constants);
            }
            points[i]
        };
        let [r, g, b] = pigment;
        let mut append = |tile, coordinates, [a, b_index, c]: [u16; 3]| {
            let (Some(a), Some(b_clip), Some(c)) = (project(a), project(b_index), project(c))
            else {
                return;
            };
            let uv = atlas.uv(tile, coordinates);
            particles.extend(
                [a, b_clip, c]
                    .into_iter()
                    .zip(uv)
                    .map(|(clip, uv)| Particle {
                        clip: clip.to_array(),
                        color: [r, g, b, 1.],
                        uv,
                        material: Particle::BODY,
                    }),
            );
        };

        if let Some(mesh) = mesh {
            // Refinement keeps the children of an original face consecutive.
            let mut indices = mesh.indices.as_slice();
            for group in mesh.origins.chunk_by(|a, b| a.0 == b.0) {
                let (triangles, rest) = indices.split_at(group.len() * 3);
                indices = rest;
                let Some(tile) = faces.remove(&group[0].0) else {
                    continue;
                };
                for ((_, coordinates), tri) in group.iter().zip(triangles.chunks_exact(3)) {
                    append(tile, *coordinates, [tri[0], tri[1], tri[2]]);
                }
            }
        } else {
            for face in skin.faces() {
                let index = (face - skin.key().1) / 2;
                let mut indices = [
                    draw.indices[index],
                    draw.indices[index + 1],
                    draw.indices[index + 2],
                ];
                let [a, b, c] = indices;
                if a == b || a == c || b == c {
                    continue;
                }
                if draw.primitive == 6 && !index.is_multiple_of(2) {
                    indices.swap(0, 1);
                }
                if let Some(tile) = faces.remove(&face) {
                    append(tile, [[0., 0.], [1., 0.], [0., 1.]], indices);
                }
            }
        }
    }
}
