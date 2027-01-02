use super::*;
use crate::{
    render_mesh::Vertex,
    renderer::sun,
    settings::{BloodStyle, Graphics, presets},
};
use effects::World;
use glam::{Mat4, Vec2, Vec3};
use tenchu_taizen::{
    practice::View as Lens,
    render::{Frame, Options},
};

#[cfg(not(target_os = "android"))]
mod benchmark;
#[cfg(not(target_os = "android"))]
pub(crate) use benchmark::benchmark_command;

#[derive(Clone, Copy)]
pub(super) struct Viewport {
    window: [usize; 2],
    limit: usize,
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            window: [WIDTH, HEIGHT],
            limit: tenchu_taizen::render::MAX_DIMENSION,
        }
    }
}

impl Viewport {
    fn size(self, s: &Settings, split: bool) -> [usize; 2] {
        if s.retro {
            return [WIDTH, HEIGHT];
        }
        let scale = s.taizen.resolution_index();
        let views = if split { 2 } else { 1 };
        let max_width = (self.limit / views).max(1);
        if scale != 0 && WIDTH * scale <= max_width {
            return [WIDTH * scale, HEIGHT * scale];
        }
        let [w, h] = if scale == 0 {
            [
                (self.window[0] / views).clamp(1, max_width),
                self.window[1].clamp(1, self.limit),
            ]
        } else {
            [max_width, self.limit]
        };
        // PSP coordinates cover 480 × 272. Fit the widescreen image using
        // physical pixels, including fractional PSP scales and odd windows.
        if w * HEIGHT > h * WIDTH {
            [((h * WIDTH + HEIGHT / 2) / HEIGHT).max(1), h]
        } else {
            [w, ((w * HEIGHT + WIDTH / 2) / WIDTH).max(1)]
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Surface {
    first: egui::TextureId,
    second: Option<egui::TextureId>,
    pub size: egui::Vec2,
}

struct Scene<'a> {
    game: &'a Game,
    world: &'a World,
    camera: Option<Lens>,
    photo: bool,
    movable: Option<Vec3>,
}

fn side_by_side([w, h]: [usize; 2], left: &[u8], right: &[u8]) -> ([usize; 2], Vec<u8>) {
    let mut both = Vec::with_capacity(left.len() + right.len());
    for (a, b) in left.chunks_exact(w * 4).zip(right.chunks_exact(w * 4)) {
        both.extend_from_slice(a);
        both.extend_from_slice(b);
    }
    ([w * 2, h], both)
}

#[derive(Default)]
pub(super) struct Benchmark {
    samples: Vec<(u16, f32, bool)>,
    pending: Vec<u16>,
}
impl Session {
    pub(super) fn benchmark_ui(&mut self, ui: &mut egui::Ui, gpu: &egui_wgpu::RenderState) {
        ui.label("Compare presets on the current view at the selected rendering resolution. Times exclude the menu and display scaling.");
        ui.weak(&self.panel.artwork_status);
        if !self.game.playing() {
            ui.weak("Start a mission to benchmark the current scene.");
            return;
        }
        if self.benchmark.pending.is_empty() && ui.button("Run benchmark").clicked() {
            self.benchmark.samples.clear();
            self.benchmark.pending = vec![
                presets::MODERN_ULTRA,
                presets::MODERN_HIGH,
                presets::MODERN_MEDIUM,
                presets::MODERN_LOW,
                0,
            ];
        }
        if let Some(index) = self.benchmark.pending.pop() {
            let mut s = self.settings.clone();
            s.retro = false;
            s.graphics.set_preset(index);
            let size = self.viewport.size(&s, self.split());
            let scene = self.scene(0);
            let mut renderer = None;
            let mut draw = || {
                if let Some((frame, env)) = scene.batches(gpu, &s, &self.artwork, size) {
                    let render = renderer.get_or_insert_with(|| gpu::Renderer::new(&gpu.device));
                    render.render(
                        &gpu.device,
                        &gpu.queue,
                        &frame,
                        size.map(|n| n as u32),
                        env.as_ref(),
                    );
                    gpu.device.poll(wgpu::Maintain::Wait);
                } else {
                    std::hint::black_box(scene.render(&s, &self.artwork, size));
                }
            };
            draw();
            let before = Instant::now();
            for _ in 0..3 {
                draw();
            }
            let ms = before.elapsed().as_secs_f32() * 1000. / 3.;
            self.benchmark.samples.push((index, ms, renderer.is_some()));
            ui.ctx().request_repaint();
        }
        for (index, ms, hardware) in self.benchmark.samples.clone() {
            ui.horizontal(|ui| {
                let path = if hardware { "GPU" } else { "CPU" };
                ui.label(format!(
                    "{}    {ms:.1} ms ({path})",
                    presets::NAMES[index as usize]
                ));
                if ui.button("Apply").clicked() {
                    self.settings.graphics.set_preset(index);
                    self.settings.retro = false;
                    self.update = true;
                    if let Err(e) = self.save_common() {
                        self.panel.notice = e;
                    }
                }
            });
        }
    }
    pub(super) fn fit_window(&mut self, pixels: egui::Vec2, limit: u32) {
        let previous = self.render_size();
        self.viewport = Viewport {
            window: [pixels.x.round() as usize, pixels.y.round() as usize],
            limit: (limit as usize).clamp(1, tenchu_taizen::render::MAX_DIMENSION),
        };
        self.update |= self.render_size() != previous;
    }

    fn split(&self) -> bool {
        self.peer.is_some() && self.room.is_none()
    }

    fn render_size(&self) -> [usize; 2] {
        self.viewport.size(&self.settings, self.split())
    }

    fn scene(&self, index: usize) -> Scene<'_> {
        if let Some(r) = &self.room {
            Scene {
                game: &r.games[r.slot],
                world: &r.world,
                camera: None,
                photo: false,
                movable: None,
            }
        } else if index == 1 {
            Scene {
                game: self.peer.as_ref().unwrap(),
                world: &self.partner_world,
                camera: None,
                photo: self.debug.photo_mode,
                movable: None,
            }
        } else {
            Scene {
                game: &self.game,
                world: &self.world,
                camera: self
                    .debug
                    .camera
                    .or(self.debug.follow_camera)
                    .map(|_| self.lens()),
                photo: self.debug.photo_mode,
                movable: self.debug.light_at(self.lens().eye),
            }
        }
    }
    pub(super) fn pixels(&self) -> ([usize; 2], Vec<u8>) {
        if self.room.is_none()
            && let Some(frame) = self.media.frame()
        {
            return ([WIDTH, HEIGHT], frame.to_vec());
        }
        let size = self.render_size();
        let render = |i| self.scene(i).render(&self.settings, &self.artwork, size);
        let left = render(0);
        if self.split() {
            side_by_side(size, &left, &render(1))
        } else {
            (size, left)
        }
    }

    pub(super) fn gpu_pixels(&self, gpu: &egui_wgpu::RenderState) -> Result<([usize; 2], Vec<u8>)> {
        let size = self.render_size();
        let read = |i: usize| {
            crate::capture::read_pixels(
                &gpu.device,
                &gpu.queue,
                self.gpu[i].as_ref().unwrap().image(),
            )
        };
        let first = read(0)?;
        Ok(if self.split() {
            side_by_side(size, &first, &read(1)?)
        } else {
            (size, first)
        })
    }

    pub(super) fn prepare_surface(&mut self, gpu: &egui_wgpu::RenderState) {
        if !self.update && !self.capture && (self.surface.is_some() || self.texture.is_some()) {
            return;
        }
        self.surface = None;
        if self.media.frame().is_some() {
            return;
        }
        let size = self.render_size();
        let split = self.split();
        if !split && let Some(renderer) = self.gpu[1].take() {
            renderer.release(gpu);
        }
        let s = &self.settings;
        let mut ids = [egui::TextureId::default(); 2];
        for (i, id) in ids.iter_mut().take(if split { 2 } else { 1 }).enumerate() {
            let scene = self.scene(i);
            let Some((frame, environment)) = scene.batches(gpu, s, &self.artwork, size) else {
                return;
            };
            let renderer = self.gpu[i].get_or_insert_with(|| gpu::Renderer::new(&gpu.device));
            *id = renderer.present(
                gpu,
                &frame,
                size.map(|n| n as u32),
                s.taizen.smooth && !self.settings.retro,
                environment.as_ref(),
            );
        }
        self.surface = Some(Surface {
            first: ids[0],
            second: split.then_some(ids[1]),
            size: egui::vec2(size[0] as f32 * if split { 2. } else { 1. }, size[1] as f32),
        });
        self.update = false;
        if std::mem::take(&mut self.capture) {
            let result = self
                .gpu_pixels(gpu)
                .and_then(|(size, pixels)| command::capture(size, &pixels));
            self.notify(result.map_or_else(|e| e, |_| "Screenshot saved".into()));
        }
    }
    pub(super) fn draw_game(&mut self, ctx: &egui::Context, screen: egui::Rect) {
        if self.update || self.capture || (self.texture.is_none() && self.surface.is_none()) {
            self.surface = None;
            self.update = false;
            let (size, pixels) = self.pixels();
            if std::mem::take(&mut self.capture) {
                let result = command::capture(size, &pixels);
                self.notify(result.map_or_else(|e| e, |_| "Screenshot saved".into()));
            }
            let image = egui::ColorImage::from_rgba_unmultiplied(size, &pixels);
            let opt = if self.settings.taizen.smooth && !self.settings.retro {
                egui::TextureOptions::LINEAR
            } else {
                egui::TextureOptions::NEAREST
            };
            if let Some(t) = &mut self.texture {
                t.set(image, opt);
            } else {
                self.texture = Some(ctx.load_texture("Taizen", image, opt));
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(egui::Color32::BLACK))
            .show(ctx, |ui| {
                let rect = ui.max_rect().intersect(screen);
                let Surface {
                    first,
                    second,
                    size,
                } = self.surface.unwrap_or_else(|| {
                    let texture = self.texture.as_ref().unwrap();
                    Surface {
                        first: texture.id(),
                        second: None,
                        size: texture.size_vec2(),
                    }
                });
                let mut factor = (rect.width() / size.x).min(rect.height() / size.y);
                if self.settings.taizen.integer_scale {
                    let scale = ctx.pixels_per_point();
                    if factor * scale > 1. {
                        factor = (factor * scale).floor() / scale;
                    }
                }
                let mut area = egui::Rect::from_center_size(rect.center(), size * factor);
                let paint = |id, rect| {
                    ui.painter().image(
                        id,
                        rect,
                        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                        egui::Color32::WHITE,
                    )
                };
                if let Some(peer) = second {
                    let mut right = area;
                    right.min.x = area.center().x;
                    area.max.x = right.min.x;
                    paint(peer, right);
                    paint(first, area);
                } else {
                    paint(first, area);
                    if self.split() {
                        area.max.x = area.center().x;
                    }
                }
                if !self.tools_open()
                    && !self.multiplayer.active()
                    && (self.debug.teleport_armed
                        || self.debug.click_teleport
                        || self.debug.click_kill)
                {
                    let click = ui
                        .interact(area, ui.id().with("pick"), egui::Sense::click())
                        .on_hover_cursor(egui::CursorIcon::Crosshair);
                    if click.clicked()
                        && let Some(pos) = click.interact_pointer_pos()
                    {
                        if let Err(e) = self.point_at(area, pos) {
                            self.notify(e);
                        }
                        self.update = true;
                    }
                }
                self.overlays(&ui.painter().with_clip_rect(area), area);
                if let Some(b) = &self.world.bleeding
                    && b.active
                    && self.room.is_none()
                    && !self.debug.photo_mode
                {
                    let text = if self.settings.bleeding_details {
                        format!(
                            "Bleeding · {} s · {} bandages",
                            b.remaining.div_ceil(30),
                            b.bandages
                        )
                    } else {
                        "Bleeding".to_owned()
                    };
                    ui.painter().text(
                        area.left_bottom() + egui::vec2(16., -14.),
                        egui::Align2::LEFT_BOTTOM,
                        text,
                        egui::FontId::proportional(16.),
                        egui::Color32::LIGHT_RED,
                    );
                }
            });
    }
}
fn tint(g: &Graphics) -> Vec3 {
    let [r, g, b, mode] = settings::blood_palette::uniform(&g.blood, [0.7, 0.015, 0.012]);
    if mode == 0. {
        Vec3::new(0.45, 0.007, 0.015)
    } else {
        Vec3::new(r, g, b)
    }
}
impl Scene<'_> {
    fn frame_options(&self, s: &Settings, size: [usize; 2]) -> (Options, Lens) {
        let Scene {
            game,
            world: w,
            camera: custom,
            photo,
            ..
        } = *self;
        let retro = s.retro;
        let s = s.rendering();
        let g = &s.graphics;
        let b = g.blood;
        let daylight = w.clock.sample(&g.sky, w.alpha());
        let sun = sun::Frame::new(&g.lighting, daylight);
        let active = game.playing() && !game.menu_controls() && !game.in_scene();
        let distance = f32::from(g.fog_distance.max(1)) * 0.01;
        let phase = w
            .animation
            .phase
            .filter(|_| active && !retro && g.interpolation);
        let camera = custom.or_else(|| phase.and_then(|a| w.animation.poses.view(a)));
        let lens = game.display_view(camera.unwrap_or_else(|| game.view()), g.fog, distance);
        let mut options = Options {
            cross_confirm: game.menu_controls().then_some(s.taizen.cross_confirm),
            fog: !game.playing() || g.fog,
            distance: if game.playing() { distance } else { 1. },
            size,
            ..Default::default()
        };
        if active {
            options = Options {
                pose: phase.and_then(|a| {
                    w.animation
                        .poses
                        .sample(game, a, crate::visuals::interpolation::blend_affine)
                }),
                models: if retro || *g == Graphics::default() {
                    Vec::new()
                } else {
                    w.models(game, lens, g, size, tint(g))
                },
                refinement: g
                    .models
                    .characters
                    .max(g.model_detail)
                    .max(u16::from(g.smooth_models)),
                size,
                magnification: g.magnification,
                relief: g.surface_detail,
                relief_strength: f32::from(g.surface_strength) / 50.,
                mipmaps: g.mipmaps,
                anisotropy: g.anisotropy,
                upscale: g.upscale,
                camera: camera.map(|_| lens.matrix()),
                free_camera: custom.is_some(),
                bilinear: g.bilinear,
                textures: g.textures,
                shading: g.shading,
                fog: g.fog,
                distance,
                shadows: g.blob_shadows,
                hud: s.show_hud && !photo,
                cross_confirm: None,
                light: sun.settings.enabled.then_some((
                    sun.direction * Vec3::new(1., -1., -1.),
                    sun.color * sun.strength,
                    sun.ambient,
                )),
                blood: [
                    b.ground.uses_original(),
                    b.hit.uses_original(),
                    b.death.uses_original(),
                ],
                blood_color: (b.palette > 1).then(|| tint(g)),
            };
        }
        (options, lens)
    }

    fn batches(
        &self,
        gpu: &egui_wgpu::RenderState,
        s: &Settings,
        art: &Artwork,
        size: [usize; 2],
    ) -> Option<(
        tenchu_taizen::render::batches::Batches,
        Option<gpu::Environment>,
    )> {
        let game = self.game;
        let g = &s.graphics;
        let active = !s.retro && game.playing() && !game.menu_controls();
        let (mut options, lens) = self.frame_options(s, size);
        let flags = gpu.adapter.get_downlevel_capabilities().flags;
        if !flags.contains(wgpu::DownlevelFlags::INDEPENDENT_BLEND) {
            return None;
        }
        if !flags.contains(wgpu::DownlevelFlags::ANISOTROPIC_FILTERING) {
            options.anisotropy = 1;
        }
        let empty = Artwork::default();
        let frame = game.render_batches(
            if !s.retro && g.asset_pack {
                art
            } else {
                &empty
            },
            options,
        )?;
        if !gpu::Renderer::supported(&gpu.device, &frame) {
            return None;
        }
        let environment = if active && lens.world().is_finite() {
            Some(environment::gpu_environment(
                game,
                lens,
                g,
                self.world,
                self.movable,
                size.map(|v| v as u32),
            )?)
        } else {
            None
        };
        if let Some(image) = environment.as_ref().and_then(|e| e.panorama.as_ref())
            && image.size.into_iter().max()? > gpu.device.limits().max_texture_dimension_2d
        {
            return None;
        }
        Some((frame, environment))
    }

    fn render(&self, s: &Settings, art: &Artwork, size: [usize; 2]) -> Vec<u8> {
        let Scene {
            game,
            world: w,
            movable,
            ..
        } = *self;
        let (options, lens) = self.frame_options(s, size);
        let retro = s.retro;
        let active = game.playing() && !game.menu_controls();
        let s = s.rendering();
        let g = &s.graphics;
        let daylight = w.clock.sample(&g.sky, w.alpha());
        let blank = Artwork::default();
        game.render_frame(if g.asset_pack { art } else { &blank }, options, |mut f| {
            if active && !retro && lens.world().is_finite() {
                let mut layer = Layer {
                    frame: &mut f,
                    clip: lens.world() * Mat4::from_scale(Vec3::splat(0.1)),
                };
                let lights = scene_lights(game, lens, g, movable);
                layer.environment(lens, g, w, daylight, &lights);
                layer.effects(g, w, game.blood_enabled(), layer.clip);
                layer.post(g);
            }
        })
    }
}
fn scene_lights(game: &Game, lens: Lens, g: &Graphics, movable: Option<Vec3>) -> Vec<Vec3> {
    let mut lights = Vec::new();
    if g.lighting.enabled {
        if g.lighting.fires {
            lights.extend(game.fires());
            lights.sort_by(|a, b| {
                a.distance_squared(lens.eye)
                    .total_cmp(&b.distance_squared(lens.eye))
            });
            lights.truncate(g.lighting.count as usize);
        }
        if let Some(p) = movable {
            lights.insert(0, p);
        }
    }

    lights
}
fn rgb(v: u32) -> Vec3 {
    let [r, g, b, _] = v.to_le_bytes();
    Vec3::new(r as f32, g as f32, b as f32) / 255.
}
fn pack(v: Vec3) -> u32 {
    let [r, g, b] = v.to_array().map(|x| (x * 255. + 0.5) as u8);
    u32::from_le_bytes([r, g, b, 255])
}
struct Layer<'a, 'b> {
    frame: &'a mut Frame<'b>,
    clip: Mat4,
}
fn project(clip: Mat4, width: f32, height: f32, point: Vec3) -> Option<Vec3> {
    let p = clip * point.extend(1.);
    if p.w <= 0. || p.z.abs() > p.w {
        return None;
    }
    let q = p.truncate() / p.w;
    Some(Vec3::new(
        (1. + q.x) * width * 0.5,
        (1. - q.y) * height * 0.5,
        q.z,
    ))
}

impl Layer<'_, '_> {
    fn project(&self, p: Vec3) -> Option<Vec3> {
        project(
            self.clip,
            self.frame.width as f32,
            self.frame.height as f32,
            p,
        )
    }
    fn blend(&mut self, x: usize, y: usize, z: f32, color: Vec3, opacity: f32) {
        let i = y * self.frame.width + x;
        if z <= self.frame.depth[i] + 0.0004 {
            let dst = &mut self.frame.image[i];
            *dst = pack(rgb(*dst).lerp(color, opacity.clamp(0., 1.)));
        }
    }
}
impl Paint for Layer<'_, '_> {
    fn drop(&mut self, pos: Vec3, radius: f32, color: Vec3, soft: bool) {
        let Some(p) = self.project(pos) else { return };
        let r = (radius * self.frame.height as f32 / self.clip.row(3).dot(pos.extend(1.)))
            .clamp(0.7, 40.);
        for y in (p.y - r) as usize..((p.y + r).ceil() as usize).min(self.frame.height) {
            for x in (p.x - r) as usize..((p.x + r).ceil() as usize).min(self.frame.width) {
                let q = (Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - p.truncate()) / r;
                self.blend(
                    x,
                    y,
                    p.z,
                    color,
                    if soft { 1. - q.length_squared() } else { 0.85 },
                );
            }
        }
    }
    fn geometry(&mut self, vertices: &[Vertex], color: Option<Vec3>) {
        for tri in vertices.chunks_exact(3) {
            let [Some(a), Some(b), Some(c)] =
                [0, 1, 2].map(|i| self.project(tri[i].position.into()))
            else {
                continue;
            };
            let lo = a.min(b).min(c);
            let hi = a.max(b).max(c);
            let ab = (b - a).truncate();
            let ac = (c - a).truncate();
            let area = ab.perp_dot(ac);
            if area.abs() < 0.001 {
                continue;
            }
            let opacity = Vec3::new(tri[0].opacity, tri[1].opacity, tri[2].opacity);
            let depth = Vec3::new(a.z, b.z, c.z);
            for y in lo.y as usize..(hi.y.ceil() as usize).min(self.frame.height) {
                for x in lo.x as usize..(hi.x.ceil() as usize).min(self.frame.width) {
                    let d = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - a.truncate();
                    let v = d.perp_dot(ac) / area;
                    let u = ab.perp_dot(d) / area;
                    let weights = Vec3::new(1. - u - v, v, u);
                    if weights.min_element() < 0. {
                        continue;
                    }
                    let mut alpha = weights.dot(opacity);
                    if color.is_none() {
                        let uv = Vec2::from(tri[0].uv) * weights.x
                            + Vec2::from(tri[1].uv) * v
                            + Vec2::from(tri[2].uv) * u;
                        alpha *= 1. - uv.length_squared();
                    }
                    self.blend(
                        x,
                        y,
                        weights.dot(depth),
                        color.unwrap_or_else(|| tri[0].color.into()),
                        alpha,
                    );
                }
            }
        }
    }
}
trait Paint {
    fn drop(&mut self, pos: Vec3, radius: f32, color: Vec3, soft: bool);
    fn geometry(&mut self, vertices: &[Vertex], color: Option<Vec3>);
    fn effects(&mut self, g: &Graphics, w: &World, enabled: bool, mut camera: Mat4) {
        for col in [
            &mut camera.x_axis,
            &mut camera.y_axis,
            &mut camera.z_axis,
            &mut camera.w_axis,
        ] {
            col.z = (col.z + col.w) * 0.5;
        }
        let red = tint(g);
        if enabled && g.blood.active() {
            for (page, _) in w.blood.projected_pages() {
                self.geometry(page, Some(red));
            }
            self.geometry(&w.blood.pool_geometry().vertices, Some(red));
            self.geometry(&w.blood.temporary_ground_geometry().vertices, Some(red));
            for p in w.blood.drop_positions(w.alpha()) {
                self.drop(
                    p,
                    g.blood.drop_radius(),
                    red,
                    g.blood.drips != BloodStyle::Original,
                );
            }
        }
        for p in &w.particles {
            let color = match p.kind {
                0 if enabled && g.blood.hit == BloodStyle::Modern => red,
                1 if enabled && g.blood.weapons => red,
                2 if g.effects.sparks => Vec3::new(1., 0.74, 0.2),
                3 if g.effects.splashes => Vec3::new(0.55, 0.72, 0.87),
                4 if g.effects.scatter => Vec3::new(0.55, 0.4, 0.2),
                _ => continue,
            };
            let position = if p.age == 0 {
                p.position
            } else {
                p.position - p.velocity * (1. - w.alpha())
            };
            self.drop(position, if p.kind == 0 { 22. } else { 12. }, color, true);
        }
        if g.weather.footprints {
            self.geometry(
                &w.tracks.geometry(&g.weather, Some(camera), 0.).vertices,
                Some(Vec3::splat(0.19)),
            );
        }
        self.geometry(
            &w.weather.geometry(camera, w.alpha(), &g.weather).vertices,
            None,
        );
    }
}

struct Particles {
    clip: Mat4,
    width: f32,
    height: f32,
    vertices: Vec<[f32; 10]>,
}

impl Particles {
    fn push(&mut self, pos: Vec3, color: Vec3, opacity: f32, uv: Vec2) {
        self.vertices.push([
            pos.x, pos.y, pos.z, 1., color.x, color.y, color.z, opacity, uv.x, uv.y,
        ]);
    }
    fn project(&self, point: Vec3) -> Option<Vec3> {
        project(self.clip, self.width, self.height, point)
    }
}

impl Paint for Particles {
    fn drop(&mut self, pos: Vec3, radius: f32, color: Vec3, soft: bool) {
        let Some(p) = self.project(pos) else { return };
        let r = (radius * self.height / self.clip.row(3).dot(pos.extend(1.))).clamp(0.7, 40.);
        for (x, y) in [
            (-1., -1.),
            (1., -1.),
            (-1., 1.),
            (-1., 1.),
            (1., -1.),
            (1., 1.),
        ] {
            let uv = Vec2::new(x, y);
            self.push(
                p + r * uv.extend(0.),
                color,
                if soft { 1. } else { 0.85 },
                if soft { uv } else { Vec2::ZERO },
            );
        }
    }
    fn geometry(&mut self, vertices: &[Vertex], color: Option<Vec3>) {
        for tri in vertices.chunks_exact(3) {
            let [Some(a), Some(b), Some(c)] =
                [0, 1, 2].map(|i| self.project(tri[i].position.into()))
            else {
                continue;
            };
            for (v, p) in tri.iter().zip([a, b, c]) {
                self.push(
                    p,
                    color.unwrap_or_else(|| tri[0].color.into()),
                    v.opacity,
                    if color.is_some() {
                        Vec2::ZERO
                    } else {
                        v.uv.into()
                    },
                );
            }
        }
    }
}

mod environment;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{menu::Item, overlay::Edit};
    #[test]
    #[ignore = "needs TENCHU_TAIZEN_DISC"]
    fn mission_tools_render_and_branch_from_rewind() -> Result<()> {
        let assets = Assets::open(source::open_disc(
            &Destination::Taizen
                .connected()?
                .ok_or("Missing Taizen disc")?,
        )?)?;
        let mut launch = Launch::default();
        launch.mission = Some(16);
        let mut session = Application::new(assets, launch)?.session;
        let s = &mut session;
        let root = std::env::temp_dir().join(format!("taizen-tools-{}", std::process::id()));
        s.store.path = root.join("settings.json");
        s.settings = Settings::default();
        s.settings.graphics = Graphics::default();
        s.settings.graphics.asset_pack = false;
        s.settings.retro = false;
        s.settings.taizen.resolution = 1;
        s.settings.rewind_seconds = 10;
        for _ in 0..600 {
            let g = &mut s.game;
            g.tick(Input {
                buttons: if g.briefing_ready() || g.in_scene() && g.frame().is_multiple_of(12) {
                    8
                } else {
                    0
                },
                ..Default::default()
            })?;
            g.take_movie();
            if !g.menu_controls() {
                break;
            }
        }
        assert!(!s.game.menu_controls());
        for _ in 0..25 {
            s.game.tick(Input::default())?;
            s.world.tick(&s.game, &s.settings.graphics);
        }
        let original = s.game.render();
        let save = |name: &str, size: [usize; 2], pixels: &[u8]| -> Result<()> {
            if let Some(dir) = std::env::var_os("TAIZEN_VISUALS") {
                command::encode(
                    std::fs::File::create(Path::new(&dir).join(format!("{name}.png")))
                        .map_err(|e| e.to_string())?,
                    size.map(|x| x as u32),
                    pixels,
                )?;
            }
            Ok(())
        };
        save("original", [WIDTH, HEIGHT], &original)?;
        let mut triangles = 0;
        s.game.terrain(|_, _| triangles += 1);
        let lens = s.lens();
        eprintln!(
            "triangles {triangles}, blood {}, actors {}, player {:?}, camera {:?} {:?} {} {} {}",
            s.game.blood_enabled(),
            s.game.actors().count(),
            s.game.actor(0),
            lens.eye,
            lens.focus,
            lens.fov,
            lens.near,
            lens.far
        );
        assert!(triangles > 0);
        assert!(original == s.pixels().1);
        if std::env::var_os("TENCHU_TAIZEN_ASSET_PACK").is_some_and(|path| !path.is_empty()) {
            s.settings.graphics.asset_pack = true;
            let painted = s.pixels().1;
            assert!(painted != original);
            save("artwork", [WIDTH, HEIGHT], &painted)?;
            s.settings.retro = true;
            assert!(s.pixels().1 == original);
            s.settings.retro = false;
            assert!(s.pixels().1 == painted);
            s.settings.graphics.asset_pack = false;
            assert!(s.pixels().1 == original);
        }
        s.settings.graphics.weather.mode = settings::WeatherMode::Snowstorm;
        s.world.preview(180, &s.game, &s.settings.graphics);
        let (size, snow) = s.pixels();
        save("snow", size, &snow)?;
        assert!(original != snow);
        s.settings.graphics.weather.mode = settings::WeatherMode::Rainstorm;
        s.world.preview(240, &s.game, &s.settings.graphics);
        s.settings.graphics.blood = settings::Blood::modern();
        let (size, rain) = s.pixels();
        save("rain", size, &rain)?;
        assert!(original != rain && rain != snow);
        s.settings.graphics.set_preset(presets::MODERN_HIGH);
        s.settings.taizen.resolution = 2;
        let (size, modern) = s.pixels();
        save("modern", size, &modern)?;
        assert_eq!(modern.len(), original.len() * 4);
        s.settings.graphics.lighting.enabled = true;
        let unlit = s.pixels().1;
        s.practice_edit(Item::PlayerLight, Some(1))?;
        assert!(unlit != s.pixels().1);
        s.practice_edit(Item::DebugLight, None)?;
        s.settings.graphics.set_preset(presets::MODERN_HIGH);
        s.settings.retro = true;
        assert!(s.pixels().1 == original);
        s.settings.retro = false;
        s.edit(Edit::Change(Item::FreeCamera, 1));
        assert!(s.debug.camera.is_some());
        let camera = s.pixels().1;
        assert!(camera != modern);
        s.edit(Edit::Change(Item::FreeCamera, 1));
        assert!(s.game.render() == original);
        s.record();
        assert_eq!(s.rewind.history.entries.len(), 1);
        let tick = s.rewind.tick;
        let frame = s.game.frame();
        for _ in 0..5 {
            s.game.tick(Input::default())?;
            s.world.tick(&s.game, &s.settings.graphics);
            s.record();
        }
        s.rewind_action(Edit::SeekRewind(tick))?;
        assert_eq!(s.game.frame(), frame);
        let (size, restored) = s.pixels();
        save("restored", size, &restored)?;
        assert!(s.game.render() == original);
        assert!(restored == modern);
        s.branch_rewind()?;
        assert_eq!(s.rewind.history.entries.len(), 1);
        s.practice_edit(Item::GodMode, Some(1))?;
        assert!(s.rules().invulnerable);
        let Some(slot) = s
            .game
            .actors()
            .find(|a| a.id == 100 && a.health > 0.)
            .map(|a| a.slot)
        else {
            return Err("No actors".into());
        };
        let point = s.game.actor(0).unwrap().position - Vec3::Z * 210.;
        s.game.move_actor(slot, point, true)?;
        s.game.tick(Input::default())?;
        s.world.tick(&s.game, &s.settings.graphics);
        assert!(s.game.actor(slot).unwrap().position.distance(point) < 50.);
        s.debug.selected_actor = slot;
        s.practice_edit(Item::FocusActor, Some(1))?;
        s.practice_edit(Item::KillActor, Some(1))?;
        assert!(s.game.actor(slot).unwrap().health <= 0.);
        for _ in 0..30 {
            s.game.tick(Input::default())?;
            s.world.tick(&s.game, &s.settings.graphics);
        }
        let (size, blood) = s.pixels();
        save("blood", size, &blood)?;
        let before = s.game.render();
        s.world.clear_blood();
        assert!(before == s.game.render());
        assert!(blood != s.pixels().1);
        s.loadout();
        s.refresh_practice();
        s.settings.experiment.remember_items = true;
        s.settings.experiment.reduce_item_counts = false;
        if let Some(&(id, _)) = s.game.inventory().first() {
            s.practice_edit(Item::Inventory(id as usize), Some(25))?;
            assert!(s.game.inventory().contains(&(id, 25)));
            s.game.set_quantity(id, 1)?;
            s.loadout();
            assert!(s.game.inventory().contains(&(id, 25)));
        }
        if root.is_dir() {
            std::fs::remove_dir_all(root).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

#[test]
fn native_fits_widescreen_and_each_split_view_in_physical_pixels() {
    let mut s = Settings::default();
    s.taizen.resolution = 0;
    let mut view = Viewport {
        window: [1920, 1080],
        limit: 8192,
    };
    assert_eq!(view.size(&s, false), [1906, 1080]);
    assert_eq!(view.size(&s, true), [960, 544]);
    view.window = [3440, 1440];
    assert_eq!(view.size(&s, false), [2541, 1440]);
    view.window = [1001, 900];
    assert_eq!(view.size(&s, true), [500, 283]);
    view.window = [0, 0];
    assert_eq!(view.size(&s, false), [1, 1]);
    s.taizen.resolution = 8;
    assert_eq!(view.size(&s, false), [3840, 2176]);
    view.limit = 2048;
    assert_eq!(view.size(&s, true), [1024, 580]);
    s.retro = true;
    assert_eq!(view.size(&s, true), [480, 272]);
}
