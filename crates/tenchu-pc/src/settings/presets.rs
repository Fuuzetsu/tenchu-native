use super::Graphics;

pub const NAMES: [&str; 14] = [
    "Original",
    "Enhanced",
    "Cinematic",
    "Crisp classic",
    "Soft classic",
    "Lantern night",
    "Moonlit",
    "Surface relief",
    "Modern High",
    "Modern Ultra",
    "Showcase",
    "Modern Low",
    "Modern Medium",
    "Custom",
];
pub const MODERN_HIGH: u16 = 8;
pub const MODERN_ULTRA: u16 = 9;
pub const SHOWCASE: u16 = 10;
pub const MODERN_LOW: u16 = 11;
pub const MODERN_MEDIUM: u16 = 12;
pub const QUALITY: [u16; 4] = [MODERN_LOW, MODERN_MEDIUM, MODERN_HIGH, MODERN_ULTRA];
pub const CUSTOM: u16 = NAMES.len() as u16 - 1;

pub fn sharp_text(index: u16) -> bool {
    QUALITY.contains(&index) || index == SHOWCASE
}

impl Graphics {
    pub fn preset(&self) -> u16 {
        let mut current = self.clone();
        current.asset_pack = true;
        current.render_height = 0;
        current.sky.image = None;
        (0..CUSTOM)
            .find(|&index| {
                let mut candidate = preset(index);
                if QUALITY.contains(&index) || index == SHOWCASE {
                    candidate.weather.mode = current.weather.mode;
                }
                current == candidate
            })
            .unwrap_or(CUSTOM)
    }

    pub fn set_preset(&mut self, index: u16) {
        let artwork = self.asset_pack;
        let height = self.render_height;
        let weather = self.weather.mode;
        let panorama = self.sky.image.clone();
        *self = preset(index);
        self.asset_pack = artwork;
        self.render_height = height;
        self.sky.image = panorama;
        if QUALITY.contains(&index) || index == SHOWCASE {
            self.weather.mode = weather;
        }
    }
}

fn preset(index: u16) -> Graphics {
    let mut graphics = Graphics::default();
    if index == 0 {
        return graphics;
    }
    if matches!(index, MODERN_HIGH | MODERN_ULTRA) {
        return modern(index == MODERN_ULTRA);
    }
    if matches!(index, MODERN_LOW | MODERN_MEDIUM) {
        let medium = index == MODERN_MEDIUM;
        let mut g = modern(false);
        g.set_filtering(if medium { 4 } else { 3 });
        g.samples = 1;
        g.model_detail = 0;
        g.models.characters = u16::from(medium);
        g.models.foliage = u16::from(medium);
        g.surface_detail = u16::from(medium);
        g.blood.marks = if medium { 4096 } else { 2048 };
        g.effects.leaves = medium;
        g.effects.scatter = medium;
        g.effects.leaf_density = 40;
        g.water.detail = 0;
        g.water.spray = if medium { 50 } else { 25 };
        g.weather.quality = u16::from(medium);
        g.lighting.count = if medium { 4 } else { 2 };
        g.lighting.shadow_count = if medium { 2 } else { 1 };
        g.lighting.resolution = 512;
        g.lighting.directional.resolution = if medium { 1024 } else { 512 };
        g.lighting.softness = 2;
        g.lighting.flame_motion = 0;
        g.lighting.heat_shimmer = 0;
        g.post.enabled = medium;
        g.post.occlusion = 0;
        return g;
    }
    if index == SHOWCASE {
        let mut g = modern(true);
        g.surface_strength = 60;
        g.lighting.count = 16;
        g.lighting.intensity = 180;
        g.lighting.ambient = 50;
        g.sky.moon = 65;
        g.sky.night_ambient = 65;
        g.exposure = 135;
        g.motion.strength = 100;
        g.water.reflections = 75;
        g.water.foam = 65;
        g.water.spray = 80;
        g.effects.spark_density = 200;
        g.post.bloom = 18;
        g.post.occlusion = 35;
        return g;
    }
    if matches!(index, 3 | 4) {
        graphics.set_filtering(6);
        graphics.magnification = if index == 3 { 1 } else { 2 };
        graphics.samples = 4;
        graphics.interpolation = true;
        return graphics;
    }
    graphics.set_filtering(if index == 2 { 6 } else { 5 });
    graphics.magnification = if index == 2 { 2 } else { 1 };
    graphics.interpolation = true;
    graphics.samples = 4;
    graphics.smooth_models = true;
    graphics.model_detail = 1;
    graphics.blob_shadows = false;
    graphics.exposure = 150;
    let light = &mut graphics.lighting;
    light.enabled = true;
    light.count = 4;
    light.shadow_count = 4;
    light.radius = 10;
    light.intensity = 220;
    light.ambient = 45;
    light.softness = 2;
    light.sky_tint = 15;
    light.directional.intensity = 70;
    light.directional.elevation = 75;
    light.directional.radius = 25;
    let post = &mut graphics.post;
    post.enabled = true;
    post.gamma = 105;
    post.haze = 10;
    if index == 2 {
        light.resolution = 1024;
        light.softness = 3;
        light.sky_tint = 25;
        post.bloom = 25;
        post.occlusion = 50;
        post.haze = 20;
        post.vignette = 10;
    }
    if index == 7 {
        graphics.surface_detail = 2;
        graphics.magnification = 2;
        graphics.surface_strength = 60;
        light.directional.elevation = 40;
    }
    match index {
        5 => {
            graphics.exposure = 125;
            light.ambient = 25;
            light.intensity = 180;
            light.directional.intensity = 25;
            light.resolution = 1024;
            light.softness = 3;
            post.bloom = 10;
            post.temperature = 8;
            post.haze = 5;
            post.occlusion = 40;
        }
        6 => {
            graphics.exposure = 135;
            light.ambient = 35;
            light.intensity = 180;
            light.sky_tint = 55;
            light.directional.intensity = 100;
            light.resolution = 1024;
            post.bloom = 10;
            post.saturation = 90;
            post.temperature = -8;
            post.haze = 15;
        }
        _ => {}
    }
    graphics
}

fn modern(ultra: bool) -> Graphics {
    let mut g = Graphics {
        fog: false,
        kurenai_stage_blur: Some(false),
        kurenai_compact_flames: true,
        blob_shadows: false,
        interpolation: true,
        stealth_camera: true,
        recover_eyes: true,
        smooth_models: true,
        model_detail: 1,
        magnification: 1,
        surface_detail: if ultra { 2 } else { 1 },
        surface_strength: 40,
        samples: if ultra { 4 } else { 2 },
        ..Default::default()
    };
    g.set_filtering(if ultra { 6 } else { 5 });
    g.blood = super::Blood::modern();
    g.blood.spurts = if ultra { 100 } else { 60 };
    g.blood.weapon_coverage = 140;
    g.blood.weapon_flow = 100;
    g.weapon_reflections = if ultra { 100 } else { 65 };
    g.shop_lighting = true;
    g.blood.memory_mib = if ultra { 512 } else { 256 };
    g.water.enabled = true;
    g.water.detail = if ultra { 2 } else { 1 };
    g.models.characters = if ultra { 2 } else { 1 };
    g.models.heroes = true;
    g.models.foliage = if ultra { 4 } else { 3 };
    g.models.variation = true;
    g.models.grapple = true;
    g.effects.sparks = true;
    g.effects.lightning = true;
    g.effects.gunfire = true;
    g.effects.splashes = true;
    g.effects.scatter = true;
    g.effects.leaves = true;
    g.effects.leaf_density = if ultra { 100 } else { 70 };
    g.motion.hair = true;
    g.motion.body = true;
    g.motion.cloth = true;
    g.motion.equipment = true;
    g.motion.strength = 80;
    g.motion.wind = 20;
    g.weather.quality = if ultra { 2 } else { 1 };
    g.weather.baked_snow = true;
    g.weather.rain_volume = 70;
    g.weather.thunder_style = tenchu_audio::ThunderStyle::Natural;
    g.sky.enabled = true;
    g.sky.time = 1320;
    g.sky.moon = 35;
    g.sky.night_ambient = 50;
    g.exposure = 125;
    g.lighting.enabled = true;
    g.lighting.count = 8;
    g.lighting.shadow_count = if ultra { 8 } else { 6 };
    g.lighting.radius = 18;
    g.lighting.flame_motion = if ultra { 50 } else { 35 };
    g.lighting.heat_shimmer = if ultra { 40 } else { 25 };
    g.lighting.intensity = 120;
    g.lighting.ambient = 50;
    g.lighting.softness = 3;
    g.lighting.resolution = if ultra { 2048 } else { 1024 };
    g.lighting.directional.resolution = if ultra { 4096 } else { 2048 };
    g.lighting.directional.radius = 45;
    g.post.enabled = true;
    g.post.bloom = 12;
    g.post.occlusion = 25;
    g.post.sharpen = 10;
    g
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wall_overlap_is_a_resettable_gaisen_graphics_setting() {
        use crate::settings::{
            Settings,
            menu::{self, Item, Page},
            runtime::Runtime,
        };
        let item = Item::WallOverlap;
        for index in [0, MODERN_HIGH, MODERN_ULTRA, SHOWCASE] {
            assert!(preset(index).wall_overlap);
        }
        assert!(Runtime::Gaisen.unavailable(item).is_none());
        assert!(Runtime::Tenchu2.unavailable(item).is_some());
        assert!(Runtime::Darkness.unavailable(item).is_some());
        let mut settings: Settings = serde_json::from_str(r#"{"graphics":{"fog":false}}"#).unwrap();
        assert!(settings.graphics.wall_overlap);
        assert!(item.change_setting(&mut settings, 1));
        let mut settings: Settings =
            serde_json::from_value(serde_json::to_value(settings).unwrap()).unwrap();
        assert!(!settings.graphics.wall_overlap);
        let rows = menu::rows(Page::Graphics, &settings, &Default::default(), false);
        assert_eq!(
            rows.iter().find(|row| row.item == item).unwrap().value,
            "Off"
        );
        assert!(item.reset_setting(&mut settings));
        assert!(settings.graphics.wall_overlap);
        assert!(!settings.graphics.fog);
    }

    #[test]
    fn kurenai_stage_blur_is_independent_of_distance_fog_after_migration() {
        use crate::settings::{Settings, menu::Item};
        let mut s: Settings = serde_json::from_str(r#"{"graphics":{"fog":false}}"#).unwrap();
        s.validate();
        assert!(Item::Fog.change_setting(&mut s, 1));
        assert!(s.graphics.fog && !s.graphics.stage_blur());
        assert!(Item::KurenaiStageBlur.change_setting(&mut s, 1));
        assert!(s.graphics.fog && s.graphics.stage_blur());
        for preset in QUALITY {
            s.set_visual_preset(preset);
            assert!(!s.rendering().graphics.stage_blur());
            s.retro = true;
            assert!(s.rendering().graphics.stage_blur());
        }
    }

    #[test]
    fn kurenai_character_shadow_profiles_preserve_sky_and_other_games() {
        use crate::settings::{
            Settings,
            menu::{self, Item, Page},
            runtime::Runtime,
        };
        let mut s: Settings = serde_json::from_str(
            r#"{"graphics":{"lighting":{"shadows":false},"blob_shadows":false}}"#,
        )
        .unwrap();
        s.validate();
        assert!(!s.graphics.kurenai_shadows());
        assert!(Item::Shadows.change_setting(&mut s, 1));
        assert!(s.graphics.lighting.shadows && !s.graphics.kurenai_shadows());
        let rows = menu::rows_for(
            Runtime::Kurenai,
            Page::Graphics,
            &s,
            &Default::default(),
            false,
        );
        let actors = Item::KurenaiCharacterShadows;
        assert!(rows.iter().any(|r| r.item == actors && r.value == "Off"));
        assert!(!rows.iter().any(|r| r.item == Item::Shadows));
        assert!(actors.reset_setting(&mut s));
        assert!(s.graphics.kurenai_shadows());
        assert!(Item::Shadows.change_setting(&mut s, 1));
        let mut restored: Settings =
            serde_json::from_value(serde_json::to_value(s).unwrap()).unwrap();
        restored.validate();
        let g = &restored.graphics;
        assert!(g.kurenai_shadows() && !g.lighting.shadows);
        assert!(g.rfd_stencil_shadows && !g.blob_shadows);
        for preset in [0, MODERN_HIGH, MODERN_ULTRA] {
            restored.graphics.set_preset(preset);
            assert!(restored.graphics.kurenai_shadows() && restored.graphics.lighting.shadows);
        }
    }

    #[test]
    fn rfd_stencil_preference_is_independent_of_ps1_blob_shadows() {
        use crate::settings::{
            Settings,
            menu::{self, Item, Page},
            runtime::Runtime,
        };
        let mut settings: Settings =
            serde_json::from_str(r#"{"graphics":{"blob_shadows":false}}"#).unwrap();
        assert!(settings.graphics.rfd_stencil_shadows);
        for preset in [0, MODERN_HIGH, MODERN_ULTRA] {
            settings.graphics.set_preset(preset);
            assert!(settings.graphics.rfd_stencil_shadows);
        }
        assert!(!settings.graphics.blob_shadows);
        let rows = menu::rows_for(
            Runtime::Darkness,
            Page::Lighting,
            &settings,
            &Default::default(),
            false,
        );
        assert!(
            rows.iter()
                .any(|r| r.item == Item::RfdStencilShadows && r.value == "On")
        );
        assert!(!rows.iter().any(|r| r.item == Item::BlobShadows));
        assert!(Item::RfdStencilShadows.change_setting(&mut settings, 1));
        let restored: Settings =
            serde_json::from_value(serde_json::to_value(settings).unwrap()).unwrap();
        assert!(!restored.graphics.rfd_stencil_shadows);
        assert!(!restored.graphics.blob_shadows);
    }

    #[test]
    fn modern_presets_keep_the_weather_choice() {
        let mut graphics = Graphics::default();
        graphics.weather.mode = crate::settings::WeatherMode::Snow;
        graphics.set_preset(MODERN_HIGH);
        assert_eq!(graphics.preset(), MODERN_HIGH);
        graphics.set_preset(MODERN_ULTRA);
        assert_eq!(graphics.preset(), MODERN_ULTRA);
        assert_eq!(graphics.weather.mode, crate::settings::WeatherMode::Snow);
        graphics.set_preset(MODERN_HIGH);
        assert_eq!(graphics.preset(), MODERN_HIGH);
    }

    #[test]
    fn presets_identify_without_changing_asset_preferences() {
        let mut graphics = Graphics {
            asset_pack: false,
            ..Default::default()
        };
        for index in 0..CUSTOM {
            graphics.set_preset(index);
            assert_eq!(graphics.preset(), index);
            assert!(!graphics.asset_pack);
            assert_eq!(
                graphics.recover_eyes,
                QUALITY.contains(&index) || index == SHOWCASE
            );
            if QUALITY.contains(&index) || index == SHOWCASE {
                assert!(
                    graphics.blood.active()
                        && graphics.blood.hit == super::super::BloodStyle::Modern
                        && graphics.effects.gunfire
                        && graphics.blood.weapon_metal_only
                );
                assert_eq!(graphics.blood.seconds, 3);
                assert!(graphics.blood.marks == 0 || graphics.blood.marks >= 2048);
            }
        }
        graphics.fog_distance = 177;
        assert_eq!(graphics.preset(), CUSTOM);
    }
}
