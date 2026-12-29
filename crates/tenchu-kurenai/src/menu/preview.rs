//! Menu camera, skin requests and fixed light assignments.
use super::{Menu, Model, Projection, Random, State};
use crate::{
    particles::render::{self, Blend, Primitive},
    player::View,
    skin,
};
use glam::Vec3;
use std::{f32::consts::PI, sync::Arc};
use tenchu_assets::kurenai::{
    menu::{Cast, Illumination},
    motion::Clip,
    save::CameraFrame,
    scenery::ModelLighting,
    skin::Skin,
};

pub struct PreviewActor<'a> {
    pub slot: u16,
    pub skin: &'a Skin,
    pub model: &'a Model,
    pub lighting: ModelLighting,
}

/// Submit quads[..behind], then Art::backdrops in order, actors, the light
/// sprite, effects and finally quads[behind..]. Translate follow_eye batches
/// by projection.eye.
pub struct Preview<'a> {
    pub projection: Projection,
    pub actors: Vec<PreviewActor<'a>>,
    /// Monzen's first backdrop carries the frame-water flag.
    pub water: &'a [crate::scenery::WaterRow],
    pub behind: usize,
    pub(crate) light: Option<glam::Vec4>,
    pub(crate) layers: Vec<render::menu::Layer<'a>>,
}

impl Preview<'_> {
    pub fn effects(
        &self,
        art: &tenchu_assets::kurenai::menu::Art,
        emit: impl FnMut(usize, Blend, Primitive),
    ) {
        render::menu::draw(art, self.projection, &self.layers, emit);
    }

    /// The light sprite keeps its projected Z for both corners.
    pub fn light_sprite(
        &self,
        art: &tenchu_assets::kurenai::menu::Art,
    ) -> Option<(usize, crate::particles::render::Primitive)> {
        use crate::particles::render::Vertex;
        let sun = self.light?;
        let y = super::fixed(sun.y);
        let quad = Primitive::Quad(std::array::from_fn(|i| {
            let x = if i & 1 == 0 { 1848. } else { 2248. };
            let y = if i & 2 == 0 { y - 125. } else { y + 125. };
            Vertex {
                position: glam::Vec4::new(x, y, sun.z.trunc(), 1.),
                uv: [i & 1, i >> 1].map(|k| [0.5, 255.][k]),
                color: [128; 4],
            }
        }));
        Some((art.page(2), quad))
    }
}

pub(crate) struct Actor {
    pub model: Model,
    skin: Arc<Skin>,
    light: Illumination,
    ambient: Vec3,
}

pub(crate) fn camera(frame: CameraFrame) -> Projection {
    let view = View {
        eye: frame.eye.into(),
        target: frame.target.into(),
        ..Default::default()
    };
    let focal = 224. * (PI * 0.5 - 0.5 * ((PI / 180.) * frame.fov)).tan();
    Projection::player(view, focal)
}

impl Actor {
    pub fn new(data: &Cast) -> Self {
        let mut model = Model::new(data.rig());
        if let Some(clip) = &data.clip {
            model.hold(true);
            model.select(clip, Vec3::ZERO, Vec3::ZERO, 0);
        }
        model.parts |= match data.skin.resource {
            0 => 0x81,
            5 => 0x80,
            _ => 0,
        };
        Self {
            model,
            skin: data.skin.clone(),
            light: data.lighting,
            ambient: Vec3::ZERO,
        }
    }

    pub fn tick(
        &mut self,
        clip: &Clip,
        view: Projection,
        hidden: bool,
        wind: Vec3,
        random: &mut Random,
        timer: &mut impl FnMut() -> u16,
    ) {
        self.model.tick(clip, false);
        self.model.finish_pose(true);
        if hidden {
            return;
        }
        let goal = Vec3::from(self.light.ambient);
        self.ambient += (goal - self.ambient) * 0.2;
        skin::advance(
            &self.skin,
            &mut self.model,
            view.eye,
            view.focal_length,
            wind,
            random,
            timer,
        );
    }

    pub fn preview(&self) -> PreviewActor<'_> {
        PreviewActor {
            slot: self.skin.resource,
            skin: &self.skin,
            model: &self.model,
            lighting: ModelLighting::from_lights(
                self.ambient.into(),
                self.model.position.into(),
                self.light.lights,
            ),
        }
    }
}

impl Menu {
    pub fn preview(&self) -> Option<Preview<'_>> {
        match &self.state {
            State::Players(page) => page.preview(),
            State::Options(page, _) => page.preview(),
            _ => None,
        }
    }
}
