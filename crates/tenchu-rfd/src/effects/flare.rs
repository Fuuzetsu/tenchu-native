use super::{Material, Point, Vertex, View};
use crate::{collision::Stage, math::wrap, terrain::normalize};
use glam::{Vec2, Vec3};
use tenchu_assets::darkness::lighting::flares::Layer;

#[derive(Clone, Copy)]
pub(crate) struct Camera {
    pub eye: Vec3,
    pub target: Vec3,
}

pub(crate) fn angles(delta: Vec3) -> Vec2 {
    Vec2::new(
        delta
            .y
            .atan2((delta.x * delta.x + delta.z * delta.z).sqrt()),
        (-delta.x).atan2(-delta.z),
    )
}

impl Camera {
    fn axis(self, angles: Vec2) -> (Vec3, Vec3) {
        // The game multiplies the rotations before transforming (0,0,-500).
        let c = angles.x.cos();
        let origin =
            Vec3::new(c * angles.y.sin(), -angles.x.sin(), c * angles.y.cos()) * -500. + self.eye;
        let projected = self.eye + normalize(self.target - self.eye) * 100.;
        (origin, normalize(projected - origin))
    }

    pub(crate) fn sun(self, view: &mut View, stage: &mut Stage, layers: &[Layer]) {
        let (origin, delta) = self.axis(Vec2::new(0.2268928, 2.565634));
        let ray = origin - self.eye;
        if stage.obscured(self.eye, normalize(ray) * 700.) {
            return;
        }
        let angle = angles(ray) - angles(self.target - self.eye);
        let pitch = wrap(angle.x);
        let yaw = wrap(angle.y).abs();
        if yaw < 0.4 && pitch > -0.3 && pitch < 0. {
            view.flare(origin, delta, layers, 1. - yaw / 0.4, 0.5);
        }
    }

    pub(crate) fn directional(
        self,
        view: &mut View,
        layers: &[Layer],
        strength: f32,
        angles: Vec2,
    ) {
        let (origin, delta) = self.axis(angles);
        view.flare(origin, delta, layers, strength, 1.);
    }
}

fn color(layer: &Layer, strength: f32, scale: f32) -> u32 {
    let value = ((layer.color >> 24) as f32 * strength * scale) as i32;
    let alpha = value.min(255) as u8;
    (u32::from(alpha) << 24)
        | ((layer.color & 255) << 16)
        | (layer.color & 0xff00)
        | ((layer.color >> 16) & 255)
}

impl View {
    fn flare(&mut self, origin: Vec3, delta: Vec3, layers: &[Layer], strength: f32, scale: f32) {
        // These overlays are always submitted at depth zero, even outside the view.
        for layer in layers {
            self.place(origin + delta * layer.distance);
            let color = color(layer, strength, scale);
            let points = Vertex::square(layer.radius, layer.uv).map(|v| Point {
                position: [v.x, v.y, 0.],
                color,
                uv: [v.u, v.v],
            });
            self.enqueue(0., Material::Overlay(layer.subtract), self.world, points);
        }
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Flash(pub i32);

impl Flash {
    fn strength(&mut self, cut: i16) -> Option<f32> {
        match cut {
            1 => {
                self.0 = 0;
                Some(0.5)
            }
            2 => {
                self.0 = self.0.wrapping_add(1);
                Some(match self.0 {
                    110..=129 => (0.5 + f64::from(self.0 - 110) * 0.075) as f32,
                    130..=150 => (2. - f64::from(self.0 - 130) * 0.075) as f32,
                    _ => 0.5,
                })
            }
            3 => Some(2.),
            _ => None,
        }
    }

    pub(crate) fn draw(&mut self, view: &mut View, layers: &[Layer], cut: i16) {
        let Some(strength) = self.strength(cut) else {
            return;
        };
        for layer in layers {
            view.billboard(
                Vec3::new(9600., 14000., 3700.),
                Vertex::square(layer.radius, layer.uv),
                color(layer, strength, 1.),
                Material::Overlay(false),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_and_fade_of_the_cut_two_flash() {
        let mut flash = Flash::default();
        for _ in 0..109 {
            flash.strength(2);
        }
        assert_eq!(flash.strength(2), Some(0.5));
        for _ in 0..19 {
            flash.strength(2);
        }
        assert_eq!(flash.strength(2), Some(2.));
        assert_eq!(flash.strength(2), Some(1.925));
        assert_eq!(flash.strength(1), Some(0.5));
        assert_eq!(flash.strength(2), Some(0.5));
        assert_eq!(flash.strength(4), None);
    }
}
