use crate::frontend::raster::{Blend, Canvas, Vertex};
use glam::{Mat3, Vec2, Vec3};
use tenchu_assets::{Result, pixels::Image};
pub(super) type Corner = (Vec3, Vec3, [f32; 2]);
pub(super) fn draw(
    textures: &[Image],
    faces: impl IntoIterator<Item = (usize, [Corner; 3])>,
) -> Result<egui::ColorImage> {
    let camera = Mat3::from_rotation_x(-0.08) * Mat3::from_rotation_y(-0.35);
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = -min;
    let mut triangles = Vec::new();
    for (texture, corners) in faces {
        let mut depth = 0.;
        let vertices = corners.map(|(position, normal, uv)| {
            let point = camera * position;
            let normal = camera * normal;
            min = min.min(point);
            max = max.max(point);
            depth += point.z;
            Vertex {
                position: point.truncate(),
                uv: Vec2::from(uv),
                color: Vec3::splat(125. + 48. * (-normal.z).max(0.)),
            }
        });
        triangles.push((depth, texture, vertices));
    }
    if !min.is_finite() || max.y <= min.y {
        return Err("Empty portrait".into());
    }
    triangles.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut canvas = Canvas::with_size([160, 208]);
    canvas.clear();
    let size = Vec2::new(160., 208.);
    let scale = (size / (max - min).truncate()).min_element() * 0.94;
    let center = (min + max).truncate() * 0.5;
    for (_, texture, mut vertices) in triangles {
        for v in &mut vertices {
            v.position = (v.position - center) * scale + size * 0.5;
        }
        let image = textures.get(texture).ok_or("Missing model texture")?;
        canvas.triangle(vertices, Blend::Opaque, |uv| {
            let [x, y] = std::array::from_fn(|i| {
                (uv[i].rem_euclid(1.) * image.size[i] as f32) as usize % image.size[i] as usize
            });
            let start = (y * image.size[0] as usize + x) * 4;
            let c = &image.rgba[start..start + 4];
            if c[3] < 128 {
                0
            } else {
                0x8000
                    | u16::from(c[0] >> 3)
                    | u16::from(c[1] >> 3) << 5
                    | u16::from(c[2] >> 3) << 10
            }
        });
    }
    Ok(egui::ColorImage::from_rgba_unmultiplied(
        canvas.size,
        &canvas.pixels,
    ))
}

#[cfg(test)]
pub(super) fn review(
    menu: &mut crate::settings::menu::Menu,
    runtime: crate::settings::runtime::Runtime,
    ctx: &egui::Context,
    file: &str,
) -> Result<()> {
    use crate::settings::{
        menu::Page,
        overlay::{State, show},
    };
    let Some(dir) = std::env::var_os("TENCHU_MODEL_REVIEW") else {
        return Ok(());
    };
    crate::fonts::install(ctx);
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::from_env_or_default());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let size = [960, 720];
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut renderer = pollster::block_on(crate::renderer::Renderer::new(
        &adapter,
        format,
        size,
        &tenchu_assets::texture::Vram::default(),
    ))?;
    let mut overlay = egui_wgpu::Renderer::new(&renderer.device, format, None, 1, false);
    menu.open = true;
    menu.select_page(Page::PlayerModel);
    menu.model_picker = true;
    let mut jobs = Vec::new();
    let mut free = Vec::new();
    for frame in 0..5 {
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(size[0] as f32, size[1] as f32),
                )),
                time: Some(f64::from(frame) / 10.),
                ..Default::default()
            },
            |ctx| {
                show(
                    ctx,
                    menu,
                    State {
                        runtime,
                        settings: &Default::default(),
                        debug: &Default::default(),
                        paused: true,
                        lights: 0,
                        samples: &[1],
                    },
                    None,
                    None,
                );
            },
        );
        renderer.update_overlay_textures(&mut overlay, &mut free, output.textures_delta);
        jobs = ctx.tessellate(output.shapes, 1.);
    }
    let screen = egui_wgpu::ScreenDescriptor {
        size_in_pixels: size,
        pixels_per_point: 1.,
    };
    crate::capture::render_to_png(
        &mut renderer,
        size,
        format,
        &std::path::Path::new(&dir).join(file),
        |r, view| {
            r.draw_overlay(view, &mut overlay, &jobs, &screen);
            Ok(())
        },
    )
}

use tenchu_assets::darkness::motions;
pub(super) fn skinned(
    model: tenchu_assets::darkness::characters::Character,
    rig: &motions::Rig,
    idle: &motions::Frame,
) -> Result<egui::ColorImage> {
    use glam::Mat4;
    let world = crate::darkness::movesets::world_transforms(rig, idle);
    let skin: [Mat4; 31] =
        std::array::from_fn(|i| world[i] * Mat4::from_cols_array(&model.mesh.inverse_bind[i]));
    crate::window::portrait::draw(
        &model.textures,
        model.mesh.triangles.iter().map(|triangle| {
            (
                triangle.texture,
                triangle.vertices.map(|v| {
                    let [a, b] = v.joints.map(|i| skin[i as usize]);
                    let transform = a * v.weights[0] + b * v.weights[1];
                    (
                        transform.transform_point3(Vec3::from(v.position)),
                        transform.transform_vector3(Vec3::from(v.normal)),
                        v.uv,
                    )
                }),
            )
        }),
    )
}
