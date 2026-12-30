//! Kakure runs at priority 23000. Releasing a cloth frees its owner slot
//! immediately, but the falling cloth remains a task for 61 updates.
use super::Effects;
use crate::{
    Stage, animal,
    combat::Combat,
    motion::{orientation, transform},
};
use glam::{Vec3, Vec4};

const WEIGHT: [f32; 9] = [
    1., 0.9, 0.81, 0.729, 0.6561, 0.59049, 0.531441, 0.4782969, 0.43046721,
];
type Grid = [[Vec3; 9]; 9];

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Cloth {
    owner: usize,
    tracked: bool,
    attached: bool,
    falling: Option<i16>,
    ground: f32,
    pub(super) visible: bool,
    pub(super) positions: Grid,
    velocities: Grid,
}

impl Effects {
    pub(crate) fn stealth_cloth(&mut self, owner: usize, enabled: bool) {
        if enabled {
            // _TaskMake still succeeds when eff_cloth_tcb_buff is full.
            self.cloths.push(Cloth {
                owner,
                tracked: self.cloths.iter().filter(|c| c.tracked).count() < 8,
                ..Default::default()
            });
        } else {
            for c in &mut self.cloths {
                if c.tracked && c.owner == owner {
                    c.tracked = false;
                    c.falling = Some(60);
                }
            }
        }
    }
}

impl Cloth {
    pub(super) fn tick(&mut self, stage: &Stage, combat: &Combat) -> bool {
        let [left, right] = if let Some(timer) = &mut self.falling {
            if *timer < 0 {
                return false;
            }
            *timer -= 1;
            [self.positions[0][0], self.positions[0][8]]
        } else {
            let Some(pose) = combat.poses.get(&self.owner) else {
                return false;
            };
            let position = combat
                .object(Some(self.owner))
                .map_or(pose.translation, |c| c.position);
            self.ground = animal::height(stage, position, -60.) - 2.;
            let matrix = orientation(pose.angles, pose.translation);
            let offset =
                transform(matrix, Vec4::new(0., -10., -10., 1.)).truncate() - pose.translation;
            let [left, right] = [15, 19].map(|i| pose.bones[i].w_axis.truncate() + offset);
            if !self.attached {
                self.positions = [std::array::from_fn(|x| {
                    let weight = 1. - 0.125 * x as f32;
                    left * (1. - weight) + right * weight
                }); 9];
                self.attached = true;
                return true;
            }
            [left, right]
        };
        self.update(left, right);
        self.visible = true;
        true
    }

    fn update(&mut self, left: Vec3, right: Vec3) {
        let l = left - self.positions[0][0];
        let r = right - self.positions[0][8];
        for y in 0..9 {
            for x in 0..9 {
                let old = self.positions[y][x];
                let mut force = if y == 0 {
                    l * WEIGHT[x] + r * WEIGHT[8 - x]
                } else {
                    self.velocities[y - 1][x] * 0.1
                };
                force.y += 1.2;
                let mut next = old + force + self.velocities[y][x];
                if y != 0 {
                    next.y = next.y.min(self.ground);
                    let above = self.positions[y - 1][x];
                    let d = next - above;
                    let length = d.length();
                    if length > 18. {
                        next = above + d * (1. / length) * 18.;
                    }
                }
                self.positions[y][x] = next;
                self.velocities[y][x] = (next - old) * 0.7;
            }
            if y == 0 {
                self.constrain_top();
            }
        }
    }

    fn constrain_top(&mut self) {
        let top = &mut self.positions[0];
        for x in 1..8 {
            // Reading left to right, each correction uses the original
            // point with the neighbour's current position.
            let point = top[x];
            for (adjacent, weight) in [(top[x - 1], WEIGHT[x]), (top[x + 1], WEIGHT[8 - x])] {
                let d = point - adjacent;
                let length = d.length();
                if length > 8. {
                    let correction = adjacent + d * (1. / length) * 8. - point;
                    top[x] += correction * weight;
                }
            }
        }
    }
}

#[test]
fn cloth_top_uses_uncorrected_point_and_velocity() {
    let mut c = Cloth {
        ground: 100.,
        ..Default::default()
    };
    c.positions[0][0].x = -18.;
    c.positions[0][2].x = 18.;
    c.update(-18. * Vec3::X, Vec3::ZERO);
    let target = -10. * WEIGHT[1] + 10. * WEIGHT[7];
    assert!((c.positions[0][1].x - target).abs() < 0.00001);
    assert_eq!(c.velocities[0][1], Vec3::Y * (1.2 * 0.7));
    assert_eq!(c.positions[1][1], Vec3::Y * (1.2 * 0.7 * 0.1 + 1.2));
}
