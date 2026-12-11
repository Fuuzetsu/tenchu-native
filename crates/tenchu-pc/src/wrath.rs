#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "requires TENCHU_WOH_DISC; checks every geometry area and stage texture against the source headers"]
    fn stage_archive() {
        let path = std::env::var_os("TENCHU_WOH_DISC").unwrap();
        let disc = crate::source::open_disc(path.as_ref()).unwrap();
        let stages = tenchu_assets::wrath::stages::available(&disc);
        assert_eq!(stages.len(), 20);
        for id in stages {
            let stage = tenchu_assets::wrath::stages::load(&disc, id).unwrap();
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
pub mod models;
#[cfg(not(target_arch = "wasm32"))]
mod source;
#[cfg(not(target_arch = "wasm32"))]
pub use source::{connect, include_models};
