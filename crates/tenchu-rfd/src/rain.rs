//! Camera-centred storm, terrain splashes and rain attached to posed models.
mod bridge;
mod draw;
mod model;
use crate::weather::scatter;
use crate::{math::wrap, random::Random, terrain::normalize};
pub(crate) use bridge::Storms;
use glam::Vec3;

pub(crate) fn region(stage: i32, current: i32, p: Vec3) -> i32 {
    if stage != current {
        return -1;
    }
    let [x, y, z] = p.to_array();
    match stage {
        0 if x < 4500. && z < -6900. => 1,
        0 if x < 8350. && z >= -4700. => 2,
        0 if (8400. ..9700.).contains(&x) && (-7500. ..-3000.).contains(&z) => 5,
        0 if (2450. ..3350.).contains(&x) && (-7500. ..-4700.).contains(&z) => 4,
        0 => 3,
        5 if x < 3900. && z >= -5300. => 1,
        5 if x >= 3900. && z >= -2350. => 6,
        5 if x >= 4900. && (-6600. ..-2350.).contains(&z) && y < -890. => 2,
        5 if x >= 6500. && (-7750. ..-5550.).contains(&z) => 7,
        5 if (7500. ..9400.).contains(&x) && (-10700. ..-7750.).contains(&z) => 3,
        5 if x >= 7400. && z >= -12250. => 8,
        5 if (x >= 5800. && z < -12250.) || ((5400. ..5800.).contains(&x) && z < -13300.) => 4,
        5 if ((5400. ..5800.).contains(&x) && (-13300. ..-12100.).contains(&z))
            || (x < 5400. && z < -10600.) =>
        {
            9
        }
        5 => 5,
        _ => -1,
    }
}

#[derive(Clone, Copy)]
struct Area {
    stage: i32,
    layout: i32,
}

impl Area {
    fn limit(self, p: Vec3, count: usize) -> usize {
        match region(0, self.stage, p) {
            1 => count / 3,
            2 | 3 if self.layout == 1 => 0,
            3 => count / 2,
            _ => count,
        }
    }
}

pub(crate) fn covered(p: Vec3) -> bool {
    p.x > 8400. && p.x < 9600. && p.z < -2600.
}

fn sheltered(p: Vec3) -> bool {
    (p.x < 3400. && p.z > -6850. && p.z < -4750.) || covered(p)
}

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Streak {
    head: Vec3,
    tail: Vec3,
    active: bool,
}

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Mist {
    p: Vec3,
    active: bool,
}

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Leaf {
    p: Vec3,
    angles: Vec3,
    alpha: u8,
}

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Splash {
    p: Vec3,
    size: f32,
    alpha: u8,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Storm {
    center: Vec3,
    streaks: [Streak; 32],
    mist: [Mist; 16],
    leaves: [Leaf; 5],
    started: bool,
    rings: [Splash; 16],
    spray: [Splash; 24],
}

impl Storm {
    fn follow(&mut self, eye: Vec3, target: Vec3) {
        self.center = eye + normalize(target - eye) * 200.;
    }

    fn tick(
        &mut self,
        wind: Option<Vec3>,
        height: impl Fn(Vec3) -> f32,
        rng: &mut Random,
    ) -> [usize; 2] {
        let center = self.center;
        let drift = wind.unwrap_or_default() * 10.;
        for drop in &mut self.streaks {
            if drop.active {
                // The vector subtraction overwrites the original tail's Y adjustment.
                drop.tail = drop.head - drift;
                drop.head.y += 70.;
                drop.head += drift;
                if drop.head.distance(center) > 400. {
                    drop.active = false;
                }
            } else {
                drop.head = scatter(center, 640., rng);
                drop.head.y -= rng.unit() * 320.;
                drop.tail = drop.head;
                drop.active = true;
            }
        }
        for m in &mut self.mist {
            if m.active {
                if let Some(wind) = wind {
                    m.p += wind * 7.;
                }
                m.p.y += 1.;
                if m.p.distance(center) > 240. {
                    m.p = center + (m.p - center);
                    m.active = false;
                }
            } else {
                m.p = scatter(center, 384., rng);
                m.p.y += (rng.unit() - 0.5) * 384.;
                m.active = true;
            }
        }
        for leaf in &mut self.leaves {
            if !self.started {
                leaf.p = scatter(center, 1000., rng);
                leaf.p.y -= rng.unit() * 500.;
                continue;
            }
            if wind.is_some() {
                leaf.p += drift;
            }
            for angle in leaf.angles.as_mut() {
                *angle = wrap(*angle + (rng.unit() - 0.5));
            }
            let delta = leaf.p - center;
            let depth = (delta.x * delta.x + delta.z * delta.z).sqrt();
            leaf.alpha = ((700. - depth) / 350.).clamp(64., 200.) as u8 + 55;
            if depth > 700. {
                leaf.p.x = center.x - delta.x * 0.9;
                leaf.p.z = center.z - delta.z * 0.9;
                leaf.p.y = center.y - (rng.unit() - 0.5) * 1000.;
            }
        }
        self.started = true;
        let mut splashes = |drops: &mut [Splash], ring: bool| {
            for drop in drops {
                drop.p = scatter(center, 1600., rng);
                drop.p.y = 1.;
                drop.p.y = height(drop.p);
                let intensity = if ring {
                    drop.p.y -= 2.;
                    drop.size = rng.unit() * 64. + 36.;
                    80.
                } else {
                    drop.size = rng.unit() * 32. + 16.;
                    120.
                };
                let depth = drop.p.distance(center);
                drop.alpha = ((1600. - depth) / 1600. * intensity) as u8;
            }
            rng.below(if ring { 3 } else { 2 }) as usize
        };
        [
            splashes(&mut self.rings, true),
            splashes(&mut self.spray, false),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roofs_and_density_zones_have_different_edges() {
        let area = Area {
            stage: 0,
            layout: 1,
        };
        let p = Vec3::new(8400., 0., -3000.);
        assert_eq!(area.limit(p, 24), 0);
        let p = p - Vec3::Z;
        assert_eq!(area.limit(p, 24), 24);
        assert!(!sheltered(p));
        assert!(sheltered(p + Vec3::X));
        assert_eq!(area.limit(Vec3::new(3000., 0., -7000.), 16), 5);
        assert_eq!(region(0, 5, p), -1);
    }

    #[test]
    fn clipped_drop_leaves_slot_for_next_attempt() {
        use crate::{effects::View, math::IDENTITY};
        use tenchu_assets::darkness::rain::Rain;
        let mut drops = [model::Drop::default(), model::Drop::default()];
        let mut rng = Random(42);
        let mut tables = Rain::default();
        let mut sequence = Random(42);
        let first = sequence.below(15) as usize;
        for _ in 0..3 {
            sequence.next();
        }
        let second = sequence.below(15) as usize;
        tables.bones[first] = [0, 0];
        tables.bones[second] = [1, 1];
        let pose = |i| Ok(Vec3::new(if i == 0 { 4. } else { 0. }, 0., 0.5));
        let mut projection = IDENTITY;
        projection[1][1] = 0.01;
        let mut view = View::new(IDENTITY, projection);
        model::draw(&mut drops, &mut view, &tables, true, true, &mut rng, pose).unwrap();
        assert_eq!(view.offsets.len(), 1);
        let seed = rng.0;
        let mut redraw = View::new(IDENTITY, projection);
        model::draw(
            &mut drops,
            &mut redraw,
            &tables,
            true,
            false,
            &mut rng,
            |_| panic!(),
        )
        .unwrap();
        assert_eq!(rng.0, seed);
        assert_eq!(redraw.words, view.words);
    }
}
