use super::*;
use tenchu_assets::darkness::map::Projection;

impl Map<'_> {
    pub(super) fn area(&self, p: Vec3) -> u16 {
        let Vec3 { x, y, z } = p;
        let [cave, tower] = self.data.floors;
        match self.stage {
            0 => match crate::rain::region(0, 0, p) {
                4 => 2,
                2 => 3,
                3 => 4,
                5 => 5,
                _ => 1,
            },
            1 => match crate::weather::snow_region(self.snow, p) {
                2 => 4,
                3 => 5,
                4 => 3,
                _ if z < -16000. => 1,
                _ => 2,
            },
            2 if y > cave[1] + 5. && self.visible => 1,
            2 if y > cave[2] + 5. && !(x > 4000. && z < -1400.) => 2,
            2 => 3,
            3 => self.rooms(x, y, z),
            5 => match crate::rain::region(5, 5, p) {
                n @ 1..=4 => n as u16 * 2 - 1,
                n @ 6..=9 => (n as u16 - 5) * 2,
                _ => 9,
            },
            6 => 1 + u16::from(x < 6000. && z > -4500. && y < -4480.),
            7 => 1 + tower[..3].iter().position(|h| y > *h + 10.).unwrap_or(3) as u16,
            8 => 1 + u16::from((y < -2400. && x < 7750.) || x < 3800.),
            9 => 1 + u16::from(y < -3250. || (x > 4400. && x < 6400. && y < -3000.)),
            15 | 25 if y > -690. => 1,
            15 | 25 => 2,
            17 if self.visible => {
                if z < -4000. {
                    2
                } else {
                    3
                }
            }
            17 => {
                if x < 10000. {
                    1
                } else {
                    4
                }
            }
            29 if x > 6000. => 1,
            29 => 2,
            _ => 0,
        }
    }
    fn rooms(&self, x: f32, y: f32, z: f32) -> u16 {
        let rooms = &self.data.rooms;
        if x > 12000. {
            return if y > rooms[6][4] + 5. {
                if self.visible { 7 } else { 6 }
            } else if y > rooms[7][4] + 5. {
                8
            } else if y > rooms[8][4] + 5. {
                if self.visible && z < -4650. { 11 } else { 9 }
            } else if x > 16500. {
                12
            } else {
                10
            };
        }
        if self.visible {
            for (area, xs, zs) in [
                (4, 6300.0..7400.0, -5200.0..-5000.0),
                (3, 6000.0..6300.0, -4800.0..-3800.0),
                (5, 6900.0..7200.0, -11200.0..-10700.0),
            ] {
                if xs.contains(&x) && zs.contains(&z) {
                    return area;
                }
            }
        }
        let inside = |i: usize, inset: f32| {
            let [left, right, far, near, floor] = rooms[i];
            x >= left + inset
                && x < right - inset
                && z >= far + inset
                && z < near - inset
                && y > floor
        };
        if (0..4).any(|i| inside(i, 10.)) {
            return 2;
        }
        let [left, right, far, near, floor] = rooms[4];
        if y > floor
            && ((x >= left + 10. && x < right - 10. && z >= far + 10. && z < -9550.)
                || ((5360.0..6490.0).contains(&x) && z >= -9550. && z < near - 10.))
        {
            return 2;
        }
        if inside(9, 0.) || inside(10, 0.) {
            13
        } else {
            1
        }
    }

    pub(super) fn projection(&self, area: u16) -> Projection {
        let i = match self.stage {
            2 | 7 => usize::from(area.saturating_sub(1)),
            3 => usize::from(area > 5 && area != 13),
            17 => usize::from(area > 3),
            _ => 0,
        };
        self.data.projections[self.layout][i]
    }
}

pub(super) fn pixels(projection: Projection, p: Vec3) -> [f32; 2] {
    let [x0, x1, z0, z1] = projection.bounds;
    let [l, r, b, t] = projection.pixels.map(f32::from);
    [
        (p.x - x0) / (x1 - x0) * (r - l) + l,
        (p.z - z0) / (z1 - z0) * (t - b) + b,
    ]
}
