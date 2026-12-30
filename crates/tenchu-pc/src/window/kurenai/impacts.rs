use super::{Aspect, Mesh, Projection, World, weather::UNITS};
use crate::{settings::Effects, visuals::contact::Contact};
use glam::{Mat4, Vec3};
use tenchu_kurenai::{
    camera::surface,
    particles::render::{Room, gunfire, splashes, weapon_impacts},
};

pub(super) fn draw(
    mesh: &mut Mesh,
    world: &World,
    view: Projection,
    aspect: Aspect,
    room: Room,
    settings: &Effects,
) {
    if settings.gunfire {
        shots(mesh, world, view);
    }
    let sparks = settings.sparks && settings.spark_density > 0;
    if !settings.splashes && !sparks {
        return;
    }
    // Inverse depth at Kurenai's far plane loses the direction to
    // rounding. The game already has the camera axes, including roll.
    let axes = (
        view.eye * UNITS,
        glam::Mat3::from_mat4(view.view.transpose()),
    );
    let camera = Mat4::from_cols_array_2d(&aspect.clip(view.matrix))
        * Mat4::from_scale(Vec3::splat(1. / UNITS));
    if settings.splashes {
        let mut water = Contact::default();
        for (origin, age, kind) in splashes(world) {
            if !room.splash_visible(world, origin) {
                continue;
            }
            let strength = match kind {
                279 => 0.55,
                38 => 0.85,
                39 => 1.,
                _ => 1.35,
            };
            water.sample_splash(origin * UNITS, age, strength);
        }
        mesh.weather(&water.geometry_in_view(camera, axes, 1., settings).vertices);
    }
    if !sparks {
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
    mesh.sparks(
        &particles
            .geometry_in_view(camera, axes, 1., settings)
            .vertices,
    );
    mesh.sparks(&particles.impact_in_view(axes, 0., settings).vertices);
}

pub(super) fn lights(world: &World) -> impl Iterator<Item = super::Light> + '_ {
    gunfire(world).filter_map(|(p, direction, fields)| {
        direction?;
        let source = crate::lighting::gun_muzzle(p * UNITS, fields as f32 * 0.5)?.light;
        Some(super::Light {
            position: p.into(),
            color: source.color,
            radius: source.radius / UNITS,
            enabled: true,
            mode: 0,
            flags: 0,
        })
    })
}

fn shots(mesh: &mut Mesh, world: &World, view: Projection) {
    use crate::render_effects::{gun_impact, soft_patch};
    use tenchu_core::effects::GunPart;

    let basis = glam::Mat3::from_mat4(view.view.transpose());
    for (origin, direction, fields) in gunfire(world) {
        let delta = origin - view.eye;
        if basis.z_axis.dot(delta) <= 0. {
            continue;
        }
        let part = if direction.is_some() {
            GunPart::Muzzle
        } else {
            GunPart::Surface
        };
        gun_impact(
            basis,
            origin * UNITS,
            direction.unwrap_or_default(),
            part,
            fields as f32 * 0.5,
            |position, axes, color, glow, rounded, opacity| {
                if opacity > 0. {
                    let vertices = soft_patch(position, axes, color, glow, rounded, opacity);
                    if glow {
                        mesh.sparks(&vertices);
                    } else {
                        mesh.weather(&vertices);
                    }
                }
            },
        );
    }
}
