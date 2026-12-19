use tenchu_core::{camera::Mode, game::Game, math::Matrix};

use glam::{Mat4, Vec3};

#[derive(Clone, Copy, Default)]
struct Shot {
    view: Matrix,
    eye: Vec3,
    focus: Vec3,
}

impl Shot {
    fn source(view: Matrix, focus: tenchu_core::math::Position) -> Self {
        let rotation = super::models::rotation(view);
        Self {
            view,
            eye: -(rotation.inverse() * Vec3::from(view.translation.to_array().map(|v| v as f32))),
            focus: Vec3::from(focus.to_array().map(|v| v as f32)),
        }
    }

    fn looking_at(eye: Vec3, focus: Vec3) -> Self {
        let mut view = super::interpolation::source_matrix(Mat4::look_at_lh(eye, focus, Vec3::Y));
        view.translation = (-(super::models::rotation(view) * eye))
            .to_array()
            .map(|v| v.round() as i32)
            .into();
        Self { view, eye, focus }
    }

    fn blend(self, other: Self, alpha: f32) -> Self {
        if alpha <= 0.0 {
            return self;
        }
        if alpha >= 1.0 {
            return other;
        }
        let (eye, focus) = blend_orbit(self.eye, self.focus, other.eye, other.focus, alpha);
        Self::looking_at(eye, focus)
    }
}
pub(crate) fn blend_orbit(
    eye: Vec3,
    focus: Vec3,
    end_eye: Vec3,
    end_focus: Vec3,
    alpha: f32,
) -> (Vec3, Vec3) {
    let a = eye - focus;
    let b = end_eye - end_focus;
    let ra = a.length().max(1.0);
    let rb = b.length().max(1.0);
    let yaw = a.x.atan2(a.z);
    let turn = (b.x.atan2(b.z) - yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;
    let yaw = yaw + turn * alpha;
    let pa = (a.y / ra).clamp(-1.0, 1.0).asin();
    let pb = (b.y / rb).clamp(-1.0, 1.0).asin();
    let pitch = (pa + (pb - pa) * alpha).clamp(-1.56, 1.56);
    let radius = ra + (rb - ra) * alpha;
    let focus = focus.lerp(end_focus, alpha);
    let eye = focus
        + Vec3::new(
            yaw.sin() * pitch.cos(),
            pitch.sin(),
            yaw.cos() * pitch.cos(),
        ) * radius;
    (eye, focus)
}

#[derive(Default)]
pub struct Camera {
    tick: Option<u64>,
    critical: bool,
    previous: Shot,
    current: Shot,
    transition: Option<(Shot, u32)>,
    active: bool,
    owner: tenchu_core::math::Position,
}

impl Camera {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn tick(&mut self, game: &Game, enabled: bool) {
        let source = Shot::source(game.rendered_view, game.camera.reference);
        let critical = game.camera.mode == Mode::Critical;
        let owner = game.player().position;
        let continuous = self.tick.is_some_and(|t| t + 1 == game.tick)
            && owner
                .to_array()
                .into_iter()
                .zip(self.owner.to_array())
                .all(|(a, b)| a.abs_diff(b) < 2000);
        if !enabled || game.cinematic.active || !continuous {
            self.reset();
            self.current = source;
        } else {
            if critical != self.critical {
                self.transition = Some((self.current, 0));
            }
            self.previous = self.current;
            self.active = critical || self.transition.is_some();
            self.current = if let Some((start, step)) = &mut self.transition {
                *step += 1;
                let t = (*step as f32 / 12.0).min(1.0);
                let view = start.blend(source, t * t * (3.0 - 2.0 * t));
                if *step >= 12 {
                    self.transition = None;
                }
                view
            } else {
                source
            };
            if self.active {
                self.current = unobstructed(game, self.current).unwrap_or(source);
            }
        }
        self.tick = Some(game.tick);
        self.critical = critical;
        self.owner = owner;
    }

    pub fn sample(&self, tick: u64, alpha: f32) -> Option<Matrix> {
        (self.active && self.tick == Some(tick)).then(|| {
            self.previous
                .blend(self.current, alpha.clamp(0.0, 1.0))
                .view
        })
    }
}

fn unobstructed(game: &Game, shot: Shot) -> Option<Shot> {
    let (time, eye) = tenchu_core::terrain::ground_ray(
        &game.mission.terrain,
        &mut tenchu_core::terrain::Cursor::new(&game.mission.terrain),
        &game.math,
        shot.focus.to_array().map(|v| v.round() as i32).into(),
        shot.eye.to_array().map(|v| v.round() as i32).into(),
        0,
    )
    .ok()?;
    if time >= 4096 {
        return Some(shot);
    }
    let eye = Vec3::from(eye.to_array().map(|v| v as f32));
    (eye.distance_squared(shot.focus) > 1.0).then(|| Shot::looking_at(eye, shot.focus))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orbit_keeps_subject_framed_across_a_large_camera_cut() {
        let focus = Vec3::new(120_000.0, -24_000.0, -80_000.0);
        let a = Shot::looking_at(focus + Vec3::new(-2000.0, -1000.0, 4000.0), focus);
        let b = Shot::looking_at(focus + Vec3::new(2000.0, -1000.0, -4000.0), focus);
        for i in 0..=60 {
            let shot = a.blend(b, i as f32 / 60.0);
            let in_view = super::super::models::rotation(shot.view) * focus
                + Vec3::from(shot.view.translation.to_array().map(|v| v as f32));
            assert!(in_view.x.abs() < 2.0 && in_view.y.abs() < 2.0);
            assert!(in_view.z > 4500.0);
        }
        assert_eq!(a.blend(b, 0.0).view, a.view);
        assert_eq!(a.blend(b, 1.0).view, b.view);
    }

    #[test]
    #[ignore = "requires TENCHU_DISC; nominal-tick camera transitions leave source state unchanged"]
    fn transitions_are_cosmetic_and_sampling_is_read_only() {
        let path = std::env::var_os("TENCHU_DISC").expect("TENCHU_DISC");
        let assets = crate::startup::open(path.as_ref()).unwrap();
        for hero in 0..2 {
            let mut game = crate::session::Options {
                character: hero,
                ..Default::default()
            }
            .load(&assets)
            .unwrap();
            let mut camera = Camera::default();
            camera.tick(&game, true);
            for tick in 0..100 {
                game.camera.mode = Mode::Normal;
                game.step(0).unwrap();
                game.camera.mode = if (20..65).contains(&tick) {
                    Mode::Critical
                } else {
                    Mode::Normal
                };
                // Controlled camera cuts isolate presentation from kill animation selection.
                game.rendered_view.translation.x += if tick < 65 { 2000 } else { 0 };
                let state = crate::session::tests::state(&game);
                camera.tick(&game, true);
                let expected = camera.sample(game.tick, 0.5);
                for frames in [1, 2, 5, 8] {
                    for frame in 0..frames {
                        let _ = camera.sample(game.tick, frame as f32 / frames as f32);
                    }
                    assert_eq!(camera.sample(game.tick, 0.5), expected);
                }
                assert_eq!(state, crate::session::tests::state(&game));
                if tick > 84 {
                    assert!(expected.is_none());
                }
            }
            camera.tick(&game, false);
            assert!(camera.sample(game.tick, 0.5).is_none());
        }
    }
}
