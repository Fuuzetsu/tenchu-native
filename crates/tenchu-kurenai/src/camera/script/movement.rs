use super::{Pair, Vec3, wrap};
use crate::motion::{orientation, transform};
use glam::Vec4;
use std::f32::consts::{FRAC_PI_2, PI};
use tenchu_assets::kurenai::camera::{Offset, Shot};

impl From<Offset> for Pair {
    fn from(offset: Offset) -> Self {
        Self {
            eye: offset.eye.into(),
            target: offset.target.into(),
        }
    }
}

// ftan uses a split pi/2 and a continued fraction ending in 19.
fn tangent(angle: f32) -> f32 {
    let quadrant = (angle / FRAC_PI_2 + if angle >= 0. { 0.5 } else { -0.5 }) as i32;
    let x = 4.454455e-6 * quadrant as f32 + (angle - 1.570_800_8 * quadrant as f32);
    let square = x * x;
    let mut tail = 0.;
    for n in (3..=19).rev().step_by(2) {
        tail = square / (n as f32 - tail);
    }
    let tan = x / (1. - tail);
    if quadrant & 1 != 0 && tan != 0. {
        -1. / tan
    } else {
        tan
    }
}

pub(super) fn lens(fov: f32) -> f32 {
    208. / tangent(wrap(fov / 2. / 180. * PI))
}

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub(super) enum Movement {
    #[default]
    Hold,
    Linear(Pair),
    Accelerate {
        start: Pair,
        delta: Pair,
        blend: f32,
        speed: f32,
        acceleration: f32,
    },
    Approach(Pair, f32),
    Orbit {
        angles: Vec4,
        step: Vec4,
    },
}

impl Movement {
    pub(super) fn new(shot: Shot, start: Pair, end: Pair, duration: i16) -> Self {
        let frames = if duration > 1 {
            duration - 1
        } else {
            shot.move_frames
        } as f32;
        match shot.movement {
            0 => Self::Hold,
            1 => Self::Linear(end),
            2 | 3 => {
                let mut speed = if shot.movement == 2 { 1. } else { -1. } / (frames * frames);
                let acceleration = speed * 2.;
                if shot.movement == 3 {
                    speed -= acceleration * frames;
                }
                Self::Accelerate {
                    start,
                    delta: Pair {
                        eye: end.eye - start.eye,
                        target: end.target - start.target,
                    },
                    blend: 0.,
                    speed,
                    acceleration,
                }
            }
            4 => Self::Approach(end, shot.damping),
            5 => {
                let reversed = Pair {
                    eye: start.target,
                    target: start.eye,
                };
                let angles = reversed
                    .angles()
                    .extend(0.)
                    .extend(-start.target.distance(start.eye));
                let delta = Vec3::from(shot.end.eye) * (1. / frames);
                let step = (delta / 180. * PI).extend(-shot.radius_delta / frames);
                Self::Orbit { angles, step }
            }
            _ => unreachable!(),
        }
    }

    pub(super) fn step(&mut self, pair: &mut Pair, remaining: i16, roll: &mut f32) {
        match self {
            Self::Hold => (),
            Self::Linear(end) => pair.damp(*end, 1. / f32::from(remaining), false),
            Self::Accelerate {
                start,
                delta,
                blend,
                speed,
                acceleration,
            } => {
                *blend += *speed;
                *speed += *acceleration;
                pair.target = start.target + delta.target * *blend;
                pair.eye = start.eye + delta.eye * *blend;
            }
            Self::Approach(end, blend) => pair.damp(*end, *blend, false),
            Self::Orbit { angles, step } => {
                *angles += *step;
                for i in 0..3 {
                    angles[i] = wrap(angles[i]);
                }
                let matrix = orientation(angles.truncate(), Vec3::ZERO);
                pair.eye =
                    pair.target + transform(matrix, Vec4::new(0., 0., angles.w, 1.)).truncate();
                *roll = angles.z;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focal_length_uses_half_the_field_of_view() {
        assert!((lens(90.) - 208.).abs() < 0.0001);
        assert!((lens(120.) - 120.08885).abs() < 0.001);
        assert_eq!(tangent(0.), 0.);
    }
}
