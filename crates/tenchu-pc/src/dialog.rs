//! A short-lived native dialog on the caller's winit event loop.
use std::sync::Arc;
#[cfg(not(target_os = "android"))]
use winit::{
    application::ApplicationHandler, event::WindowEvent, event_loop::EventLoop,
    platform::run_on_demand::EventLoopExtRunOnDemand, window::WindowId,
};
use winit::{event_loop::ActiveEventLoop, window::Window};

#[cfg(not(target_os = "android"))]
pub(crate) trait Content {
    /// Return true to dismiss the window.
    fn paint(&mut self, ctx: &egui::Context) -> bool;
    fn about_to_wait(&mut self, _window: &Window, _events: &ActiveEventLoop) {}
}

#[cfg(not(target_os = "android"))]
pub(crate) fn show(
    events: &mut EventLoop<()>,
    title: &str,
    size: [f64; 2],
    content: &mut dyn Content,
) -> tenchu_assets::Result<()> {
    let mut dialog = Dialog {
        title,
        size,
        content,
        view: None,
        result: Ok(()),
    };
    let result = events.run_app_on_demand(&mut dialog);
    events.set_control_flow(winit::event_loop::ControlFlow::Wait);
    result.map_err(|e| e.to_string())?;
    dialog.result
}

#[cfg(not(target_os = "android"))]
struct Dialog<'a> {
    title: &'a str,
    size: [f64; 2],
    content: &'a mut dyn Content,
    view: Option<View>,
    result: tenchu_assets::Result<()>,
}

#[cfg(not(target_os = "android"))]
impl ApplicationHandler for Dialog<'_> {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.view.is_some() {
            return;
        }
        match View::new(events, self.title, self.size) {
            Ok(view) => self.view = Some(view),
            Err(e) => {
                self.result = Err(e.to_string());
                events.exit();
            }
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        if let Some(view) = &self.view {
            self.content.about_to_wait(&view.window, events);
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(view) = &mut self.view else { return };
        if id != view.window.id() {
            return;
        }
        if view.input.on_window_event(&view.window, &event).repaint {
            view.window.request_redraw();
        }
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::RedrawRequested => match view.draw(|ctx, _| self.content.paint(ctx)) {
                Ok(false) => {}
                Ok(true) => events.exit(),
                Err(error) => {
                    self.result = Err(error);
                    events.exit();
                }
            },
            _ => {}
        }
    }
}

pub(crate) struct View {
    pub(crate) window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    gpu: egui_wgpu::RenderState,
    pub(crate) input: egui_winit::State,
    size: [u32; 2],
    vsync: bool,
}

impl View {
    #[cfg(not(target_os = "android"))]
    pub(crate) fn new(
        events: &ActiveEventLoop,
        title: &str,
        size: [f64; 2],
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let size = winit::dpi::LogicalSize::<f64>::from(size);
        Self::with_attributes(
            events,
            crate::app_icon::window_attributes()
                .with_title(title)
                .with_inner_size(size)
                .with_min_inner_size(size),
            1.2,
        )
    }

    pub(crate) fn game(
        events: &ActiveEventLoop,
        title: &str,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Self::with_attributes(
            events,
            crate::app_icon::window_attributes()
                .with_title(title)
                .with_inner_size(crate::window::GAME_WINDOW_SIZE),
            1.,
        )
    }

    fn with_attributes(
        events: &ActiveEventLoop,
        attributes: winit::window::WindowAttributes,
        zoom: f32,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let window = Arc::new(events.create_window(attributes)?);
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
        ctx.set_zoom_factor(zoom);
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
            vsync: true,
        })
    }

    pub(crate) fn set_vsync(&mut self, enabled: bool) {
        if enabled != self.vsync {
            self.vsync = enabled;
            self.size = [0; 2];
        }
    }

    pub(crate) fn draw(
        &mut self,
        mut paint: impl FnMut(&egui::Context, &egui_wgpu::RenderState) -> bool,
    ) -> tenchu_assets::Result<bool> {
        let size: [u32; 2] = self.window.inner_size().into();
        if size.contains(&0) {
            return Ok(false);
        }
        if size != self.size {
            let Some(mut config) =
                self.surface
                    .get_default_config(&self.gpu.adapter, size[0], size[1])
            else {
                return Err("Cannot configure the dialog surface".into());
            };
            config.format = self.gpu.target_format;
            if !self.vsync {
                config.present_mode = wgpu::PresentMode::AutoNoVsync;
            }
            self.surface.configure(&self.gpu.device, &config);
            self.size = size;
        }
        let frame = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(
                wgpu::SurfaceError::Outdated
                | wgpu::SurfaceError::Lost
                | wgpu::SurfaceError::Timeout,
            ) => {
                self.size = [0; 2];
                self.window.request_redraw();
                return Ok(false);
            }
            Err(error) => return Err(error.to_string()),
        };
        let ctx = self.input.egui_ctx().clone();
        let mut close = false;
        let output = ctx.run(self.input.take_egui_input(&self.window), |ctx| {
            close = paint(ctx, &self.gpu);
        });
        if output
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .is_some_and(|output| output.repaint_delay.is_zero())
        {
            self.window.request_redraw();
        }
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
        Ok(close)
    }
}
