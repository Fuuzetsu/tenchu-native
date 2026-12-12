#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "requires TENCHU_RFD_DISC; validates all music extents and both character recording catalogues"]
    fn darkness_audio_archive() {
        let path = std::env::var_os("TENCHU_RFD_DISC").unwrap();
        let disc = crate::source::open_disc(path.as_ref()).unwrap();
        let tracks = tenchu_assets::darkness::music::tracks(&disc).unwrap();
        assert_eq!(tracks.len(), 65);
        for (index, track) in tracks.iter().enumerate() {
            let clip = tenchu_assets::audio::stream::Clip::load(&disc, track).unwrap();
            assert_eq!(clip.rate, 48000);
            assert_eq!(clip.frames.len(), track.end as usize * 48);
            assert!(
                clip.frames.iter().flatten().any(|&s| s != 0),
                "silent track {index}"
            );
        }
        for japanese in [false, true] {
            for bank in 0..19 {
                let clips = tenchu_assets::darkness::sounds::load(&disc, bank, japanese)
                    .unwrap_or_else(|e| panic!("bank {bank}, Japanese={japanese}: {e}"));
                assert!(clips.iter().all(|c| !c.frames.is_empty()));
                eprintln!("{bank}, Japanese={japanese}: {} samples", clips.len());
            }
        }
    }
    #[test]
    #[ignore = "requires TENCHU_RFD_DISC; checks every geometry area and stage texture against the source headers"]
    fn stage_archive() {
        let path = std::env::var_os("TENCHU_RFD_DISC").unwrap();
        let disc = crate::source::open_disc(path.as_ref()).unwrap();
        let stages = tenchu_assets::darkness::stages::available(&disc);
        assert_eq!(stages.len(), 22);
        let mut regions = 0;
        for id in stages {
            let stage = tenchu_assets::darkness::stages::load(&disc, id).unwrap();
            let collision = tenchu_assets::darkness::collision::load(&disc, id).unwrap();
            assert!(!collision.triangles.is_empty());
            regions += stage.regions.len();
            eprintln!(
                "{} regions, {} collision triangles, {} ground grids",
                stage.regions.len(),
                collision.triangles.len(),
                collision.grounds.len()
            );
            eprintln!(
                "stage {}: {} areas, {} triangles, {} textures",
                stage.id,
                stage.areas.len(),
                stage.areas.iter().map(|a| a.triangles.len()).sum::<usize>(),
                stage.areas.iter().map(|a| a.textures.len()).sum::<usize>()
            );
        }
        assert_eq!(regions, 121);
    }
    #[test]
    #[ignore = "requires TENCHU_RFD_DISC; decodes every primary character package from the owned Xbox ISO"]
    fn character_archive() {
        let path = std::env::var_os("TENCHU_RFD_DISC").unwrap();
        let disc = crate::source::open_disc(path.as_ref()).unwrap();
        let characters = tenchu_assets::darkness::characters::load(&disc).unwrap();
        assert_eq!(characters.len(), 98);
        for (id, triangles) in [
            ("pl00", 4085),
            ("pl01", 5578),
            ("pl02", 4953),
            ("em00", 4881),
        ] {
            let character = characters.iter().find(|c| c.id == id).unwrap();
            assert_eq!(
                character.mesh.triangles.len(),
                triangles,
                "missing model parts for {id}"
            );
        }
        let mut winding = [0; 2];
        for c in characters.iter().filter(|c| c.id == "pl00") {
            for t in &c.mesh.triangles {
                let [a, b, c] = t.vertices.map(|v| glam::Vec3::from(v.position));
                let normal = t
                    .vertices
                    .iter()
                    .map(|v| glam::Vec3::from(v.normal))
                    .sum::<glam::Vec3>();
                winding[usize::from((b - a).cross(c - a).dot(normal) > 0.0)] += 1;
            }
        }
        assert!(
            winding[0] > winding[1] * 100,
            "strip restarts reversed the body faces: {winding:?}"
        );
        let triangles: usize = characters.iter().map(|c| c.mesh.triangles.len()).sum();
        let textures: usize = characters.iter().map(|c| c.textures.len()).sum();
        eprintln!(
            "{} bodies, {triangles} triangles, {textures} textures",
            characters.len()
        );
    }
}
pub mod catalog;
pub mod menu;
pub mod models;
pub mod movesets;
#[cfg(not(target_arch = "wasm32"))]
mod source;
pub mod stages;
#[cfg(not(target_arch = "wasm32"))]
pub use source::{clear_cache, connect, include_models, include_movesets, path};

#[cfg(test)]
mod stage_tests;
