//! Falling below a zone requires a strict increase of Y. The castle
//! selects a map by height, including the two stairwell exceptions.
use super::{
    Terrain, Vec3,
    area::{mapped, static_floor},
};
use tenchu_assets::darkness::areas::Regions;

fn threshold(stage: u32, area: i8) -> Option<f32> {
    Some(match (stage, area) {
        (1, 40) => -1600.,
        (1, 34 | 43) => -400.,
        (2, 25 | 6 | 109 | 10) => -450.,
        (2, 26 | 11) => -120.,
        (4, 25 | 26) => -4500.,
        (4, 27 | 28) => -5000.,
        (4, 8 | 29) => -3100.,
        (4, 30) => -2900.,
        (4, 5 | 31) => -4600.,
        (4, 32) => -4900.,
        (4, 33) => -4400.,
        (6, 25 | 27) => -1000.,
        (6, 26) => -900.,
        (6, 28) => -1500.,
        (6, 29) => -2200.,
        (6, 30..=32) => -2000.,
        (7, 80..=82) => -330.,
        (7, 83) => -1490.,
        (7, 84) => -1370.,
        (7, 87) => -4200.,
        (7, 90) => -3400.,
        (8, 25) => -2800.,
        (9, 25) => -100.,
        (9, 26) => -1900.,
        (9, 20 | 21 | 27) => -3000.,
        _ => return None,
    })
}

impl Terrain {
    pub(crate) fn castle_area(&self, regions: &Regions, p: [f32; 3]) -> i8 {
        mapped(self.area(p, static_floor(regions, Vec3::from_array(p)) as usize))
    }

    pub(crate) fn in_fall_zone(
        &self,
        regions: &Regions,
        stage: u32,
        p: [f32; 3],
        layer: i32,
    ) -> bool {
        if self.selector == Some(crate::extra::STAGE) {
            return self.maps[0].as_ref().is_some_and(|map| {
                p[1] > map.heights[0] - crate::extra::VOID_DEPTH + crate::extra::FALL_DEPTH
            });
        }
        let area = match stage {
            1 | 4 | 8 | 9 => self.area(p, 0),
            2 if layer == 2 => self.area(p, 2),
            6 => self.area(p, 1),
            7 => self.castle_area(regions, p),
            30 => return p[1] > -600.,
            _ => return false,
        };
        threshold(stage, area).is_some_and(|limit| p[1] > limit)
    }
}
