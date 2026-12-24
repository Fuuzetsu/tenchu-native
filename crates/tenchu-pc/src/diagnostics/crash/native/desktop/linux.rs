//! The portable archive can run without Zenity, which rfd uses for Linux
//! message boxes. Prefer a system dialog even if the GPU caused the crash.
use super::{Command, Dialogs, HEADING, Path, SHARING, TITLE};
use std::sync::Arc;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    platform::run_on_demand::EventLoopExtRunOnDemand,
    window::{Window, WindowId},
};

impl Dialogs {
    pub(super) fn show(&mut self, text: &str, path: &Path) {
        for (tool, args) in [
            (
                "zenity",
                &["--error", "--no-markup", "--title", TITLE, "--text", text][..],
            ),
            ("kdialog", &["--title", TITLE, "--error", text][..]),
        ] {
            if Command::new(tool)
                .args(args)
                .status()
                .is_ok_and(|s| matches!(s.code(), Some(0 | 1)))
            {
                return;
            }
        }
        if self.events.is_none() {
            self.events = EventLoop::new().ok();
        }
        if let Some(events) = &mut self.events {
            let _ = events.run_app_on_demand(&mut Dialog { path, view: None });
        }
    }
}

struct Dialog<'a> {
    path: &'a Path,
    view: Option<View>,
}

impl ApplicationHandler for Dialog<'_> {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        match View::new(events) {
            Ok(view) => self.view = Some(view),
            Err(e) => {
                eprintln!("Cannot open report window: {e}");
                events.exit();
            }
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(view) = &mut self.view else { return };
        if view.input.on_window_event(&view.window, &event).repaint {
            view.window.request_redraw();
        }
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::RedrawRequested if !view.draw(self.path) => events.exit(),
            _ => {}
        }
    }
}

struct View {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    gpu: egui_wgpu::RenderState,
    input: egui_winit::State,
    size: [u32; 2],
}

impl View {
    fn new(events: &ActiveEventLoop) -> Result<Self, Box<dyn std::error::Error>> {
        let window = Arc::new(
            events.create_window(
                crate::app_icon::window_attributes()
                    .with_title(TITLE)
                    .with_inner_size(winit::dpi::LogicalSize::new(580., 300.)),
            )?,
        );
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(window.clone())?;
        let gpu = pollster::block_on(egui_wgpu::RenderState::create(
            &Default::default(),
            &instance,
            Some(&surface),
            None,
            1,
            false,
        ))?;
        let ctx = egui::Context::default();
        crate::fonts::install(&ctx);
        ctx.set_zoom_factor(1.2);
        let input = egui_winit::State::new(
            ctx,
            egui::ViewportId::ROOT,
            window.as_ref(),
            Some(window.scale_factor() as f32),
            window.theme(),
            None,
        );
        window.request_redraw();
        Ok(Self {
            window,
            surface,
            gpu,
            input,
            size: [0; 2],
        })
    }

    fn draw(&mut self, path: &Path) -> bool {
        let size: [u32; 2] = self.window.inner_size().into();
        if size.contains(&0) {
            return true;
        }
        if size != self.size {
            let Some(mut config) =
                self.surface
                    .get_default_config(&self.gpu.adapter, size[0], size[1])
            else {
                return false;
            };
            config.format = self.gpu.target_format;
            self.surface.configure(&self.gpu.device, &config);
            self.size = size;
        }
        let Ok(frame) = self.surface.get_current_texture() else {
            return false;
        };
        let ctx = self.input.egui_ctx().clone();
        let mut close = false;
        let output = ctx.run(self.input.take_egui_input(&self.window), |ctx| {
            close = ctx.input(|i| i.key_pressed(egui::Key::Escape));
            egui::CentralPanel::default()
                .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(18))
                .show(ctx, |ui| {
                    ui.heading(HEADING);
                    ui.add_space(10.);
                    ui.label("Crash report saved to");
                    egui::ScrollArea::vertical()
                        .max_height((ui.available_height() - 115.).max(42.))
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(path.to_string_lossy())
                                        .monospace()
                                        .strong(),
                                )
                                .wrap()
                                .selectable(true),
                            );
                        });
                    ui.add_space(10.);
                    ui.label(SHARING);
                    ui.add_space(14.);
                    ui.horizontal(|ui| {
                        if ui.button("Copy path").clicked() {
                            ctx.copy_text(path.to_string_lossy().into_owned());
                        }
                        close |= ui.button("Close").clicked();
                    });
                });
        });
        self.input
            .handle_platform_output(&self.window, output.platform_output);
        let pixels_per_point = output.pixels_per_point;
        let jobs = ctx.tessellate(output.shapes, pixels_per_point);
        let mut renderer = self.gpu.renderer.write();
        let device = &self.gpu.device;
        let queue = &self.gpu.queue;
        for (id, image) in &output.textures_delta.set {
            renderer.update_texture(device, queue, *id, image);
        }
        let target = frame.texture.create_view(&Default::default());
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: size,
            pixels_per_point,
        };
        crate::renderer::draw_interface(device, queue, &target, &mut renderer, &jobs, &screen);
        frame.present();
        for id in output.textures_delta.free {
            renderer.free_texture(&id);
        }
        !close
    }
}
