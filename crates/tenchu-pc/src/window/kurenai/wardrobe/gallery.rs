//! Imported models and previews share the local player's skinned geometry.
use super::{Disc, Wardrobe};
use crate::{
    kurenai::models,
    settings::menu::Menu,
    startup::Destination,
    window::{portrait, roster::Discs},
};
use glam::Vec3;
use tenchu_assets::{
    Result,
    darkness::characters::Character,
    kurenai::{
        menu::Screen,
        skin::{Geometry, Skin},
    },
};
use tenchu_kurenai::{motion::Model, skin};

impl Discs {
    pub(super) fn outfit(&self, assets: &Disc, hero: usize, id: &str) -> Result<Skin> {
        let template = models::template(assets, hero)?;
        let target = models::bind(&template)?;
        let (index, character) = if let Some((i, (_, model))) = self
            .external
            .iter()
            .enumerate()
            .find(|(_, (_, m))| m.id == id)
        {
            let mut mesh = model.mesh.clone();
            tenchu_rfd::fit_body(&mut mesh, target);
            (
                self.library.bodies.len() + i,
                Character {
                    id: model.id.clone(),
                    mesh,
                    textures: model.textures.clone(),
                },
            )
        } else {
            let i = self
                .library
                .bodies
                .iter()
                .position(|b| b.id == id)
                .ok_or_else(|| format!("Connect the source disc for {id}"))?;
            let body = &self.library.bodies[i];
            (
                i,
                tenchu_rfd::playstation_character(id, &body.parts, &body.vram, target)?,
            )
        };
        // The GPU caches textures by resource, independently of the local
        // player's slot. Keep imported IDs outside the disc's archive range.
        let resource =
            u16::try_from(0x8000 + index * 2 + hero).map_err(|_| "Too many player models")?;
        models::import(template, resource, character)
    }
}

impl Wardrobe {
    pub(in crate::window::kurenai) fn gallery(
        &mut self,
        assets: &Disc,
        menu: &mut Menu,
        ctx: &egui::Context,
    ) {
        if menu.player_models.is_empty() || menu.cast.loading {
            let data = self.roster.load(Destination::Kurenai, false);
            if menu.player_models.is_empty() {
                menu.player_models
                    .push((String::new(), "Equipped outfit".into()));
                menu.player_models.extend(
                    models::outfits().map(|(id, name)| (format!("pack:kurenai/{id}"), name)),
                );
            }
            menu.cast.loading = data.is_none();
            if let Some(discs) = data {
                discs.populate(menu, false);
            }
        }
        if let Some(id) = menu.cast.requested.take() {
            let portrait = self
                .preview(assets, &id)
                .map(|image| ctx.load_texture(&id, image, egui::TextureOptions::LINEAR));
            menu.cast.portraits.insert(id, portrait);
        }
    }

    fn preview(&mut self, assets: &Disc, id: &str) -> Result<egui::ColorImage> {
        if self.stance.is_none() {
            let art = assets.menu_art(Screen::Players)?;
            let data = art.cast.first().ok_or("Missing player pose")?;
            let mut model = Box::new(Model::new(data.rig()));
            let clip = art
                .players
                .as_ref()
                .and_then(|p| p.motions.clip(8))
                .ok_or("Missing player animation")?;
            model.hold(true);
            model.select(clip, Vec3::ZERO, Vec3::ZERO, 0);
            model.tick(clip, false);
            model.finish_pose(true);
            self.stance = Some(model);
        }
        let outfit = if let Some(index) = id.strip_prefix("pack:kurenai/") {
            assets
                .skin(index.parse().map_err(|_| "Invalid player model")?)?
                .ok_or("Missing Kurenai player model")?
        } else {
            self.roster
                .discs
                .as_ref()
                .ok_or("Missing character library")?
                .outfit(assets, 0, id)?
        };
        let mut model = self.stance.as_ref().unwrap().clone();
        if let Geometry::Character(data) = &outfit.geometry
            && let Some(level) = data.level(0)
        {
            model.parts = level.rig.parts | if outfit.resource < 5 { 0x81 } else { 0x80 };
        }
        let mut faces = Vec::new();
        skin::draw(&outfit, &model, Vec3::new(0., -90., -250.), 800., |m, t| {
            if let Some(slot) = m.texture {
                faces.push((slot, t.map(|v| (v.position, v.normal, v.uv))));
            }
        });
        portrait::draw(&outfit.textures, faces)
    }
}

#[test]
#[ignore = "requires Kurenai, Gaisen, T2 JP, RFD and Wrath of Heaven discs"]
fn kurenai_connected_gallery() -> Result<()> {
    let assets = Disc::open(crate::source::open_disc(
        &Destination::Kurenai.connected()?.unwrap(),
    )?)?;
    let mut wardrobe = Wardrobe::default();
    let mut menu = Menu::default();
    wardrobe.roster.load(Destination::Kurenai, true);
    let ctx = egui::Context::default();
    wardrobe.gallery(&assets, &mut menu, &ctx);
    assert!(menu.cast.status.is_empty(), "{}", menu.cast.status);
    for key in [
        "pack:kurenai/0",
        "pack:kurenai/9",
        "disc:0",
        "tenchu2-jp:tatumaru",
        "pack:rfd/pl00",
        "pack:woh/",
    ] {
        assert!(
            menu.player_models.iter().any(|(id, _)| id.starts_with(key)),
            "{key}"
        );
    }
    assert!(!menu.player_models.iter().any(|(id, _)| id == "disc:130"));
    for (id, name) in menu.player_models.iter().skip(1) {
        let image = wardrobe
            .preview(&assets, id)
            .map_err(|e| format!("{id}: {e}"))?;
        let painted = image
            .pixels
            .iter()
            .filter(|p| **p != egui::Color32::BLACK)
            .count();
        assert!(
            painted > 100,
            "Missing portrait for {id} {name} ({painted} pixels)"
        );
        if let Some(dir) = std::env::var_os("TENCHU_MODEL_REVIEW") {
            if id.starts_with("pack:kurenai/") {
                menu.cast.portraits.insert(
                    id.clone(),
                    Ok(ctx.load_texture(id, image.clone(), egui::TextureOptions::LINEAR)),
                );
            }
            let path = std::path::Path::new(&dir).join(format!(
                "kurenai-picker-{}.png",
                id.replace([':', '/'], "-")
            ));
            let file = std::fs::File::create(path).unwrap();
            let [w, h] = image.size;
            let mut encoder = png::Encoder::new(file, w as u32, h as u32);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder
                .write_header()
                .unwrap()
                .write_image_data(
                    &image
                        .pixels
                        .iter()
                        .flat_map(|c| c.to_array())
                        .collect::<Vec<_>>(),
                )
                .unwrap();
        }
    }
    portrait::review(
        &mut menu,
        crate::settings::runtime::Runtime::Kurenai,
        &ctx,
        "kurenai-gallery-models.png",
    )?;
    println!("{} outfits", menu.player_models.len() - 1);
    Ok(())
}
