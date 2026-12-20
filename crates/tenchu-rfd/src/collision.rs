//! BOH stage geometry. The group order, per-triangle flags, sphere tests
//! and tree leaves are all part of contact selection.
use crate::terrain::{normalize, plane_side};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use std::sync::Arc;

mod archive;
mod bridge;
mod camera;
pub(crate) use camera::Probe;
mod floor;
mod ledge;
pub(crate) use ledge::{LedgeContact, LedgeFace};
pub(crate) mod path;
mod radius;
mod surface;
pub(crate) use floor::FloorHit;
pub(crate) use surface::{player_flags, surface_view};
mod trace;
mod wall;

type Vector = [f32; 4];

fn xyz(v: Vector) -> Vec3 {
    Vec3::from_slice(&v)
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Bounds {
    min: Vec3,
    max: Vec3,
}
impl Bounds {
    fn overlaps(self, other: Self) -> bool {
        !self.min.cmpgt(other.max).any() && !other.min.cmpgt(self.max).any()
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
#[derive(serde::Serialize, serde::Deserialize)]
struct Triangle {
    a: Vector,
    b: Vector,
    c: Vector,
    normal: Vector,
    sphere: Vector,
}

impl Triangle {
    fn flags(&self) -> u32 {
        self.a[3].to_bits()
    }

    fn contains(&self, p: Vec3, threshold: f32) -> bool {
        let (a, b, c, normal) = (xyz(self.a), xyz(self.b), xyz(self.c), xyz(self.normal));
        for (start, end) in [(a, b), (b, c), (c, a)] {
            let product = (end - start).cross(p - start);
            if normal.dot(product) - threshold <= 0.0 {
                return false;
            }
        }
        true
    }

    fn face_normal(&self) -> Vec3 {
        let a = xyz(self.a);
        normalize((xyz(self.c) - a).cross(xyz(self.b) - a))
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Group {
    offset: u32,
    disabled: bool,
    bounds: Bounds,
    sphere: Vector,
    triangles: Vec<Triangle>,
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
struct Scene {
    groups: Vec<Group>,
    tree: Option<archive::Node>,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Stage {
    pub revision: u32,
    scene: Arc<Scene>,
    loading: archive::Loading,
    base: u32,
    projection_w: f32,
    pub(crate) slide_angle: f32,
}

impl Stage {
    pub(crate) fn capture<C: tenchu_assets::checkpoint::Capture>(
        &self,
        out: &mut C,
    ) -> Result<(), C::Error> {
        out.value(&self.revision)?;
        out.shared_arc(&self.scene, true)?;
        out.value(&(
            &self.loading,
            self.base,
            self.projection_w,
            self.slide_angle,
        ))
    }
}

#[derive(Clone, Copy)]
struct Hit<'a> {
    point: Vector,
    distance: f32,
    triangle: &'a Triangle,
    index: usize,
    offset: u32,
}

#[cfg(feature = "gpu")]
impl Stage {
    pub(crate) fn surfaces(&self, mut draw: impl FnMut([Vec3; 3], Vec3, u32)) {
        for group in self.scene.groups.iter().filter(|g| !g.disabled) {
            for t in &group.triangles {
                if t.flags() != 0 {
                    draw([xyz(t.a), xyz(t.b), xyz(t.c)], t.face_normal(), t.flags());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        trace::{Search, Trace},
        *,
    };

    fn floor(offset: u32, flags: u32) -> Group {
        let sphere = [50., 0., -50., 72.];
        let triangle = Triangle {
            a: [0., 0., 0., f32::from_bits(flags)],
            b: [100., 0., 0., 0.],
            c: [0., 0., -100., 1.],
            sphere,
            normal: [0., 1., 0., 0.],
        };
        Group {
            offset,
            disabled: false,
            bounds: Bounds {
                min: Vec3::new(0., 0., -100.),
                max: Vec3::new(100., 0., 0.),
            },
            sphere,
            triangles: vec![triangle, triangle],
        }
    }

    fn down(mode: Search) -> Trace {
        Trace {
            origin: Vec3::new(20., -10., -20.),
            delta: Vec3::Y * 30.,
            mask: 0x20000,
            exclude: 0,
            mode,
            strict: false,
            radius: 10.,
            capacity: 3,
        }
    }

    #[test]
    fn duplicate_floor_contacts_and_ties() {
        let scene = Scene {
            groups: vec![floor(48, 0x20000), floor(288, 0x20000)],
            tree: None,
        };
        let hits = scene.trace(&down(Search::Collect), &mut 0.);
        assert_eq!(hits.count, 3);
        assert_eq!(
            hits.list.iter().map(|h| h.offset).collect::<Vec<_>>(),
            [128, 208, 368]
        );
        let hit = hits.line.unwrap();
        assert_eq!(hit.distance, 11.);
        assert_eq!(hit.offset, 368);
        assert_eq!(hit.triangle.face_normal(), Vec3::NEG_Y);
        let first = scene.trace(&down(Search::First), &mut 0.);
        assert_eq!(first.count, 2);
        assert_eq!(first.line.unwrap().offset, 368);
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn a_drop_beyond_the_limit_can_still_land_on_a_platform() -> tenchu_assets::Result<()> {
        use bytemuck::bytes_of;
        let actor = 16;
        let mut ram = crate::host::Memory(&mut [0; 1024]);
        let mut stage = Stage::default();
        let terrain = crate::terrain::Terrain::default();
        let position = [20f32, 40., -20., 1.];
        ram.write(actor + 32, bytes_of(&position))?;
        ram.write(actor + 64, bytes_of(&10f32))?;
        // Unmapped terrain has height 1. The 200-unit limit uses stagePosition.
        ram.write(actor + 604, bytes_of(&(-199f32)))?;
        assert_eq!(
            stage.stealth_floor(&mut ram, &terrain, actor, 912)?,
            (1., true)
        );
        ram.write(actor + 604, bytes_of(&(-200f32)))?;
        assert_eq!(
            stage.stealth_floor(&mut ram, &terrain, actor, 912)?,
            (1., false)
        );
        Arc::make_mut(&mut stage.scene)
            .groups
            .push(floor(48, 0x20000));
        assert_eq!(
            stage.stealth_floor(&mut ram, &terrain, actor, 912)?,
            (0., true)
        );
        assert_eq!(ram.read::<[f32; 4]>(actor + 32)?, position);
        Ok(())
    }

    #[test]
    fn material_gate_and_moving_sphere() {
        let mut group = floor(48, 0x20000);
        group.triangles[0].a[3] = 0.;
        let mut scene = Scene {
            groups: vec![group],
            tree: None,
        };
        assert_eq!(scene.trace(&down(Search::Both), &mut 0.).count, 0);
        let nearest = scene.trace(&down(Search::Nearest), &mut 0.);
        assert_eq!(nearest.line.unwrap().index, 1);
        let center = [20., -4., -20., 1.];
        assert_eq!(scene.push(center, 10., 5., 0x20000, 0).groups, 0);
        scene.groups[0].triangles.remove(0);
        let push = scene.push(center, 10., 5., 0x20000, 0);
        assert_eq!(push.last.unwrap().point, [20., -9., -20., 1.]);
        scene.groups[0].disabled = true;
        assert_eq!(scene.trace(&down(Search::Nearest), &mut 0.).count, 0);
    }
}
