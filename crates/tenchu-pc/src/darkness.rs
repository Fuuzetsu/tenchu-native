#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "requires TENCHU_RFD_DISC or TENCHU_WOH_DISC; validates all music extents and both character recording catalogues"]
    fn darkness_audio_archive() {
        let path = crate::darkness::path().unwrap();
        let disc = crate::source::open_disc(path.as_ref()).unwrap();
        let tracks = tenchu_assets::darkness::music::tracks(&disc).unwrap();
        assert_eq!(tracks.len(), if disc.is_xbox() { 65 } else { 63 });
        for (index, track) in tracks.iter().enumerate() {
            let clip = tenchu_assets::audio::stream::Clip::load(&disc, track).unwrap();
            assert_eq!(clip.rate, 48000);
            assert_eq!(
                clip.frames.len(),
                if disc.is_xbox() {
                    track.end as usize * 48
                } else {
                    (track.end - track.start) as usize / 4
                }
            );
            assert!(
                clip.frames.iter().flatten().any(|&s| s != 0),
                "silent track {index}"
            );
        }
        for japanese in [false, true] {
            for bank in 0..tenchu_assets::darkness::sounds::bank_count(disc.is_xbox()) {
                let clips = tenchu_assets::darkness::sounds::load(&disc, bank, japanese)
                    .unwrap_or_else(|e| panic!("bank {bank}, Japanese={japanese}: {e}"));
                assert!(clips.iter().all(|c| !c.frames.is_empty()));
                eprintln!("{bank}, Japanese={japanese}: {} samples", clips.len());
            }
        }
    }
    #[test]
    #[ignore = "requires TENCHU_RFD_DISC or TENCHU_WOH_DISC; checks every geometry area and stage texture against the source headers"]
    fn stage_archive() {
        let path = crate::darkness::path().unwrap();
        let disc = crate::source::open_disc(path.as_ref()).unwrap();
        let stages = tenchu_assets::darkness::stages::available(&disc);
        assert_eq!(stages.len(), if disc.is_xbox() { 22 } else { 20 });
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
        assert_eq!(regions, if disc.is_xbox() { 121 } else { 114 });
    }
    #[test]
    #[ignore = "requires TENCHU_RFD_DISC or TENCHU_WOH_DISC; decodes every primary character package from the owned resource ISO"]
    fn character_archive() {
        let path = crate::darkness::path().unwrap();
        let disc = crate::source::open_disc(path.as_ref()).unwrap();
        let characters = tenchu_assets::darkness::characters::load(&disc).unwrap();
        if disc.is_xbox() {
            assert_eq!(characters.len(), 98);
        } else {
            assert!(characters.len() >= 89);
        }
        let expected = if disc.is_xbox() {
            [
                ("pl00", 4085),
                ("pl01", 5573 + 8), // Strip faces plus eight triangle-list faces.
                ("pl02", 4953),
                ("em00", 4881),
            ]
        } else {
            [
                ("00000000", 3698),
                ("005648d0", 5573),
                ("009c3f90", 4621),
                ("02272320", 2640),
            ]
        };
        for (id, triangles) in expected {
            let character = characters.iter().find(|c| c.id == id).unwrap();
            assert_eq!(
                character.mesh.triangles.len(),
                triangles,
                "missing model parts for {id}"
            );
        }
        let mut winding = [0; 2];
        for c in characters.iter().filter(|c| c.id == expected[0].0) {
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Edition {
    #[default]
    Xbox,
    Ps2,
}

impl Edition {
    pub fn of(disc: &tenchu_assets::disc::Disc<impl tenchu_assets::ReadAt>) -> Self {
        if disc.is_xbox() {
            Self::Xbox
        } else {
            Self::Ps2
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Xbox => "Return from Darkness",
            Self::Ps2 => "Wrath of Heaven",
        }
    }

    pub fn prefix(self) -> &'static str {
        match self {
            Self::Xbox => "rfd",
            Self::Ps2 => "woh",
        }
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
pub use source::{
    active, clear_cache, connect, connected_models, include_models, include_movesets, known_discs,
    path,
};

#[cfg(test)]
mod stage_tests;
