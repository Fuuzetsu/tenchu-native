use super::{Debug, Game};
use crate::{
    lighting::{self, Light, Source, Sources},
    renderer::darkness::UNITS,
    settings::Lighting,
};
use glam::Vec3;
use tenchu_assets::Result;

fn sources(game: &Game) -> Sources {
    let mut sources = Sources::default();
    for lamp in game.lights() {
        let (kind, list) = if lamp.transient {
            ("Effect", &mut sources.flashes)
        } else if lamp.flame {
            ("Flame", &mut sources.fires)
        } else {
            ("Lamp", &mut sources.lamps)
        };
        let light = Light {
            flame: lamp.flame,
            emission_radius: 0.,
            position: lamp.position * UNITS,
            color: lamp.color,
            // Use the search extent of lighting/nearest.cpp as the cutoff.
            radius: lamp.radius * 2.5 * UNITS,
        };
        list.push(Source {
            name: format!("{kind} {}", lamp.slot),
            light,
        });
    }
    sources
}

pub(super) fn active(
    game: &Game,
    debug: &Debug,
    graphics: &crate::settings::Graphics,
    impacts: &super::impacts::Impacts,
) -> Vec<Source> {
    let settings = &graphics.lighting;
    if !settings.enabled || settings.count == 0 {
        return Vec::new();
    }
    let mut active = impacts.lights(&graphics.effects);
    active.extend(stage_lights(game, debug, settings));
    active.truncate(lighting::MAX_SCENE_LIGHTS);
    active
}

fn stage_lights(game: &Game, debug: &Debug, settings: &Lighting) -> Vec<Source> {
    let eye = debug.inspection_eye(game).unwrap_or(Vec3::ZERO);
    lighting::select(
        settings,
        eye * UNITS,
        debug.light_at(eye).map(|p| p * UNITS),
        sources(game),
    )
}

pub(super) fn focus(game: &Game, debug: &mut Debug, settings: &Lighting) -> Result<String> {
    let eye = debug.inspection_eye(game)? * UNITS;
    let projection = debug
        .camera
        .or(debug.follow_camera)
        .and_then(|camera| super::inspection::projection(game, camera))
        .or_else(|| game.frame().primary_view().map(|view| view.matrix()))
        .ok_or("Start a mission before inspecting lights.")?;
    let in_view = |s: &Source| {
        let point = s.light.position / UNITS;
        let clip = projection * Vec3::new(point.x, -point.y, point.z).extend(1.);
        clip.z > 0. && clip.z < clip.w && clip.x.abs() < clip.w && clip.y.abs() < clip.w
    };
    let sources = sources(game);
    let mut nearest = sources
        .lamps
        .into_iter()
        .chain(sources.fires)
        .filter(|s| {
            !settings.enabled
                || settings.count > 0
                    && if s.light.flame {
                        settings.fires
                    } else {
                        settings.lamps
                    }
        })
        .min_by(|a, b| {
            in_view(b).cmp(&in_view(a)).then_with(|| {
                eye.distance_squared(a.light.position)
                    .total_cmp(&eye.distance_squared(b.light.position))
            })
        })
        .ok_or("No room lights match the current lighting settings.")?;
    nearest.light.position /= UNITS;
    debug.focus_position(game, nearest.light.position)?;
    if let Some(camera) = &mut debug.camera {
        let ray = nearest.light.position - eye / UNITS;
        let distance = ray.length();
        if distance > 1. {
            camera.pitch = (-ray.y / distance).clamp(-1., 1.).asin().clamp(-1.5, 1.5);
            camera.position =
                nearest.light.position - camera.forward() * distance.clamp(100., 450.);
        }
    }
    Ok(nearest.name)
}

pub(super) fn markers(game: &Game, debug: &Debug, settings: &Lighting) -> Vec<Source> {
    if settings.enabled {
        return stage_lights(game, debug, settings);
    }
    let inspection = Lighting {
        enabled: true,
        ..Lighting::default()
    };
    stage_lights(game, debug, &inspection)
}
