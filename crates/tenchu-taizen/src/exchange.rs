//! Mesh interchange with the existing S4 wardrobe. The portable model and
//! Kurenai have the same 27 bind joints plus the repeated chest/head pair.
use crate::{Game, data, retail::field};
use glam::Vec3;
use tenchu_assets::{
    Result,
    darkness::characters::{Character, Mesh, Triangle, Vertex},
};

pub(crate) struct Imported {
    pub mesh: Mesh,
    pub textures: Vec<(String, crate::render::Levels)>,
}

pub(crate) use tenchu_assets::kurenai::motion::style::JOINTS;
use tenchu_assets::kurenai::motion::style::TO_S4;

impl Game {
    pub fn character(&self, id: u8) -> Result<Character> {
        let record = self.load_costume(id, 2)?;
        let set = self.i32(record + field::ModelResource_sets);
        let inverse_bind = JOINTS.map(|i| {
            self.matrix(set + field::JointMatrices_joints + i as i32 * 64)
                .to_cols_array()
        });
        let mut triangles = Vec::new();
        let mut textures = Vec::new();
        for slot in 0..4 {
            let texture = self.i32(record + 0x180 + 4 * slot);
            if texture == 0 {
                break;
            }
            textures.push(self.decode_texture(texture)?);
        }
        self.character_parts(set, &mut triangles)?;
        let extra = self.i32(record + field::ModelResource_variants);
        if extra > 0 {
            self.character_parts(extra, &mut triangles)?;
        }
        if triangles.is_empty() || triangles.iter().any(|t| t.texture >= textures.len()) {
            return Err(format!("Incomplete Taizen character {id}"));
        }
        Ok(Character {
            id: format!("taizen/{id}"),
            mesh: Mesh {
                triangles,
                inverse_bind,
            },
            textures,
        })
    }
    fn character_parts(&self, set: i32, out: &mut Vec<Triangle>) -> Result<()> {
        for part in 0..self.i32(set + field::JointMatrices_partCount) {
            let entry = |offset| self.i32(self.i32(set + offset) + part * 4);
            let mut p = entry(field::JointMatrices_parts);
            let fmt = entry(field::JointMatrices_formats);
            let bones = self.i32(set + field::JointMatrices_bones) + part * 8;
            let weights = ((fmt >> 14) & 7) + 1;
            let texture = entry(field::JointMatrices_textures) as usize;
            if fmt & 0x7ff != 0x5a1 {
                return Err(format!("Unknown Taizen costume vertex format {fmt:x}"));
            }
            let mut strip = [Vertex::default(); 3];
            for i in 0..entry(field::JointMatrices_vertexCounts) {
                let mut vertex = Vertex::default();
                let mut count = 0;
                for j in 0..weights {
                    let weight = self.u16(p);
                    p += 2;
                    if weight == 0 {
                        continue;
                    }
                    if count >= 2 {
                        return Err("Too many influences for the shared rig".into());
                    }
                    vertex.joints[count] = *TO_S4
                        .get(self.u8(bones + j) as usize)
                        .ok_or("Invalid Taizen joint")?;
                    vertex.weights[count] = f32::from(weight) / 32768.;
                    count += 1;
                }
                vertex.uv = [self.u8(p), self.u8(p + 1)].map(|x| f32::from(x) / 128.);
                vertex.normal =
                    [self.i8(p + 2), self.i8(p + 3), self.i8(p + 4)].map(|x| f32::from(x) / 128.);
                p = (p + 8) & !3;
                vertex.position = self.vec3(p).to_array();
                p += 12;
                strip.rotate_left(1);
                strip[2] = vertex;
                if i < 2 {
                    continue;
                }
                let [a, b, c] = strip.map(|v| Vec3::from(v.position));
                if (a - b).cross(a - c).length_squared() < 1e-8 {
                    continue;
                }
                let mut vertices = strip;
                if i % 2 != 0 {
                    vertices.swap(0, 1)
                }
                out.push(Triangle { texture, vertices });
            }
        }
        Ok(())
    }
    pub fn set_imported_character(&mut self, model: Option<Character>) {
        self.imported = model.map(|model| Imported {
            mesh: model.mesh,
            textures: model
                .textures
                .into_iter()
                .map(|page| {
                    (
                        tenchu_assets::pixels::image_id(page.size.map(|n| n as u16), &page.rgba),
                        [page].into(),
                    )
                })
                .collect(),
        });
    }
    pub(crate) fn draw_import(&self, model: i32) -> bool {
        let player = self.i32(data::players);
        if self.imported.is_none() || player == 0 || model != player + field::Actor_model {
            return false;
        }
        // Keep the actor's original hierarchy and bind the external triangles
        // during presentation, at the same point in the opaque scene.
        self.emitCommand(0x09000000);
        self.clearBoneIds();
        self.put_u32(
            model + field::ActorModel_state,
            self.u32(model + field::ActorModel_state) & !0x100,
        );
        true
    }
}
