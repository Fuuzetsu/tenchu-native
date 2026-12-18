use std::f32::consts::FRAC_PI_4;
use tenchu_assets::darkness::events::Door;

fn facing(yaw: f32) -> u8 {
    if yaw > -FRAC_PI_4 && yaw < FRAC_PI_4 {
        0
    } else if (FRAC_PI_4..3. * FRAC_PI_4).contains(&yaw) {
        1
    } else if yaw <= -FRAC_PI_4 && yaw > -3. * FRAC_PI_4 {
        3
    } else {
        2
    }
}

pub(super) fn inside(zone: Door, [x, _, z]: [f32; 3], wall: bool) -> bool {
    let mx = if wall && zone.axis != 0 {
        zone.margin
    } else {
        0.
    };
    let mz = if wall && zone.axis == 0 {
        zone.margin
    } else {
        0.
    };
    x >= zone.min_x - mx && x <= zone.max_x + mx && z >= zone.min_z - mz && z <= zone.max_z + mz
}

pub(super) fn approach(zone: Door, [x, _, z]: [f32; 3], yaw: f32, wall: bool) -> bool {
    let direction = facing(yaw);
    let (facing, along, min, max) = if zone.axis == 0 {
        if direction & 1 == 0 {
            return false;
        }
        let mid = (zone.max_x - zone.min_x) / 2. + zone.min_x;
        let side = if x >= mid && x <= zone.max_x {
            1
        } else if x >= zone.min_x && x <= mid {
            3
        } else {
            return false;
        };
        (side, z, zone.min_z, zone.max_z)
    } else {
        if direction & 1 != 0 {
            return false;
        }
        let mid = (zone.min_z - zone.max_z) / 2. + zone.max_z;
        let side = if z <= zone.max_z && z >= mid {
            0
        } else if z <= mid && z >= zone.min_z {
            2
        } else {
            return false;
        };
        (side, x, zone.min_x, zone.max_x)
    };
    if wall {
        direction == facing ^ 2
            && ((max..=max + zone.margin).contains(&along)
                || (min - zone.margin..=min).contains(&along))
    } else {
        direction == facing && (min..=max).contains(&along)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn center_prefers_positive_side_and_wall_reverses_facing() {
        let zone = Door {
            axis: 0,
            min_x: 0.,
            max_x: 8.,
            min_z: -3.,
            max_z: 3.,
            margin: 2.,
        };
        assert!(approach(zone, [4., 0., 0.], FRAC_PI_4, false));
        assert!(!approach(zone, [4., 0., 0.], -FRAC_PI_4, false));
        assert!(approach(zone, [4., 0., -5.], -FRAC_PI_4, true));
        assert!(!approach(zone, [4., 0., 0.], -FRAC_PI_4, true));
        assert!(!approach(zone, [4., 0., -5.], -FRAC_PI_4, false));
    }
}
