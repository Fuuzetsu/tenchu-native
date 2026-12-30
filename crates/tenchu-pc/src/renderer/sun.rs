use crate::{
    settings::{Directional, Lighting},
    visuals::sky::Daylight,
};
use glam::{Mat4, Vec3};

pub fn direction(settings: &Directional) -> Vec3 {
    let azimuth = f32::from(settings.azimuth).to_radians();
    let elevation = f32::from(settings.elevation).to_radians();
    Vec3::new(
        azimuth.sin() * elevation.cos(),
        -elevation.sin(),
        azimuth.cos() * elevation.cos(),
    )
}

pub fn color(settings: &Directional) -> [f32; 3] {
    match settings.color {
        1 => [0.65, 0.78, 1.0],
        2 => [1.0, 0.85, 0.65],
        _ => [1.0; 3],
    }
}

pub fn matrix(settings: &Directional, camera: Mat4, direction: Vec3, second: Option<Mat4>) -> Mat4 {
    let view = Mat4::look_to_rh(Vec3::ZERO, -direction, Vec3::NEG_Y);
    let focus = |camera: Mat4| {
        let inverse = camera.inverse();
        let near = inverse.project_point3(Vec3::ZERO);
        let far = inverse.project_point3(Vec3::Z);
        view.transform_point3(near + (far - near).normalize() * 8000.0)
    };
    let mut center = focus(camera);
    let mut radius = f32::from(settings.radius) * 1000.0;
    let mut depth = 100_000.;
    if let Some(second) = second {
        // One shared target must cover the requested distance for both
        // players even when a network peer only draws its own half.
        let other = focus(second);
        let margin = (other - center).abs() * 0.5;
        center = (center + other) * 0.5;
        radius += margin.x.max(margin.y);
        depth += margin.z;
    }
    let texel = 2.0 * radius / settings.resolution as f32;
    center.x = (center.x / texel).floor() * texel;
    center.y = (center.y / texel).floor() * texel;
    Mat4::orthographic_rh(
        center.x - radius,
        center.x + radius,
        center.y - radius,
        center.y + radius,
        -center.z - depth,
        -center.z + depth,
    ) * view
}

pub fn target(device: &wgpu::Device, resolution: u32) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("Directional shadow"),
            size: wgpu::Extent3d {
                width: resolution,
                height: resolution,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

pub struct Frame {
    pub settings: Lighting,
    pub direction: Vec3,
    pub color: Vec3,
    pub strength: f32,
    pub ambient: f32,
    pub tint: f32,
    pub weather: crate::visuals::weather::SurfaceWeather,
    pub rain: [f32; 4],
    pub weather_resolution: u32,
    pub weather_bounds: bool,
    pub indoor_ambient: Option<f32>,
    pub precipitation: Vec3,
    pub visual_time: f32,
    pub wind: f32,
    pub day: f32,
    pub elapsed: Option<f32>,
    /// Override the receiver projection when the eye matrices are
    /// affine views (used to build the precipitation cover).
    pub point_clip: Option<(Mat4, Option<Mat4>)>,
    pub adaptive_shadows: bool,
    pub radius_scaled_shadows: bool,
}

impl Frame {
    pub fn new(settings: &Lighting, daylight: Option<Daylight>) -> Self {
        let mut frame = Self {
            settings: settings.clone(),
            direction: direction(&settings.directional),
            color: Vec3::from(color(&settings.directional)),
            strength: f32::from(settings.directional.intensity) / 400.0,
            ambient: f32::from(settings.ambient) / 100.0,
            tint: f32::from(settings.sky_tint) / 100.0,
            weather: Default::default(),
            rain: [0.0; 4],
            weather_resolution: 1,
            weather_bounds: false,
            indoor_ambient: None,
            precipitation: Vec3::Y,
            visual_time: 0.0,
            wind: 0.0,
            day: 0.0,
            elapsed: None,
            point_clip: None,
            adaptive_shadows: false,
            radius_scaled_shadows: false,
        };
        if let Some(sky) = daylight {
            frame.settings.enabled = true;
            frame.settings.directional.intensity = 1;
            frame.direction = sky.direction;
            frame.color = sky.color;
            frame.strength = sky.strength;
            frame.ambient = sky.ambient;
            frame.tint = sky.tint;
            frame.day = sky.day;
        }
        frame
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn shelter(&mut self, settings: &Lighting) {
        self.indoor_ambient = Some(if settings.enabled {
            f32::from(settings.ambient) / 100.
        } else {
            1.
        });
        // Reuse both precipitation depth maps, even during clear weather.
        self.weather_resolution = self.weather_resolution.max(512);
    }

    pub fn with_motion(mut self, time: f32, settings: &crate::settings::Motion) -> Self {
        self.visual_time = time;
        self.wind = f32::from(settings.wind) / 100.0;
        self
    }

    pub fn with_weather(
        mut self,
        weather: crate::visuals::weather::SurfaceWeather,
        settings: &crate::settings::Weather,
    ) -> Self {
        if settings.mode != crate::settings::WeatherMode::Original {
            let settings = &*settings.resolved(weather.conditions);
            self.weather = weather;
            let amount = if settings.mode.rain() {
                f32::from(settings.amount) / 100.0
            } else {
                0.0
            };
            self.rain = [
                f32::from(settings.reflections) / 100.0,
                settings.haze_strength(),
                amount,
                f32::from(settings.snow_drift) / 100.0,
            ];
            self.precipitation = settings.direction();
            if weather.wet > 0.0
                || weather.snow > 0.0
                || weather.puddles > 0.0
                || self.rain[1] > 0.0
                || settings.mode.storm()
            {
                self.weather_resolution = [256, 512, 1024][usize::from(settings.quality.min(2))];
            }
        }
        self
    }
}
