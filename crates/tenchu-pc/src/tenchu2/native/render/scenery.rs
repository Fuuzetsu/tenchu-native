use std::collections::BTreeSet;
use tenchu_assets::tenchu2::level::Level;
use tenchu_core::tenchu2::{
    environment::scenery::{Frame, Model, Source},
    world::World,
};

#[derive(Default)]
pub(super) struct Terrain {
    key: Option<TerrainKey>,
    surfaces: Vec<crate::render_effects::Surface>,
}

#[derive(PartialEq)]
struct TerrainKey {
    phases: Vec<i16>,
    atmosphere: bool,
    fog: Option<(tenchu_core::math::Matrix, u16)>,
}

impl Terrain {
    pub fn invalidate(&mut self) {
        self.key = None;
    }

    pub fn surfaces(&self) -> &[crate::render_effects::Surface] {
        &self.surfaces
    }

    pub fn prepare(
        &mut self,
        source: Static<'_>,
        view: tenchu_core::math::Matrix,
        renderer: &mut crate::renderer::Renderer,
        mesh: &mut crate::renderer::Mesh,
    ) {
        let graphics = renderer.graphics();
        let key = TerrainKey {
            phases: source
                .level
                .scene
                .statics
                .iter()
                .zip(source.phases.unwrap_or_default())
                .filter_map(|(object, &phase)| {
                    matches!(
                        object.kind,
                        tenchu_assets::tenchu2::level::objects::StaticKind::Model(_)
                    )
                    .then_some(phase)
                })
                .collect(),
            atmosphere: super::atmosphere(graphics),
            fog: graphics.fog.then_some((view, graphics.fog_distance)),
        };
        if self.key.as_ref() == Some(&key) {
            return;
        }
        // Source fog bakes camera depth into vertex colours. Reuse the buffer
        // as the camera moves, and keep sorting transparent faces each draw.
        let mut output = super::Builder::new(view, source.level, graphics);
        source.draw(&mut output, true);
        if graphics.fog {
            renderer.update_mesh(mesh, &mut output.terrain);
        } else {
            *mesh = renderer.upload_owned(output.terrain);
        }
        self.surfaces = output.surfaces;
        self.key = Some(key);
    }
}

pub(super) struct Static<'a> {
    pub level: &'a Level,
    pub meshes: &'a crate::visuals::models::Meshes,
    pub math: &'a tenchu_core::math::Math,
    pub phases: Option<&'a [i16]>,
}

impl Static<'_> {
    pub fn draw(&self, output: &mut super::Builder, props: bool) {
        for part in &self.level.map {
            output.model(
                self.meshes,
                part,
                tenchu_core::math::Matrix {
                    translation: part.position.map(|v| i32::from(v) * 10).into(),
                    ..Default::default()
                },
                super::ModelStyle::Terrain,
            );
        }
        if props {
            for (part, matrix) in super::static_models(self.level, self.math, self.phases) {
                output.model(self.meshes, part, matrix, super::ModelStyle::Terrain);
            }
        }
    }
}

pub(super) fn distant_objects<'a>(
    world: &'a World,
    level: &'a Level,
    frame: &Frame,
    math: &'a tenchu_core::math::Math,
) -> impl Iterator<Item = Model> + 'a {
    let drawn: BTreeSet<_> = frame
        .models
        .iter()
        .filter_map(|model| match model.source {
            Source::Object(index) => Some(index),
            Source::Static(_) => None,
        })
        .collect();
    world
        .environment
        .objects
        .iter()
        .enumerate()
        .filter(move |(index, object)| level.grid.contains(object.cell) && !drawn.contains(index))
        .flat_map(move |(index, object)| {
            let yaw = object.fall_yaw.unwrap_or_else(|| {
                object
                    .actor
                    .and_then(|i| world.actors.get(i))
                    .map_or(object.yaw, |a| a.actor.rotation.y)
            });
            Model::poses(index, object, yaw, math).into_iter().flatten()
        })
}

#[cfg(test)]
mod tests;
