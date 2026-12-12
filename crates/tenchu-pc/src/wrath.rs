#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "requires TENCHU_WOH_DISC; validates all music extents and both character recording catalogues"]
    fn wrath_audio_archive() {
        let path = std::env::var_os("TENCHU_WOH_DISC").unwrap();
        let disc = crate::source::open_disc(path.as_ref()).unwrap();
        let tracks = tenchu_assets::wrath::music::tracks(&disc).unwrap();
        assert_eq!(tracks.len(), 63);
        for (index, track) in tracks.iter().enumerate() {
            let clip = tenchu_assets::audio::stream::Clip::load(&disc, track).unwrap();
            assert_eq!(clip.rate, 48000);
            assert_eq!(clip.frames.len(), (track.end - track.start) as usize / 4);
            assert!(
                clip.frames.iter().flatten().any(|&s| s != 0),
                "silent track {index}"
            );
        }
        for japanese in [false, true] {
            for bank in 0..=16 {
                let clips = tenchu_assets::wrath::sounds::load(&disc, bank, japanese)
                    .unwrap_or_else(|e| panic!("bank {bank}, Japanese={japanese}: {e}"));
                assert!(clips.iter().all(|c| !c.frames.is_empty()));
                eprintln!("{bank}, Japanese={japanese}: {} samples", clips.len());
            }
        }
    }
    #[test]
    #[ignore = "requires TENCHU_WOH_DISC; checks every geometry area and stage texture against the source headers"]
    fn stage_archive() {
        let path = std::env::var_os("TENCHU_WOH_DISC").unwrap();
        let disc = crate::source::open_disc(path.as_ref()).unwrap();
        let stages = tenchu_assets::wrath::stages::available(&disc);
        assert_eq!(stages.len(), 20);
        for id in stages {
            let stage = tenchu_assets::wrath::stages::load(&disc, id).unwrap();
            let collision = tenchu_assets::wrath::collision::load(&disc, id).unwrap();
            assert!(!collision.triangles.is_empty());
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
    }
    #[test]
    #[ignore = "requires TENCHU_WOH_DISC; decodes every primary character package from the owned USA ISO"]
    fn character_archive() {
        let path = std::env::var_os("TENCHU_WOH_DISC").unwrap();
        let disc = crate::source::open_disc(path.as_ref()).unwrap();
        let characters = tenchu_assets::wrath::characters::load(&disc).unwrap();
        assert_eq!(characters.len(), 89);
        for (offset, triangles) in [
            (0, 3698),
            (0x5648d0, 5573),
            (0x9c3f90, 4621),
            (0x2272320, 2640),
        ] {
            let character = characters.iter().find(|c| c.offset == offset).unwrap();
            assert_eq!(
                character.mesh.triangles.len(),
                triangles,
                "missing body/face/hair/hand parts at {offset:x}"
            );
        }
        let mut winding = [0; 2];
        for c in characters.iter().filter(|c| c.offset == 0) {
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
