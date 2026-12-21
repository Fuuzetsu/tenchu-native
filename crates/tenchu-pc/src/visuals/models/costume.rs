use crate::settings::Models;
use tenchu_assets::model::{Face, Geometry};

pub(super) fn enabled(id: &str, settings: &Models) -> bool {
    (settings.hide_kagami_cape || settings.hide_kagami_shoulders)
        && id.starts_with("tenchu2/actors/kagami/")
}

pub(super) fn hidden(id: &str, face: &Face, settings: &Models) -> bool {
    let Some(part) = id.strip_prefix("tenchu2/actors/kagami/") else {
        return false;
    };
    let Some(texture) = face.texture.filter(|t| t.page == 23) else {
        return false;
    };
    // Source material slots identify the cape and armor independently of skin.
    // Right shoulder is joint 9 natively and joint 5 in the Gaisen adapter.
    (settings.hide_kagami_cape && texture.palette == 24856)
        || (settings.hide_kagami_shoulders
            && matches!(part, "1" | "3" | "5" | "9")
            && matches!(texture.palette, 24600 | 24664))
}

// The cape supplies the two top faces of the torso. The raised collar also
// hides an open seam at the base of the neck. Reuse adjacent skin material.
pub(super) fn uncovered(id: &str, source: &Geometry, settings: &Models) -> Option<Geometry> {
    if id != "tenchu2/actors/kagami/1" || !enabled(id, settings) {
        return None;
    }
    let (skin, n) = match (source.vertices.len(), source.faces.len()) {
        (49, 76) => (&source.faces[67], 44),
        (53, 84) => (&source.faces[68], 45),
        _ => return None,
    };
    if skin.texture?.palette != 25048 || skin.corners.len() != 3 {
        return None;
    }
    let mut torso = source.clone();
    let mut close = |indices: [u16; 3]| {
        let mut face = skin.clone();
        for (corner, index) in face.corners.iter_mut().zip(indices) {
            corner.vertex = index;
        }
        face.double_sided = true;
        torso.faces.push(face);
    };
    if settings.hide_kagami_cape {
        close([16, 15, 26]);
        close([25, 11, 16]);
    }
    if settings.hide_kagami_shoulders {
        for triangle in [
            [n, n + 2, n + 1],
            [n + 2, n + 3, n + 1],
            [15, n + 3, n + 2],
            [11, n + 1, n + 3],
        ] {
            close(triangle);
        }
    }
    Some(torso)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::visuals::{catalog, models::Meshes, pack::Pack};

    #[test]
    #[ignore = "requires JP and EU T2 discs; checks the source costume regions on native and converted rigs"]
    fn kagami_costume_keeps_skin_and_both_rigs() {
        for key in ["TENCHU2_DISC", "TENCHU2_EU_DISC"] {
            let disc = crate::source::open_disc(std::env::var_os(key).unwrap().as_ref()).unwrap();
            let registry = tenchu_assets::tenchu2::registry::Registry::load(&disc).unwrap();
            let kinds = registry
                .actors
                .iter()
                .filter(|a| a.model == "kagami")
                .map(|a| a.kind)
                .collect();
            let converted = tenchu_assets::tenchu2::characters::load(&disc, Some(&kinds)).unwrap();
            let native = tenchu_assets::tenchu2::characters::rig(&disc, "kagami").unwrap();
            let converted = converted.iter().find(|c| c.name == "kagami").unwrap();
            for (parts, vram) in [
                (&native.parts, &native.vram),
                (&converted.parts, &converted.vram),
            ] {
                let before = postcard::to_allocvec(parts).unwrap();
                let mut counts = Vec::new();
                for (cape, shoulders) in
                    [(false, false), (true, false), (false, true), (true, true)]
                {
                    let mut graphics = crate::settings::Graphics::default();
                    graphics.models.hide_kagami_cape = cape;
                    graphics.models.hide_kagami_shoulders = shoulders;
                    let sources = parts
                        .iter()
                        .enumerate()
                        .map(|(i, p)| catalog::ModelSource {
                            id: format!("tenchu2/actors/kagami/{i}"),
                            label: "Kagami".into(),
                            geometry: &p.geometry,
                            role: catalog::Role::Actor,
                            hero_part: None,
                        })
                        .collect();
                    let mesh = Meshes::build(
                        vram,
                        &Pack::default(),
                        &graphics,
                        sources,
                        !cape && !shoulders,
                    )
                    .unwrap();
                    counts.push(
                        mesh.meshes
                            .values()
                            .map(|m| m.triangles.len())
                            .sum::<usize>(),
                    );
                    for (i, p) in parts.iter().enumerate() {
                        for face in p
                            .geometry
                            .iter()
                            .flat_map(|g| &g.faces)
                            .filter(|f| f.texture.is_some_and(|t| t.palette == 25048))
                        {
                            assert!(!hidden(
                                &format!("tenchu2/actors/kagami/{i}"),
                                face,
                                &graphics.models
                            ));
                            assert!(!hidden("tenchu2/actors/ayame/1", face, &graphics.models));
                        }
                    }
                }
                assert_eq!(
                    counts,
                    [counts[0], counts[0] - 16, counts[0] - 44, counts[0] - 60]
                );
                assert_eq!(postcard::to_allocvec(parts).unwrap(), before);
            }
        }
    }
}
