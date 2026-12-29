use super::{
    geometry::{Mesh, Page},
    gpu::{Capture, Gpu},
};
use glam::Vec2;
use std::collections::HashMap;
use tenchu_assets::kurenai::{hud::HudData, scenery::SceneTexture, ui::SOLID};
use tenchu_kurenai::{
    particles::render::{self, Texture},
    projection::Projection,
};
use tenchu_kurenai::{player::View, scenery::project_sky, world::World};

pub(super) struct Overlay {
    pages: HashMap<usize, Page>,
    slots: HashMap<i32, Page>,
}

impl Overlay {
    pub fn new(gpu: &mut Gpu, textures: Vec<SceneTexture>) -> Self {
        let mut slots = HashMap::new();
        let mut pages = HashMap::from([(SOLID, Page::SOLID)]);
        for texture in &textures {
            let page = usize::from(texture.page);
            let cockpit =
                HudData::texture(&textures, page).is_some_and(|t| std::ptr::eq(t, texture));
            if !cockpit && texture.slot < 0 {
                continue;
            }
            let entry = Page {
                image: gpu.upload(std::slice::from_ref(&texture.image)),
                size: texture.image.size,
                origin: texture.origin,
            };
            if cockpit {
                pages.insert(page, entry);
            }
            if texture.slot >= 0 {
                slots.insert(texture.slot, entry);
            }
        }
        Self { pages, slots }
    }

    pub fn cloth(&self, mesh: &mut Mesh, world: &World, view: Projection) {
        render::cloth(&world.mission.particles, view, |blend, primitive| {
            mesh.effect(Page::SOLID, blend, primitive);
        });
    }

    pub fn effects(
        &self,
        mesh: &mut Mesh,
        world: &World,
        view: Projection,
        viewer: glam::Vec3,
        camera: usize,
    ) -> Vec<(usize, Capture)> {
        let mut captures = Vec::new();
        let mut sampling = false;
        render::draw_for(world, view, viewer, camera, |texture, blend, primitive| {
            let active = matches!(texture, Texture::Framebuffer | Texture::Distortion { .. });
            if sampling && !active {
                mesh.screen_boundary();
            }
            sampling = active;
            let mut frame = |source: Capture, start: bool| {
                if start {
                    captures.push((mesh.screen_boundary(), source));
                }
                Some(Page {
                    size: source.size(),
                    ..Page::SOLID
                })
            };
            let page = match texture {
                Texture::Page(page) => self.pages.get(&page).copied(),
                Texture::Slot(slot) => self.slots.get(&slot).copied(),
                Texture::Framebuffer => frame(Capture::Framebuffer, true),
                Texture::Distortion { capture } => frame(Capture::Distortion, capture),
                Texture::Solid => Some(Page::SOLID),
            };
            if let Some(page) = page {
                mesh.effect(page, blend, primitive);
            }
        });
        for plate in world.mission.clash_plates() {
            mesh.quad(Page::SOLID, &plate);
        }
        captures
    }

    pub fn background(
        &self,
        mesh: &mut Mesh,
        world: &World,
        index: usize,
        free: Option<View>,
        aspect: super::Aspect,
    ) {
        let partner = world.partner.as_deref().filter(|_| index == 1);
        let (camera, quake, player) = partner
            .map_or((&world.camera, &world.mission.quake, &world.player), |p| {
                (&p.camera, &p.quake, &p.player)
            });
        let (view, center, roll) = if let Some(v) = free {
            (v, Vec2::splat(2048.), 0.)
        } else if let Some(story) = world.story.as_ref().filter(|s| s.projection().is_some()) {
            let play = &story.director.playback;
            let dir = play.target - play.eye;
            (
                View {
                    eye: play.eye,
                    target: play.target,
                    yaw: dir.x.atan2(dir.z),
                    direct: false,
                },
                Vec2::splat(2048.),
                play.roll,
            )
        } else {
            (camera.view(), quake.center, quake.roll)
        };
        let environment = &world.display.environment;
        if let Some(sky) = &environment.sky
            && let Some(&page) = self.slots.get(&0)
        {
            let batch = project_sky(sky, view, center, roll);
            for layer in world.display.sky.layers(sky).into_iter().flatten() {
                mesh.sky(page, &batch, sky.alpha, layer);
            }
        }
        let part = world
            .stage
            .events
            .get(3)
            .map_or(0, |grid| grid.lookup(player.actor.position.into()));
        if let Some(landscape) = &environment.landscape
            && landscape.visible(view.eye.into(), view.yaw, part)
        {
            for quad in landscape.quads_from(
                view.eye.into(),
                view.target.into(),
                center.y,
                -aspect.margin(),
            ) {
                if let Some(&page) = self.slots.get(&quad.slot) {
                    mesh.panorama(page, quad, landscape);
                }
            }
        }
    }

    pub fn hud(
        &self,
        mesh: &mut Mesh,
        world: &World,
        index: usize,
        layout: tenchu_kurenai::hud::Layout,
    ) {
        let projection = world.projection_for(index);
        let quads = if let Some(partner) = world.partner.as_deref().filter(|_| index == 1) {
            partner.placed_hud(&world.roster, &projection, layout)
        } else {
            world.display.hud.placed(
                &world.mission,
                &world.player,
                &world.roster,
                &projection,
                layout,
            )
        };
        self.quads(mesh, quads);
    }

    pub fn quads(&self, mesh: &mut Mesh, quads: Vec<tenchu_assets::kurenai::ui::Quad>) {
        for quad in quads {
            let entry = if let Some(slot) = quad.slot() {
                self.slots.get(&slot)
            } else {
                self.pages.get(&quad.page)
            };
            if let Some(&page) = entry {
                mesh.quad(page, &quad);
            }
        }
    }
}
