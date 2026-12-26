use glam::Vec3;
use tenchu_assets::Result;

/// Native positive-down RFD coordinates. Winding faces the solid interior.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Surface {
    pub points: [[f32; 3]; 3],
    pub uv: [[f32; 2]; 3],
    pub colors: [u32; 3],
    pub flags: u32,
    pub texture: String,
    pub visible: bool,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Texture {
    pub key: String,
    /// Exact member of the user's RFD T.CON, including its container prefix.
    pub path: String,
    pub cutout: bool,
}

impl Texture {
    pub(crate) fn name(&self) -> &str {
        let name = self.path.rsplit('/').next().unwrap_or("");
        name.strip_suffix(".dds").unwrap_or(name)
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Prepared {
    pub name: String,
    pub start: [f32; 4],
    pub surfaces: Vec<Surface>,
    /// Texture containers from the user's RFD disc.
    pub texture_groups: Vec<String>,
    pub textures: Vec<Texture>,
    pub actors: Vec<super::Actor>,
    pub animals: Vec<super::Animal>,
}

impl Prepared {
    pub(crate) fn validate(&self) -> Result<()> {
        let mut keys = std::collections::BTreeSet::new();
        for texture in &self.textures {
            let parts: Vec<_> = texture.path.split('/').collect();
            if texture.key.is_empty()
                || texture.key.len() >= 32
                || !texture.key.is_ascii()
                || texture.key.as_bytes().contains(&0)
                || !keys.insert(&texture.key)
                || parts.len() != 2
                || !parts[0].ends_with(".con")
                || !parts[1].ends_with(".dds")
                || !texture.path.is_ascii()
                || texture.path.contains(['\\', '\0'])
                || parts.iter().any(|p| p.is_empty() || p.contains(".."))
                || texture.name().is_empty()
                || texture.name().len() >= 32
            {
                return Err("Invalid extra-stage texture binding".into());
            }
        }
        if self.actors.len() > 120 || self.animals.len() > 40 {
            return Err("Too many extra-stage actors".into());
        }
        let mut slots = std::collections::BTreeSet::new();
        for actor in &self.actors {
            actor.validate()?;
            if !slots.insert(actor.source_slot) {
                return Err("Duplicate extra-stage source actor slot".into());
            }
        }
        for animal in &self.animals {
            if !slots.insert(animal.source_slot)
                || !animal
                    .start
                    .iter()
                    .all(|v| v.is_finite() && v.abs() <= 300_000.)
            {
                return Err("Invalid extra-stage animal placement".into());
            }
        }
        if self.name.is_empty() || !self.start.iter().all(|v| v.is_finite()) {
            return Err("Invalid extra-stage name or start".into());
        }
        let collision = self.surfaces.iter().filter(|s| s.flags != 0).count();
        let visible = self.surfaces.iter().filter(|s| s.visible).count();
        if collision == 0
            || collision > 120_000
            || visible == 0
            || visible > 8 * super::FACES_PER_MESH
        {
            return Err("Invalid extra-stage surface count".into());
        }
        for face in &self.surfaces {
            if !face
                .points
                .iter()
                .flatten()
                .chain(face.uv.iter().flatten())
                .all(|v| v.is_finite())
                || face.points.iter().flatten().any(|v| v.abs() > 300_000.)
                || face.texture.len() >= 32
                || face.texture.as_bytes().contains(&0)
            {
                return Err("Invalid extra-stage surface".into());
            }
            let [a, b, c] = face.points.map(Vec3::from_array);
            if (b - a).cross(c - a).length_squared() < 0.000001 {
                return Err("Degenerate extra-stage surface".into());
            }
        }
        let visible: Vec<_> = self.surfaces.iter().filter(|s| s.visible).collect();
        for group in visible.chunks(20_000) {
            let mut counts = std::collections::BTreeMap::<&str, usize>::new();
            for face in group {
                *counts.entry(&face.texture).or_default() += 1;
            }
            if counts.values().map(|n| n.div_ceil(10_000)).sum::<usize>() > 300 {
                return Err("Too many extra-stage material batches".into());
            }
        }
        Ok(())
    }

    pub(crate) fn texture(&self, key: &str) -> Option<&Texture> {
        self.textures.iter().find(|t| t.key == key)
    }

    pub(crate) fn void_height(&self) -> f32 {
        self.surfaces
            .iter()
            .filter(|s| s.flags != 0)
            .flat_map(|s| s.points)
            .map(|p| p[1])
            .fold(self.start[1], f32::max)
            + super::VOID_DEPTH
    }

    pub(crate) fn collision(&self) -> Vec<u8> {
        // Keep the authored order. The native collision walker returns the first
        // acceptable face, and its group pointers also live in the game's RAM.
        let surfaces: Vec<_> = self.surfaces.iter().filter(|s| s.flags != 0).collect();
        let count = surfaces.len().div_ceil(128);
        let mut bytes = vec![0u8; (64 + count * 4).next_multiple_of(16)];
        bytes[..2].copy_from_slice(&(count as u16).to_le_bytes());
        bytes[4..8].copy_from_slice(&64u32.to_le_bytes());
        for (index, faces) in surfaces.chunks(128).enumerate() {
            let base = bytes.len();
            bytes[64 + index * 4..68 + index * 4].copy_from_slice(&(base as u32).to_le_bytes());
            bytes.resize(base + 80, 0);
            bytes[base..base + 2].copy_from_slice(&(faces.len() as u16).to_le_bytes());
            let mut low = Vec3::splat(f32::INFINITY);
            let mut high = Vec3::splat(f32::NEG_INFINITY);
            for p in faces.iter().flat_map(|s| s.points).map(Vec3::from_array) {
                low = low.min(p);
                high = high.max(p);
            }
            let center = (low + high) * 0.5;
            let sphere = center.extend((high - center).length() + 1.).to_array();
            for (at, value) in [
                (16, low.extend(0.).to_array()),
                (32, high.extend(0.).to_array()),
                (48, sphere),
            ] {
                bytes[base + at..base + at + 16].copy_from_slice(bytemuck::bytes_of(&value));
            }
            for face in faces {
                let [a, b, c] = face.points.map(Vec3::from_array);
                let normal = (b - a).cross(c - a).normalize();
                let center = (a + b + c) / 3.;
                let radius = [a, b, c]
                    .into_iter()
                    .map(|p| p.distance(center))
                    .fold(0., f32::max)
                    + 1.;
                let raw = [
                    a.extend(f32::from_bits(face.flags)).to_array(),
                    b.extend(-normal.dot(a)).to_array(),
                    c.extend(1.).to_array(),
                    normal.extend(0.).to_array(),
                    center.extend(radius).to_array(),
                ];
                bytes.extend_from_slice(bytemuck::bytes_of(&raw));
            }
        }
        bytes
    }
}
