use super::{Aspect, Mesh, Projection, World, weather::UNITS};
use crate::{settings::Effects, visuals::contact::Contact};
use glam::{Mat4, Vec3};
use tenchu_kurenai::{camera::surface, particles::render::weapon_impacts};

pub(super) fn draw(
    mesh: &mut Mesh,
    world: &World,
    view: Projection,
    aspect: Aspect,
    settings: &Effects,
) {
    if !settings.sparks || settings.spark_density == 0 {
        return;
    }
    let mut impacts = weapon_impacts(world).peekable();
    if impacts.peek().is_none() {
        return;
    }
    let mut particles = Contact::default();
    for (origin, age) in impacts {
        particles.sample_sparks(origin * UNITS, age, settings.spark_density, |from, to| {
            surface(&world.stage, from / UNITS, to / UNITS).is_some()
        });
    }
    // Inverse depth at Kurenai's far plane loses the direction to
    // rounding. The game already has the camera axes, including roll.
    let axes = (
        view.eye * UNITS,
        glam::Mat3::from_mat4(view.view.transpose()),
    );
    let camera = Mat4::from_cols_array_2d(&aspect.clip(view.matrix))
        * Mat4::from_scale(Vec3::splat(1. / UNITS));
    mesh.sparks(
        &particles
            .geometry_in_view(camera, axes, 1., settings)
            .vertices,
    );
    mesh.sparks(&particles.impact_in_view(axes, 0., settings).vertices);
}
