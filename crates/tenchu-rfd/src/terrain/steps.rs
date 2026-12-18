//! Fast movement crosses one grid axis at a time. The second pass starts
//! after the first has been clipped. A tie starts with Z.
use super::{Terrain, Vec3, contact::SLOPE};

fn edge(corners: [Vec3; 4], y: f32, spacing: f32, axis: usize, positive: bool) -> Option<f32> {
    let (mut top, mut bottom) = (0, 0);
    for i in 1..4 {
        if corners[top].y > corners[i].y {
            top = i;
        } else if corners[i].y > corners[bottom].y {
            bottom = i;
        }
    }
    let min = corners[top].y;
    if min > y || (min - corners[bottom].y) / spacing > -SLOPE {
        return None;
    }
    // Keep the first occurrence of either extreme. When both are on
    // the same side the choice falls back to the direction of travel.
    let side = if axis == 0 { 1 } else { 2 };
    let corner = if top & side == bottom & side {
        if positive { 0 } else { side }
    } else {
        let blocks_positive = if axis == 0 {
            bottom & 1 == 0
        } else {
            bottom & 2 != 0
        };
        if positive != blocks_positive {
            return None;
        }
        bottom & side
    };
    Some(corners[corner][axis])
}

impl Terrain {
    fn sweep_step(&self, mut p: Vec3, axis: usize, mut travel: f32, spacing: f32) -> Option<f32> {
        if travel == 0. || !travel.is_finite() || spacing <= 0. {
            return None;
        }
        let goal = p[axis] + travel;
        let positive = travel > 0.;
        loop {
            if let Some(cell) = self.cell(p)
                && let Some(edge) = edge(cell.corners(), p.y, spacing, axis, positive)
                && if positive { goal >= edge } else { goal <= edge }
            {
                return Some(edge);
            }
            if positive {
                if travel <= 0. {
                    break;
                }
                p[axis] += travel.min(spacing);
                travel -= spacing;
            } else {
                if travel >= 0. {
                    break;
                }
                p[axis] += travel.max(-spacing);
                travel += spacing;
            }
        }
        None
    }

    pub(crate) fn clip_steps(
        &self,
        mut start: Vec3,
        movement: &mut [f32; 4],
        normal: &mut [f32; 4],
        radius: f32,
        spacing: f32,
    ) -> u32 {
        let [x, _, z, _] = *movement;
        if x * x + z * z < 900. {
            return 0;
        }
        let order = if x.abs() > z.abs() { [0, 2] } else { [2, 0] };
        let mut mask = 0;
        for i in order {
            if movement[i] == 0. {
                continue;
            }
            let span = if movement[i] >= 0. { radius } else { -radius };
            if let Some(edge) = self.sweep_step(start, i, span + movement[i], spacing) {
                normal[i] = if movement[i] > 0. { -1. } else { 1. };
                movement[i] = edge - start[i] - span;
                mask |= if i == 0 { 1 } else { 2 };
            }
            start[i] += movement[i];
        }
        mask
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_edges_use_downward_y_and_reversed_grid_z() {
        let cell = [
            Vec3::new(0., 0., 50.),
            Vec3::new(50., -86., 50.),
            Vec3::new(0., 0., 0.),
            Vec3::new(50., -86., 0.),
        ];
        assert_eq!(edge(cell, -86., 50., 0, true), Some(0.));
        assert_eq!(edge(cell, -86., 50., 0, false), None);
        assert_eq!(edge(cell, -87., 50., 0, true), None);
        assert_eq!(edge(cell, -86., 50., 2, false), Some(0.));
        let slope = [cell[1], cell[1], cell[2], cell[2]];
        assert_eq!(edge(slope, 0., 50., 2, true), Some(0.));
        assert_eq!(edge(slope, 0., 50., 2, false), None);
    }
}
