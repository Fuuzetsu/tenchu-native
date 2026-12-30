use super::{
    Assets, Darkness, EffectGroup, Fog, Landscape, Light, Material, ModelLighting, Moon, Sky,
    Stage,
    lighting::Lighting,
    shade::{Background, Shades},
};
use crate::{ReadAt, Result, darkness, kurenai::skin::Cloth, pixels::Image, slice, u16_le, u32_le};

pub struct BackgroundCloth {
    pub visibility: u32,
    pub cloth: Cloth,
    pub texture: Image,
}

impl BackgroundCloth {
    fn read(row: &[u8]) -> Result<Self> {
        let offset = u32_le(row, 24)? as usize;
        let cloth = Cloth::background(slice(row, 0, offset)?)?;
        let texture = darkness::texture::ps2(&row[offset..])?;
        Ok(Self {
            visibility: u32_le(row, 28)?,
            cloth,
            texture,
        })
    }
}

pub struct Environment {
    pub sky: Option<Sky>,
    pub moons: Vec<Moon>,
    pub cloth: Vec<BackgroundCloth>,
    pub landscape: Option<Landscape>,
    pub effects: Vec<EffectGroup>,
    lighting: Lighting,
    shades: Shades,
    pub darkness: Vec<Darkness>,
    background: Option<Background>,
    presets: [Fog; 64],
    palette: [u8; 8],
}

impl Environment {
    pub fn check_darkness(&self, position: [f32; 3]) -> bool {
        Darkness::check(&self.darkness, position)
    }

    pub fn lighting(&self, position: [f32; 3]) -> Material {
        self.material(self.shades.shaded(position))
    }

    pub fn material(&self, shaded: bool) -> Material {
        self.lighting.materials[usize::from(shaded)]
    }

    pub fn lights(&self, viewer: [f32; 3], area_mask: u32) -> Vec<Light> {
        self.lighting.search(viewer, area_mask, &[])
    }

    pub fn lights_with_moving(
        &self,
        viewer: [f32; 3],
        area_mask: u32,
        moving: &[Light],
    ) -> Vec<Light> {
        self.lighting.search(viewer, area_mask, moving)
    }

    pub fn model_lighting(
        &self,
        stage_position: [f32; 3],
        model_position: [f32; 3],
        lights: &[Light],
    ) -> ModelLighting {
        self.lighting(stage_position)
            .model_lighting(stage_position, model_position, lights)
    }

    pub fn preset(&self, index: u16) -> Fog {
        self.presets[usize::from(index & 63)]
    }

    pub fn fog_index(&self, eye: [f32; 3], cutscene_background: Option<u16>) -> u16 {
        self.background.as_ref().map_or(0, |background| {
            cutscene_background.unwrap_or_else(|| u16::from(background.color(eye)))
        })
    }

    pub fn fog_color(&self, index: u16) -> Fog {
        let preset = self
            .palette
            .get(usize::from(index))
            .copied()
            .unwrap_or(self.palette[0]);
        self.preset(u16::from(preset))
    }

    pub fn fog(&self, eye: [f32; 3], cutscene_background: Option<u16>) -> Fog {
        self.fog_color(self.fog_index(eye, cutscene_background))
    }
}

impl<S: ReadAt> Assets<S> {
    pub fn stage_material_path(&self, episode: u8) -> Result<String> {
        self.path(self.stage_init(episode)? + 4)
    }

    pub fn environment(&self, stage: &Stage) -> Result<Environment> {
        let episode = stage.episode;
        let path = self.stage_material_path(episode)?;
        let data = darkness::read(&self.disc, &path, 4 * 1024 * 1024)?;
        if slice(&data, 0, 4)? != b"TgBC" {
            return Err(format!("Invalid Kurenai SSP header in {path}"));
        }
        let payload = data.get(128..).ok_or("Missing Kurenai stage materials")?;
        let block = |at| -> Result<Option<&[u8]>> {
            let offset = u32_le(&data, at)?;
            if offset == u32::MAX {
                return Ok(None);
            }
            Ok(Some(
                payload
                    .get(offset as usize..)
                    .ok_or("Invalid Kurenai SSP section")?,
            ))
        };
        let mut cloth = Vec::new();
        for at in (0x10..0x50).step_by(8) {
            let Some(row) = block(at)? else { break };
            let size = u32_le(&data, at + 4)? as usize;
            cloth.push(BackgroundCloth::read(slice(row, 0, size)?)?);
        }
        let lights = block(0x50)?.ok_or("Missing Kurenai stage lights")?;
        let lighting = Lighting::read(lights)?;
        let shades = block(0x60)?
            .map(Shades::read)
            .transpose()?
            .unwrap_or_default();
        let color_episode = match episode {
            0..=19 => usize::from(episode),
            21..=31 => usize::from(u16_le(
                self.table(0x344f60, 22)?,
                usize::from(episode - 21) * 2,
            )?),
            33..=39 => usize::from(u16_le(
                self.table(0x344f78, 14)?,
                usize::from(episode - 33) * 2,
            )?),
            _ => 0,
        };
        let background = block(0x68)?
            .map(|section| Background::read(section, color_episode))
            .transpose()?;
        let (presets, palette) = self.fog_data(episode)?;
        // lightInitialize disables all volumes. The retail lightSetTable
        // has no darkness entries, and SetStgLightData installs lights only.
        Ok(Environment {
            sky: self.sky(episode, 0)?,
            moons: self.moons(episode)?,
            cloth,
            effects: self.stage_effects(episode, lights)?,
            landscape: self.landscape(episode, 0)?,
            lighting,
            shades,
            darkness: Vec::new(),
            background,
            presets,
            palette,
        })
    }
}
