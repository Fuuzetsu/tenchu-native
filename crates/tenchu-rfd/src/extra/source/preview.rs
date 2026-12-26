//! Construction review before a remake has its full objects and mission rules.
use super::*;
use crate::extra::{Prepared, scenery};
use glam::{Mat4, Quat, Vec3};
use std::collections::BTreeSet;
use tenchu_assets::{
    darkness::props::Library,
    script::{ActorCommand, Command, Language, Scripts},
    texture::Vram,
};

pub struct Preview {
    pub map: Prepared,
    pub missing_props: BTreeSet<String>,
}

impl GaisenMap {
    pub fn textures(&self, game: &GameAssets<impl ReadAt>) -> Result<Vram> {
        let mut vram = Vram::default();
        vram.upload_tpd(&game.asset(&format!("STAGE/{}/TIM.TPD", self.stage.directory))?)?;
        vram.upload_tpd(&game.asset("IMAGE/COMMON.TPD")?)?;
        Ok(vram)
    }

    pub fn entry(&self, game: &GameAssets<impl ReadAt>, hero: i16) -> Result<[f32; 4]> {
        let scripts = Scripts::load(game, self.stage.id, hero, Language::English)?;
        let mut start = self.stage.start;
        let mut facing = self.stage.facing;
        if let Some(event) = scripts.events.iter().find(|e| e.id == 0)
            && let Some((index, _)) = scripts.cutscenes.sequence(i16::from(event.sequence))
        {
            for command in &scripts.cutscenes.commands[index + 1..] {
                match command {
                    Command::Wait { until: 0 } | Command::Sequence { .. } => break,
                    Command::Actor {
                        id: 0,
                        action: ActorCommand::Activate { placement: Some(p) },
                    } => {
                        start = p.position.map(|v| i32::from(v) * 1000);
                        facing = i32::from(p.yaw);
                    }
                    _ => {}
                }
            }
        }
        let [x, y, z] = start.map(|v| v as f32 / 10.);
        Ok([x, y, z, facing as f32 * std::f32::consts::TAU / 4096.])
    }

    pub fn preview(
        &self,
        game: &GameAssets<impl ReadAt>,
        rfd: &Disc<impl ReadAt>,
        library: &Library,
        hero: i16,
        variant: u8,
    ) -> Result<Preview> {
        let geometry = self.geometry(game)?;
        let vram = self.textures(game)?;
        let mut surfaces = gaisen_surfaces(&self.terrain, "")?;
        for surface in &mut surfaces {
            surface.visible = false;
        }
        surfaces.extend(architecture_walls(&geometry)?);
        let mut palette = scenery::Palette::default();
        let mut architecture = scenery::architecture(&geometry, &vram)?;
        palette.bind(&mut architecture, "st00_a00.con");
        surfaces.extend(architecture);
        let source = tenchu_assets::stage::Layout::load(game, &self.stage, usize::from(variant))?;
        let population = gaisen_population(&source)?;
        if !population.special.is_empty() {
            return Err("Unassigned Gaisen actors".into());
        }
        let objects = tenchu_assets::model::archive(
            &game.asset(&format!("STAGE/{}/OBJECTS.MAD", self.stage.directory))?,
        )?;
        self.construction.validate_models(objects.len())?;
        let mut missing_props = BTreeSet::new();
        for placement in &self.construction.placements {
            if placement.position[1] >= 1_000_000 {
                continue;
            }
            let name = &self.construction.object_names[placement.part];
            let id = match name.as_str() {
                "TARU00" | "TARU01" => 107,
                "TUBO" => 110,
                _ => {
                    missing_props.insert(name.clone());
                    continue;
                }
            };
            let mesh = library.load(rfd, id)?;
            let (low, high) = bounds(
                objects[placement.part]
                    .geometry
                    .iter()
                    .flat_map(|g| &g.vertices)
                    .map(|p| Vec3::from(p.map(|v| f32::from(v) / 10.))),
            );
            let (native_low, native_high) = bounds(mesh.vertices.iter().map(|v| {
                let [x, y, z] = v.position;
                Vec3::new(x, -y, z)
            }));
            let scale = (high - low) / (native_high - native_low).max(Vec3::ONE);
            let transform = Mat4::from_rotation_translation(
                Quat::from_rotation_y(placement.facing as f32 * std::f32::consts::TAU / 4096.),
                Vec3::from(placement.position.map(|v| v as f32 / 10.)),
            ) * Mat4::from_translation((high + low) * 0.5)
                * Mat4::from_scale(scale)
                * Mat4::from_translation(-(native_high + native_low) * 0.5);
            let mut prop = scenery::prop(&mesh, transform)?;
            palette.bind(&mut prop, "mapobj00.con");
            surfaces.extend(prop);
        }
        Ok(Preview {
            map: Prepared {
                name: format!(
                    "T1 {} · layout {variant} · construction preview",
                    self.stage.name
                ),
                start: self.entry(game, hero)?,
                surfaces,
                texture_groups: Vec::new(),
                textures: palette.textures,
                actors: population.actors,
                animals: population.animals,
            },
            missing_props,
        })
    }
}

fn bounds(points: impl Iterator<Item = Vec3>) -> (Vec3, Vec3) {
    points.fold(
        (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
        |(low, high), p| (low.min(p), high.max(p)),
    )
}
