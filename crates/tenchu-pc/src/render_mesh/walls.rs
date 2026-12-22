//! WORLD.C DrawConstruction shifts only the nearest scenery bucket by 0x37
//! ordering-table slots relative to HUMAN.C and EFFECT.C DrawShadow. Allow
//! this overlap only at a wall immediately behind the actor in the view.
use super::{Part, Vertex};
use crate::visuals::surfaces::intersect_points;
use glam::{Vec3, Vec4};
use tenchu_assets::model::Geometry;
use tenchu_core::{construction::Mesh, game::Game, ids::ATTR_SUSPEND};

// MAX_HUMANS in main.exe.h. The camera uniform in scene.wgsl has one plane
// per actor. A zero plane leaves ordinary depth testing intact.
pub(crate) const SLOTS: usize = 40;
pub(crate) type Walls = [Vec4; SLOTS];
pub(crate) const EMPTY: Walls = [Vec4::ZERO; SLOTS];
const REACH: f32 = (0x37 * 16) as f32;

pub(crate) fn owner(part: Part) -> Option<usize> {
    match part {
        Part::Actor { root, .. } | Part::Equipment { root, .. } => Some(root),
        _ => None,
    }
}

fn slot(game: &Game, root: usize) -> Option<usize> {
    game.roster
        .order
        .iter()
        .take(SLOTS)
        .position(|&id| game.roster.get(id).root_model == root)
}

// The PSX texture page occupies the low 16 bits. Keep the owner with the
// vertex across batching, including the separately sorted translucent faces.
pub(crate) fn tag<'a>(
    game: &Game,
    root: usize,
    vertices: impl IntoIterator<Item = &'a mut Vertex>,
) {
    if let Some(slot) = slot(game, root) {
        let tag = (slot as u32 + 1) << 16;
        for v in vertices {
            v.page |= tag;
        }
    }
}

pub(crate) fn contacts(game: &Game, eye: Vec3) -> Walls {
    let mut planes = EMPTY;
    let Ok(buckets) = game.construction.select(&game.scene, &game.camera) else {
        return planes;
    };
    for (plane, &id) in planes.iter_mut().zip(&game.roster.order) {
        let actor = game.roster.get(id);
        if actor.attribute & ATTR_SUSPEND != 0 {
            continue;
        }
        // Probe at the standing waist, keeping the root on the camera side
        // even when the pose leans through the panel.
        let Some(waist) = game
            .mission
            .models
            .get(&actor.mesh_kind)
            .and_then(|parts| parts.first())
        else {
            continue;
        };
        let mut root = Vec3::from(actor.position.to_array().map(|v| v as f32));
        root.y += f32::from(waist.position[1]);
        let mut end = root + (root - eye).normalize_or_zero() * REACH;
        for &index in &buckets[0] {
            let object = &game.construction.objects[index];
            let Mesh::Map(part) = object.mesh else {
                continue;
            };
            let part = &game.mission.map[part];
            let origin = Vec3::from(part.position.map(f32::from)) * 10.0;
            if (origin - root).abs().max_element() > f32::from(object.size) + REACH {
                continue;
            }
            for geometry in &part.geometry {
                nearest_wall(geometry, origin, root, &mut end, plane);
            }
        }
    }
    planes
}

fn nearest_wall(geometry: &Geometry, origin: Vec3, root: Vec3, end: &mut Vec3, plane: &mut Vec4) {
    for face in super::draw_tmd_faces(geometry).filter(|face| !face.translucent) {
        for tri in super::face_order(face).chunks_exact(3) {
            let points = std::array::from_fn(|i| {
                let v = geometry.vertices[face.corners[tri[i]].vertex as usize];
                origin + Vec3::from(v.map(f32::from))
            });
            if let Some(hit) = intersect_points(points, root, *end, 0)
                && hit.normal.y == 0.0
            {
                *end = hit.position;
                *plane = hit.normal.extend(-hit.normal.dot(hit.position));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_assets::game::GameAssets;

    #[test]
    #[ignore = "requires TENCHU_DISC; Gaisen Mission 1 merchant house panel at the gold screen"]
    fn wall_overlap_is_limited_to_the_near_side_of_the_panel() {
        let disc = std::env::var_os("TENCHU_DISC").unwrap();
        let assets = GameAssets::open(crate::source::open_disc(disc.as_ref()).unwrap()).unwrap();
        let mut game = crate::session::Options::default().load(&assets).unwrap();
        // BizHawk Rikimaru, layout 1, tick 1000. The head reaches Z -11521
        // even though the root is still 82 units in front of MAP.MAD part 152.
        let eye = [18560, -2004, -15488];
        game.camera
            .set_view(eye.into(), [18642, -1597, -10611].into(), &game.math)
            .unwrap();
        let eye = Vec3::from(eye.map(|v| v as f32));
        let player = slot(&game, game.player().root_model).unwrap();
        let mut contact = |z, eye| {
            game.roster.get_mut(game.player_id).position = [18619, -500, z].into();
            contacts(&game, eye)[player]
        };
        let wall = contact(-12082, eye);
        assert_eq!(wall.truncate(), Vec3::NEG_Z);
        assert!((wall.w + 12000.).abs() < 0.01);
        assert_eq!(contact(-13200, eye), Vec4::ZERO);
        assert_eq!(contact(-11918, eye), Vec4::ZERO);
        assert_eq!(
            contact(-12082, Vec3::new(18619., -2004., -9000.)),
            Vec4::ZERO
        );
    }
}
