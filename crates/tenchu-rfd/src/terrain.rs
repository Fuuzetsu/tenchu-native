//! Live THIT height and area grids. The stage can replace a slot while
//! playing. All queries use the same map until that transfer completes.
use glam::Vec3;
use tenchu_assets::darkness::collision::{Area, Ground, map_index};

mod area;
mod passage;
pub(crate) use area::Activity;
mod bridge;
mod contact;
mod grid;
mod ledge;
pub(crate) mod lifecycle;
mod push;
pub(crate) mod scene;
mod steps;
pub(crate) mod stream;
pub(crate) use push::{OPPOSING, Push};
mod wall;
mod water;
mod zones;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Terrain {
    pub scene: scene::Selection,
    stream: stream::Stream,
    selector: Option<u8>,
    alternate: bool,
    support_material: u8,
    #[serde(skip)]
    areas: [Option<Area>; 16],
    #[serde(skip)]
    maps: [Option<Ground>; 8],
}

#[derive(serde::Deserialize)]
pub(crate) struct Grids {
    areas: [Option<Area>; 16],
    maps: [Option<Ground>; 8],
}
impl Terrain {
    pub(crate) fn extra_stage(&mut self, void_height: f32) {
        self.selector = Some(crate::extra::STAGE);
        self.scene = Default::default();
        self.maps[0] = Some(Ground {
            origin: [-320_000., 320_000.],
            dimensions: [1, 1],
            cell_size: 640_000.,
            heights: vec![void_height; 4],
            materials: vec![0; 4],
        });
    }
    pub(crate) fn capture_grids<C: tenchu_assets::checkpoint::Capture>(
        &self,
        out: &mut C,
    ) -> Result<(), C::Error> {
        out.shared(&self.areas)?;
        out.shared(&self.maps)
    }
    pub(crate) fn restore_grids(&mut self, data: Grids) {
        self.areas = data.areas;
        self.maps = data.maps;
    }
}
struct Cell<'a> {
    map: &'a Ground,
    index: usize,
    x: f32,
    z: f32,
    local: Vec3,
}

impl Terrain {
    fn map(&self, point: Vec3) -> Option<&Ground> {
        let stage = self.selector?;
        let slot = match stage {
            0 if point.y == 1.0 => {
                if !self.alternate {
                    return None;
                }
                3
            }
            // The Deserted Temple callback can select two empty slots.
            30 if point.x >= 10500.0 => 2,
            30 if point.z <= -11000.0 => 1,
            _ => map_index(stage, self.areas[1].as_ref(), point.to_array()),
        };
        self.maps[slot].as_ref()
    }

    fn cell(&self, point: Vec3) -> Option<Cell<'_>> {
        let map = self.map(point)?;
        Cell::new(map, point, indices(map, point))
    }

    // Follow, climb and landing reuse one material byte. An out-of-grid
    // probe returns height 1 without overwriting the previous sample.
    pub(crate) fn actor_contact(&mut self, point: Vec3, spacing: f32) -> (f32, Option<Vec3>, u8) {
        let (height, normal, material) = self.contact_at(point, spacing);
        if let Some(value) = material {
            self.support_material = value;
        }
        (height, normal, self.support_material)
    }

    pub(crate) fn contact_at(&self, point: Vec3, spacing: f32) -> (f32, Option<Vec3>, Option<u8>) {
        let Some(cell) = self.cell(point) else {
            return (1., None, None);
        };
        let material = cell.map.materials[cell.third() + 1];
        let (height, normal) = cell.contact(point, spacing);
        (height, normal, Some(material))
    }

    pub(crate) fn triangle_side(&self, point: Vec3) -> Option<u32> {
        Some(triangle_side(point, self.cell(point)?.corners()))
    }

    pub(crate) fn triangle_at(&self, p: Vec3) -> Option<[Vec3; 3]> {
        let [a, b, c, _] = self.cell(p)?.corners();
        Some([a, b, c])
    }

    pub(crate) fn normal_at(&self, p: Vec3) -> Vec3 {
        let Some([a, b, c]) = self.triangle_at(p) else {
            return Vec3::ZERO;
        };
        normalize((b - a).cross(c - a))
    }

    pub(crate) fn height(&self, point: Vec3, material: bool) -> (f32, Option<u8>) {
        let Some(map) = self.map(point) else {
            return (if material { 100.0 } else { 1.0 }, None);
        };
        let Some(cell) = Cell::new(map, point, indices(map, point)) else {
            return (1.0, None);
        };
        cell.height(material)
    }
}

fn indices(map: &Ground, point: Vec3) -> [i32; 2] {
    // The small strip just before zero truncates into the first cell.
    [
        ((point.x - map.origin[0]) / map.cell_size) as i32,
        (-((point.z - map.origin[1]) / map.cell_size)) as i32,
    ]
}

impl<'a> Cell<'a> {
    fn new(map: &'a Ground, point: Vec3, [x, z]: [i32; 2]) -> Option<Self> {
        let [width, depth] = map.dimensions;
        if x as usize >= width || z as usize >= depth {
            return None;
        }
        Some(Self {
            map,
            index: z as usize * (width + 1) + x as usize,
            x: x as f32 * map.cell_size,
            z: z as f32 * map.cell_size,
            local: Vec3::new(point.x - map.origin[0], point.y, point.z - map.origin[1]),
        })
    }

    fn third(&self) -> usize {
        self.index + self.map.dimensions[0] + 1
    }

    fn height(&self, material: bool) -> (f32, Option<u8>) {
        let h = &self.map.heights;
        let a = h[self.index];
        let b = h[self.index + 1];
        let c = h[self.third()];
        let max = a.max(b).max(c);
        if max - a.min(b).min(c) >= 100.0 {
            return (max, None);
        }
        // The height query projects in local coordinates, whereas the
        // polygon queries below first translate the upper left corner.
        let s = self.map.cell_size;
        let value = project_height(
            self.local,
            Vec3::new(self.x, a, -self.z),
            Vec3::new(self.x + s, b, -self.z),
            Vec3::new(self.x, c, -(self.z + s)),
        );
        let mat = (material && value != 1.0).then(|| self.map.materials[self.third()]);
        (value, mat)
    }

    fn corners(&self) -> [Vec3; 4] {
        let x = self.x + self.map.origin[0];
        let z = -self.z + self.map.origin[1];
        let s = self.map.cell_size;
        let h = &self.map.heights;
        [
            Vec3::new(x, h[self.index], z),
            Vec3::new(x + s, h[self.index + 1], z),
            Vec3::new(x, h[self.third()], z - s),
            Vec3::new(x + s, h[self.third() + 1], z - s),
        ]
    }
}

fn project_height(point: Vec3, a: Vec3, b: Vec3, c: Vec3) -> f32 {
    plane_height(point, a, b, c).unwrap_or(point.y)
}

pub(crate) fn plane_height(point: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
    let first = a - c;
    let second = b - c;
    let ny = first.z * second.x - first.x * second.z;
    if ny == 0.0 {
        return None;
    }
    Some(
        0.0 - (((first.y * second.z - first.z * second.y) * (point.x - c.x)
            + (first.x * second.y - first.y * second.x) * (point.z - c.z))
            / ny
            - c.y),
    )
}

pub(crate) fn normalize(v: Vec3) -> Vec3 {
    let length = v.length();
    if length == 0.0 {
        Vec3::ZERO
    } else {
        v * (1.0 / length)
    }
}

pub(crate) fn plane_side(point: Vec3, origin: Vec3, normal: Vec3) -> u32 {
    let projection = (origin - point).dot(normal);
    if projection < -0.001 {
        16
    } else if projection > 0.001 {
        1
    } else {
        256
    }
}

fn triangle_side(point: Vec3, [a, b, c, _]: [Vec3; 4]) -> u32 {
    let normal = normalize((b - a).cross(c - a));
    plane_side(point - normal, a, normal)
}

#[cfg(test)]
impl Terrain {
    pub(crate) fn test_cell(heights: [f32; 4], cell_size: f32) -> Self {
        let mut terrain = Terrain {
            selector: Some(0),
            ..Default::default()
        };
        terrain.maps[0] = Some(Ground {
            origin: [50.0, -50.0],
            dimensions: [1, 1],
            cell_size,
            heights: heights.to_vec(),
            materials: vec![2, 4, 6, 8],
        });
        terrain
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn terrain(heights: [f32; 4]) -> Terrain {
        Terrain::test_cell(heights, 50.)
    }

    #[test]
    fn height_and_material_have_distinct_early_returns() {
        let mut terrain = terrain([10., 20., 30., 100.]);
        let mut point = Vec3::new(75., 0., -75.);
        assert_eq!(terrain.height(point, true), (25., Some(6)));
        point.x = 25.;
        assert_eq!(terrain.height(point, true), (15., Some(6)));
        point.x = 0.;
        assert_eq!(terrain.height(point, true), (1., None));
        point.y = 1.;
        assert_eq!(terrain.height(point, true), (100., None));
        point.x = 75.;
        terrain.maps[3] = terrain.maps[0].clone();
        terrain.alternate = true;
        terrain.maps[3].as_mut().unwrap().heights[2] = 110.;
        assert_eq!(terrain.height(point, true), (110., None));
    }

    #[test]
    fn missing_ground_preserves_the_last_actor_material() {
        let mut terrain = terrain([10.; 4]);
        assert_eq!(
            terrain.actor_contact(Vec3::new(75., 0., -75.), 50.),
            (10., None, 8)
        );
        assert_eq!(terrain.actor_contact(Vec3::ZERO, 50.), (1., None, 8));
        assert_eq!(terrain.contact_at(Vec3::ZERO, 50.), (1., None, None));
    }

    #[test]
    fn careful_steps_use_strict_drop_and_relief_thresholds() {
        let flat = terrain([0.; 4]);
        let ledge = terrain([0., 0., 0., 61.]);
        let point = |y| Vec3::new(75., y, -75.);
        assert!(!flat.unsafe_footing(point(-120.)));
        assert!(flat.unsafe_footing(point(-120.01)));
        assert!(ledge.unsafe_footing(point(59.99)));
        assert!(!ledge.unsafe_footing(point(60.)));
        assert!(!terrain([0., 0., 0., 60.]).unsafe_footing(point(10.)));
    }

    #[test]
    fn steep_edges_follow_the_isolated_corner() {
        let terrain = terrain([0., 0., 0., -100.]);
        let point = Vec3::new(75., -50., -75.);
        let cell = terrain.cell(point).unwrap();
        let (height, normal) = cell.contact(point, 50.);
        assert_eq!(height, 0.);
        assert!(normal.unwrap().y < 0.);
        let (flags, crossing, direction) = cell.edges(point, 50., 3).unwrap();
        assert_eq!(flags, 15);
        assert_eq!(crossing, point);
        assert_eq!(direction.x, -direction.z);
        assert!(direction.x < 0.);
        assert!(cell.edges(Vec3::new(75., -101., -75.), 50., 3).is_none());
    }

    #[test]
    fn item_support_checks_the_fourth_corner_before_projecting_three() {
        let point = Vec3::new(75., 0., -75.);
        let at_limit = terrain([0., 0., 0., -86.]);
        let above_limit = terrain([0., 0., 0., -86.01]);
        assert_eq!(at_limit.item_floor(point, 50.), Some(0.));
        assert_eq!(at_limit.item_floor(point - Vec3::Y, 50.), None);
        assert_eq!(above_limit.item_floor(point, 50.), None);
    }

    #[test]
    fn shoulders_and_feet_disagree_at_exact_ground_height() {
        let terrain = terrain([10.; 4]);
        let p = Vec3::new(75., 10., -75.);
        assert!(terrain.reaches(p, Vec3::X, 25., 50.));
        assert_eq!(terrain.wall_distance(p, Vec3::X, 25., 50.), None);
        assert_eq!(
            terrain.wall_distance(p + Vec3::Y, Vec3::X, 25., 50.),
            Some(-50.)
        );
    }

    #[test]
    fn crossing_requires_more_than_the_maximum_walkable_rise() {
        let p = Vec3::new(75., -40., -75.);
        let steep = |rise: f32| terrain([0., 0., 0., -rise]).crosses_wall(p, Vec3::X, 25., 50.);
        assert!(!steep(86f32));
        assert!(steep(86f32.next_up()));
    }

    #[test]
    fn stepping_beyond_a_tile_and_resolving_a_sphere() {
        let terrain = terrain([0.; 4]);
        let p = Vec3::new(75., -5., -75.);
        let floor = terrain.line(p, p + Vec3::Y * 15., true);
        assert_eq!(floor.result, 1);
        assert_eq!(floor.point, Some(Vec3::new(75., 0., -75.)));
        assert_eq!(floor.normal, Some(Vec3::NEG_Y));
        assert_eq!(terrain.radius(p, 15.), Some(Vec3::new(75., -15., -75.)));
        let edge = terrain.line(p, p + Vec3::X * 35., false);
        assert_eq!(edge.result, 2);
        assert_eq!(edge.point, Some(p + Vec3::X * 40.));
        assert_eq!(edge.normal, Some(Vec3::NEG_X));
    }
}
