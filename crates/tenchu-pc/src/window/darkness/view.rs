use super::*;
use crate::{performance::CpuFrame, renderer::post::darkness::Effects};
use std::sync::Arc;
use winit::window::Window;

pub(super) struct View {
    pub window: Arc<Window>,
    adapter: wgpu::AdapterInfo,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    pub(super) gpu: Drawing,
    context: egui::Context,
    pub state: egui_winit::State,
    overlay: egui_wgpu::Renderer,
}

pub(super) struct Drawing {
    player_view: Option<usize>,
    pub(super) samples: Vec<u32>,
    gl: bool,
    float_targets: bool,
    effects: Option<Effects>,
    lights: Option<crate::renderer::darkness::Stage>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: tenchu_rfd::gpu::Renderer,
    vegetation: crate::visuals::vegetation::darkness::Plants,
    ground: blood::Ground,
    stains: blood::BodyStains,
    format: wgpu::TextureFormat,
}

pub(super) fn widescreen(game: &Game, settings: &Settings) -> bool {
    settings.rfd_widescreen
        && !settings.retro
        && game.state().movie_frame < 0
        // Gameplay can briefly have only HUD or history draws during combat.
        && (game.state().mode == 3
            || matches!(game.state().mode, 2 | 5 | 11) && game.frame().primary_view().is_some())
}

pub(super) fn aspect(matrix: glam::Mat4, wide: bool) -> glam::Mat4 {
    if wide {
        glam::Mat4::from_scale(glam::Vec3::new(0.75, 1., 1.)) * matrix
    } else {
        matrix
    }
}

pub(super) fn viewport([w, h]: [u32; 2], wide: bool) -> [f32; 4] {
    let (w, h) = (w as f32, h as f32);
    let (x, y) = if wide { (16., 9.) } else { (4., 3.) };
    let width = w.min(h * x / y);
    let height = h.min(w * y / x);
    [(w - width) * 0.5, (h - height) * 0.5, width, height]
}

impl Drawing {
    fn resolution(&self, rect: [f32; 4], settings: &Settings) -> [u32; 2] {
        if settings.retro {
            [640, 480]
        } else {
            settings.graphics.render_size(
                [
                    rect[2].round().max(1.) as u32,
                    rect[3].round().max(1.) as u32,
                ],
                self.device.limits().max_texture_dimension_2d,
            )
        }
    }

    async fn new(adapter: &wgpu::Adapter, format: wgpu::TextureFormat) -> Result<Self> {
        let required_features =
            adapter.features() & wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES;
        let samples = tenchu_rfd::gpu::sample_counts(adapter, required_features);
        let required_limits = crate::renderer::device_limits(adapter);
        let float_targets = crate::renderer::post::supported(adapter);
        #[cfg(target_os = "android")]
        crate::android::graphics_stage(&format!(
            "Requesting RFD device on {:?} with float targets {float_targets} and limits {required_limits:?}",
            adapter.get_info()
        ));
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    required_features,
                    required_limits,
                    ..Default::default()
                },
                None,
            )
            .await
            .map_err(|e| e.to_string())?;
        let gl = adapter.get_info().backend == wgpu::Backend::Gl;
        let renderer = tenchu_rfd::gpu::Renderer::new(&device, &queue, format, [640, 480], gl);
        Ok(Self {
            player_view: None,
            samples,
            gl,
            float_targets,
            effects: None,
            lights: None,
            device,
            queue,
            renderer,
            vegetation: Default::default(),
            ground: Default::default(),
            stains: Default::default(),
            format,
        })
    }

    fn reset(&mut self) {
        self.vegetation = Default::default();
        self.ground = Default::default();
        self.stains = Default::default();
        self.lights = None;
        self.renderer = tenchu_rfd::gpu::Renderer::new(
            &self.device,
            &self.queue,
            self.format,
            [640, 480],
            self.gl,
        );
    }

    fn texture(&self, [width, height]: [u32; 2]) -> wgpu::Texture {
        self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Return from Darkness screenshot"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
    }

    fn draw(
        &mut self,
        game: &Game,
        screen: &wgpu::Texture,
        environment: &weather::Environment,
        settings: &Settings,
        debug: &Debug,
        camera: Option<glam::Mat4>,
    ) -> Result<()> {
        let wide = widescreen(game, settings);
        let rect = viewport([screen.width(), screen.height()], wide);
        let effective = settings.rendering();
        let g = &effective.graphics;
        let resolution = self.resolution(rect, settings);
        use tenchu_rfd::gpu::CollisionView;
        let collision = if debug.photo_mode {
            CollisionView::Hidden
        } else if debug.collision_only {
            CollisionView::Only
        } else if !debug.collision {
            CollisionView::Hidden
        } else if debug.xray {
            CollisionView::Xray
        } else {
            CollisionView::Overlay
        };
        let split = game.frame().world_view(320).is_some();
        let in_stage =
            wide || matches!(game.state().mode, 3 | 5) || (self.player_view.is_some() && split);
        let post = self.float_targets && g.post.enabled && in_stage;
        let view = in_stage.then(|| game.frame().primary_view()).flatten();
        let distant_doors = !settings.retro
            && g.distant_doors
            && (settings.rfd_all_areas || !g.fog || g.fog_distance > 100 || camera.is_some());
        let pose = environment.poses.sample(game, settings);
        let selected = self.player_view.filter(|&player| {
            player < game.arena_players().map_or(2, <[_]>::len)
                && (game.arena_players().is_some() || split)
        });
        let camera = if let Some(player) = selected.filter(|&p| p >= 2 || !split) {
            game.arena_camera(player)
                .zip(game.arena_camera(0))
                .zip(view)
                .map(|((camera, first), view)| {
                    let ratio = camera.focal / first.focal;
                    glam::Mat4::from_scale(glam::Vec3::new(
                        if split { 0.5 * ratio } else { ratio },
                        ratio,
                        1.,
                    )) * view.projection
                        * glam::Mat4::from_cols_array_2d(&camera.view)
                })
        } else if let Some(player) = selected {
            game.frame().world_view(player as u32 * 320).map(|view| {
                let matrix = pose
                    .as_ref()
                    .and_then(|p| p.camera(player))
                    .unwrap_or_else(|| view.matrix());
                glam::Mat4::from_scale(glam::Vec3::new(0.5, 1., 1.)) * matrix
            })
        } else {
            camera.or_else(|| pose.as_ref()?.camera(0))
        };
        // The network path already expands one 320-pixel half to 640. Widen
        // that lens, or both local lenses, by the same additional factor.
        let camera = if wide {
            camera
                .or_else(|| view.map(|v| v.matrix()))
                .map(|m| aspect(m, true))
        } else {
            camera
        };
        let second = if selected.is_some() {
            camera
        } else {
            let right = pose.as_ref().and_then(|p| p.camera(1));
            if wide && split {
                right
                    .or_else(|| game.frame().world_view(320).map(|v| v.matrix()))
                    .map(|m| aspect(m, true))
            } else {
                right
            }
        };
        self.renderer.show_original_bodies(settings.retro);
        self.renderer.set_pose(pose);
        let daylight = view.and_then(|_| environment.sky.sample(&g.sky, 1.));
        let replace_weather = view.is_some() && g.weather.mode != settings::WeatherMode::Original;
        let baked = view.is_some()
            && game.state().stage == 1
            && g.weather.baked_snow
            && g.weather.footprints;
        let options = tenchu_rfd::gpu::Options {
            second_camera: second,
            widescreen: wide,
            single_view: selected.map(|player| if split && player == 1 { 1 } else { 0 }),
            blood: environment.blood.options(&g.blood),
            replace_weather,
            replace_tracks: replace_weather || baked,
            replace_splashes: view.is_some() && g.effects.splashes,
            replace_gunfire: view.is_some() && g.effects.gunfire,
            distant_doors,
            all_areas: settings.rfd_all_areas && !settings.retro,
            sharp_text: effective.sharp_text,
            models: tenchu_rfd::gpu::ModelOptions {
                smooth: g.smooth_models,
                contours: g.model_detail,
                surfaces: g.models.characters,
                heroes: g.models.heroes,
                grapple: g.models.grapple,
            },
            collision,
            stencil_shadows: g.rfd_stencil_shadows,
            camera,
            samples: supported_samples(&self.samples, g.samples),
            filtering: g.filtering(),
            magnification: g.magnification,
            upscale: g.upscale,
            surface_detail: g.surface_detail,
            surface_strength: g.surface_strength,
            fog: g.fog,
            fog_distance: f32::from(g.fog_distance) / 100.,
            fog_tint: daylight.map_or_else(|| g.post.fog_color(), |light| light.horizon.to_array()),
            haze: if g.post.enabled {
                f32::from(g.post.haze) / 100.
            } else {
                0.
            },
            soft_heat: g.lighting.enabled && g.lighting.heat_shimmer > 0,
            recover_eyes: g.recover_eyes,
            textures: g.textures,
            shading: g.shading,
            hide_hud: (debug.photo_mode || debug.collision_only || !settings.show_hud)
                && game.state().mode == 3
                && game.state().flags & (1 << 31) == 0,
            hide_cinematic_bars: g.hide_cinematic_bars,
            hide_frame_history: !g.stealth_blur
                && game.player_view().is_some_and(|view| view.stealth),
            exposure: if post {
                1.
            } else {
                f32::from(g.exposure) / 100.
            },
        };
        self.renderer.configure(&self.device, resolution, options);
        self.renderer.set_motion(
            environment
                .motion
                .frame
                .as_ref()
                .filter(|_| g.motion.actors()),
        );
        self.renderer.set_vegetation(
            self.vegetation.prepare(
                game,
                g.models.foliage,
                g.models.variation,
                g.motion.wind != 0,
            ),
            game.state().unpaused as f32 / tenchu_rfd::TICKS_PER_SECOND as f32,
            g.motion.wind,
            crate::renderer::darkness::UNITS,
        );
        use crate::renderer::darkness::{Scene, Stage};
        let lights: Vec<_> = if self.float_targets && g.lighting.enabled && view.is_some() {
            lighting::active(game, debug, g, &environment.impacts)
                .into_iter()
                .map(|s| s.light)
                .collect()
        } else {
            Vec::new()
        };
        let frame = Scene {
            graphics: g,
            weather: environment.weather.sample(&g.weather),
            daylight,
            lights: &lights,
            second: view
                .filter(|_| selected.is_none())
                .filter(|v| v.viewport[2] == 320)
                .and_then(|_| game.frame().world_view(320))
                .map(|v| second.unwrap_or_else(|| v.matrix())),
            tick: game.state().total,
        };
        let primary = view.map(|view| camera.unwrap_or_else(|| view.matrix()));
        let views = [
            primary,
            if selected == Some(1) {
                camera
            } else {
                frame.second
            },
        ];
        let mut decals =
            self.ground
                .prepare(&self.device, game, &environment.blood, &g.blood, views);
        self.renderer
            .set_weapon_coatings(environment.blood.weapon_coatings(
                game,
                &g.blood,
                environment.poses.alpha,
            ));
        self.stains.prepare(
            &self.device,
            &self.queue,
            &mut self.renderer,
            &environment.blood,
            &g.blood,
        );
        let particles = std::array::from_fn(|half| {
            let mut vertices = Vec::new();
            if let Some(matrix) = views[half] {
                environment.blood.append(
                    game,
                    &g.blood,
                    (matrix, half),
                    Some(&mut decals),
                    &mut vertices,
                );
                environment
                    .impacts
                    .append(&g.effects, matrix, &mut vertices);
                if replace_weather || baked {
                    let depth = game
                        .frame()
                        .world_view(half as u32 * 320)
                        .map(|view| [view.projection.z_axis.z, view.projection.w_axis.z])
                        .unwrap_or_default();
                    vertices.extend(environment.weather.vertices(
                        &g.weather,
                        matrix,
                        selected.unwrap_or(half),
                        depth,
                    ));
                }
            }
            vertices
        });
        self.renderer.set_particles(
            &self.device,
            tenchu_assets::BLOOD_SHADER,
            particles,
            environment.blood.submerged(game, &g.blood),
            decals,
            views,
        );
        if let Some(matrix) = primary
            && (daylight.is_some() || g.sky.scenery())
        {
            frame.sky(
                &self.device,
                &self.queue,
                &mut self.renderer,
                matrix,
                options.exposure,
            );
        } else {
            self.renderer.clear_sky();
        }
        if let Some(matrix) = primary
            && self.float_targets
            && (g.lighting.enabled
                || g.water.enabled
                || g.weapon_reflections > 0
                || daylight.is_some()
                || replace_weather)
        {
            let stage = self
                .lights
                .get_or_insert_with(|| Stage::new(&self.device, self.gl));
            stage.apply(
                &self.device,
                &self.queue,
                &mut self.renderer,
                game,
                matrix,
                &frame,
            );
        } else {
            self.renderer.clear_lighting();
            // Some combat frames have no primary view. Reset their light
            // selection without rebuilding all shadow targets on the next tick.
            if in_stage && primary.is_none() && g.lighting.enabled && g.lighting.shadows {
                if let Some(stage) = &mut self.lights {
                    stage.suspend();
                }
            } else {
                self.lights = None;
            }
        }
        let mut encoder = self.device.create_command_encoder(&Default::default());
        if let Some(scene) =
            self.renderer
                .render_scene(&self.device, &self.queue, game, &mut encoder, post)?
        {
            Effects::apply(
                &mut self.effects,
                &self.device,
                &self.queue,
                &mut encoder,
                scene,
                &frame,
                self.gl,
            );
        } else if !g.post.enabled {
            self.effects = None;
        }
        self.renderer.present(
            &self.device,
            &self.queue,
            game,
            &mut encoder,
            &screen.create_view(&Default::default()),
            rect,
        )?;
        self.queue.submit([encoder.finish()]);
        Ok(())
    }
}

#[cfg(not(target_os = "android"))]
pub(crate) fn benchmark_command(
    path: &Path,
    options: crate::window::benchmark::Options,
) -> Result<()> {
    let settings = Store::new()?.load_for(settings::runtime::Runtime::Darkness)?;
    let mut textures = artwork::Textures::default();
    let status = textures.reload(crate::visuals::pack::configured_rfd_root().as_deref())?;
    let adapter =
        pollster::block_on(wgpu::Instance::default().request_adapter(&Default::default()))
            .ok_or("No graphics adapter")?;
    let size = options.size.unwrap_or([1024, 768]);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut gpu = pollster::block_on(Drawing::new(&adapter, format))?;
    if size
        .iter()
        .any(|&n| n > gpu.device.limits().max_texture_dimension_2d)
    {
        return Err("Benchmark size exceeds GPU limits".into());
    }
    let mut suite = benchmark::Benchmarks::default();
    suite.ui.pending = Some(options);
    suite.start(
        &settings,
        &gpu.device,
        &gpu.samples,
        &adapter.get_info(),
        size,
        format,
    );
    loop {
        let mut timing = CpuFrame::default();
        if !suite.advance(path, &textures, &mut timing)? {
            break;
        }
        let run = suite.ui.run.as_mut().unwrap();
        let scene = suite.scene.as_ref().unwrap();
        if run.frame == 1 {
            gpu.reset();
            if run.settings.graphics.asset_pack {
                run.artwork.clone_from(&status);
            }
            gpu.renderer.set_artwork(textures.active(&run.settings));
        }
        let start = Instant::now();
        gpu.draw(
            &scene.game,
            run.target_texture().unwrap(),
            &scene.environment,
            &run.settings,
            &scene.debug,
            scene.camera(run),
        )?;
        timing.draw.submit = ms(start);
        let start = Instant::now();
        run.wait(&gpu.device, &gpu.queue);
        timing.draw.wait = ms(start);
        run.record(timing, None);
    }
    suite.ui.finish(None).unwrap().export
}

pub(crate) fn render(disc: Disc, path: &Path) -> Result<()> {
    let mut game = tenchu_rfd::Game::open(disc, None, Box::<tenchu_rfd::Xmv>::default())?;
    game.advance_to_title()?;
    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .ok_or("No graphics adapter")?;
        Drawing::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let size = [1280, 960];
    let image = gpu.texture(size);
    let original = Settings::default();
    for _ in 0..60 {
        game.tick([Some(tenchu_rfd::Pad::default()), None, None, None])?;
        gpu.draw(
            &game,
            &image,
            &Default::default(),
            &original,
            &Debug::default(),
            None,
        )?;
    }
    crate::capture::read_image(&gpu.device, &gpu.queue, &image, path)
}

impl View {
    pub(super) fn crash_display(&self, session: &Session) -> serde_json::Value {
        let size = [self.config.width, self.config.height];
        crate::diagnostics::display(
            &self.adapter,
            &self.window,
            &self.config,
            self.gpu.resolution(
                viewport(size, widescreen(&session.game, &session.settings)),
                &session.settings,
            ),
            &self.gpu.samples,
        )
    }
    pub async fn new(events: &ActiveEventLoop, settings: &Settings) -> Result<Self> {
        let window = Arc::new(
            events
                .create_window(
                    crate::app_icon::window_attributes()
                        .with_title("Tenchu Native · Return from Darkness")
                        .with_inner_size(crate::window::GAME_WINDOW_SIZE)
                        .with_fullscreen(
                            settings.fullscreen.then_some(Fullscreen::Borderless(None)),
                        ),
                )
                .map_err(|e| e.to_string())?,
        );
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            #[cfg(target_os = "android")]
            backends: crate::android::graphics_backend(),
            ..Default::default()
        });
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| e.to_string())?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .ok_or("No graphics adapter")?;
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("No surface configuration")?;
        if let Some(format) = surface
            .get_capabilities(&adapter)
            .formats
            .into_iter()
            .find(|f| !f.is_srgb())
        {
            config.format = format;
        }
        let gpu = Drawing::new(&adapter, config.format).await?;
        config.present_mode = present_mode(settings.vsync);
        surface.configure(&gpu.device, &config);
        let context = egui::Context::default();
        crate::fonts::install(&context);
        let state = egui_winit::State::new(
            context.clone(),
            egui::ViewportId::ROOT,
            window.as_ref(),
            Some(window.scale_factor() as f32),
            window.theme(),
            None,
        );
        let overlay = egui_wgpu::Renderer::new(&gpu.device, config.format, None, 1, false);
        Ok(Self {
            window,
            adapter: adapter.get_info(),
            surface,
            config,
            gpu,
            context,
            state,
            overlay,
        })
    }

    pub(super) fn touch(&self, session: &mut Session, t: &winit::event::Touch) -> bool {
        use crate::touch::Action;
        let point =
            egui::pos2(t.location.x as f32, t.location.y as f32) / self.context.pixels_per_point();
        let (handled, action) = session.touch.event(t.id, t.phase, point);
        session.controls.touch(session.touch.sample());
        if let Some(action) = action {
            let key = match action {
                Action::Settings => KeyCode::F1,
                Action::Pause => KeyCode::F3,
                Action::QuickMenu => KeyCode::F6,
                Action::Back => KeyCode::Escape,
                Action::Recenter => {
                    session.edit(settings::overlay::Edit::Change(
                        settings::menu::Item::RecenterOrbit,
                        1,
                    ));
                    return true;
                }
            };
            session.keyboard(key, true, false);
            session.keyboard(key, false, false);
        }
        handled
    }

    pub fn draw(&mut self, session: &mut Session, time: &mut CpuFrame) -> Result<()> {
        if session.benchmarks.running() {
            session.benchmarks.start(
                &session.settings,
                &self.gpu.device,
                &self.gpu.samples,
                &self.adapter,
                [self.config.width, self.config.height],
                self.config.format,
            );
            session.advance_benchmark(time);
            if session
                .benchmarks
                .ui
                .run
                .as_ref()
                .is_some_and(|run| run.frame == 1)
            {
                session.reset_drawing = true;
            }
        } else if session.panel.open && !session.benchmarks.active() {
            super::inspection::behavior(&session.game, &mut session.debug);
        }
        let start = Instant::now();
        if std::mem::take(&mut session.reset_drawing) {
            self.gpu.reset();
        }
        let win = &self.window;
        let fullscreen = session.settings.fullscreen;
        if win.fullscreen().is_some() != fullscreen {
            win.set_fullscreen(fullscreen.then_some(Fullscreen::Borderless(None)));
        }
        let size = win.inner_size();
        if size.width == 0 || size.height == 0 {
            return Ok(());
        }
        let mode = present_mode(session.settings.vsync && !session.benchmarks.running());
        if self.config.width != size.width
            || self.config.height != size.height
            || self.config.present_mode != mode
        {
            self.config.width = size.width;
            self.config.height = size.height;
            self.config.present_mode = mode;
            self.surface.configure(&self.gpu.device, &self.config);
        }
        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(wgpu::SurfaceError::Outdated | wgpu::SurfaceError::Lost) => {
                self.surface.configure(&self.gpu.device, &self.config);
                return Ok(());
            }
            Err(wgpu::SurfaceError::Timeout) => return Ok(()),
            Err(error) => return Err(error.to_string()),
        };
        time.draw.wait += ms(start);
        let size = [size.width, size.height];
        let start = Instant::now();
        let (game, environment, settings, debug, camera) =
            match (&session.benchmarks.scene, &session.benchmarks.ui.run) {
                (Some(scene), Some(run)) => (
                    &scene.game,
                    &scene.environment,
                    &run.settings,
                    &scene.debug,
                    scene.camera(run),
                ),
                _ => (
                    &session.game,
                    &session.environment,
                    &session.settings,
                    &session.debug,
                    session.camera_matrix(),
                ),
            };
        self.gpu
            .renderer
            .set_artwork(session.artwork.active(settings));
        self.gpu
            .renderer
            .set_imported_artwork(session.artwork.bodies(settings, &session.cast));
        self.gpu.player_view = session.network_view();
        self.gpu
            .draw(game, &frame.texture, environment, settings, debug, camera)?;
        time.draw.submit += ms(start);
        let start = Instant::now();
        let input = self.state.take_egui_input(win);
        #[cfg(target_os = "android")]
        let (input, edited) = crate::android::text_input(&self.context, input);
        let output = self.context.run(input, |ctx| {
            if session.settings.rfd_subtitles != tenchu_assets::darkness::events::Subtitles::Off
                && session.game.state().flags & 0x80000000 == 0
                && let Some(caption) = session.game.extra_tenchu2_caption()
            {
                let [x, y, width, height] =
                    viewport(size, widescreen(&session.game, &session.settings));
                let scale = ctx.pixels_per_point();
                let rect = egui::Rect::from_min_size(
                    egui::pos2(x, y) / scale,
                    egui::vec2(width, height) / scale,
                );
                crate::fonts::paint(
                    ctx,
                    rect,
                    &[crate::fonts::Text {
                        position: egui::pos2(0., 90.),
                        text: caption.to_owned(),
                        color: egui::Color32::WHITE,
                        size: 14.,
                        width: 300.,
                        align: crate::fonts::Align::Center,
                    }],
                );
            }
            session.wave_hud(ctx);
            session.fighter_picker(ctx);
            if session.multiplayer.active() {
                session.network_hud(ctx);
                if let Some(event) = session
                    .multiplayer
                    .show(ctx, || self.state.clipboard_text())
                {
                    session.room_action(event);
                }
            } else {
                session.show(ctx);
            }
            session.show_touch(ctx);
        });
        #[cfg(target_os = "android")]
        let output = crate::android::text_output(&self.context, output, edited);
        if std::mem::take(&mut session.reports.requested) {
            let renderer = crate::diagnostics::display(
                &self.adapter,
                win,
                &self.config,
                self.gpu.resolution(
                    viewport(size, widescreen(&session.game, &session.settings)),
                    &session.settings,
                ),
                &self.gpu.samples,
            );
            session.save_diagnostics(renderer);
        }
        self.state
            .handle_platform_output(win, output.platform_output);
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: size,
            pixels_per_point: output.pixels_per_point,
        };
        let jobs = self
            .context
            .tessellate(output.shapes, output.pixels_per_point);
        let gpu = &mut self.gpu;
        for (id, delta) in &output.textures_delta.set {
            self.overlay
                .update_texture(&gpu.device, &gpu.queue, *id, delta);
        }
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        let buffers =
            self.overlay
                .update_buffers(&gpu.device, &gpu.queue, &mut encoder, &jobs, &screen);
        let paint = |encoder: &mut wgpu::CommandEncoder, texture: &wgpu::Texture| {
            let target = texture.create_view(&Default::default());
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("RFD tools"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            self.overlay
                .render(&mut pass.forget_lifetime(), &jobs, &screen);
        };
        paint(&mut encoder, &frame.texture);
        let screenshot = std::mem::take(&mut session.screenshot).then(|| gpu.texture(size));
        if let Some(image) = &screenshot {
            gpu.draw(
                &session.game,
                image,
                &session.environment,
                &session.settings,
                &session.debug,
                session.camera_matrix(),
            )?;
            paint(&mut encoder, image);
        }
        gpu.queue
            .submit(buffers.into_iter().chain([encoder.finish()]));
        for id in &output.textures_delta.free {
            self.overlay.free_texture(id);
        }
        time.overlay += ms(start);
        let start = Instant::now();
        // The swapchain paces the active window. A Wayland frame callback
        // adds another wait and can halve the rate even below the GPU budget.
        // Keep callbacks for inactive windows so hidden surfaces can sleep.
        if !win.has_focus() {
            win.pre_present_notify();
        }
        frame.present();
        #[cfg(target_os = "android")]
        crate::android::first_frame();
        time.draw.wait += ms(start);
        if let Some(run) = &mut session.benchmarks.ui.run {
            run.record(*time, None);
        }
        if let Some(image) = screenshot {
            let result =
                crate::capture::screenshot_path(&format!("rfd-{}", session.game.state().total))
                    .and_then(|path| {
                        crate::capture::read_image(&gpu.device, &gpu.queue, &image, &path)?;
                        Ok(format!("Saved {}", path.display()))
                    });
            session.notice(result.unwrap_or_else(|e| e));
        }
        Ok(())
    }
}

fn present_mode(vsync: bool) -> wgpu::PresentMode {
    if vsync {
        wgpu::PresentMode::AutoVsync
    } else {
        wgpu::PresentMode::AutoNoVsync
    }
}

#[cfg(test)]
mod tests {
    mod effects;
    mod fire;
    mod imports;
    mod network;
    mod patrols;
    mod scenery;
    use super::*;
    use crate::settings::presets::{MODERN_HIGH, MODERN_ULTRA};
    use tenchu_rfd::fixtures;

    #[test]
    fn aspect_ratio_survives_graphics_presets_and_a_restart() {
        use crate::settings::{
            menu::{Item, Page, rows_for},
            runtime::Runtime,
        };
        let mut settings = Settings::default();
        let rows = rows_for(
            Runtime::Darkness,
            Page::Graphics,
            &settings,
            &Debug::default(),
            false,
        );
        let row = rows
            .iter()
            .find(|row| matches!(row.item, Item::RfdWidescreen))
            .unwrap();
        assert_eq!(row.value, "4:3");
        assert!(Runtime::Darkness.unavailable(row.item).is_none());
        assert!(row.item.change_setting(&mut settings, 1));
        settings.graphics.set_preset(MODERN_ULTRA);
        let restored: Settings =
            serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
        assert!(restored.rfd_widescreen);
        assert_eq!(
            viewport([2400, 1080], restored.rfd_widescreen),
            [240., 0., 1920., 1080.]
        );
        assert_eq!(
            viewport([1024, 768], restored.rfd_widescreen),
            [0., 96., 1024., 576.]
        );
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn benchmarks_leave_a_live_mission_and_rewind_alone() -> Result<()> {
        use crate::{settings::overlay::Edit, window::benchmark::Options};
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut session =
            Session::new(path.clone(), crate::source::open_disc(&path)?, false, true)?;
        session.settings = Settings::default();
        session.settings.rewind_seconds = 5;
        session.reset_game(false);
        let mission = tenchu_rfd::campaign::Mission::default();
        session.game.start_mission(mission)?;
        fixtures::wait_for_mission(&mut session.game, mission)?;
        session.record_state();
        let original = *session.game.state();
        let bytes = session.debug.rewind_bytes;
        assert!(bytes > 0);
        session.toggle();
        session.edit(Edit::Benchmark);
        assert!(session.benchmarks.ui.open);
        let adapter =
            pollster::block_on(wgpu::Instance::default().request_adapter(&Default::default()))
                .ok_or("No graphics adapter")?;
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let mut gpu = pollster::block_on(Drawing::new(&adapter, format))?;
        let size = [640, 480];
        let image = gpu.texture(size);
        session.benchmarks.ui.pending = Some(Options {
            seconds: 2,
            ..Default::default()
        });
        session.benchmarks.start(
            &session.settings,
            &gpu.device,
            &gpu.samples,
            &adapter.get_info(),
            size,
            format,
        );
        let mut stages = Vec::new();
        while session.benchmarks.running() {
            session.update(Instant::now(), &mut Default::default())?;
            let mut timing = CpuFrame::default();
            session.advance_benchmark(&mut timing);
            let Some(run) = &mut session.benchmarks.ui.run else {
                break;
            };
            let scene = session.benchmarks.scene.as_ref().unwrap();
            if run.frame == 1 {
                gpu.reset();
                stages.push(scene.game.state().stage);
            }
            let camera = scene.camera(run).ok_or("Invalid camera")?;
            assert!(camera.is_finite());
            let start = Instant::now();
            gpu.draw(
                &scene.game,
                &image,
                &scene.environment,
                &run.settings,
                &scene.debug,
                Some(camera),
            )?;
            timing.draw.submit = ms(start);
            run.record(timing, None);
        }
        let report = serde_json::to_value(session.benchmarks.ui.report.as_ref().unwrap()).unwrap();
        assert!(report["cancelled"].is_null(), "{report}");
        assert_eq!(stages, [3, 1, 4, 7]);
        assert_eq!(report["scenes"].as_array().unwrap().len(), 4);
        assert_eq!(report["scenes"][0]["frame"]["samples"], 60);
        session.keyboard(KeyCode::Escape, true, false);
        assert!(!session.benchmarks.active());
        assert!(session.panel.open);
        assert_eq!(&original, session.game.state());
        assert_eq!(session.debug.rewind_bytes, bytes);
        Ok(())
    }

    fn drawing_on(backends: wgpu::Backends) -> Result<Drawing> {
        pollster::block_on(async {
            let adapter = wgpu::Instance::new(&wgpu::InstanceDescriptor {
                backends,
                ..Default::default()
            })
            .request_adapter(&Default::default())
            .await
            .ok_or("No graphics adapter")?;
            Drawing::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
        })
    }

    fn drawing() -> Result<Drawing> {
        drawing_on(wgpu::Backends::all())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc, OpenGL and a primary graphics backend"]
    fn opengl_renders_a_mission_without_compute_support() -> Result<()> {
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::enter_mission(&mut game, Default::default())?;
        let render = |gpu: &mut Drawing, settings: &Settings| {
            let image = gpu.texture([640, 480]);
            gpu.draw(
                &game,
                &image,
                &Default::default(),
                settings,
                &Debug::default(),
                None,
            )?;
            crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
        };
        let original = Settings::default();
        let reference = render(&mut drawing_on(wgpu::Backends::PRIMARY)?, &original)?;
        let mut gpu = drawing_on(wgpu::Backends::GL)?;
        let pixels = render(&mut gpu, &original)?;
        let changed = pixels
            .chunks_exact(4)
            .zip(reference.chunks_exact(4))
            .filter(|(a, b)| (0..3).any(|i| a[i].abs_diff(b[i]) > 8))
            .count();
        assert!(
            changed < 640 * 480 / 100,
            "{changed} differing pixels in Echigoya"
        );
        let mut modern = original;
        modern.set_visual_preset(crate::settings::presets::MODERN_LOW);
        let scene = render(&mut gpu, &modern)?;
        assert!(scene.chunks_exact(4).any(|pixel| pixel[..3] != scene[..3]));
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn modern_gunfire_follows_tesshus_shot() -> Result<()> {
        use crate::settings::{menu::Item, runtime::Runtime};
        use glam::Vec3;
        use tenchu_rfd::{
            EQUIPMENT, Gunfire, Pad,
            campaign::{Hero, Mission},
        };
        assert_eq!(Runtime::Darkness.unavailable(Item::Gunfire), None);
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::enter_mission(
            &mut game,
            Mission {
                hero: Hero::Tesshu,
                stage: 3,
                layout: 0,
                difficulty: 1,
            },
        )?;
        let mut counts = [Some(0); EQUIPMENT.len()];
        counts[EQUIPMENT.iter().position(|(id, _)| *id == 26).unwrap()] = Some(3);
        game.set_inventory(0, &counts)?;
        let original = Settings::default();
        let mut modern = original.clone();
        modern.graphics.effects.gunfire = true;
        let mut retro = modern.clone();
        retro.retro = true;
        let mut env = weather::Environment::default();
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let mut events = Vec::new();
        for tick in 0..=208 {
            let buttons = match tick {
                0 => Pad::RIGHT,
                36 => Pad::Y,
                _ => 0,
            };
            game.tick([
                Some(Pad {
                    buttons,
                    ..Pad::default()
                }),
                None,
                None,
                None,
            ])?;
            env.impacts
                .advance(&game, &modern.graphics, Default::default());
            for fire in game.gunfire() {
                match *fire {
                    Gunfire::Muzzle {
                        position,
                        direction,
                    } => {
                        assert!(direction.is_normalized());
                        assert!(
                            position.distance(Vec3::from_array(game.state().players[0].position))
                                < 150.
                        );
                        events.push((tick, true));
                    }
                    Gunfire::Impact { body, .. } => {
                        assert!(!body);
                        events.push((tick, false));
                    }
                    Gunfire::Spark { .. } => {}
                }
            }
            if !matches!(tick, 92 | 93 | 96 | 103 | 111 | 115 | 160 | 208) {
                continue;
            }
            let before = *game.state();
            let camera = inspection::projection(
                &game,
                crate::debug::camera::Camera {
                    position: if matches!(tick, 111 | 115) {
                        Vec3::new(1362., -551., -8917.)
                    } else {
                        Vec3::new(980., -599., -8030.)
                    },
                    yaw: if matches!(tick, 111 | 115) { 0. } else { 0.22 },
                    pitch: if matches!(tick, 111 | 115) {
                        -0.42
                    } else {
                        -0.25
                    },
                    fov: 57.,
                },
            );
            let mut draw = |name: &str,
                            settings: &Settings,
                            environment: &weather::Environment|
             -> Result<Vec<u8>> {
                gpu.draw(
                    &game,
                    &image,
                    environment,
                    settings,
                    &Debug::default(),
                    camera,
                )?;
                if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                    let file = PathBuf::from(dir).join(format!("rfd-gun-{tick}-{name}.png"));
                    crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
                }
                crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
            };
            let base = draw("original", &original, &env)?;
            let changed = draw("modern", &modern, &env)?;
            let lights = env.impacts.lights(&modern.graphics.effects);
            assert_eq!(!lights.is_empty(), matches!(tick, 93 | 96));
            if matches!(tick, 92 | 208) {
                assert!(base == changed);
            } else {
                let blank = weather::Environment::default();
                let empty = draw("suppressed", &modern, &blank)?;
                assert!(base != changed, "tick {tick} original");
                // Modern smoke has expired at 160. The Xbox smoke task
                // keeps drawing until its own 110 ticks elapse.
                assert_eq!(changed == empty, tick == 160, "tick {tick} modern");
                assert!(base == draw("retro", &retro, &env)?);
                env.impacts
                    .advance(&game, &modern.graphics, Default::default());
                assert!(changed == draw("paused", &modern, &env)?);
                if tick == 93 {
                    let mut lit = modern.clone();
                    lit.graphics.lighting.enabled = true;
                    assert!(draw("lit", &lit, &env)? != draw("lit-base", &lit, &blank)?);
                }
            }
            assert_eq!(game.state(), &before);
        }
        assert_eq!(events, [(93, true), (99, false), (111, false)]);
        assert_eq!(game.state().players[0].items[26], 2);
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn secondary_motion_preserves_original_skinning() -> Result<()> {
        use crate::settings::{menu::Item, runtime::Runtime};
        use glam::Vec3;
        use tenchu_rfd::{
            Pad,
            campaign::{Hero, Mission},
        };
        for item in [
            Item::HairMotion,
            Item::EquipmentMotion,
            Item::ClothMotion,
            Item::MotionWind,
            Item::MotionResponse,
            Item::MotionStrength,
            Item::BodyMotion,
        ] {
            assert_eq!(Runtime::Darkness.unavailable(item), None);
        }
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        for hero in Hero::ALL {
            let mut game = Game::open(
                crate::source::open_disc(&path)?,
                None,
                Box::new(fixtures::EndMovies),
            )?;
            fixtures::enter_mission(
                &mut game,
                Mission {
                    hero,
                    stage: 3,
                    layout: 0,
                    difficulty: 1,
                },
            )?;
            let mut gpu = drawing()?;
            let image = gpu.texture([640, 480]);
            let original = Settings {
                show_hud: false,
                ..Default::default()
            };
            let custom = motion::Rules::new(
                serde_json::from_value(serde_json::json!({
                    "rfd/m_02/21":[{
                        "kind":"body", "materials":["Main"],"axis":[0,1,0],
                        "start":1150,"end":1400,"anchor":[0,1300,96],"limit":6,
                        "region":{"center":[0,1300,96],"radii":[130,120,60]}
                    }]
                }))
                .unwrap(),
            )?;
            let mut variants: Vec<_> = [
                "body",
                "disc-body",
                "hair",
                "cloth",
                "equipment",
                "all",
                "breeze",
                "response",
                "strength",
                "off",
            ]
            .into_iter()
            .map(|name| {
                let mut variant = original.clone();
                let all = !matches!(name, "body" | "disc-body" | "hair" | "cloth" | "equipment");
                let m = &mut variant.graphics.motion;
                m.body = matches!(name, "body" | "disc-body");
                m.hair = all || name == "hair";
                m.cloth = all || name == "cloth";
                m.equipment = all || name == "equipment";
                if name == "breeze" {
                    m.wind = 100;
                }
                if name == "response" {
                    m.response = 100;
                }
                if name == "strength" {
                    m.strength = 50;
                }
                if name == "off" {
                    m.strength = 0;
                }
                (name, variant, weather::Environment::default())
            })
            .collect();
            for tick in 0..74 {
                game.tick([
                    Some(Pad {
                        left: if (5..62).contains(&tick) {
                            [0, 26500]
                        } else {
                            [0, 0]
                        },
                        ..Default::default()
                    }),
                    None,
                    None,
                    None,
                ])?;
                for (name, s, env) in &mut variants {
                    env.motion.advance(
                        &game,
                        &s.graphics.motion,
                        (*name == "body").then_some(&custom),
                    );
                }
            }
            let before = *game.state();
            let player = before.players[0];
            let yaw = player.heading
                + std::f32::consts::PI
                + if hero == Hero::Tesshu { 0.37 } else { -1.35 };
            let camera = inspection::projection(
                &game,
                crate::debug::camera::Camera {
                    position: Vec3::from_array(player.position)
                        - Vec3::new(yaw.sin() * 158., 123., yaw.cos() * 158.),
                    yaw,
                    pitch: -0.04,
                    fov: 48.,
                },
            );
            let mut draw =
                |name: &str, s: &Settings, env: &weather::Environment| -> Result<Vec<u8>> {
                    gpu.draw(&game, &image, env, s, &Debug::default(), camera)?;
                    if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                        crate::capture::read_image(
                            &gpu.device,
                            &gpu.queue,
                            &image,
                            &PathBuf::from(dir).join(format!("rfd-motion-{hero:?}-{name}.png")),
                        )?;
                    }
                    crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
                };
            let blank = weather::Environment::default();
            let base = draw("original", &original, &blank)?;
            let mut combined = Vec::new();
            for (name, settings, env) in &mut variants {
                let pixels = draw(name, settings, env)?;
                let moving = !matches!(*name, "off" | "disc-body")
                    && (*name != "body" || hero == Hero::Ayame)
                    && !(hero == Hero::Tesshu && matches!(*name, "hair" | "equipment"));
                assert_eq!(pixels != base, moving, "{hero:?} {name}");
                if *name == "breeze" {
                    assert!(pixels != draw("breeze-base", settings, &blank)?);
                }
                if *name == "all" {
                    combined = pixels.clone();
                    env.motion.advance(&game, &settings.graphics.motion, None);
                    assert!(draw("paused", settings, env)? == combined);
                    let mut retro = settings.clone();
                    retro.retro = true;
                    assert!(draw("retro", &retro, env)? == base);
                    let mut lit = settings.clone();
                    lit.graphics.models.heroes = true;
                    lit.graphics.lighting.enabled = true;
                    lit.graphics.lighting.shadows = false;
                    assert!(draw("lit", &lit, env)? != draw("lit-base", &lit, &blank)?);
                } else if matches!(*name, "strength" | "response") {
                    assert!(pixels != combined);
                }
            }
            assert!(draw("restored", &original, &blank)? == base);
            assert_eq!(game.state(), &before);
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn character_refinement_preserves_the_animation_and_original_draws() -> Result<()> {
        use crate::settings::{menu::Item, runtime::Runtime};
        use glam::Vec3;
        use tenchu_rfd::Pad;
        for item in [
            Item::HeroModels,
            Item::CharacterRefinement,
            Item::SmoothModels,
            Item::ModelDetail,
        ] {
            assert_eq!(Runtime::Darkness.unavailable(item), None);
        }
        let mut game = guard_scene(100.)?;
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let original = Settings {
            show_hud: false,
            ..Default::default()
        };
        let mut surfaces = original.clone();
        surfaces.graphics.models.characters = 1;
        let mut fine = surfaces.clone();
        fine.graphics.models.characters = 2;
        let mut hero = original.clone();
        hero.graphics.models.heroes = true;
        let mut smooth = original.clone();
        smooth.graphics.smooth_models = true;
        let mut curved = original.clone();
        curved.graphics.model_detail = 2;
        let mut retro = hero.clone();
        retro.retro = true;
        let mut lit = original.clone();
        lit.graphics.lighting.enabled = true;
        lit.graphics.lighting.shadows = false;
        let mut detailed = lit.clone();
        detailed.graphics.models.heroes = true;
        for tick in 0..=104 {
            game.tick([
                Some(Pad {
                    buttons: if tick % 20 == 4 { Pad::X } else { 0 },
                    ..Default::default()
                }),
                None,
                None,
                None,
            ])?;
            if tick < 60 {
                continue;
            }
            let before = *game.state();
            let player = before.players[0];
            let yaw = player.heading + std::f32::consts::PI + 0.48;
            let distance = if tick < 80 { 162. } else { 210. };
            let mut eye = Vec3::from_array(player.position)
                - Vec3::new(yaw.sin() * distance, 126., yaw.cos() * distance);
            if tick >= 80 {
                eye -= Vec3::new(yaw.cos(), 0., -yaw.sin()) * 52.;
            }
            let camera = inspection::projection(
                &game,
                crate::debug::camera::Camera {
                    position: eye,
                    yaw,
                    pitch: -0.1,
                    fov: 48.,
                },
            );
            // Keep the Xbox capture history current through the attack.
            if !matches!(tick, 64 | 104) {
                gpu.draw(
                    &game,
                    &image,
                    &Default::default(),
                    &original,
                    &Debug::default(),
                    camera,
                )?;
                continue;
            }
            let mut draw = |name: &str, settings: &Settings| -> Result<Vec<u8>> {
                gpu.draw(
                    &game,
                    &image,
                    &Default::default(),
                    settings,
                    &Debug::default(),
                    camera,
                )?;
                if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                    crate::capture::read_image(
                        &gpu.device,
                        &gpu.queue,
                        &image,
                        &PathBuf::from(dir).join(format!("rfd-model-{tick}-{name}.png")),
                    )?;
                }
                crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
            };
            let baseline = draw("original", &original)?;
            let high = draw("hero", &hero)?;
            assert!(high != baseline);
            assert!(draw("paused", &hero)? == high);
            assert!(draw("retro", &retro)? == baseline);
            assert!(draw("smooth", &smooth)? != baseline);
            assert!(draw("rounded", &curved)? != baseline);
            let refined = draw("refined", &surfaces)?;
            assert!(refined != baseline);
            assert!(draw("fine", &fine)? != refined);
            assert!(draw("lit", &lit)? != draw("lit-hero", &detailed)?);
            assert!(draw("restored", &original)? == baseline);
            assert_eq!(game.state().total, before.total);
            assert_eq!(game.state().players[0].frame, player.frame);
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn detailed_rope_follows_the_grappling_hook() -> Result<()> {
        use crate::settings::{menu::Item, runtime::Runtime};
        use glam::Vec3;
        use tenchu_rfd::{
            Command, EffectLayer, Pad,
            campaign::{Hero, Mission},
        };
        assert_eq!(Runtime::Darkness.unavailable(Item::GrappleDetail), None);
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::enter_mission(
            &mut game,
            Mission {
                hero: Hero::Rikimaru,
                stage: 9,
                layout: 0,
                difficulty: 1,
            },
        )?;
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let original = Settings {
            show_hud: false,
            ..Default::default()
        };
        let mut detail = original.clone();
        detail.graphics.models.grapple = true;
        let mut retro = detail.clone();
        retro.retro = true;
        let mut lit = original.clone();
        lit.graphics.lighting.enabled = true;
        lit.graphics.lighting.shadows = false;
        let mut lit_detail = lit.clone();
        lit_detail.graphics.models.grapple = true;
        for tick in 0..=162 {
            game.tick([
                Some(Pad {
                    buttons: if (32..98).contains(&tick) { Pad::Y } else { 0 },
                    ..Default::default()
                }),
                None,
                None,
                None,
            ])?;
            if tick < 106 {
                continue;
            }
            let before = *game.state();
            let (target, yaw, distance) = match tick {
                106..=120 => (Vec3::new(15824., -180., -9116.), 2.2f32, 65.),
                121..=135 => (Vec3::new(15760., -220., -9206.), 2.2, 500.),
                _ => (Vec3::new(15716., -240., -9260.), -0.94, 330.),
            };
            let eye = target - Vec3::new(yaw.sin(), 0., yaw.cos()) * distance;
            let camera = inspection::projection(
                &game,
                crate::debug::camera::Camera {
                    position: eye,
                    yaw,
                    pitch: 0.,
                    fov: 48.,
                },
            );
            // Keep the Xbox capture history current through the cast.
            if !matches!(tick, 120 | 135 | 162) {
                gpu.draw(
                    &game,
                    &image,
                    &Default::default(),
                    &original,
                    &Debug::default(),
                    camera,
                )?;
                continue;
            }
            let mut draw = |name: &str, settings: &Settings| -> Result<Vec<u8>> {
                gpu.draw(
                    &game,
                    &image,
                    &Default::default(),
                    settings,
                    &Debug::default(),
                    camera,
                )?;
                if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                    crate::capture::read_image(
                        &gpu.device,
                        &gpu.queue,
                        &image,
                        &PathBuf::from(dir).join(format!("rfd-braid-{tick}-{name}.png")),
                    )?;
                }
                crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
            };
            let baseline = draw("original", &original)?;
            for layer in [EffectLayer::Rope, EffectLayer::GrappleHook] {
                assert!(
                    game.frame()
                        .commands
                        .iter()
                        .any(|cmd| matches!(cmd,Command::Draw(d) if d.layer==layer))
                );
            }
            let high = draw("detailed", &detail)?;
            assert!(high != baseline);
            assert!(draw("paused", &detail)? == high);
            assert!(draw("retro", &retro)? == baseline);
            assert!(draw("lit", &lit)? != draw("lit-detail", &lit_detail)?);
            assert!(draw("restored", &original)? == baseline);
            assert_eq!(game.state().total, before.total);
            assert_eq!(game.state().players[0].frame, before.players[0].frame);
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn distant_doors_follow_the_free_camera_and_retro_on_a_paused_tick() -> Result<()> {
        use crate::settings::{menu::Item, runtime::Runtime};
        use tenchu_rfd::campaign::{Hero, Mission};
        assert_eq!(Runtime::Darkness.unavailable(Item::DistantDoors), None);
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::enter_mission(
            &mut game,
            Mission {
                hero: Hero::Rikimaru,
                stage: 3,
                layout: 0,
                difficulty: 1,
            },
        )?;
        for _ in 0..6 {
            game.tick([Some(tenchu_rfd::Pad::default()), None, None, None])?;
        }
        let camera = inspection::projection(
            &game,
            crate::debug::camera::Camera {
                position: glam::Vec3::new(15425., -584., -2902.),
                yaw: std::f32::consts::FRAC_PI_2,
                pitch: 0.,
                fov: 57.,
            },
        );
        let unloaded = inspection::projection(
            &game,
            crate::debug::camera::Camera {
                position: glam::Vec3::new(16150., -680., -5250.),
                yaw: 0.,
                pitch: 0.,
                fov: 57.,
            },
        );
        let tick = game.state().total;
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let mut draw = |camera, name: &str, enabled: bool, retro: bool| -> Result<Vec<u8>> {
            let mut settings = Settings {
                show_hud: false,
                retro,
                ..Default::default()
            };
            settings.graphics.distant_doors = enabled;
            gpu.draw(
                &game,
                &image,
                &Default::default(),
                &settings,
                &Debug::default(),
                camera,
            )?;
            if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                crate::capture::read_image(
                    &gpu.device,
                    &gpu.queue,
                    &image,
                    &PathBuf::from(dir).join(format!("rfd-doors-{name}.png")),
                )?;
            }
            crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
        };
        let off = draw(camera, "off", false, false)?;
        let on = draw(camera, "on", true, false)?;
        assert!(on != off);
        assert!(draw(camera, "retro", true, true)? == off);
        assert!(draw(camera, "restored", true, false)? == on);
        assert!(draw(camera, "off-again", false, false)? == off);
        let empty = draw(unloaded, "unloaded", false, false)?;
        let distant = draw(unloaded, "unloaded-on", true, false)?;
        // The house on the left still has a doorway. The right half
        // looks at registered panels whose room has not been drawn.
        for (off, on) in empty
            .chunks_exact(640 * 4)
            .zip(distant.chunks_exact(640 * 4))
        {
            assert!(off[320 * 4..] == on[320 * 4..]);
        }
        assert_eq!(game.state().total, tick);
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn sharp_text_preserves_the_frame_behind_subtitles_and_digits() -> Result<()> {
        use crate::settings::{menu::Item, runtime::Runtime};
        use tenchu_rfd::{Command, EffectLayer, Pad, campaign::Mission};
        assert_eq!(Runtime::Darkness.unavailable(Item::SharpText), None);
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        game.advance_to_title()?;
        let mission = Mission {
            stage: 0,
            ..Default::default()
        };
        game.start_mission(mission)?;
        for _ in 0..1741 {
            game.tick([Some(Pad::default()), None, None, None])?;
        }
        let mut gpu = drawing()?;
        for (name, slot) in [("subtitle", 12), ("hud", 3)] {
            if slot == 3 {
                fixtures::wait_for_mission(&mut game, mission)?;
            }
            let tick = game.state().total;
            let mut covered = vec![false; 1280 * 960];
            let mut found = false;
            for command in &game.frame().commands {
                let Command::Draw(d) = command else { continue };
                if d.layer != EffectLayer::Glyph {
                    continue;
                }
                found |= d.queue_slot == Some(slot);
                let mut points = d.streams[0]
                    .chunks_exact(d.strides[0] as usize)
                    .map(|v| bytemuck::pod_read_unaligned::<[f32; 2]>(&v[..8]));
                let [x0, y0] = points.next().unwrap();
                let [x1, y1] = points.next_back().unwrap();
                for y in (2. * y0 - 2.) as usize..((2. * y1 + 2.) as usize).min(960) {
                    for x in (2. * x0 - 2.) as usize..((2. * x1 + 2.) as usize).min(1280) {
                        covered[y * 1280 + x] = true;
                    }
                }
            }
            assert!(found, "no {name} glyphs");
            let image = gpu.texture([1280, 960]);
            let mut draw = |sharp_text, retro, label: &str| -> Result<Vec<u8>> {
                let settings = Settings {
                    sharp_text,
                    retro,
                    ..Default::default()
                };
                gpu.draw(
                    &game,
                    &image,
                    &Default::default(),
                    &settings,
                    &Debug::default(),
                    None,
                )?;
                if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                    let path = PathBuf::from(dir).join(format!("rfd-{name}-{label}.png"));
                    crate::capture::read_image(&gpu.device, &gpu.queue, &image, &path)?;
                }
                crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
            };
            let off = draw(false, false, "off")?;
            let on = draw(true, false, "on")?;
            assert!(off != on, "unchanged {name}");
            for (i, (a, b)) in off.chunks_exact(4).zip(on.chunks_exact(4)).enumerate() {
                assert!(
                    a == b || covered[i],
                    "{name} pixel outside text at {},{}",
                    i % 1280,
                    i / 1280
                );
            }
            assert!(draw(false, false, "again")? == off);
            // F8 also changes resolution, rebuilding the previous frame's
            // world targets. Compare like resolutions for the full frame.
            assert!(draw(true, true, "retro")? == draw(false, true, "retro-off")?);
            let restored = draw(true, false, "restored")?;
            for (i, (a, b)) in on.chunks_exact(4).zip(restored.chunks_exact(4)).enumerate() {
                assert!(
                    !covered[i] || a == b,
                    "changed {name} after F8 at {},{}",
                    i % 1280,
                    i / 1280
                );
            }
            assert_eq!(game.state().total, tick);
        }
        Ok(())
    }

    fn mission_wall() -> Result<(Game, Option<glam::Mat4>)> {
        use tenchu_rfd::campaign::{Hero, Mission};
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::enter_mission(
            &mut game,
            Mission {
                hero: Hero::Rikimaru,
                stage: 9,
                layout: 0,
                difficulty: 1,
            },
        )?;
        let camera = inspection::projection(
            &game,
            crate::debug::camera::Camera {
                position: glam::Vec3::new(15760., -298., -9195.),
                yaw: -2.55,
                pitch: -0.21,
                fov: 57.,
            },
        );
        Ok((game, camera))
    }

    #[test]
    #[ignore = "requires an Xbox disc, the RFD HD pack and a GPU"]
    fn rfd_hd_materials_on_disc_scenery() -> Result<()> {
        use tenchu_rfd::campaign::{Hero, Mission};
        let pack = hd_pack()?;
        for (label, mission) in [
            ("wall", None),
            ("echigoya", Some(Mission::default())),
            (
                "forest",
                Some(Mission {
                    hero: Hero::Ayame,
                    stage: 1,
                    ..Default::default()
                }),
            ),
        ] {
            let (game, camera) = if let Some(mission) = mission {
                (artwork_mission(mission)?, None)
            } else {
                mission_wall()?
            };
            compare_artwork(&pack, &game, label, camera, true)?;
        }
        Ok(())
    }

    fn hd_pack() -> Result<artwork::Textures> {
        let mut pack = artwork::Textures::default();
        let path = crate::visuals::pack::configured_rfd_root().ok_or("Missing RFD artwork pack")?;
        let start = std::time::Instant::now();
        let status = pack.reload(Some(&path))?;
        eprintln!("{status} in {:?}", start.elapsed());
        Ok(pack)
    }

    #[test]
    #[ignore = "requires an Xbox disc, the RFD HD pack and a GPU"]
    fn rfd_hd_health_atlas_preserves_hidden_hud_and_restores_disc() -> Result<()> {
        let pack = hd_pack()?;
        let mut settings = Settings::default();
        settings.graphics.asset_pack = true;
        let original = pack.active(&settings).unwrap();
        let id = "8dc09ce86bfdd42bf88f79745e3f56fc";
        let texture = original
            .textures
            .get(id)
            .ok_or("Missing replacement health atlas")?;
        let hud = std::sync::Arc::new(tenchu_rfd::gpu::Artwork {
            textures: [(id.to_owned(), texture.clone())].into(),
            paintings: Default::default(),
            reconstruction: Default::default(),
            layers: Default::default(),
        });
        let mut game = artwork_mission(Default::default())?;
        for tick in 0..1000 {
            if game.state().mode == 3
                && game.state().mission_time > 120
                && game.state().flags & (1 << 31) == 0
            {
                break;
            }
            game.tick([
                Some(tenchu_rfd::Pad {
                    buttons: if tick % 20 == 0 {
                        tenchu_rfd::Pad::START
                    } else {
                        0
                    },
                    ..Default::default()
                }),
                None,
                None,
                None,
            ])?;
        }
        assert_eq!(game.state().mode, 3);
        assert_eq!(game.state().flags & (1 << 31), 0);
        let mut gpu = drawing_on(wgpu::Backends::VULKAN)?;
        let image = gpu.texture([2560, 1920]);
        let mut draw = |active: bool, visible: bool, label: &str| -> Result<Vec<u8>> {
            settings.show_hud = visible;
            gpu.renderer.set_artwork(active.then_some(&hud));
            gpu.draw(
                &game,
                &image,
                &Default::default(),
                &settings,
                &Debug::default(),
                None,
            )?;
            if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                crate::capture::read_image(
                    &gpu.device,
                    &gpu.queue,
                    &image,
                    &PathBuf::from(dir).join(format!("hud-{label}.png")),
                )?;
            }
            crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
        };
        let disc = draw(false, true, "disc")?;
        let replacement = draw(true, true, "pack")?;
        assert!(disc != replacement);
        assert!(draw(false, true, "restored")? == disc);
        let hidden_disc = draw(false, false, "hidden-disc")?;
        let hidden_pack = draw(true, false, "hidden-pack")?;
        // This atlas also supplies world sparks; the hidden HUD region must
        // remain clear while those world effects retain their replacement.
        assert!(hidden_disc[2560 * 1200 * 4..] == hidden_pack[2560 * 1200 * 4..]);
        Ok(())
    }

    fn artwork_game() -> Result<Game> {
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )
    }

    fn artwork_mission(mission: tenchu_rfd::campaign::Mission) -> Result<Game> {
        let mut game = artwork_game()?;
        fixtures::enter_mission(&mut game, mission)?;
        Ok(game)
    }

    #[test]
    #[ignore = "requires an Xbox disc, RFD HD title painting and a GPU"]
    fn rfd_hd_title_on_disc() -> Result<()> {
        let mut game = artwork_game()?;
        game.advance_to_title()?;
        for _ in 0..60 {
            game.tick([Some(tenchu_rfd::Pad::default()), None, None, None])?;
        }
        compare_artwork(&hd_pack()?, &game, "title", None, true)
    }

    #[test]
    #[ignore = "requires an Xbox disc, the RFD HD pack and a GPU"]
    fn rfd_hd_multiplayer_menu() -> Result<()> {
        let mut game = artwork_game()?;
        game.advance_to_multiplayer()?;
        for _ in 0..60 {
            let pad = Some(tenchu_rfd::Pad::default());
            game.tick([pad, pad, None, None])?;
        }
        let pack = hd_pack()?;
        compare_artwork(&pack, &game, "multiplayer", None, true)?;
        for tick in 0..600 {
            if game.state().mode == 7 {
                break;
            }
            let [a, b] = fixtures::split_pads(game.state(), tick, false);
            game.tick([Some(a), Some(b), None, None])?;
        }
        for tick in 0..240 {
            let mut second = tenchu_rfd::Pad::default();
            if tick == 180 {
                assert_eq!(game.state().mode, 7);
                compare_artwork(&pack, &game, "roster", None, true)?;
                second.buttons = tenchu_rfd::Pad::START;
            }
            game.tick([Some(tenchu_rfd::Pad::default()), Some(second), None, None])?;
        }
        assert_eq!(game.state().mode, 7);
        compare_artwork(&pack, &game, "joined", None, true)
    }

    #[test]
    #[ignore = "requires an Xbox disc, RFD HD character paintings and a GPU"]
    fn rfd_hd_costumes_on_disc() -> Result<()> {
        use tenchu_rfd::campaign::{Hero, Mission};
        let mut pack = hd_pack()?;
        pack.only_paintings();
        for hero in Hero::ALL {
            let game = artwork_mission(Mission {
                hero,
                stage: hero.story()[0],
                ..Default::default()
            })?;
            let player = game.state().players[0];
            let yaw = player.heading - 0.24;
            let camera = inspection::projection(
                &game,
                crate::debug::camera::Camera {
                    position: glam::Vec3::from_array(player.position)
                        - glam::Vec3::new(yaw.sin() * 111., 140., yaw.cos() * 111.),
                    yaw,
                    pitch: -0.04,
                    fov: 46.,
                },
            );
            compare_artwork(&pack, &game, hero.name(), camera, true)?;
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires an Xbox disc, the RFD HD pack and a GPU"]
    fn rfd_hd_all_mission_openings() -> Result<()> {
        use tenchu_rfd::campaign::{Hero, Mission};
        let pack = hd_pack()?;
        for hero in Hero::ALL {
            for stage in hero.stages() {
                let label = format!("{}-{stage}", hero.name());
                let game = artwork_mission(Mission {
                    hero,
                    stage,
                    ..Default::default()
                })?;
                compare_artwork(&pack, &game, &label, None, false)?;
            }
        }
        Ok(())
    }

    fn compare_artwork(
        pack: &artwork::Textures,
        game: &Game,
        label: &str,
        camera: Option<glam::Mat4>,
        check_retro: bool,
    ) -> Result<()> {
        let tick = game.state().total;
        let mut gpu = drawing_on(wgpu::Backends::from_env().unwrap_or_else(wgpu::Backends::all))?;
        let image = gpu.texture([1280, 960]);
        let mut settings = Settings {
            show_hud: false,
            ..Default::default()
        };
        settings.graphics.set_filtering(2);
        settings.graphics.surface_detail = 2;
        settings.graphics.exposure = 150;
        let mut draw = |variant: &str, active, retro| {
            settings.graphics.asset_pack = active;
            settings.retro = retro;
            gpu.renderer.set_artwork(pack.active(&settings));
            gpu.draw(
                game,
                &image,
                &Default::default(),
                &settings,
                &Debug::default(),
                camera,
            )?;
            if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                crate::capture::read_image(
                    &gpu.device,
                    &gpu.queue,
                    &image,
                    &PathBuf::from(dir).join(format!("rfd-material-{label}-{variant}.png")),
                )?;
            }
            crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
        };
        let off = draw("disc", false, false)?;
        let on = draw("hd", true, false)?;
        let changed = on
            .chunks_exact(4)
            .zip(off.chunks_exact(4))
            .filter(|(a, b)| {
                assert_eq!(a[3], b[3]);
                a != b
            })
            .count();
        eprintln!("{label} changed {changed} pixels");
        assert!(
            changed > 1280 * 960 / 100,
            "only {changed} pixels changed in {label}"
        );
        if check_retro {
            assert!(draw("retro", true, true)? == draw("retro-off", false, true)?);
            assert!(draw("restored", true, false)? == on);
        }
        assert!(draw("off", false, false)? == off);
        assert_eq!(game.state().total, tick);
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn rfd_artwork_on_paused_frame() -> Result<()> {
        use crate::settings::{menu::Item, runtime::Runtime};
        use std::{
            collections::{BTreeMap, BTreeSet},
            fs,
        };
        use tenchu_rfd::{Command, EffectLayer};
        for item in [Item::AssetPack, Item::ReloadAssets] {
            assert_eq!(Runtime::Darkness.unavailable(item), None);
        }
        let (game, camera) = mission_wall()?;
        let tick = game.state().total;
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let mut pack = artwork::Textures::default();
        let root = std::env::temp_dir().join(format!("rfd-artwork-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let stage: BTreeSet<_> = game
            .frame()
            .commands
            .iter()
            .filter_map(|cmd| match cmd {
                Command::Draw(d) if d.layer == EffectLayer::OpaqueStage => {
                    Some(d.device.textures[0])
                }
                _ => None,
            })
            .collect();
        let textures: BTreeMap<_, _> = game
            .textures()
            .filter(|(id, _)| stage.contains(id))
            .filter_map(|(_, t)| Some((t.artwork_id()?, "tile.png")))
            .collect();
        assert!(!textures.is_empty());
        let manifest = serde_json::json!({"version":1,"textures":textures});
        fs::write(root.join("pack.json"), manifest.to_string()).unwrap();
        let tile = root.join("tile.png");
        let replace = |rgba: [u8; 4]| {
            let mut png = png::Encoder::new(fs::File::create(&tile).unwrap(), 35, 33);
            png.set_color(png::ColorType::Rgba);
            let pixels: Vec<u8> = (0..35 * 33)
                .flat_map(|i| {
                    if (i % 35 / 5 + i / 35 / 3) % 2 == 0 {
                        rgba
                    } else {
                        [222, 222, 222, 255]
                    }
                })
                .collect();
            png.write_header()
                .unwrap()
                .write_image_data(&pixels)
                .unwrap();
        };
        let original = Settings {
            show_hud: false,
            ..Default::default()
        };
        let mut off = original.clone();
        off.graphics.asset_pack = false;
        let mut retro = original.clone();
        retro.retro = true;
        let mut raised = original.clone();
        raised.graphics.set_filtering(2);
        raised.graphics.surface_detail = 2;
        raised.graphics.surface_strength = 100;
        let mut draw =
            |name: &str, settings: &Settings, pack: &artwork::Textures| -> Result<Vec<u8>> {
                gpu.renderer.set_artwork(pack.active(settings));
                gpu.draw(
                    &game,
                    &image,
                    &Default::default(),
                    settings,
                    &Debug::default(),
                    camera,
                )?;
                if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                    crate::capture::read_image(
                        &gpu.device,
                        &gpu.queue,
                        &image,
                        &PathBuf::from(dir).join(format!("rfd-artwork-{name}.png")),
                    )?;
                }
                crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
            };
        let baseline = draw("original", &original, &pack)?;
        replace([230, 41, 20, 255]);
        pack.reload(Some(&root))?;
        let red = draw("red", &original, &pack)?;
        assert!(red != baseline);
        assert!(draw("paused", &original, &pack)? == red);
        fs::write(&tile, "Invalid PNG").unwrap();
        assert!(pack.reload(Some(&root)).is_err());
        assert!(draw("retained", &original, &pack)? == red);
        replace([10, 75, 250, 255]);
        pack.reload(Some(&root))?;
        let blue = draw("blue", &original, &pack)?;
        assert!(blue != red && blue != baseline);
        assert!(draw("raised", &raised, &pack)? != blue);
        assert!(draw("retro", &retro, &pack)? == baseline);
        assert!(draw("restored", &original, &pack)? == blue);
        assert!(draw("off", &off, &pack)? == baseline);
        assert_eq!(game.state().total, tick);
        fs::remove_dir_all(&root).unwrap();
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn texture_reconstruction_on_paused_frame() -> Result<()> {
        use crate::settings::{menu::Item, runtime::Runtime};
        assert_eq!(Runtime::Darkness.unavailable(Item::Upscale), None);
        let (game, camera) = mission_wall()?;
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let original = Settings {
            show_hud: false,
            ..Default::default()
        };
        let mut twice = original.clone();
        twice.graphics.upscale = 2;
        let mut four = twice.clone();
        four.graphics.upscale = 4;
        let mut retro = four.clone();
        retro.retro = true;
        let mut raised = four.clone();
        raised.graphics.surface_detail = 2;
        raised.graphics.surface_strength = 100;
        let tick = game.state().total;
        let mut draw = |name: &str, settings: &Settings| -> Result<Vec<u8>> {
            gpu.draw(
                &game,
                &image,
                &Default::default(),
                settings,
                &Debug::default(),
                camera,
            )?;
            if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                crate::capture::read_image(
                    &gpu.device,
                    &gpu.queue,
                    &image,
                    &PathBuf::from(dir).join(format!("rfd-reconstruction-{name}.png")),
                )?;
            }
            crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
        };
        let baseline = draw("original", &original)?;
        let two = draw("2x", &twice)?;
        let high = draw("4x", &four)?;
        assert!(two != baseline && high != two);
        assert!(draw("paused", &four)? == high);
        assert!(draw("raised", &raised)? != high);
        assert!(draw("retro", &retro)? == baseline);
        assert!(draw("restored", &original)? == baseline);
        assert_eq!(game.state().total, tick);
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn surface_depth_on_opaque_stage_geometry() -> Result<()> {
        use crate::settings::{menu::Item, runtime::Runtime};
        use glam::Vec3;
        use tenchu_rfd::{Command, EffectLayer, Pad};
        for item in [Item::SurfaceDetail, Item::SurfaceStrength] {
            assert_eq!(Runtime::Darkness.unavailable(item), None);
        }
        use tenchu_rfd::campaign::{Hero, Mission};
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::enter_mission(
            &mut game,
            Mission {
                hero: Hero::Rikimaru,
                stage: 9,
                layout: 0,
                difficulty: 1,
            },
        )?;

        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let original = Settings {
            show_hud: false,
            ..Default::default()
        };
        let mut bump = original.clone();
        bump.graphics.surface_detail = 1;
        bump.graphics.surface_strength = 100;
        let mut deep = bump.clone();
        deep.graphics.surface_detail = 2;
        let mut retro = deep.clone();
        retro.retro = true;
        let mut zero = deep.clone();
        zero.graphics.surface_strength = 0;
        let mut lit = original.clone();
        lit.graphics.lighting.enabled = true;
        lit.graphics.lighting.shadows = false;
        let mut raised = lit.clone();
        raised.graphics.surface_detail = 1;
        raised.graphics.surface_strength = 100;
        let mut plain = deep.clone();
        plain.graphics.textures = false;
        let mut blank = original.clone();
        blank.graphics.textures = false;
        for tick in 0..=135 {
            game.tick([
                Some(Pad {
                    buttons: if (32..98).contains(&tick) { Pad::Y } else { 0 },
                    ..Default::default()
                }),
                None,
                None,
                None,
            ])?;
            if tick < 126 {
                continue;
            }
            let before = *game.state();
            let camera = inspection::projection(
                &game,
                crate::debug::camera::Camera {
                    position: Vec3::new(15760., -298., -9195.),
                    yaw: -2.55,
                    pitch: -0.21,
                    fov: 57.,
                },
            );
            // Keep the Xbox capture history current up to the comparison.
            if tick != 135 {
                gpu.draw(
                    &game,
                    &image,
                    &Default::default(),
                    &original,
                    &Debug::default(),
                    camera,
                )?;
                continue;
            }
            let mut draw = |name: &str, settings: &Settings| -> Result<Vec<u8>> {
                gpu.draw(
                    &game,
                    &image,
                    &Default::default(),
                    settings,
                    &Debug::default(),
                    camera,
                )?;
                if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                    crate::capture::read_image(
                        &gpu.device,
                        &gpu.queue,
                        &image,
                        &PathBuf::from(dir).join(format!("rfd-relief-{tick}-{name}.png")),
                    )?;
                }
                crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
            };
            let baseline = draw("original", &original)?;
            assert!(
                game.frame()
                    .commands
                    .iter()
                    .any(|cmd| matches!(cmd,Command::Draw(d) if d.layer==EffectLayer::OpaqueStage))
            );
            let ridges = draw("bump", &bump)?;
            let displaced = draw("parallax", &deep)?;
            assert!(ridges != baseline);
            assert!(displaced != ridges);
            assert!(draw("paused", &deep)? == displaced);
            assert!(draw("retro", &retro)? == baseline);
            assert!(draw("zero", &zero)? == baseline);
            assert!(draw("untextured", &plain)? == draw("blank", &blank)?);
            assert!(draw("lit", &lit)? != draw("raised", &raised)?);
            assert!(draw("restored", &original)? == baseline);
            assert_eq!(game.state().total, before.total);
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn scatter_follows_feet_and_landings() -> Result<()> {
        use crate::settings::{menu::Item, runtime::Runtime};
        use glam::Vec3;
        use tenchu_rfd::Pad;
        assert_eq!(Runtime::Darkness.unavailable(Item::ContactScatter), None);
        use tenchu_rfd::campaign::{Hero, Mission};
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::enter_mission(
            &mut game,
            Mission {
                hero: Hero::Rikimaru,
                stage: 1,
                layout: 0,
                difficulty: 1,
            },
        )?;

        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let original = Settings {
            show_hud: false,
            ..Default::default()
        };

        let mut scatter = original.clone();
        scatter.graphics.effects.scatter = true;
        let mut retro = scatter.clone();
        retro.retro = true;
        let mut env = weather::Environment::default();
        for tick in 0..=114 {
            game.tick([
                Some(Pad {
                    left: if tick < 50 { [0, 29000] } else { [0, 0] },
                    buttons: if tick == 52 { Pad::A } else { 0 },
                    ..Default::default()
                }),
                None,
                None,
                None,
            ])?;
            let before = *game.state();
            let player = before.players[0];
            env.impacts
                .advance(&game, &scatter.graphics, Default::default());
            let yaw = player.heading + std::f32::consts::PI + 0.7;
            let eye = Vec3::from_array(player.position)
                - Vec3::new(yaw.sin() * 140., 70., yaw.cos() * 140.);
            let camera = inspection::projection(
                &game,
                crate::debug::camera::Camera {
                    position: eye,
                    yaw,
                    pitch: -0.38,
                    fov: 48.,
                },
            );
            if tick == 100 {
                assert_ne!(player.state & 0x200, 0);
            }
            if !matches!(tick, 49 | 114) {
                continue;
            }
            assert_eq!(player.state & 0x200, 0);
            env.impacts
                .advance(&game, &scatter.graphics, Default::default());
            let mut draw = |name: &str, settings: &Settings| -> Result<Vec<u8>> {
                gpu.draw(&game, &image, &env, settings, &Debug::default(), camera)?;
                if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                    crate::capture::read_image(
                        &gpu.device,
                        &gpu.queue,
                        &image,
                        &PathBuf::from(dir).join(format!("rfd-footfall-{tick}-{name}.png")),
                    )?;
                }
                crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
            };
            let baseline = draw("original", &original)?;

            let disturbed = draw("scatter", &scatter)?;
            assert!(disturbed != baseline);
            assert!(draw("paused", &scatter)? == disturbed);
            assert!(draw("retro", &retro)? == baseline);
            assert!(draw("restored", &original)? == baseline);
            assert_eq!(*game.state(), before);
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn petals_and_leaves_follow_stage_branches() -> Result<()> {
        use crate::settings::{menu::Item, runtime::Runtime};
        use glam::Vec3;
        use tenchu_rfd::Pad;
        for item in [Item::FallingLeaves, Item::LeafDensity] {
            assert_eq!(Runtime::Darkness.unavailable(item), None);
        }
        use tenchu_rfd::campaign::{Hero, Mission};
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let original = Settings {
            show_hud: false,
            ..Default::default()
        };

        let mut leaves = original.clone();
        leaves.graphics.effects.leaves = true;
        leaves.graphics.effects.leaf_density = 100;
        let mut retro = leaves.clone();
        retro.retro = true;
        let mut zero = leaves.clone();
        zero.graphics.effects.leaf_density = 0;
        for stage in [3, 6] {
            gpu.reset();
            let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
            let mut game = Game::open(
                crate::source::open_disc(&path)?,
                None,
                Box::new(fixtures::EndMovies),
            )?;
            fixtures::enter_mission(
                &mut game,
                Mission {
                    hero: Hero::Rikimaru,
                    stage,
                    layout: 0,
                    difficulty: 1,
                },
            )?;

            let mut env = weather::Environment::default();
            let mut still = weather::Environment::default();
            for tick in 0..=360 {
                game.tick([Some(Pad::default()), None, None, None])?;
                env.impacts
                    .advance(&game, &leaves.graphics, Default::default());
                still
                    .impacts
                    .advance(&game, &zero.graphics, Default::default());
                if tick != 360 {
                    continue;
                }
                let before = *game.state();
                let camera = inspection::projection(
                    &game,
                    crate::debug::camera::Camera {
                        position: if stage == 3 {
                            Vec3::new(1230., -675., -9610.)
                        } else {
                            Vec3::new(7800., -2650., -9200.)
                        },
                        yaw: if stage == 3 { -0.24 } else { 2.97 },
                        pitch: if stage == 3 { 0.12 } else { 0.2 },
                        fov: 57.,
                    },
                );
                let mut none = Vec::new();
                still
                    .impacts
                    .append(&zero.graphics.effects, camera.unwrap(), &mut none);
                assert!(none.is_empty());
                let mut draw = |name: &str, settings: &Settings| -> Result<Vec<u8>> {
                    gpu.draw(&game, &image, &env, settings, &Debug::default(), camera)?;
                    if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                        crate::capture::read_image(
                            &gpu.device,
                            &gpu.queue,
                            &image,
                            &PathBuf::from(dir)
                                .join(format!("rfd-grove-{stage}-{tick}-{name}.png")),
                        )?;
                    }
                    crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
                };
                let baseline = draw("original", &original)?;

                let enhanced = draw("leaves", &leaves)?;
                assert!(enhanced != baseline);
                assert!(draw("paused", &leaves)? == enhanced);
                assert!(draw("retro", &retro)? == baseline);
                assert!(draw("restored", &original)? == baseline);
                assert_eq!(*game.state(), before);
            }
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn vegetation_keeps_the_underlying_strip() -> Result<()> {
        use crate::settings::{menu::Item, runtime::Runtime};
        use glam::Vec3;
        use tenchu_rfd::Pad;
        for item in [
            Item::MotionWind,
            Item::FoliageDetail,
            Item::VegetationVariation,
        ] {
            assert_eq!(Runtime::Darkness.unavailable(item), None);
        }
        use tenchu_rfd::campaign::{Hero, Mission};
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let original = Settings {
            show_hud: false,
            ..Default::default()
        };

        let options = |detail, variation| {
            let mut out = original.clone();
            out.graphics.models.variation = variation;
            out.graphics.models.foliage = detail;
            out
        };
        let mut retro = options(4, true);
        retro.retro = true;
        for stage in [3, 6] {
            gpu.reset();
            let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
            let mut game = Game::open(
                crate::source::open_disc(&path)?,
                None,
                Box::new(fixtures::EndMovies),
            )?;
            fixtures::enter_mission(
                &mut game,
                Mission {
                    hero: Hero::Rikimaru,
                    stage,
                    layout: 0,
                    difficulty: 1,
                },
            )?;

            let env = weather::Environment::default();
            for _ in 0..30 {
                game.tick([Some(Pad::default()), None, None, None])?;
            }
            let before = *game.state();
            let camera = inspection::projection(
                &game,
                crate::debug::camera::Camera {
                    position: if stage == 3 {
                        Vec3::new(1230., -675., -9610.)
                    } else {
                        Vec3::new(7800., -2650., -9200.)
                    },
                    yaw: if stage == 3 { -0.24 } else { 2.97 },
                    pitch: if stage == 3 { 0.12 } else { 0.2 },
                    fov: 57.,
                },
            );
            let mut draw = |name: &str, settings: &Settings| -> Result<Vec<u8>> {
                gpu.draw(&game, &image, &env, settings, &Debug::default(), camera)?;
                if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                    crate::capture::read_image(
                        &gpu.device,
                        &gpu.queue,
                        &image,
                        &PathBuf::from(dir).join(format!("rfd-plants-{stage}-{name}.png")),
                    )?;
                }
                crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
            };
            let baseline = draw("original", &original)?;

            let mut wind = original.clone();
            wind.graphics.motion.wind = 100;
            let moving = draw("wind", &wind)?;
            assert!(moving != baseline);
            let mut previous = baseline.clone();
            for (name, settings) in [
                ("fuller", options(1, false)),
                ("dense", options(2, false)),
                ("botanical", options(3, false)),
                ("dense-botanical", options(4, false)),
                ("varied", options(0, true)),
                ("ultra", options(4, true)),
            ] {
                let enhanced = draw(name, &settings)?;
                assert!(
                    enhanced != baseline && enhanced != previous,
                    "{stage} {name}"
                );
                previous = enhanced;
            }
            assert!(draw("paused", &options(4, true))? == previous);
            assert!(draw("retro", &retro)? == baseline);
            assert!(draw("paused-wind", &wind)? == moving);
            let mut lit = original.clone();
            lit.graphics.lighting.enabled = true;
            lit.graphics.lighting.directional.intensity = 175;
            lit.graphics.lighting.directional.resolution = 512;
            lit.graphics.lighting.shadows = true;
            let light = draw("lit", &lit)?;
            lit.graphics.models.foliage = 4;
            lit.graphics.models.variation = true;
            lit.graphics.motion.wind = 100;
            assert!(draw("raised", &lit)? != light);
            assert!(draw("restored", &original)? == baseline);
            assert_eq!(*game.state(), before);
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn stealth_camera_blends_both_cuts_without_changing_play() -> Result<()> {
        use crate::settings::{menu::Item, runtime::Runtime};
        use tenchu_rfd::Pad;
        assert_eq!(Runtime::Darkness.unavailable(Item::StealthCamera), None);
        assert_eq!(Runtime::Darkness.unavailable(Item::StealthBlur), None);
        let mut game = guard_scene(100.)?;
        let mut camera = super::super::cinematic::Cinematic::default();
        let mut options = Settings::default();
        for preset in [MODERN_HIGH, MODERN_ULTRA] {
            options.graphics.set_preset(preset);
            assert!(options.graphics.stealth_camera);
        }
        let original = Settings::default();
        let mut smooth = original.clone();
        smooth.graphics.stealth_camera = true;
        let mut retro = smooth.clone();
        retro.retro = true;
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let env = weather::Environment::default();
        let mut transitions = [0; 2];
        for tick in 0..480 {
            let pad = Pad {
                buttons: if tick == 64 { Pad::X } else { 0 },
                ..Default::default()
            };
            game.tick([Some(pad), None, None, None])?;
            let before = *game.state();
            camera.advance(&game, &smooth);
            let sample = camera.sample(&smooth);
            camera.advance(&game, &smooth);
            assert_eq!(sample, camera.sample(&smooth));
            assert!(camera.sample(&original).is_none());
            assert!(camera.sample(&retro).is_none());
            if let Some(m) = sample {
                assert!(m.is_finite());
                let direction = usize::from(!game.player_view().unwrap().stealth);
                transitions[direction] += 1;
                if matches!(transitions[direction], 1 | 6 | 11) {
                    let mut draw = |name: &str, s: &Settings| -> Result<Vec<u8>> {
                        gpu.draw(&game, &image, &env, s, &Debug::default(), camera.sample(s))?;
                        if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                            let file =
                                PathBuf::from(dir).join(format!("rfd-shot-{tick:03}-{name}.png"));
                            crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
                        }
                        crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
                    };
                    let base = draw("original", &original)?;
                    assert!(base == draw("retro", &retro)?);
                    if direction == 0 && transitions[direction] == 6 {
                        let mut sharp = original.clone();
                        sharp.graphics.stealth_blur = false;
                        assert!(base != draw("sharp", &sharp)?);
                        sharp.retro = true;
                        assert!(base == draw("sharp-retro", &sharp)?);
                    }
                    assert!(base != draw("smooth", &smooth)?);
                    assert_eq!(game.state(), &before);
                    continue;
                }
            }
            // Advance the Xbox capture history even between the selected frames.
            gpu.draw(&game, &image, &env, &smooth, &Debug::default(), sample)?;
            assert_eq!(game.state(), &before);
        }
        assert_eq!(transitions, [11, 11]);
        Ok(())
    }

    #[test]
    #[ignore = "requires Gaisen, registered T2 JP and Xbox discs and a GPU"]
    fn playstation_outfits_use_the_xbox_pose_and_leave_combat_alone() -> Result<()> {
        use tenchu_rfd::{Pad, Tweaks, campaign::Hero};
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let open = || {
            Game::open(
                crate::source::open_disc(&path)?,
                None,
                Box::new(fixtures::EndMovies),
            )
        };
        let mut original = open()?;
        let mut game = open()?;
        let mut cast = cast::Cast::default();
        cast.load(&mut Menu::default(), true);
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let env = weather::Environment::default();
        let draw = |gpu: &mut Drawing, game: &Game, retro: bool, name: &str| -> Result<Vec<u8>> {
            let settings = Settings {
                retro,
                ..Default::default()
            };
            gpu.draw(game, &image, &env, &settings, &Debug::default(), None)?;
            if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                let file = PathBuf::from(dir).join(format!("{name}.png"));
                crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
            }
            crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
        };
        let ids = ["disc:0", "tenchu2-jp:tatumaru"];
        fixtures::split_screen(&mut original, true)?;
        fixtures::split_screen(&mut game, true)?;
        for (slot, id) in ids.into_iter().enumerate() {
            cast.dress(&mut game, slot, id)?;
        }
        for _ in 0..64 {
            let pad = Pad {
                left: [0, 28000],
                ..Default::default()
            };
            for current in [&mut game, &mut original] {
                current.tick([Some(pad), Some(pad), None, None])?;
            }
            assert_eq!(game.state(), original.state());
            assert_eq!(game.actors(), original.actors());
        }
        let before = draw(&mut gpu, &original, false, "original")?;
        gpu.reset();
        let after = draw(&mut gpu, &game, false, "imported")?;
        assert!(before == draw(&mut gpu, &game, true, "retro")?);
        assert!(after == draw(&mut gpu, &game, false, "resume")?);
        for x in [0, 320] {
            let changed = before
                .chunks_exact(4)
                .zip(after.chunks_exact(4))
                .enumerate()
                .filter(|(i, (a, b))| (x..x + 320).contains(&(i % 640)) && a != b)
                .count();
            assert!(changed > 100, "view {x}: {changed} changed pixels");
        }
        drop(original);
        drop(game);
        let mut game = open()?;
        for (slot, id) in ids.into_iter().enumerate() {
            cast.dress(&mut game, slot, id)?;
            cast.select_style(&mut game, &path, slot, id)?;
        }
        game.set_tweaks(Tweaks {
            movesets: [Some(Hero::Rikimaru as u32), Some(Hero::Tesshu as u32)],
            ..Default::default()
        });
        fixtures::split_screen(&mut game, true)?;
        gpu.reset();
        let mut attack = false;
        for tick in 0..75 {
            let pad = Pad {
                buttons: if tick == 50 { Pad::X } else { 0 },
                ..Default::default()
            };
            game.tick([Some(pad), Some(pad), None, None])?;
            let players = game.state().players;
            attack |= players.iter().all(|p| p.animation == 0x74);
            if matches!(tick, 48 | 58 | 65) {
                draw(&mut gpu, &game, false, &format!("combination-{tick}"))?;
            }
        }
        assert!(attack);
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn both_players_can_change_bodies_and_retro_restores_the_same_tick() -> Result<()> {
        use crate::settings::{
            menu::{Item, Page},
            runtime::Runtime,
        };
        use tenchu_rfd::Pad;
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let open = || -> Result<Box<Game>> {
            let mut game = Box::new(Game::open(
                crate::source::open_disc(&path)?,
                None,
                Box::new(fixtures::EndMovies),
            )?);
            fixtures::split_screen(&mut *game, true)?;
            Ok(game)
        };
        let mut game = open()?;
        let mut original = open()?;
        let choices = menu::bodies(&game)?;
        let settings = Settings {
            rfd_bodies: ["bs02".into(), "pl10".into()],
            ..Default::default()
        };
        let rows = crate::settings::menu::rows_for(
            Runtime::Darkness,
            Page::PlayerModel,
            &settings,
            &Debug::default(),
            false,
        );
        for (i, id) in settings.rfd_bodies.iter().enumerate() {
            assert!(choices.iter().any(|(key, _)| key == id));
            assert!(
                rows.iter()
                    .any(|r| r.item == Item::RfdBody(i) && r.value == *id)
            );
            assert_eq!(Runtime::Darkness.unavailable(Item::RfdVoice(i)), None);
            game.set_player_body(i, id)?;
        }
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let env = weather::Environment::default();
        for _ in 0..64 {
            let pad = Pad {
                left: [0, 28000],
                ..Pad::default()
            };
            for g in [&mut original, &mut game] {
                g.tick([Some(pad), Some(pad), None, None])?;
            }
        }
        let draw = |gpu: &mut Drawing, name: &str, g: &Game, s: &Settings| -> Result<Vec<u8>> {
            gpu.draw(g, &image, &env, s, &Debug::default(), None)?;
            if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                let file = PathBuf::from(dir).join(format!("rfd-bodies-{name}.png"));
                crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
            }
            crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
        };
        let before = draw(&mut gpu, "original", &original, &Settings::default())?;
        gpu.reset();
        let mut show = |name: &str, s: &Settings| draw(&mut gpu, name, &game, s);
        let after = show("custom", &settings)?;
        let retro = Settings {
            retro: true,
            ..settings.clone()
        };
        assert!(before == show("retro", &retro)?);
        assert!(after == show("resume", &settings)?);
        assert_eq!(original.state(), game.state());
        for x in [0, 320] {
            let changed = before
                .chunks_exact(4)
                .zip(after.chunks_exact(4))
                .enumerate()
                .filter(|(i, (a, b))| (x..x + 320).contains(&(i % 640)) && a != b)
                .count();
            assert!(changed > 100, "view {x}: {changed} changed pixels");
        }
        let gear = Settings {
            rfd_weapons: [2, 3],
            ..Default::default()
        };
        for i in 0..2 {
            assert_eq!(Runtime::Darkness.unavailable(Item::RfdWeapon(i)), None);
            game.set_player_body(i, "")?;
            game.set_player_weapon(i, gear.rfd_weapons[i])?;
        }
        for g in [&mut original, &mut game] {
            g.tick([Some(Pad::default()), Some(Pad::default()), None, None])?;
        }
        gpu.reset();
        let base = draw(
            &mut gpu,
            "weapons-original",
            &original,
            &Settings::default(),
        )?;
        gpu.reset();
        let swapped = draw(&mut gpu, "weapons-custom", &game, &gear)?;
        let retro = Settings {
            retro: true,
            ..gear.clone()
        };
        assert!(base == draw(&mut gpu, "weapons-retro", &game, &retro)?);
        assert!(swapped == draw(&mut gpu, "weapons-resume", &game, &gear)?);
        assert_eq!(original.state(), game.state());
        for x in [0, 320] {
            let changed = base
                .chunks_exact(4)
                .zip(swapped.chunks_exact(4))
                .enumerate()
                .filter(|(i, (a, b))| (x..x + 320).contains(&(i % 640)) && a != b)
                .count();
            assert!(changed > 10, "weapon {x}: {changed} changed pixels");
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn interpolation_tracks_both_players_between_ticks_and_retro_restores_exact_pose() -> Result<()>
    {
        use crate::settings::{menu::Item, runtime::Runtime};
        use tenchu_rfd::Pad;
        assert_eq!(Runtime::Darkness.unavailable(Item::Interpolation), None);
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::split_screen(&mut game, true)?;
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let mut env = weather::Environment::default();
        let original = Settings::default();
        let mut smooth = original.clone();
        for preset in [MODERN_HIGH, MODERN_ULTRA] {
            smooth.graphics.set_preset(preset);
            assert!(smooth.graphics.interpolation);
        }
        let mut smooth = original.clone();
        smooth.graphics.interpolation = true;
        let mut retro = smooth.clone();
        retro.retro = true;
        let mut camera_changes = [0; 2];
        for tick in 0..96 {
            let pad = Pad {
                left: [0, 30000],
                right: if tick < 72 { [25000, 0] } else { [0, 0] },
                ..Pad::default()
            };
            game.tick([Some(pad), Some(pad), None, None])?;
            env.poses.advance(&game, &smooth);
            env.poses.alpha = 0.5;
            if let Some(sample) = env.poses.sample(&game, &smooth) {
                for (i, n) in camera_changes.iter_mut().enumerate() {
                    if let Some(camera) = sample.camera(i) {
                        assert!(camera.is_finite());
                        *n += 1;
                    }
                }
            }
        }
        assert!(
            camera_changes.into_iter().all(|n| n > 5),
            "{camera_changes:?}"
        );
        let before = *game.state();
        let fixed = Some(game.frame().primary_view().unwrap().matrix());
        let mut draw = |alpha, name: &str, settings: &Settings, camera| -> Result<Vec<u8>> {
            env.poses.alpha = alpha;
            gpu.draw(&game, &image, &env, settings, &Debug::default(), camera)?;
            if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                let file = PathBuf::from(dir).join(format!("rfd-interpolation-{name}.png"));
                crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
            }
            crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
        };
        let base = draw(0.5, "original", &original, None)?;
        let middle = draw(0.5, "half", &smooth, None)?;
        assert!(base == draw(1., "paused", &smooth, None)?);
        assert!(base == draw(0.5, "retro", &retro, None)?);
        assert!(middle == draw(0.5, "repeat", &smooth, None)?);
        let changed = |a: &[u8], b: &[u8], side: usize| {
            a.chunks_exact(640 * 4)
                .zip(b.chunks_exact(640 * 4))
                .any(|(a, b)| {
                    let r = side * 320 * 4..(side + 1) * 320 * 4;
                    a[r.clone()] != b[r]
                })
        };
        for i in 0..2 {
            assert!(changed(&base, &middle, i));
        }
        // Hold the primary view fixed to distinguish pose motion from camera motion.
        let start = draw(0., "fixed-start", &smooth, fixed)?;
        let halfway = draw(0.5, "fixed-half", &smooth, fixed)?;
        assert!(changed(&start, &halfway, 0));
        assert!(changed(
            &halfway,
            &draw(1., "fixed-end", &smooth, fixed)?,
            0
        ));
        assert_eq!(*game.state(), before);
        Ok(())
    }

    fn guard_scene(distance: f32) -> Result<Game> {
        use tenchu_rfd::campaign::{Hero, Mission};
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::enter_mission(
            &mut game,
            Mission {
                hero: Hero::Ayame,
                stage: 1,
                layout: 0,
                difficulty: 1,
            },
        )?;
        let [x, y, z] = game.actors().iter().find(|a| a.id == 23).unwrap().position;
        game.move_player(0, [x - distance, y, z])?;
        Ok(game)
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn modern_sparks_follow_the_block_and_leave_original_frames_intact() -> Result<()> {
        use tenchu_rfd::Pad;
        let mut game = guard_scene(220.)?;
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let original = Settings::default();
        let mut modern = original.clone();
        modern.graphics.effects.sparks = true;
        let mut dense = modern.clone();
        dense.graphics.effects.spark_density = 300;
        let mut zero = modern.clone();
        zero.graphics.effects.spark_density = 0;
        let mut retro = modern.clone();
        retro.retro = true;
        let mut normal = weather::Environment::default();
        let mut extra = weather::Environment::default();
        for tick in 0..=325 {
            let pad = Pad {
                buttons: if tick >= 116 { Pad::B } else { 0 },
                ..Pad::default()
            };
            game.tick([Some(pad), None, None, None])?;
            let before = *game.state();
            normal
                .impacts
                .advance(&game, &modern.graphics, Default::default());
            extra
                .impacts
                .advance(&game, &dense.graphics, Default::default());
            if !matches!(tick, 276 | 277 | 282 | 325) {
                continue;
            }
            let mut draw =
                |name: &str, settings: &Settings, env: &weather::Environment| -> Result<Vec<u8>> {
                    gpu.draw(&game, &image, env, settings, &Debug::default(), None)?;
                    if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                        let file = PathBuf::from(dir).join(format!("rfd-sparks-{tick}-{name}.png"));
                        crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
                    }
                    crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
                };
            let base = draw("original", &original, &normal)?;
            let modern_frame = draw("modern", &modern, &normal)?;
            let lights = normal.impacts.lights(&modern.graphics.effects);
            if tick == 276 || tick == 325 {
                assert!(lights.is_empty());
                assert!(base == modern_frame);
            } else {
                assert!(!lights.is_empty());
                assert!(base != modern_frame);
                assert!(base == draw("zero", &zero, &normal)?);
                assert!(base == draw("retro", &retro, &normal)?);
                assert!(normal.impacts.lights(&zero.graphics.effects).is_empty());
                normal
                    .impacts
                    .advance(&game, &modern.graphics, Default::default());
                assert!(modern_frame == draw("paused", &modern, &normal)?);
                if tick == 277 {
                    assert_eq!(game.impact_points().len(), 1);
                    assert_eq!(game.state().players[0].action, 29);
                    assert_eq!(game.state().players[0].health, 100.);
                } else {
                    assert!(game.impact_points().is_empty());
                    assert!(modern_frame != draw("dense", &dense, &extra)?);
                    let mut lit = modern.clone();
                    lit.graphics.lighting.enabled = true;
                    let no_sparks = weather::Environment::default();
                    assert!(draw("lit", &lit, &normal)? != draw("lit-base", &lit, &no_sparks)?);
                }
            }
            assert_eq!(game.state(), &before);
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn blood_on_a_moving_character_follows_the_guard_hit() -> Result<()> {
        use tenchu_rfd::Pad;
        let mut game = guard_scene(220.)?;
        let original = Settings::default();
        let mut marked = original.clone();
        marked.graphics.blood.model_stains = true;
        let mut bleeding = marked.clone();
        bleeding.graphics.blood.drips = settings::BloodStyle::Modern;
        bleeding.graphics.blood.spurts = 200;
        let mut retro = bleeding.clone();
        retro.retro = true;
        let mut stains = weather::Environment::default();
        let mut drops = weather::Environment::default();
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let mut first_row = 0.;
        for tick in 0..=351 {
            game.tick([Some(Pad::default()), None, None, None])?;
            stains.blood.advance(&game, &marked.graphics.blood);
            drops.blood.advance(&game, &bleeding.graphics.blood);
            if !matches!(tick, 276 | 277 | 332 | 351) {
                continue;
            }
            let before = *game.state();
            let mut draw = |name: &str,
                            settings: &Settings,
                            environment: &weather::Environment|
             -> Result<Vec<u8>> {
                gpu.draw(
                    &game,
                    &image,
                    environment,
                    settings,
                    &Debug::default(),
                    None,
                )?;
                if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                    let file = PathBuf::from(dir).join(format!("rfd-wound-{tick}-{name}.png"));
                    crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
                }
                crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
            };
            let base = draw("original", &original, &drops)?;
            let stain = draw("stain", &marked, &stains)?;
            let wet = draw("drips", &bleeding, &drops)?;
            assert_eq!(game.wounds().len(), usize::from(tick == 277));
            if tick == 276 {
                assert!(base == stain && base == wet);
            } else {
                // The cut moves down the screen with the coat during recoil.
                let rows: Vec<_> = base
                    .chunks_exact(4)
                    .zip(stain.chunks_exact(4))
                    .enumerate()
                    .filter_map(|(i, (a, b))| (a != b).then_some(i / 640))
                    .collect();
                assert!(!rows.is_empty());
                let row = rows.iter().sum::<usize>() as f32 / rows.len() as f32;
                if tick == 277 {
                    first_row = row;
                }
                if tick == 332 {
                    assert!(
                        row > first_row + 20.,
                        "stain did not follow recoil: {first_row} -> {row}"
                    );
                    assert!(stain != wet);
                }
            }
            assert!(base == draw("retro", &retro, &drops)?);
            if tick == 351 {
                drops.blood.clear();
                assert!(base == draw("cleared", &bleeding, &drops)?);
            }
            assert_eq!(before, *game.state());
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn blood_on_paired_blades_waits_for_the_stealth_kill_cue() -> Result<()> {
        use tenchu_rfd::Pad;
        let mut game = guard_scene(100.)?;
        let mut full = Settings::default();
        full.graphics.blood.weapons = true;
        full.graphics.blood.weapon_coverage = 200;
        let mut metal = full.clone();
        metal.graphics.blood.weapon_metal_only = true;
        let mut burst = Settings::default();
        burst.graphics.blood.death_gush = 200;
        let mut gush = weather::Environment::default();
        let mut both = weather::Environment::default();
        let mut edges = weather::Environment::default();
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        for tick in 0..=175 {
            let pad = Pad {
                buttons: if tick % 20 == 4 { Pad::X } else { 0 },
                ..Default::default()
            };
            game.tick([Some(pad), None, None, None])?;
            both.blood.advance(&game, &full.graphics.blood);
            edges.blood.advance(&game, &metal.graphics.blood);
            gush.blood.advance(&game, &burst.graphics.blood);
            if !matches!(tick, 96 | 98 | 104 | 126 | 175) {
                continue;
            }
            let before = *game.state();
            let mut draw =
                |name: &str, s: &Settings, env: &weather::Environment| -> Result<Vec<u8>> {
                    gpu.draw(&game, &image, env, s, &Debug::default(), None)?;
                    if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                        let file = PathBuf::from(dir).join(format!("rfd-weapon-{tick}-{name}.png"));
                        crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
                    }
                    crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
                };
            let original = draw("original", &Settings::default(), &both)?;
            let all = draw("full", &full, &both)?;
            let blades = draw("metal", &metal, &edges)?;
            let fatal = draw("burst", &burst, &gush)?;
            if tick == 96 {
                assert!(game.actors().iter().any(|a| a.id == 23 && a.health == 0.));
                assert!(game.wounds().is_empty());
                assert!(original == fatal);
            } else if tick >= 104 {
                assert!(original != fatal);
            }
            let mut retro = full.clone();
            retro.retro = true;
            assert!(draw("retro", &retro, &both)? == original);
            if tick == 98 {
                assert!(original == all && all == blades);
            } else if tick == 104 {
                assert_eq!(game.weapons().iter().filter(|w| w.bleeding).count(), 2);
                assert!(original != all && original != blades && all != blades);
                // A wrong history texture scale enlarges the captured scene
                // but leaves the coating at the unscaled coordinates.
                let changed: Vec<_> = original
                    .chunks_exact(4)
                    .zip(blades.chunks_exact(4))
                    .filter_map(|(a, b)| (a != b).then_some(a))
                    .collect();
                let silver = changed
                    .iter()
                    .filter(|p| p[2] > p[0] && p[2] > p[1] && p[2] > 25)
                    .count();
                assert!(silver * 2 > changed.len());
                // Exercise the same paused frame with and without a lighting pass.
                let mut finish = Settings::default();
                finish.graphics.weapon_reflections = 100;
                let reflected = draw("reflected", &finish, &both)?;
                let pixels = |left: &[u8], right: &[u8]| {
                    left.chunks_exact(4)
                        .zip(right.chunks_exact(4))
                        .filter(|(a, b)| a != b)
                        .count()
                };
                let count = pixels(&original, &reflected);
                assert!(
                    (5..640 * 480 / 20).contains(&count),
                    "{count} reflected pixels"
                );
                assert!(
                    reflected
                        .chunks_exact(4)
                        .zip(original.chunks_exact(4))
                        .zip(blades.chunks_exact(4))
                        .any(|((metal, base), coated)| base != metal && base != coated)
                );
                finish.graphics.weapon_reflections = 200;
                assert!(reflected != draw("polished", &finish, &both)?);
                finish.retro = true;
                assert!(original == draw("retro-finish", &finish, &both)?);
                finish.retro = false;
                finish.graphics.lighting.enabled = true;
                let lit = draw("lit-finish", &finish, &both)?;
                finish.graphics.weapon_reflections = 0;
                assert!(lit != draw("lit-base", &finish, &both)?);
            }
            assert_eq!(*game.state(), before);
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn blood_layers_and_original_on_the_same_tick() -> Result<()> {
        use settings::BloodStyle;
        use tenchu_rfd::{Command, EffectLayer, Pad};
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::story(&mut game, true, |_| Ok(()))?;
        let guard = *game.actors().iter().find(|a| a.id == 23).unwrap();
        let [x, y, z] = guard.position;
        game.move_player(0, [x - 220., y, z])?;
        let has = |game: &Game, layer| {
            game.frame()
                .commands
                .iter()
                .any(|cmd| matches!(cmd,Command::Draw(d) if d.layer==layer))
        };
        for _ in 0..540 {
            game.tick([Some(Pad::default()), None, None, None])?;
            if has(&game, EffectLayer::BloodMark) {
                break;
            }
        }
        assert!(has(&game, EffectLayer::BloodMark) && has(&game, EffectLayer::BloodSpray));
        let before = *game.state();
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let mut settings = Settings::default();
        let mut environment = weather::Environment::default();
        let mut draw = |game: &Game,
                        name: &str,
                        settings: &Settings,
                        environment: &weather::Environment|
         -> Result<Vec<u8>> {
            gpu.draw(game, &image, environment, settings, &Debug::default(), None)?;
            if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                let file = PathBuf::from(dir).join(format!("rfd-blood-{name}.png"));
                crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
            }
            crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
        };
        let original = draw(&game, "original", &settings, &environment)?;
        settings.graphics.blood.hit = BloodStyle::Off;
        let marks = draw(&game, "marks", &settings, &environment)?;
        settings.graphics.blood.ground = BloodStyle::Off;
        let clear = draw(&game, "clear", &settings, &environment)?;
        assert!(marks != original && clear != marks);
        settings.graphics.blood.hit = BloodStyle::OriginalHd;
        settings.graphics.blood.ground = BloodStyle::OriginalHd;
        let hd = draw(&game, "hd", &settings, &environment)?;
        assert!(hd != clear && hd != original);
        settings.graphics.blood = settings::Blood::modern();
        let modern = draw(&game, "modern", &settings, &environment)?;
        assert!(modern != hd && modern != clear);
        settings.graphics.blood.palette = 3;
        settings.graphics.blood.color = [20, 90, 245];
        assert!(draw(&game, "blue", &settings, &environment)? != modern);
        settings.graphics.blood.amount = 0;
        assert!(draw(&game, "zero", &settings, &environment)? == clear);
        settings.retro = true;
        assert!(draw(&game, "retro", &settings, &environment)? == original);
        settings = Settings::default();
        settings.graphics.blood.hit = BloodStyle::Off;
        settings.graphics.blood.retain_original = true;
        environment.blood.advance(&game, &settings.graphics.blood);
        let retained = draw(&game, "retained", &settings, &environment)?;
        assert!(retained != clear);
        settings.graphics.blood.ground = BloodStyle::OriginalHd;
        environment.blood.advance(&game, &settings.graphics.blood);
        let retained_hd = draw(&game, "retained-hd", &settings, &environment)?;
        assert!(retained_hd != clear && retained_hd != retained);
        settings.graphics.blood.ground = BloodStyle::Modern;
        environment.blood.advance(&game, &settings.graphics.blood);
        let soft = draw(&game, "retained-soft", &settings, &environment)?;
        assert!(soft != clear && soft != retained);
        let mut recorder = crate::rewind::Recorder::default();
        recorder.begin();
        environment.capture(&mut recorder)?;
        let snapshot = recorder.finish()?;
        assert!(snapshot.bytes()? == crate::rewind::Snapshot::encode(&environment)?.bytes()?);
        let restored = snapshot.decode::<weather::Environment>()?;
        assert!(draw(&game, "restored", &settings, &restored)? == soft);
        environment.blood.advance(&game, &settings.graphics.blood);
        assert!(draw(&game, "same", &settings, &environment)? == soft);
        settings.retro = true;
        assert!(draw(&game, "retained-f8", &settings, &environment)? == original);
        settings.retro = false;
        settings.graphics.blood.marks = 1;
        environment.blood.advance(&game, &settings.graphics.blood);
        let limited = draw(&game, "limited", &settings, &environment)?;
        assert!(limited != soft && limited != clear);
        environment.blood.clear();
        environment.blood.advance(&game, &settings.graphics.blood);
        assert!(draw(&game, "removed", &settings, &environment)? == clear);
        assert_eq!(*game.state(), before);

        for _ in 0..20 {
            game.tick([Some(Pad::default()), None, None, None])?;
        }
        game.kill_actor(guard.slot)?;
        for _ in 0..300 {
            game.tick([Some(Pad::default()), None, None, None])?;
            if has(&game, EffectLayer::BloodPool) {
                break;
            }
        }
        assert!(has(&game, EffectLayer::BloodPool));
        for _ in 0..30 {
            game.tick([Some(Pad::default()), None, None, None])?;
        }
        let before = *game.state();
        settings = Settings::default();
        settings.graphics.blood.hit = BloodStyle::Off;
        settings.graphics.blood.ground = BloodStyle::Off;
        let pool = draw(&game, "pool", &settings, &environment)?;
        settings.graphics.blood.death_size = 180;
        let enlarged = draw(&game, "larger", &settings, &environment)?;
        settings.graphics.blood.death = BloodStyle::Off;
        let hidden = draw(&game, "hidden", &settings, &environment)?;
        assert!(pool != enlarged && pool != hidden && enlarged != hidden);
        settings.graphics.blood.death = BloodStyle::Modern;
        environment.blood.advance(&game, &settings.graphics.blood);
        let grown = draw(&game, "grown", &settings, &environment)?;
        assert!(grown != enlarged && grown != hidden);
        settings.graphics.blood.death_size = 100;
        environment.blood.advance(&game, &settings.graphics.blood);
        assert!(draw(&game, "resized", &settings, &environment)? != grown);
        settings.graphics.blood.death = BloodStyle::Original;
        settings.graphics.blood.fade_seconds = 1;
        environment.blood.advance(&game, &settings.graphics.blood);
        assert!(draw(&game, "timed", &settings, &environment)? != hidden);
        assert_eq!(*game.state(), before);
        for _ in 0..62 {
            game.tick([Some(Pad::default()), None, None, None])?;
            environment.blood.advance(&game, &settings.graphics.blood);
        }
        assert!(has(&game, EffectLayer::BloodPool));
        let faded = draw(&game, "faded", &settings, &environment)?;
        settings.graphics.blood.death = BloodStyle::Off;
        assert!(draw(&game, "faded-control", &settings, &environment)? == faded);
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn weather_preview_keeps_the_game_and_original_draws() -> Result<()> {
        use settings::WeatherMode;
        use tenchu_rfd::campaign::{Hero, Mission};
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::enter_mission(
            &mut game,
            Mission {
                hero: Hero::Rikimaru,
                stage: 0,
                layout: 0,
                difficulty: 1,
            },
        )?;
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let before = *game.state();
        let mut environment = weather::Environment::default();
        let mut settings = Settings::default();
        let mut draw =
            |name: &str, settings: &Settings, env: &weather::Environment| -> Result<Vec<u8>> {
                gpu.draw(&game, &image, env, settings, &Debug::default(), None)?;
                if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                    let file = PathBuf::from(dir).join(format!("rfd-weather-{name}.png"));
                    crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
                }
                crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
            };
        let original = draw("original", &settings, &environment)?;
        settings.graphics.weather.mode = WeatherMode::Clear;
        environment
            .weather
            .advance(&game, &settings.graphics.weather, None);
        let clear = draw("clear", &settings, &environment)?;
        assert!(original != clear);
        for (name, mode) in [
            ("rain", WeatherMode::Rain),
            ("snow", WeatherMode::Snow),
            ("blizzard", WeatherMode::Blizzard),
        ] {
            settings.graphics.weather.mode = mode;
            environment
                .weather
                .advance(&game, &settings.graphics.weather, Some(180));
            let changed = draw(name, &settings, &environment)?;
            assert!(changed != clear);
            settings.retro = true;
            assert!(draw("retro", &settings, &environment)? == original);
            settings.retro = false;
            assert!(draw("again", &settings, &environment)? == changed);
        }
        settings.graphics.weather.mode = WeatherMode::Original;
        assert!(draw("restored", &settings, &environment)? == original);
        assert_eq!(*game.state(), before);
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn daylight_and_backgrounds_on_a_paused_stage() -> Result<()> {
        use crate::level_editor::custom::{Asset, Kind};
        use tenchu_rfd::campaign::{Hero, Mission};
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::enter_mission(
            &mut game,
            Mission {
                hero: Hero::Rikimaru,
                stage: 3,
                layout: 0,
                difficulty: 1,
            },
        )?;
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let before = *game.state();
        let camera = inspection::projection(
            &game,
            crate::debug::camera::Camera {
                position: glam::vec3(1290., -2230., -12100.),
                yaw: 0.89,
                pitch: -0.1,
                fov: 70.,
            },
        );
        let mut draw = |name: &str, settings: &Settings| -> Result<Vec<u8>> {
            gpu.draw(
                &game,
                &image,
                &Default::default(),
                settings,
                &Debug::default(),
                camera,
            )?;
            if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                let file = PathBuf::from(dir).join(format!("rfd-sky-{name}.png"));
                crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
            }
            crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
        };
        let mut settings = Settings::default();
        let original = draw("original", &settings)?;
        settings.graphics.sky.enabled = true;
        let noon = draw("noon", &settings)?;
        assert!(noon != original);
        settings.graphics.sky.heading = 130;
        assert!(noon != draw("rotated", &settings)?);
        settings.graphics.sky.heading = 0;
        settings.graphics.sky.relighting = 0;
        assert!(noon != draw("baked", &settings)?);
        settings.graphics.sky.relighting = 90;
        settings.graphics.sky.time = 430;
        let sunrise = draw("sunrise", &settings)?;
        assert!(sunrise != noon);
        settings.graphics.sky.time = 0;
        let midnight = draw("midnight", &settings)?;
        assert!(midnight != noon);
        settings.graphics.sky.stars = 100;
        settings.graphics.sky.star_density = 100;
        let stars = draw("stars", &settings)?;
        assert!(stars != midnight);
        settings.graphics.sky.backdrop = 2;
        assert!(stars != draw("hills", &settings)?);
        settings.graphics.sky.enabled = false;
        let mut png = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut png, 4, 2);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder
                .write_header()
                .unwrap()
                .write_image_data(&[20, 180, 230, 255].repeat(8))
                .unwrap();
        }
        settings.graphics.sky.image = Some(Arc::new(Asset::import(
            "Test panorama".into(),
            Kind::Texture,
            png,
        )?));
        settings.graphics.sky.backdrop = 4;
        let panorama = draw("panorama", &settings)?;
        assert!(
            panorama
                .chunks_exact(4)
                .filter(|p| p[0] < 25 && p[1] > 170 && p[2] > 220)
                .count()
                > 500
        );
        settings.retro = true;
        assert!(draw("retro", &settings)? == original);
        settings.retro = false;
        assert!(draw("again", &settings)? == panorama);
        settings.graphics.sky = Default::default();
        assert!(draw("restored", &settings)? == original);
        assert_eq!(before, *game.state());
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn presentation_on_a_single_game_tick() -> Result<()> {
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let disc = crate::source::open_disc(&path)?;
        let mut game = Game::open(disc, None, Box::new(fixtures::EndMovies))?;
        let mut gpu = drawing()?;
        let size = [640, 480];
        let image = gpu.texture(size);
        let mut captured = false;
        fixtures::story(&mut game, true, |game| {
            if game.state().total != 2880 {
                return Ok(());
            }
            let mut draw = |name: &str, settings: &Settings, debug: &Debug| -> Result<Vec<u8>> {
                let camera = debug.camera.and_then(|c| inspection::projection(game, c));
                gpu.draw(game, &image, &Default::default(), settings, debug, camera)?;
                if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                    let file = PathBuf::from(dir).join(format!("rfd-ayame-{name}.png"));
                    crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
                }
                crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
            };
            let mut settings = Settings::default();
            let mut debug = Debug::default();
            let baseline = draw("pc-original", &settings, &debug)?;
            let mut preview = settings.clone();
            preview.shadow_preview();
            debug.change_tool(game, crate::settings::menu::Item::PlayerLight, 1)?;
            let cast = draw("pc-preview", &preview, &debug)?;
            preview.graphics.lighting.shadows = false;
            let lit = draw("pc-no-shadow", &preview, &debug)?;
            assert!(cast != lit);
            debug.light = None;
            assert!(lit != draw("pc-ambient", &preview, &debug)?);
            preview.graphics.lighting.directional.intensity = 175;
            preview.graphics.lighting.directional.resolution = 512;
            let sky = draw("pc-sky", &preview, &debug)?;
            preview.graphics.lighting.shadows = true;
            assert!(sky != draw("pc-sky-shadow", &preview, &debug)?);
            assert!(draw("pc-after-light", &settings, &debug)? == baseline);
            assert_eq!(game.state().total, 2880);
            let mut fire = settings.clone();
            fire.graphics.lighting.enabled = true;
            fire.graphics.lighting.shadows = false;
            fire.graphics.post.enabled = true;
            let mut inspect = Debug::default();
            lighting::focus(game, &mut inspect, &fire.graphics.lighting)?;
            let steady = draw("pc-flame", &fire, &inspect)?;
            fire.graphics.lighting.heat_shimmer = 100;
            assert!(steady != draw("pc-shimmer", &fire, &inspect)?);
            fire.graphics.lighting.heat_shimmer = 0;
            assert!(steady == draw("pc-cool", &fire, &inspect)?);
            fire.graphics.lighting.fires = false;
            assert!(steady != draw("pc-flame-off", &fire, &inspect)?);
            debug.photo_mode = true;
            let photo = draw("pc-photo", &settings, &debug)?;
            debug.photo_mode = false;
            assert!(baseline != photo);
            settings.show_hud = false;
            assert!(draw("pc-nohud", &settings, &debug)? == photo);
            settings.show_hud = true;
            settings.set_visual_preset(MODERN_HIGH);
            let high = draw("pc-high", &settings, &debug)?;
            assert!(baseline != high);
            settings.set_visual_preset(MODERN_ULTRA);
            let ultra = draw("pc-ultra", &settings, &debug)?;
            assert!(ultra != baseline);
            debug.collision = true;
            let overlay = draw("pc-collision", &settings, &debug)?;
            debug.xray = true;
            let xray = draw("pc-xray", &settings, &debug)?;
            debug.collision_only = true;
            let only = draw("pc-only", &settings, &debug)?;
            assert!(ultra != overlay && overlay != xray && xray != only);
            debug.photo_mode = true;
            let clean = draw("pc-clean", &settings, &debug)?;
            debug.collision_only = false;
            debug.collision = false;
            assert!(draw("pc-clean2", &settings, &debug)? == clean);
            debug.photo_mode = false;
            assert!(draw("pc-restored", &settings, &debug)? == ultra);
            settings.graphics.post.saturation = 0;
            let mono = draw("pc-mono", &settings, &debug)?;
            assert!(mono != ultra);
            settings.graphics.post.occlusion = 0;
            settings.graphics.samples = 1;
            draw("pc-single", &settings, &debug)?;
            settings.retro = true;
            assert!(draw("pc-f8", &settings, &debug)? == baseline);
            captured = true;
            Ok(())
        })?;
        assert!(captured);
        Ok(())
    }
    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn retained_blood_uses_both_cameras_and_clears_on_a_paused_frame() -> Result<()> {
        use glam::Vec3;
        use tenchu_rfd::Pad;
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::split_screen(&mut game, true)?;
        let mut settings = Settings::default();
        settings.graphics.blood.retain_original = true;
        settings.graphics.blood.ground = settings::BloodStyle::OriginalHd;
        let mut environment = weather::Environment::default();
        for center in game.state().players.map(|p| Vec3::from(p.position)) {
            for offset in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] {
                game.land_blood(center + offset * 85.);
            }
        }
        for _ in 0..25 {
            game.tick([Some(Pad::default()), Some(Pad::default()), None, None])?;
            environment.blood.advance(&game, &settings.graphics.blood);
        }
        let tick = game.state().total;
        let mut gpu = drawing_on(wgpu::Backends::from_env().unwrap_or_else(wgpu::Backends::all))?;
        let image = gpu.texture([640, 480]);
        let mut draw = |env: &weather::Environment| {
            gpu.draw(&game, &image, env, &settings, &Debug::default(), None)?;
            crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
        };
        let marked = draw(&environment)?;
        let clear = draw(&weather::Environment::default())?;
        for half in 0..2 {
            let side = half * 320 * 4..(half + 1) * 320 * 4;
            assert!(
                marked
                    .chunks_exact(640 * 4)
                    .zip(clear.chunks_exact(640 * 4))
                    .any(|(a, b)| a[side.clone()] != b[side.clone()]),
                "no retained marks in view {half}"
            );
        }
        assert!(marked == draw(&environment)?);
        assert_eq!(game.state().total, tick);
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn shared_lights_in_both_views() -> Result<()> {
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::split_screen(&mut game, true)?;
        let mut gpu = drawing()?;
        let size = [640, 480];
        let image = gpu.texture(size);
        let mut settings = Settings::default();
        settings.shadow_preview();
        let mut debug = Debug::default();
        let mut draw = |name: &str, debug: &Debug, settings: &Settings| -> Result<Vec<u8>> {
            gpu.draw(&game, &image, &Default::default(), settings, debug, None)?;
            if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                let file = PathBuf::from(dir).join(format!("rfd-coop-{name}.png"));
                crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
            }
            crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
        };
        let original = draw("ambient", &debug, &settings)?;
        for (i, p) in game.state().players.iter().enumerate() {
            debug.light = Some(glam::Vec3::from(p.position) + glam::Vec3::new(200., -400., 200.));
            let lit = draw(&format!("player-{i}"), &debug, &settings)?;
            let changed = original
                .chunks_exact(640 * 4)
                .zip(lit.chunks_exact(640 * 4))
                .any(|(a, b)| {
                    let side = i * 320 * 4..(i + 1) * 320 * 4;
                    a[side.clone()] != b[side]
                });
            assert!(changed, "player {i} light missing");
        }

        debug.light = None;
        assert!(draw("restored", &debug, &settings)? == original);
        settings.graphics.sky.enabled = true;
        settings.graphics.sky.time = 720;
        let daytime = draw("noon", &debug, &settings)?;
        settings.graphics.sky.time = 0;
        let night = draw("midnight", &debug, &settings)?;
        for i in 0..2 {
            let side = i * 320 * 4..(i + 1) * 320 * 4;
            let changed = daytime
                .chunks_exact(640 * 4)
                .zip(night.chunks_exact(640 * 4))
                .filter(|(a, b)| a[side.clone()] != b[side.clone()])
                .count();
            assert!(changed > 100, "player {i} missing day cycle");
        }
        let mut environment = weather::Environment::default();
        settings.graphics.weather.mode = settings::WeatherMode::Blizzard;
        environment
            .weather
            .advance(&game, &settings.graphics.weather, Some(120));
        gpu.draw(&game, &image, &environment, &settings, &debug, None)?;
        if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
            let file = PathBuf::from(dir).join("rfd-coop-blizzard.png");
            crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
        }
        let snow = crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)?;
        for i in 0..2 {
            let side = i * 320 * 4..(i + 1) * 320 * 4;
            assert!(
                snow.chunks_exact(640 * 4)
                    .zip(night.chunks_exact(640 * 4))
                    .filter(|(a, b)| a[side.clone()] != b[side.clone()])
                    .count()
                    > 100,
                "player {i} missing blizzard"
            );
        }
        Ok(())
    }
    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn water_in_the_river_cascades_and_lava() -> Result<()> {
        use tenchu_rfd::campaign::{Hero, Mission};
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut gpu = drawing()?;
        let size = [640, 480];
        let image = gpu.texture(size);
        for stage in [4, 26, 7] {
            gpu.reset();
            let mut game = Game::open(
                crate::source::open_disc(&path)?,
                None,
                Box::new(fixtures::EndMovies),
            )?;
            fixtures::enter_mission(
                &mut game,
                Mission {
                    hero: Hero::Rikimaru,
                    stage,
                    layout: 0,
                    difficulty: 1,
                },
            )?;
            let camera = if stage == 4 {
                let c = crate::debug::camera::Camera {
                    position: glam::vec3(3000., -5940., -18450.),
                    yaw: -0.28,
                    pitch: -0.18,
                    fov: 64.,
                };
                inspection::projection(&game, c)
            } else {
                None
            };
            let before = *game.state();
            let mut settings = Settings::default();
            let mut draw = |name: &str, settings: &Settings| -> Result<Vec<u8>> {
                gpu.draw(
                    &game,
                    &image,
                    &Default::default(),
                    settings,
                    &Debug::default(),
                    camera,
                )?;
                if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                    let file = PathBuf::from(dir).join(format!("rfd-water-{stage}-{name}.png"));
                    crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
                }
                crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
            };
            let original = draw("original", &settings)?;
            settings.graphics.water.enabled = true;
            let modern = draw("modern", &settings)?;
            assert_eq!(modern != original, stage != 7, "materials on stage {stage}");
            settings.graphics.water.reflective = true;
            let reflective = draw("reflective", &settings)?;
            assert_eq!(
                modern != reflective,
                stage != 7,
                "reflective on stage {stage}"
            );
            settings.graphics.water.reflective = false;
            settings.graphics.water.spray = 0;
            let dry = draw("no-spray", &settings)?;
            assert_eq!(modern != dry, stage == 4, "mist on stage {stage}");
            settings.graphics.water.detail = 0;
            let flat = draw("no-curve", &settings)?;
            assert_eq!(flat != dry, stage == 4, "curve on stage {stage}");
            settings.graphics.water.foam = 0;
            let clear = draw("no-foam", &settings)?;
            assert_eq!(flat != clear, stage == 4, "foam on stage {stage}");
            settings.graphics.water.flow = 0;
            let still = draw("still", &settings)?;
            assert_eq!(clear != still, stage != 7, "flow on stage {stage}");
            settings.graphics.water.ripples = 0;
            let calm = draw("calm", &settings)?;
            assert_eq!(calm != still, stage != 7, "ripples on stage {stage}");
            settings.graphics.water.reflections = 0;
            let dark = draw("dark", &settings)?;
            assert_eq!(calm != dark, stage != 7, "reflections on stage {stage}");
            settings.graphics.water.enabled = false;
            assert!(original == draw("restored", &settings)?);
            assert_eq!(before, *game.state());
        }
        Ok(())
    }

    fn river_scene() -> Result<Game> {
        use tenchu_rfd::campaign::{Hero, Mission};
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::enter_mission(
            &mut game,
            Mission {
                hero: Hero::Rikimaru,
                stage: 4,
                layout: 0,
                difficulty: 1,
            },
        )?;
        Ok(game)
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn modern_water_follows_the_ford() -> Result<()> {
        use glam::Vec3;
        use tenchu_rfd::{Pad, WaterContact};
        let mut game = river_scene()?;
        game.move_player(0, [2480., -5263., -17760.])?;
        let original = Settings::default();
        let mut modern = original.clone();
        modern.graphics.effects.splashes = true;
        let mut retro = modern.clone();
        retro.retro = true;
        let mut env = weather::Environment::default();
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        for tick in 0..=108 {
            let pad = Pad {
                buttons: if tick == 12 { Pad::A } else { 0 },
                left: if tick >= 55 { [0, 32767] } else { [0; 2] },
                ..Pad::default()
            };
            game.tick([Some(pad), None, None, None])?;
            let before = *game.state();
            env.impacts
                .advance(&game, &modern.graphics, Default::default());
            match tick {
                28 | 70 => assert!(
                    matches!(game.water_contacts(),[WaterContact::Spray{spread,..},WaterContact::Ripple{wide:true,..}] if *spread==(tick==70))
                ),
                100 => assert!(matches!(
                    game.water_contacts(),
                    [WaterContact::FineSpray { .. }, WaterContact::Ripple { .. }]
                )),
                27 | 36 | 78 | 108 => {}
                _ => continue,
            }
            let [x, _, z] = game.state().players[0].position;
            let camera = inspection::projection(
                &game,
                crate::debug::camera::Camera {
                    position: Vec3::new(x, -5330., z) + Vec3::new(0., -250., -300.),
                    yaw: 0.,
                    pitch: -0.64,
                    fov: 56.,
                },
            );
            let mut draw = |name: &str,
                            settings: &Settings,
                            environment: &weather::Environment|
             -> Result<Vec<u8>> {
                gpu.draw(
                    &game,
                    &image,
                    environment,
                    settings,
                    &Debug::default(),
                    camera,
                )?;
                if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                    let file = PathBuf::from(dir).join(format!("rfd-water-{tick}-{name}.png"));
                    crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
                }
                crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
            };
            let base = draw("original", &original, &env)?;
            let changed = draw("modern", &modern, &env)?;
            if tick == 27 {
                assert!(base == changed);
            } else if matches!(tick, 36 | 78 | 108) {
                assert!(game.frame().commands.iter().any(|command|matches!(command,tenchu_rfd::Command::Draw(d) if d.layer==tenchu_rfd::EffectLayer::WaterContact)));
                let empty = draw("suppressed", &modern, &weather::Environment::default())?;
                assert!(base != empty, "tick {tick} original");
                assert!(changed != empty, "tick {tick} modern");
                assert!(base == draw("retro", &retro, &env)?);
                env.impacts
                    .advance(&game, &modern.graphics, Default::default());
                assert!(changed == draw("paused", &modern, &env)?);
                assert!(env.impacts.lights(&modern.graphics.effects).is_empty());
            }
            assert_eq!(game.state(), &before);
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn blood_river_contact_and_dry_bank() -> Result<()> {
        use glam::Vec3;
        use tenchu_rfd::Pad;
        let mut game = river_scene()?;
        // Riverbed, bank edge and a raised bank above the same water mesh.
        let wet = Vec3::new(2480., -5263., -17760.);
        let edge = Vec3::new(2000., -5295., -17040.);
        let dry = Vec3::new(2400., -5493., -16960.);
        game.land_blood(wet);
        game.land_blood(dry);
        game.land_blood(edge);
        let mut settings = Settings::default();
        let mut environment = weather::Environment::default();
        settings.graphics.blood.water_seconds = 2;
        for _ in 0..25 {
            game.tick([Some(Pad::default()), None, None, None])?;
            environment.blood.advance(&game, &settings.graphics.blood);
        }
        let before = *game.state();
        let camera = inspection::projection(
            &game,
            crate::debug::camera::Camera {
                position: wet + Vec3::new(0., -330., -120.),
                yaw: 0.,
                pitch: -1.14,
                fov: 56.,
            },
        );
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        let mut draw = |name: &str,
                        settings: &Settings,
                        environment: &weather::Environment|
         -> Result<Vec<u8>> {
            gpu.draw(
                &game,
                &image,
                environment,
                settings,
                &Debug::default(),
                camera,
            )?;
            if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                let file = PathBuf::from(dir).join(format!("rfd-river-blood-{name}.png"));
                crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
            }
            crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
        };
        let submerged = environment.blood.submerged(&game, &settings.graphics.blood);
        let mut wet_count = 0;
        let mut dry_count = 0;
        for (i, c) in game.frame().commands.iter().enumerate() {
            if let tenchu_rfd::Command::Draw(d) = c
                && let Some(center) = d.blood_center()
            {
                if center.z < -17600. {
                    assert!(submerged.contains(&i));
                    wet_count += 1;
                } else if center.x > 2300. {
                    assert!(!submerged.contains(&i));
                    dry_count += 1;
                }
            }
        }
        assert_eq!((wet_count, dry_count), (6, 6));
        assert!(submerged.len() > 6 && submerged.len() < 12);
        let original = draw("original", &Settings::default(), &environment)?;
        let stream = draw("stream", &settings, &environment)?;
        settings.graphics.blood.water_flow = 0;
        environment.blood.advance(&game, &settings.graphics.blood);
        let still = draw("still", &settings, &environment)?;
        settings.retro = true;
        assert!(original == draw("retro", &settings, &environment)?);
        settings.retro = false;
        let mut timed = weather::Environment::default();
        timed.blood.advance(&game, &settings.graphics.blood);
        environment.blood.clear();
        let clear = draw("clear", &settings, &environment)?;
        assert!(still != stream && stream != original && still != clear && stream != clear);
        assert_eq!(before, *game.state());
        let particles = |game: &Game, timed: &weather::Environment| {
            let mut output = Vec::new();
            timed.blood.append(
                game,
                &settings.graphics.blood,
                (camera.unwrap(), 0),
                None,
                &mut output,
            );
            output.len()
        };
        assert!(particles(&game, &timed) > 0);
        for _ in 25..122 {
            game.tick([Some(Pad::default()), None, None, None])?;
            timed.blood.advance(&game, &settings.graphics.blood);
        }
        assert_eq!(particles(&game, &timed), 0);
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc and a GPU"]
    fn blood_severed_tracks_both_joints_and_expires() -> Result<()> {
        use settings::BloodStyle;
        use tenchu_rfd::{
            Pad,
            campaign::{Hero, Mission},
        };
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::enter_mission(
            &mut game,
            Mission {
                hero: Hero::Ayame,
                stage: 1,
                layout: 0,
                difficulty: 1,
            },
        )?;
        let [x, y, z] = game.actors().iter().find(|a| a.id == 23).unwrap().position;
        game.move_player(0, [x, y, z - 100.])?;
        let mut settings = Settings::default();
        settings.graphics.blood.severed = 100;
        settings.graphics.blood.severed_seconds = 1;
        let mut full = weather::Environment::default();
        let mut sparse = weather::Environment::default();
        let mut less = settings.clone();
        less.graphics.blood.severed = 25;
        let mut gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        for tick in 0..=145 {
            let pad = Pad {
                buttons: if tick % 20 == 10 { Pad::X } else { 0 },
                ..Default::default()
            };
            game.tick([Some(pad), None, None, None])?;
            let before = *game.state();
            full.blood.advance(&game, &settings.graphics.blood);
            sparse.blood.advance(&game, &less.graphics.blood);
            let camera = game.frame().primary_view().unwrap().matrix();
            let particles = |env: &weather::Environment, s: &Settings| {
                let mut out = Vec::new();
                env.blood
                    .append(&game, &s.graphics.blood, (camera, 0), None, &mut out);
                out
            };
            let drops = particles(&full, &settings);
            if !(74..134).contains(&tick) {
                assert!(drops.is_empty(), "tick {tick}");
            }
            if tick == 74 {
                assert_eq!(game.separations().len(), 1);
                let [a, b] = game.separations()[0].positions();
                let centers = [a, b].map(|v| camera * (v * glam::vec3(1., -1., 1.)).extend(1.));
                for center in centers {
                    assert!(drops.chunks_exact(6).any(|p| {
                        let midpoint =
                            (glam::Vec4::from(p[0].clip) + glam::Vec4::from(p[5].clip)) * 0.5;
                        (midpoint - center).abs().max_element() < 0.03
                    }));
                }
                assert!(drops.len() > particles(&sparse, &less).len());
            }
            if tick == 104 {
                let [a, b] = game.separations()[0].positions();
                assert!(a.distance(b) > 50.);
                let side = inspection::projection(
                    &game,
                    crate::debug::camera::Camera {
                        position: (a + b) * 0.5 + glam::vec3(0., -75., 265.),
                        yaw: std::f32::consts::PI,
                        pitch: -0.275,
                        fov: 52.,
                    },
                );
                let mut draw =
                    |name: &str, s: &Settings, env: &weather::Environment| -> Result<Vec<u8>> {
                        gpu.draw(&game, &image, env, s, &Debug::default(), side)?;
                        if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                            let file = PathBuf::from(dir).join(format!("rfd-separated-{name}.png"));
                            crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
                        }
                        crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
                    };
                let original = draw("original", &Settings::default(), &full)?;
                let modern = draw("modern", &settings, &full)?;
                assert!(modern != original && modern != draw("low", &less, &sparse)?);
                full.blood.advance(&game, &settings.graphics.blood);
                assert!(particles(&full, &settings) == drops);
                for (style, name) in [
                    (BloodStyle::Original, "atlas"),
                    (BloodStyle::OriginalHd, "hd"),
                ] {
                    settings.graphics.blood.severed_style = style;
                    full.blood.advance(&game, &settings.graphics.blood);
                    let textured = draw(name, &settings, &full)?;
                    assert!(textured != modern && textured != original);
                }
                settings.retro = true;
                assert!(draw("retro", &settings, &full)? == original);
                settings.retro = false;
                sparse.blood.clear();
                assert!(draw("clear", &less, &sparse)? == original);
            }
            if tick > 104 {
                assert!(particles(&sparse, &less).is_empty());
            }
            assert_eq!(before, *game.state());
        }
        Ok(())
    }
}
