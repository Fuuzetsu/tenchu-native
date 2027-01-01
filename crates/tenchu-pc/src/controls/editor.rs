use super::{
    Controls,
    bindings::{Bindings, PadInput, Target},
};
use winit::keyboard::KeyCode;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Device {
    #[default]
    Keyboard,
    Controller,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Capture {
    target: Target,
    slot: usize,
    device: Device,
}

#[derive(Default)]
pub struct Editor {
    pub open: bool,
    pub notice: String,
    device: Device,
    capture: Option<Capture>,
    filter: String,
    setup: bool,
    reset: bool,
}

impl Controls {
    pub fn capturing(&self) -> bool {
        self.editor.open && self.editor.capture.is_some()
    }

    pub fn cancel_capture(&mut self) {
        self.editor.capture = None;
    }

    pub fn close_editor(&mut self) {
        self.editor.open = false;
        self.editor.reset = false;
        self.editor.filter.clear();
        self.editor.setup = false;
        self.cancel_capture();
        self.clear();
    }

    pub fn editor_key(&mut self, code: KeyCode) {
        if code == KeyCode::Escape {
            if self.capturing() {
                self.cancel_capture();
            } else {
                self.close_editor();
            }
        } else if let Some(Capture {
            target,
            slot,
            device: Device::Keyboard,
        }) = self.editor.capture
        {
            match self.bindings.bind_key(target, slot, code) {
                Ok(()) => {
                    self.cancel_capture();
                    self.save_bindings();
                }
                Err(error) => self.editor.notice = error,
            }
        }
    }

    pub(super) fn editor_button(&mut self, input: PadInput) {
        if let Some(Capture {
            target,
            slot,
            device: Device::Controller,
        }) = self.editor.capture
        {
            self.bindings.bind_controller(target, slot, input);
            self.cancel_capture();
            self.save_bindings();
        }
    }

    pub fn show_bindings(&mut self, ctx: &egui::Context) {
        if !self.editor.open {
            return;
        }
        let capture = self.editor.capture;
        let changed = self.draw_bindings(ctx);
        if changed {
            self.save_bindings();
        }
        if capture != self.editor.capture || !self.editor.open {
            self.clear();
        }
    }
}

impl Controls {
    fn action_label(&self, target: Target) -> Option<&'static str> {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(ports) = &self.xbox {
            return if ports.ps2 {
                super::kurenai::label(target, self.editor.device == Device::Keyboard)
            } else {
                super::xbox::label(target)
            };
        }
        (!target.xbox_only()).then(|| target.description().0)
    }

    fn binding_label(&self, target: Target, slot: usize) -> Option<String> {
        let row = &self.bindings.0[&target];
        match self.editor.device {
            Device::Keyboard => {
                row.keys[slot].map(|key| format!("{key:?}").trim_start_matches("Key").to_owned())
            }
            Device::Controller => row.controller[slot].map(PadInput::label),
        }
    }

    fn binding_slot(
        &mut self,
        ui: &mut egui::Ui,
        target: Target,
        slot: usize,
        label: Option<&str>,
        width: f32,
    ) -> bool {
        let device = self.editor.device;
        let capture = Capture {
            target,
            slot,
            device,
        };
        let listening = self.editor.capture == Some(capture);
        let text = if listening {
            "Press input…"
        } else {
            label.unwrap_or("Unbound")
        };
        let clear_size = ui.spacing().interact_size.y.max(24.);
        let size = [width - clear_size - ui.spacing().item_spacing.x, clear_size];
        let response = ui.add_sized(size, egui::Button::new(text).wrap().selected(listening));
        if response.clicked() {
            self.editor.capture = (!listening).then_some(capture);
            self.editor.notice.clear();
            self.editor.reset = false;
            response.surrender_focus();
        }
        let clear = ui.add_enabled(
            label.is_some(),
            egui::Button::new("×").min_size(egui::Vec2::splat(clear_size)),
        );
        if !clear.on_hover_text("Clear this binding").clicked() {
            return false;
        }
        let row = self.bindings.0.get_mut(&target).unwrap();
        match device {
            Device::Keyboard => row.keys[slot] = None,
            Device::Controller => row.controller[slot] = None,
        }
        self.cancel_capture();
        true
    }

    fn binding_list(&mut self, ui: &mut egui::Ui) -> bool {
        let width = ui.available_width();
        let stacked = width < 500.;
        let gap = ui.spacing().item_spacing.x;
        let name_width = if stacked {
            0.
        } else {
            (width * 0.36).min(310.) + gap
        };
        let slot_width = (width - name_width - gap) * 0.5;
        let mut changed = false;
        ui.horizontal(|ui| {
            if !stacked {
                ui.add_sized(
                    [name_width - gap, 20.],
                    egui::Label::new("Action").halign(egui::Align::Min),
                );
            }
            ui.add_sized([slot_width, 20.], egui::Label::new("Primary"));
            ui.add_sized([slot_width, 20.], egui::Label::new("Alternate"));
        });
        let query = self.editor.filter.to_lowercase();
        let mut count = 0;
        for target in Target::ALL {
            let Some(name) = self.action_label(target) else {
                continue;
            };
            let labels = [0, 1].map(|slot| self.binding_label(target, slot));
            if !query.is_empty() {
                let text = format!(
                    "{name} {} {}",
                    labels[0].as_deref().unwrap_or("Unbound"),
                    labels[1].as_deref().unwrap_or("Unbound")
                )
                .to_lowercase();
                if !query.split_whitespace().all(|word| text.contains(word)) {
                    continue;
                }
            }
            ui.push_id(target as usize, |ui| {
                let fill = if count & 1 == 0 {
                    ui.visuals().faint_bg_color
                } else {
                    egui::Color32::TRANSPARENT
                };
                egui::Frame::NONE.fill(fill).show(ui, |ui| {
                    if stacked {
                        ui.strong(name);
                    }
                    ui.horizontal(|ui| {
                        if !stacked {
                            ui.allocate_ui_with_layout(
                                egui::vec2(name_width - gap, 20.),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.set_width(name_width - gap);
                                    ui.add(egui::Label::new(name).wrap());
                                },
                            );
                        }
                        for (slot, label) in labels.iter().enumerate() {
                            changed |=
                                self.binding_slot(ui, target, slot, label.as_deref(), slot_width);
                        }
                    });
                });
            });
            count += 1;
        }
        if count == 0 {
            ui.label("No matching controls. Try another name or binding.");
        }
        changed
    }

    fn binding_help(&mut self, ui: &mut egui::Ui) {
        ui.label("Select a slot, then press a key, button or stick direction. Assigning an input moves it from its previous action. Use × to clear a slot. Changes save for this game only.");
        ui.weak("Escape cancels capture. Enter, Escape and F1–F12 keep their shortcuts. Backspace keeps cutscene fast-forward. Keyboard bindings use physical key positions.");
        #[cfg(not(target_arch = "wasm32"))]
        if self.xbox.is_some() {
            self.xbox_editor(ui);
            return;
        }
        if self.runtime == crate::settings::runtime::Runtime::Tenchu2 {
            ui.weak("Original T2 controls use Circle to guard/dash and R1 to crouch. Change Shift / Circle action under Movement.");
        } else {
            ui.weak("Actions are shown for original layout 1. Other original layouts still apply. Under Movement, Shift / Circle action follows the moveset. T1 crouches. T2 guards or dashes, with R1 for crouch. With optional R1 guard in T1, press a fresh direction to dash or hold crouch to roll.");
            ui.weak("Next combat style starts unbound. Choose at least two slots under Player model and switch while standing or moving freely.");
        }
        ui.weak("Choose confirm and back under General → Menu buttons. Changing the gameplay stance keeps the same menu buttons.");
    }

    fn draw_bindings(&mut self, ctx: &egui::Context) -> bool {
        let title = format!("Controls · {}", self.runtime.title());
        let mut changed = false;
        let closed =
            crate::settings::surface::editor(ctx, &title, "control-bindings", [746., 620.], |ui| {
                let narrow = ui.available_width() < 550.;
                let mut reset_view = false;
                let tabs = |ui: &mut egui::Ui, this: &mut Self| {
                    ui.spacing_mut().button_padding.x = 5.;
                    let mut changed = false;
                    for (device, label) in [
                        (Device::Keyboard, "Keyboard"),
                        (Device::Controller, "Controller"),
                    ] {
                        if ui
                            .selectable_label(
                                !this.editor.setup && this.editor.device == device,
                                label,
                            )
                            .clicked()
                        {
                            this.editor.device = device;
                            this.editor.setup = false;
                            changed = true;
                        }
                    }
                    if ui
                        .selectable_label(this.editor.setup, "Setup & help")
                        .clicked()
                    {
                        this.editor.setup = true;
                        changed = true;
                    }
                    changed
                };
                let filter = |ui: &mut egui::Ui, this: &mut Self| {
                    let enabled = !this.capturing();
                    !this.editor.setup
                        && crate::settings::surface::filter(
                            ui,
                            &mut this.editor.filter,
                            "Find an action or binding",
                            enabled,
                        )
                        .changed()
                };
                ui.horizontal(|ui| {
                    if tabs(ui, self) {
                        self.cancel_capture();
                        self.editor.reset = false;
                        self.editor.notice.clear();
                        reset_view = true;
                    }
                    if !narrow {
                        reset_view |= filter(ui, self);
                    }
                });
                self.test_keyboard_active = false;
                if self.editor.setup {
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .id_salt("control-setup")
                        .show(ui, |ui| {
                            self.binding_help(ui);
                            ui.separator();
                            ui.strong("Controller connection and input test");
                            self.controller_ui(ui);
                        });
                    return;
                }
                if narrow {
                    ui.horizontal(|ui| {
                        reset_view |= filter(ui, self);
                    });
                }
                if self.capturing() {
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Cancel").clicked() {
                            self.cancel_capture();
                        }
                        ui.strong("Release held inputs, then press the new input.");
                    });
                }
                if !self.editor.notice.is_empty() {
                    ui.label(&self.editor.notice);
                }
                ui.separator();
                let height = (ui.available_height() - ui.spacing().interact_size.y - 24.).max(52.);
                let mut list = egui::ScrollArea::vertical()
                    .id_salt("binding-rows")
                    .max_height(height)
                    .auto_shrink([false, false]);
                if reset_view {
                    list = list.vertical_scroll_offset(0.);
                }
                list.show(ui, |ui| {
                    changed |= self.binding_list(ui);
                });
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    let device = match self.editor.device {
                        Device::Keyboard => "keyboard",
                        Device::Controller => "controller",
                    };
                    if self.editor.reset {
                        if ui.button(format!("Reset {device}?")).clicked() {
                            for (target, default) in Bindings::default().0 {
                                let row = self.bindings.0.get_mut(&target).unwrap();
                                match self.editor.device {
                                    Device::Keyboard => row.keys = default.keys,
                                    Device::Controller => row.controller = default.controller,
                                }
                            }
                            self.editor.reset = false;
                            changed = true;
                        }
                        if ui.button("Cancel").clicked() {
                            self.editor.reset = false;
                        }
                    } else if ui.button(format!("Reset {device}…")).clicked() {
                        self.cancel_capture();
                        self.editor.reset = true;
                    }
                    if !narrow {
                        ui.weak("Saved automatically for this game");
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Done").clicked() {
                            self.editor.open = false;
                        }
                    });
                });
            });
        if closed || !self.editor.open {
            self.close_editor();
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_core::input;

    #[test]
    fn controls_resize_and_filter_in_a_short_window() {
        use egui::{Event, Modifiers, PointerButton, Pos2, Rect, vec2};
        let ctx = egui::Context::default();
        crate::fonts::install(&ctx);
        let mut controls = Controls::default();
        controls.editor.open = true;
        let large = vec2(1240., 900.);
        let frame = |c: &mut Controls, size, events| {
            let screen = Rect::from_min_size(Pos2::ZERO, size);
            let output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ctx| c.show_bindings(ctx),
            );
            let id = crate::settings::surface::id_for_screen(&ctx, "control-bindings");
            let window = ctx.memory(|memory| memory.area_rect(id).unwrap());
            let labels = output
                .shapes
                .into_iter()
                .filter_map(|shape| {
                    let egui::Shape::Text(t) = shape.shape else {
                        return None;
                    };
                    let rect = t.visual_bounding_rect();
                    screen
                        .intersect(shape.clip_rect)
                        .expand(1.)
                        .contains_rect(rect)
                        .then(|| t.galley.job.text.clone())
                })
                .collect::<Vec<_>>();
            (window, labels)
        };
        let pointer = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        for _ in 0..4 {
            frame(&mut controls, large, vec![]);
        }
        let (original, _) = frame(&mut controls, large, vec![]);
        let p = original.right_bottom() - vec2(4., 4.);
        let q = p + vec2(104., 65.);
        frame(&mut controls, large, vec![Event::PointerMoved(p)]);
        frame(&mut controls, large, vec![pointer(p, true)]);
        frame(&mut controls, large, vec![Event::PointerMoved(q)]);
        frame(&mut controls, large, vec![pointer(q, false)]);
        let (expanded, _) = frame(&mut controls, large, vec![]);
        assert!(
            expanded.width() > original.width() + 60.
                && expanded.height() > original.height() + 30.,
            "{original:?} to {expanded:?}"
        );
        for small in [vec2(640., 360.), vec2(320., 510.)] {
            controls.editor.filter.clear();
            for _ in 0..4 {
                frame(&mut controls, small, vec![]);
            }
            let (_, labels) = frame(&mut controls, small, vec![]);
            for name in [
                "Keyboard",
                "Controller",
                "Setup & help",
                "Forward / up",
                "Backward / down",
                "Done",
            ] {
                assert!(
                    labels.iter().any(|s| s == name),
                    "{small} {name} {labels:?}"
                );
            }
            controls.editor.filter = "jump".into();
            let (_, labels) = frame(&mut controls, small, vec![]);
            assert!(
                labels.iter().any(|s| s == "Space") && !labels.iter().any(|s| s == "Forward / up"),
                "{small} {labels:?}"
            );
        }
        for _ in 0..3 {
            frame(&mut controls, large, vec![]);
        }
        let (restored, _) = frame(&mut controls, large, vec![]);
        assert!((expanded.size() - restored.size()).length() < 3.);
    }

    #[test]
    fn captures_save_without_playing_the_input_and_escape_cancels_without_saving() {
        let path =
            std::env::temp_dir().join(format!("tenchu-bindings-{}.json", std::process::id()));
        let mut controls = Controls {
            bindings_path: Some(path.clone()),
            ..Default::default()
        };
        controls.editor.open = true;
        controls.editor.capture = Some(Capture {
            target: Target::Cross,
            slot: 0,
            device: Device::Keyboard,
        });
        controls.editor_key(KeyCode::Enter);
        assert!(controls.capturing());
        controls.editor_key(KeyCode::KeyK);
        assert!(!controls.capturing());
        assert_eq!(controls.buttons(), 0);
        let saved = std::fs::read(&path).unwrap();
        assert_eq!(
            Bindings::decode(&saved).unwrap().key(KeyCode::KeyK) as u16,
            input::CROSS
        );
        controls.editor.capture = Some(Capture {
            target: Target::Square,
            slot: 0,
            device: Device::Keyboard,
        });
        controls.editor_key(KeyCode::Escape);
        assert!(controls.editor.open);
        assert!(!controls.capturing());
        assert_eq!(std::fs::read(&path).unwrap(), saved);
        controls.editor.capture = Some(Capture {
            target: Target::Cross,
            slot: 0,
            device: Device::Controller,
        });
        controls.editor_button(PadInput::Button(gilrs::Button::RightThumb));
        let restored = Bindings::decode(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(
            restored.controller(|b| b == gilrs::Button::RightThumb, [0; 4]) as u16,
            input::CROSS
        );
        assert_eq!(controls.buttons(), 0);
        controls.editor_key(KeyCode::Escape);
        assert!(!controls.editor.open);
        controls.key(KeyCode::KeyK, true);
        controls.key(KeyCode::KeyK, false);
        assert_eq!(controls.buttons(), input::CROSS);
        assert_eq!(controls.buttons(), 0);
        std::fs::remove_file(path).unwrap();
    }
}
