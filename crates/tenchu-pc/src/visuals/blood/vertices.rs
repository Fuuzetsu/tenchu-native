//! Lossless checkpoint encoding for projected fans. Neighboring triangles
//! repeat the center and a corner. References count back in the original
//! stream so even a clipped fan preserves its winding and source ranges.
use super::Vertex;
use bytemuck::{Zeroable, bytes_of};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser::SerializeSeq};

#[derive(Serialize, Deserialize)]
enum Corner {
    Full(Vertex),
    Stain {
        position: [f32; 3],
        color: [f32; 3],
        flags: u32,
        opacity: f32,
    },
    Back(u8),
}

impl Corner {
    fn new(v: Vertex) -> Self {
        let Vertex {
            position,
            color,
            flags,
            opacity,
            ..
        } = v;
        let bare = Vertex {
            position,
            color,
            flags,
            opacity,
            ..Vertex::zeroed()
        };
        if bytes_of(&bare) == bytes_of(&v) {
            Self::Stain {
                position,
                color,
                flags,
                opacity,
            }
        } else {
            Self::Full(v)
        }
    }
}

// Limit expansion on load to three corners per literal, even for malformed
// data. Ordinary fans contain at least one new corner per triangle on average.
const REPEATS: usize = 2;

pub(super) fn serialize<S: Serializer>(
    vertices: &[Vertex],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let mut seq = serializer.serialize_seq(Some(vertices.len()))?;
    let mut remaining = 0;
    for (i, v) in vertices.iter().enumerate() {
        if remaining != 0
            && let Some(distance) = vertices[i.saturating_sub(8)..i]
                .iter()
                .rev()
                .position(|old| bytes_of(old) == bytes_of(v))
        {
            seq.serialize_element(&Corner::Back(distance as u8 + 1))?;
            remaining -= 1;
        } else {
            seq.serialize_element(&Corner::new(*v))?;
            remaining += REPEATS;
        }
    }
    seq.end()
}

pub(super) fn deserialize<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: From<Vec<Vertex>>,
{
    struct Vertices;
    impl<'de> de::Visitor<'de> for Vertices {
        type Value = Vec<Vertex>;

        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("blood mark vertices")
        }

        fn visit_seq<A: de::SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut out = Vec::with_capacity(seq.size_hint().unwrap_or(0).min(16384));
            let mut remaining = 0;
            while let Some(corner) = seq.next_element()? {
                let v = match corner {
                    Corner::Full(v) => v,
                    Corner::Stain {
                        position,
                        color,
                        flags,
                        opacity,
                    } => Vertex {
                        position,
                        color,
                        flags,
                        opacity,
                        ..Vertex::zeroed()
                    },
                    Corner::Back(distance) => {
                        let distance = usize::from(distance);
                        if remaining == 0 || !(1..=8).contains(&distance) || distance > out.len() {
                            return Err(de::Error::custom("Invalid blood vertex reference"));
                        }
                        out.push(out[out.len() - distance]);
                        remaining -= 1;
                        continue;
                    }
                };
                out.push(v);
                remaining += REPEATS;
            }
            Ok(out)
        }
    }
    deserializer.deserialize_seq(Vertices).map(T::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Serialize, Deserialize)]
    struct Patch(#[serde(with = "super")] Vec<Vertex>);

    #[test]
    fn shared_edges_preserve_material_seams_and_float_bits() {
        let a = Vertex {
            color: [0.2, 0.4, 0.6],
            flags: 4096,
            ..Vertex::zeroed()
        };
        let b = Vertex { uv: [-0., 0.], ..a };
        let c = Vertex {
            normal: [1., 0., 0.],
            page: 9,
            ..a
        };
        let source = Patch(vec![a, b, c, a, c, b, a, b, c]);
        let bytes = postcard::to_allocvec(&source).unwrap();
        let restored: Patch = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(
            bytemuck::cast_slice::<_, u8>(&restored.0),
            bytemuck::cast_slice::<_, u8>(&source.0)
        );
        for bad in [
            vec![Corner::Back(1)],
            vec![Corner::Full(a), Corner::Back(0)],
            vec![
                Corner::Full(a),
                Corner::Back(1),
                Corner::Back(1),
                Corner::Back(1),
            ],
        ] {
            assert!(postcard::from_bytes::<Patch>(&postcard::to_allocvec(&bad).unwrap()).is_err());
        }
    }
}
