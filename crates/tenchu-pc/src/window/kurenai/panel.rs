use super::{Session, Window, WindowEvent};
use crate::settings;
use wgpu::Texture;

#[path = "panel/guide.rs"]
mod guide;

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

    pub fn touch(&self, session: &mut Session, t: &winit::event::Touch) -> bool {
        use crate::touch::Action;
        use winit::keyboard::KeyCode as Key;
        let point =
            egui::pos2(t.location.x as f32, t.location.y as f32) / self.context.pixels_per_point();
        let (handled, action) = session.touch.event(t.id, t.phase, point);
        session.controls.touch(session.touch.sample());
        if let Some(action) = action {
            let key = match action {
                Action::Settings => Key::F1,
                Action::Pause => Key::F3,
                Action::QuickMenu => Key::F6,
                Action::Back => Key::Escape,
                Action::Recenter => {
                    session.recenter_orbit();
                    return handled;
                }
            };
            session.key(key, true);
            session.key(key, false);
        }
        handled
    }

    pub fn run(
        &mut self,
        session: &mut Session,
        window: &Window,
        graphics: &mut super::Graphics,
    ) -> egui::FullOutput {
        let input = self.state.take_egui_input(window);
        #[cfg(target_os = "android")]
        let (input, edited) = crate::android::text_input(&self.context, input);
        let output = self.context.run(input, |ctx| {
            if session.benchmarks.active() {
                session.benchmarks.show(ctx);
                if !session.benchmarks.active() {
                    session.reset_input();
                }
                return;
            }
            if let Some(hint) = session.selection_guide() {
                guide::draw(
                    ctx,
                    hint,
                    session.settings.show_fps && !session.multiplayer.active(),
                    session.guide_keyboard(),
                    session
                        .campaign
                        .menu_buttons(session.settings.menu_buttons()),
                );
            }
            if session.multiplayer.active() {
                if let Some(event) = session
                    .multiplayer
                    .show(ctx, || self.state.clipboard_text())
                {
                    session.room_action(event);
                }
            } else if session.randomizer.open() {
                session.show_randomizer(ctx);
            } else if session.launcher.is_some() {
                session.launcher_ui(ctx);
            } else if session.panel.open || session.rewind.preview {
                if session.panel.open {
                    session.navigation(ctx);
                    if session.panel.page == settings::menu::Page::PlayerModel {
                        session
                            .wardrobe
                            .gallery(&session.campaign.assets, &mut session.panel, ctx);
                    }
                    if session.panel.page == settings::menu::Page::Actor {
                        session.actor_catalog();
                    }
                }
                let lights = if session.panel.page == settings::menu::Page::Lighting
                    && let Some(world) = session.campaign.world()
                {
                    session.options().stage_lights(world).len()
                } else {
                    0
                };
                let edits = settings::overlay::show(
                    ctx,
                    &mut session.panel,
                    settings::overlay::State {
                        runtime: settings::runtime::Runtime::Kurenai,
                        settings: &session.settings,
                        debug: &session.debug,
                        paused: session.paused,
                        lights,
                        samples: &session.sample_counts,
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
            } else if !session.debug.photo_mode {
                if session.settings.show_fps {
                    egui::Area::new("kurenai-fps".into())
                        .anchor(egui::Align2::RIGHT_TOP, [-12., 12.])
                        .show(ctx, |ui| {
                            if let Some(w) = session.campaign.world() {
                                ui.label(format!(
                                    "{:.0} FPS · Tick {}",
                                    session.fps, w.mission.total_count
                                ));
                            } else {
                                ui.label(format!("{:.0} FPS", session.fps));
                            }
                        });
                }
                if session.campaign.at_title() {
                    egui::Area::new("kurenai-title".into())
                        .anchor(egui::Align2::CENTER_BOTTOM, [0., -6.])
                        .show(ctx, |ui| {
                            ui.set_max_width((ctx.screen_rect().width() - 12.).max(1.));
                            ui.horizontal_wrapped(|ui| {
                                if ui.button("◀ Return from Darkness").clicked() {
                                    session.destination = Some(super::Destination::Darkness);
                                }
                                if ui.button("Shinobi Gaisen ▶").clicked() {
                                    session.destination = Some(super::Destination::Gaisen);
                                }
                                if ui.button("Tenchu 2").clicked() {
                                    session.destination = Some(super::Destination::Tenchu2);
                                }
                                if !session.touch.visible(session.settings.touch) {
                                    use settings::menu::Item;
                                    for (name, item, on) in [
                                        (
                                            "English menus",
                                            Item::KurenaiEnglishMenus,
                                            session.settings.kurenai_english_menus,
                                        ),
                                        (
                                            "English subtitles",
                                            Item::KurenaiEnglishSubtitles,
                                            session.settings.kurenai_english_subtitles,
                                        ),
                                        (
                                            "English menu guide",
                                            Item::KurenaiMenuGuide,
                                            session.settings.kurenai_menu_guide,
                                        ),
                                    ] {
                                        if ui.add(egui::Button::new(name).selected(on)).clicked() {
                                            session.edit(settings::overlay::Edit::Change(item, 1));
                                        }
                                    }
                                    #[cfg(not(target_os = "android"))]
                                    ui.menu_button("Fatal Shadows", |ui| {
                                        fatal_shadows(ui, session, graphics);
                                    });
                                    if ui.button("Settings · F1").clicked() {
                                        session.key(super::KeyCode::F1, true);
                                    }
                                    if ui.button("Quick launcher · F6").clicked() {
                                        session.key(super::KeyCode::F6, true);
                                    }
                                }
                            });
                        });
                }
                if session.holding_death() {
                    egui::Area::new("kurenai-defeat".into())
                        .anchor(egui::Align2::CENTER_BOTTOM, [0., -24.])
                        .show(ctx, |ui| {
                            egui::Frame::popup(ui.style()).show(ui, |ui| {
                                if ui
                                    .button("Continue to Game Over  ·  Enter / Start")
                                    .clicked()
                                {
                                    session.confirm_death();
                                }
                            });
                        });
                } else if let Some(message) = &session.notice {
                    egui::Area::new("kurenai-notice".into())
                        .anchor(egui::Align2::CENTER_BOTTOM, [0., -24.])
                        .show(ctx, |ui| {
                            egui::Frame::popup(ui.style()).show(ui, |ui| {
                                ui.label(message);
                            });
                        });
                }
            }
            if session.settings.show_performance && !session.debug.photo_mode {
                let mut visible = true;
                session.performance.show(
                    ctx,
                    &mut visible,
                    session.panel.open,
                    graphics
                        .gpu
                        .device
                        .features()
                        .contains(crate::renderer::timing::FEATURES),
                    false,
                );
                if !visible {
                    session.edit(settings::overlay::Edit::Change(
                        settings::menu::Item::Performance,
                        1,
                    ));
                }
            }
            session.inspection(ctx, graphics);
            session.show_touch(ctx);
        });
        #[cfg(target_os = "android")]
        let output = crate::android::text_output(&self.context, output, edited);
        output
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

impl Session {
    fn guide_keyboard(&self) -> Option<&crate::controls::Controls> {
        (!self.touch.visible(self.settings.touch)).then_some(&self.controls)
    }

    pub(super) fn selection_guide(&self) -> Option<tenchu_kurenai::menu::Guide> {
        if !self.settings.kurenai_menu_guide || self.debug.photo_mode || self.rewind.preview {
            return None;
        }
        if self.multiplayer.open {
            return None;
        }
        let practice = self.campaign.world().is_some_and(|w| {
            !w.mission.game.paused && w.tutorial.as_ref().is_some_and(|lesson| lesson.playing())
        });
        if practice && !self.settings.show_hud {
            return None;
        }
        if let Some(slot) = self.network_view() {
            let mut hint = self.campaign.guide_with_keys(true, self.guide_keyboard())?;
            if slot != 0 {
                hint.controls = if practice {
                    &["Player one ends the lesson"]
                } else {
                    &["Player one chooses"]
                };
            }
            return Some(hint);
        }
        if self.menu_active() {
            return None;
        }
        self.campaign.guide_with_keys(false, self.guide_keyboard())
    }

    fn show_touch(&mut self, ctx: &egui::Context) {
        use crate::touch::Mode;
        if self.panel.touch_controls {
            self.touch.suspend();
            self.controls.touch(self.touch.sample());
            return;
        }
        let tools = if self.multiplayer.active() {
            self.multiplayer.open || self.network_view().is_none()
        } else {
            self.menu_active() || self.dialog.active() || self.rewind.preview
        };
        let mode = if self.debug.camera.is_some() {
            Mode::FreeCamera
        } else if self.paused {
            Mode::Paused
        } else if self
            .campaign
            .world()
            .is_some_and(|w| !w.mission.game.paused)
        {
            Mode::Gameplay
        } else {
            Mode::Menus
        };
        self.touch
            .layout(ctx.screen_rect(), self.settings.touch, mode, tools, true);
        self.controls.touch(self.touch.sample());
        if !self.debug.photo_mode || tools {
            self.touch.paint(ctx, self.settings.touch);
        }
    }
}

#[cfg(not(target_os = "android"))]
fn fatal_shadows(ui: &mut egui::Ui, session: &mut Session, graphics: &mut super::Graphics) {
    use crate::{kurenai::fatal_shadows, settings::menu::Item};
    ui.set_max_width(280.);
    ui.label("English subtitles for Japanese voices");
    if graphics.fatal_shadows.is_some() {
        ui.label("Using Fatal Shadows (USA) for English.");
        if ui.button("Remove imported subtitles").clicked() {
            ui.close_menu();
            match fatal_shadows::remove() {
                Ok(()) => {
                    graphics.fatal_shadows = None;
                    session.notice = Some("English will use the built-in translation.".into());
                }
                Err(e) => session.notice = Some(e),
            }
        }
    } else {
        ui.label("Use your own US disc for the official English script in story scenes and gallery replays.");
        if ui.button("Import subtitles from CHD or ISO…").clicked() {
            ui.close_menu();
            if let Some(path) = rfd::FileDialog::new()
                .set_title("Choose Tenchu Fatal Shadows (USA)")
                .add_filter("Fatal Shadows (SLUS-21129)", &["chd", "iso"])
                .pick_file()
            {
                match fatal_shadows::import(&path) {
                    Ok(captions) => {
                        graphics.fatal_shadows = Some(captions);
                        if !session.settings.kurenai_english_subtitles {
                            session.edit(settings::overlay::Edit::Change(
                                Item::KurenaiEnglishSubtitles,
                                1,
                            ));
                        }
                        session.notice = Some("Imported Fatal Shadows subtitles. Enable Subtitles under Options → Display.".into());
                    }
                    Err(e) => session.notice = Some(e),
                }
            }
        }
    }
}
