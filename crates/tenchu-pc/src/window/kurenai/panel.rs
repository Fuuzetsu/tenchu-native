use super::{Session, Window, WindowEvent};
use crate::settings;
use wgpu::Texture;

pub(super) struct Panel {
    context: egui::Context,
    state: egui_winit::State,
    overlay: egui_wgpu::Renderer,
}

impl Panel {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, window: &Window) -> Self {
        let context = egui::Context::default();
        crate::fonts::install(&context);
        let state = egui_winit::State::new(
            context.clone(),
            egui::ViewportId::ROOT,
            window,
            Some(window.scale_factor() as f32),
            window.theme(),
            None,
        );
        let overlay = egui_wgpu::Renderer::new(device, format, None, 1, false);
        Self {
            context,
            state,
            overlay,
        }
    }

    pub fn event(&mut self, window: &Window, event: &WindowEvent) {
        let _ = self.state.on_window_event(window, event);
    }

    pub fn run(&mut self, session: &mut Session, window: &Window) -> egui::FullOutput {
        let input = self.state.take_egui_input(window);
        self.context.run(input, |ctx| {
            if session.launcher.is_some() {
                session.launcher_ui(ctx);
            } else if session.panel.open {
                session.navigation(ctx);
                let edits = settings::overlay::show(
                    ctx,
                    &mut session.panel,
                    settings::overlay::State {
                        runtime: settings::runtime::Runtime::Kurenai,
                        settings: &session.settings,
                        debug: &session.debug,
                        paused: session.paused,
                        lights: 0,
                        samples: &[1],
                    },
                    Some(&session.presets.library),
                    None,
                );
                for edit in edits {
                    session.edit(edit);
                }
                if let Some(choice) = session.presets.show(ctx, &session.settings) {
                    session.edit(settings::overlay::Edit::Preset(choice));
                }
                session.controls.show_bindings(ctx);
                if !session.panel.open {
                    session.reset_input();
                }
            } else if !session.debug.photo_mode {
                if session.settings.show_fps {
                    egui::Area::new("kurenai-fps".into())
                        .anchor(egui::Align2::RIGHT_TOP, [-12., 12.])
                        .show(ctx, |ui| {
                            ui.label(format!("{:.0} FPS", session.fps));
                        });
                }
                if let Some(message) = &session.notice {
                    egui::Area::new("kurenai-notice".into())
                        .anchor(egui::Align2::CENTER_BOTTOM, [0., -24.])
                        .show(ctx, |ui| {
                            egui::Frame::popup(ui.style()).show(ui, |ui| {
                                ui.label(message);
                            });
                        });
                }
            }
        })
    }

    pub fn paint(
        &mut self,
        window: &Window,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &Texture,
        capture: Option<&Texture>,
        output: egui::FullOutput,
    ) {
        self.state
            .handle_platform_output(window, output.platform_output);
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [frame.width(), frame.height()],
            pixels_per_point: output.pixels_per_point,
        };
        let jobs = self
            .context
            .tessellate(output.shapes, output.pixels_per_point);
        for (id, delta) in &output.textures_delta.set {
            self.overlay.update_texture(device, queue, *id, delta);
        }
        if !jobs.is_empty() {
            let mut encoder = device.create_command_encoder(&Default::default());
            let buffers = self
                .overlay
                .update_buffers(device, queue, &mut encoder, &jobs, &screen);
            for texture in std::iter::once(frame).chain(capture) {
                let view = texture.create_view(&Default::default());
                let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Kurenai tools"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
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
            }
            queue.submit(buffers.into_iter().chain([encoder.finish()]));
        }
        for id in &output.textures_delta.free {
            self.overlay.free_texture(id);
        }
    }
}
