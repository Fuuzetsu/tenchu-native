use tenchu_core::{camera::Mode, game::Game, math::Matrix};

use super::interpolation::blend_camera;

#[derive(Default)]
pub struct Camera {
    tick: Option<u64>,
    critical: bool,
    previous: Matrix,
    current: Matrix,
    transition: Option<(Matrix, u32)>,
    active: bool,
    owner: tenchu_core::math::Position,
}

impl Camera {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn tick(&mut self, game: &Game, enabled: bool) {
        let source = game.rendered_view;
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
                let t = (*step as f32 / 18.0).min(1.0);
                let view = blend_camera(*start, source, t * t * (3.0 - 2.0 * t));
                if *step >= 18 {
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
        (self.active && self.tick == Some(tick))
            .then(|| blend_camera(self.previous, self.current, alpha.clamp(0.0, 1.0)))
    }
}

fn unobstructed(game: &Game, mut view: Matrix) -> Option<Matrix> {
    let rotation = super::models::rotation(view);
    let eye =
        -(rotation.inverse() * glam::Vec3::from(view.translation.to_array().map(|v| v as f32)));
    let eye = eye.to_array().map(|v| v.round() as i32).into();
    let (_, eye) = tenchu_core::terrain::ground_ray(
        &game.mission.terrain,
        &mut tenchu_core::terrain::Cursor::new(&game.mission.terrain),
        &game.math,
        game.camera.reference,
        eye,
        0,
    )
    .ok()?;
    view.translation = (-(rotation * glam::Vec3::from(eye.to_array().map(|v| v as f32))))
        .to_array()
        .map(|v| v.round() as i32)
        .into();
    Some(view)
}

#[cfg(test)]
mod tests {
    use super::*;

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
