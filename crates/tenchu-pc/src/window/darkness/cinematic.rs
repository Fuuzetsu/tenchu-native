//! Cosmetic blends between the player view and the game's stealth shots.
use super::{Game, Settings};
use crate::visuals::stealth_camera::blend_orbit;
use glam::{Mat4, Vec3};

#[derive(Clone, Copy)]
struct Pose {
    eye: Vec3,
    target: Vec3,
    focal: f32,
}

#[derive(Default)]
pub(super) struct Cinematic {
    last: Option<(u32, bool, Vec3, Pose)>,
    start: Option<(u32, Pose)>,
    matrix: Option<Mat4>,
}

impl Cinematic {
    pub(super) fn sample(&self, settings: &Settings) -> Option<Mat4> {
        if settings.graphics.stealth_camera && !settings.retro {
            self.matrix
        } else {
            None
        }
    }

    pub(super) fn advance(&mut self, game: &Game, settings: &Settings) {
        let Some(source) = game
            .player_view()
            .filter(|_| settings.graphics.stealth_camera && !settings.retro)
        else {
            *self = Self::default();
            return;
        };
        let tick = game.state().unpaused;
        if self.last.is_some_and(|(t, ..)| t == tick) {
            return;
        }
        let Some(view) = game.frame().primary_view() else {
            *self = Self::default();
            return;
        };
        let player = Vec3::from(game.state().players[0].position);
        let goal = Pose {
            eye: source.eye.into(),
            target: source.target.into(),
            focal: view.projection.y_axis.y,
        };
        let mut current = goal;
        self.matrix = None;
        if let Some((previous, critical, owner, pose)) = self.last
            && previous.wrapping_add(1) == tick
            && (player - owner).abs().max_element() < 200.
        {
            if critical != source.stealth {
                self.start = Some((previous, pose));
            }
        } else {
            self.start = None;
        }
        if let Some((begin, from)) = self.start {
            let elapsed = tick.wrapping_sub(begin);
            if elapsed < 12 {
                let t = elapsed as f32 / 12.;
                let t = t * t * (3. - 2. * t);
                let (eye, target) = blend_orbit(from.eye, from.target, goal.eye, goal.target, t);
                let eye = Vec3::from(game.clip_view(eye.into(), target.into()));
                let focal = from.focal + (goal.focal - from.focal) * t;
                let stage = Vec3::new(1., -1., 1.);
                if (eye - target).cross(Vec3::Y).length_squared() > 1. && focal > 0. {
                    let mut projection = view.projection;
                    projection.x_axis.x *= focal / projection.y_axis.y;
                    projection.y_axis.y = focal;
                    let matrix =
                        projection * Mat4::look_at_lh(eye * stage, target * stage, Vec3::Y);
                    if matrix.is_finite() {
                        self.matrix = Some(matrix);
                        current = Pose { eye, target, focal };
                    }
                }
            } else {
                self.start = None;
            }
        }
        self.last = Some((tick, source.stealth, player, current));
    }
}
