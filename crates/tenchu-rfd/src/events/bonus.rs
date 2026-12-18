//! The final two maps use ordered open boxes instead of room cells.
use tenchu_assets::darkness::events::Bounds;

#[derive(Clone, Copy)]
struct Room {
    id: i8,
    bounds: Bounds,
}

const fn room(id: i8, x: [f32; 2], y: f32, z: [f32; 2]) -> Room {
    Room {
        id,
        bounds: Bounds {
            low: [x[0], y, z[0]],
            high: [x[1], f32::INFINITY, z[1]],
        },
    }
}

const ANY: f32 = f32::NEG_INFINITY;
const ROOMS: [Room; 15] = [
    room(46, [2750., 3250.], -1500., [-6350., -6000.]),
    room(47, [1790., 2060.], -1500., [-5200., -4850.]),
    room(49, [1300., 1540.], -1500., [-5870., -5600.]),
    room(40, [7800., 7935.], -700., [-2600., -2390.]),
    room(41, [3730., 3880.], -700., [-5100., -5000.]),
    room(42, [8600., 8750.], -1200., [-1200., -1000.]),
    room(43, [2200., 2300.], -1200., [-4400., -4200.]),
    room(60, [2000., 2200.], -1500., [-4760., -4540.]),
    room(61, [1830., 2055.], -1500., [-5150., -4900.]),
    room(15, [7933., 8320.], ANY, [-2600., -2390.]),
    room(16, [3730., 3880.], ANY, [-5450., -5099.]),
    room(17, [8600., 8750.], ANY, [-1200., -750.]),
    room(18, [2165., 2329.], ANY, [-4300., -3890.]),
    room(44, [6100., 6250.], ANY, [-3200., -2900.]),
    room(45, [5900., 6100.], ANY, [-3200., -2900.]),
];

const TEMPLE: Room = room(46, [2400., 3500.], -1900., [-2930., -1360.]);

fn rooms(stage: u16) -> &'static [Room] {
    if stage == 30 {
        std::slice::from_ref(&TEMPLE)
    } else {
        &ROOMS
    }
}

pub(super) fn bounds(stage: u16, area: i8) -> Option<Bounds> {
    rooms(stage).iter().find(|r| r.id == area).map(|r| r.bounds)
}

pub(crate) fn area(stage: u16, layout: u16, index: i8, p: [f32; 3]) -> i8 {
    for room in rooms(stage) {
        if room.id == 60 && !((layout == 0 && index > 0) || layout == 1) {
            continue;
        }
        if (0..3).all(|i| p[i] > room.bounds.low[i] && p[i] < room.bounds.high[i]) {
            return room.id;
        }
    }
    let [x, y, z] = p;
    if stage == 29
        && ((x > 4500. && x < 7650.)
            || (x > 1200. && x < 3600. && y > -1800. && z < -3600. && z > -6500.)
            || y < -1000.)
    {
        48
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opening_has_priority_over_the_lower_corridor() {
        assert_eq!(area(29, 0, 0, [7934., -699., -2500.]), 40);
        assert_eq!(area(29, 0, 0, [7934., -700., -2500.]), 15);
        assert_eq!(area(29, 0, 0, [7933., -700., -2500.]), 0);
    }
}
