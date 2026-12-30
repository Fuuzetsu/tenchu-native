use crate::render_mesh::{DOUBLE_SIDED, SCREEN, SCREEN_WIDE, SKY, Vertex};
use bytemuck::Zeroable;
use glam::{Mat4, Vec3};

pub fn geometry(camera: Mat4) -> [Vertex; 6] {
    let inverse = camera.inverse();
    let corners = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];
    [0, 1, 2, 1, 3, 2].map(|i| {
        let (x, y) = corners[i];
        let near = inverse.project_point3(Vec3::new(x, y, 0.0));
        let far = inverse.project_point3(Vec3::new(x, y, 0.9));
        Vertex {
            position: [x * 160.0, -y * 120.0, 0.99999994],
            normal: (far - near).to_array(),
            flags: SCREEN | SCREEN_WIDE | DOUBLE_SIDED | SKY,
            opacity: 1.0,
            ..Vertex::zeroed()
        }
    })
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct Background<'a> {
    pub settings: &'a crate::settings::Sky,
    pub daylight: Option<crate::visuals::sky::Daylight>,
    pub camera: Mat4,
    pub second: Option<Mat4>,
    pub horizon: Vec3,
    pub time: f32,
    pub exposure: f32,
    pub weather: [f32; 4],
}

#[cfg(not(target_arch = "wasm32"))]
impl Background<'_> {
    pub(crate) fn prepare(
        &self,
        draw: impl FnOnce(tenchu_rfd::gpu::Sky, Option<tenchu_rfd::gpu::Panorama<'_>>, &str),
    ) {
        use tenchu_rfd::gpu::{Panorama, Sky};
        // Clip W equals view Z. A direction has homogeneous W=0 so
        // translations cannot move the horizon, even for distant cameras.
        let rays = |matrix: Mat4| {
            let rows = matrix.transpose();
            Mat4::from_cols(rows.x_axis, rows.y_axis, rows.w_axis, glam::Vec4::W)
                .transpose()
                .inverse()
                .to_cols_array_2d()
        };
        let settings = self.settings;
        let image = settings
            .image
            .as_ref()
            .filter(|_| settings.backdrop == 4)
            .and_then(|asset| Some((asset.id(), asset.image().ok()?)));
        let panorama = image.as_ref().map(|(id, image)| Panorama {
            id,
            size: image.size,
            pixels: &image.rgba,
        });
        let horizon = self.daylight.map_or(self.horizon, |sun| sun.horizon);
        let sky = Sky {
            star_animation: settings.star_animation(self.time),
            weather: self.weather,
            rays: [rays(self.camera), rays(self.second.unwrap_or(self.camera))],
            horizon: horizon
                .extend(self.daylight.map_or(0., |sun| sun.day))
                .to_array(),
            options: [
                f32::from(settings.stars) / 100.,
                f32::from(settings.star_density) / 100.,
                f32::from(settings.backdrop),
                f32::from(self.daylight.is_some()),
            ],
            backdrop: [
                f32::from(settings.backdrop_heading).to_radians(),
                f32::from(settings.horizon) / 100.,
                f32::from(panorama.is_some()),
                f32::from(self.second.is_some()),
            ],
            sun: self
                .daylight
                .map_or([0.; 4], |sun| sun.direction.extend(sun.strength).to_array()),
            color: self
                .daylight
                .map_or(Vec3::ZERO, |sun| sun.color)
                .extend(self.exposure)
                .to_array(),
        };
        draw(
            sky,
            panorama,
            concat!(
                include_str!("sky_gradient.wgsl"),
                include_str!("sky.wgsl"),
                include_str!("mist.wgsl")
            ),
        );
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl super::darkness::Scene<'_> {
    pub(crate) fn sky(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        renderer: &mut tenchu_rfd::gpu::Renderer,
        camera: Mat4,
        exposure: f32,
    ) {
        let weather = self.graphics.weather.resolved(self.weather.conditions);
        Background {
            settings: &self.graphics.sky,
            daylight: self.daylight,
            camera: Self::projection(camera),
            second: self.second.map(Self::projection),
            horizon: Vec3::from_array(self.graphics.post.fog_color()),
            time: self.time(),
            exposure,
            weather: [
                weather.haze_strength(),
                self.weather.flash,
                f32::from(weather.mode == crate::settings::WeatherMode::Blizzard),
                0.,
            ],
        }
        .prepare(|sky, panorama, atmosphere| {
            renderer.set_sky(device, queue, sky, panorama, atmosphere)
        });
    }
}
