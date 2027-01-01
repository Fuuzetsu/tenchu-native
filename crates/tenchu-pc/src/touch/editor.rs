use super::*;
use egui::{Align2, Sense, Stroke, vec2};

pub(crate) struct Editor {
    draft: Settings,
    selected: usize,
    offset: Vec2,
    menus: bool,
}

impl Editor {
    pub(crate) fn new(settings: Settings) -> Self {
        Self {
            draft: settings,
            selected: Target::Button(input::CIRCLE.into()).slot(),
            offset: Vec2::ZERO,
            menus: false,
        }
    }

    // Only the explicit Save button changes the live overlay.
    pub(crate) fn show(
        &mut self,
        ctx: &egui::Context,
        controller: Controller,
        camera: bool,
        settings: &mut Settings,
    ) -> bool {
        let bounds = ctx.screen_rect();
        let mut preview = Overlay {
            controller,
            bandage: controller == Controller::Xbox,
            ..Overlay::default()
        };
        let mode = if self.menus {
            Mode::Menus
        } else {
            Mode::Gameplay
        };
        preview.layout(
            bounds,
            Settings {
                visibility: Visibility::Always,
                ..self.draft
            },
            mode,
            false,
            camera,
        );
        let find = |slot| preview.controls.iter().find(|c| c.target.slot() == slot);
        if find(self.selected).is_none() {
            self.selected = preview.controls[0].target.slot();
        }
        let gold = Color32::from_rgb(255, 201, 81);
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(Color32::from_black_alpha(160)))
            .show(ctx, |ui| {
                let response = ui.allocate_rect(bounds, Sense::click_and_drag());
                if response.clicked() || response.drag_started() {
                    let point = if response.drag_started() {
                        ctx.input(|i| i.pointer.press_origin())
                    } else {
                        response.interact_pointer_pos()
                    };
                    if let Some(at) = point
                        && let Some(control) = preview.at(at)
                    {
                        self.selected = control.target.slot();
                        self.offset = control.center - at;
                    } else {
                        self.offset = Vec2::INFINITY;
                    }
                }
                if response.dragged()
                    && self.offset.is_finite()
                    && let Some(pointer) = response.interact_pointer_pos()
                    && let Some(control) = find(self.selected)
                {
                    let pos = control.position(pointer + self.offset, bounds);
                    let mut uv = (pos - bounds.min) / bounds.size();
                    if self.draft.left_handed {
                        uv.x = 1. - uv.x;
                    }
                    self.draft.layout.controls[self.selected].position =
                        Some([uv.x, uv.y].map(|v| (v * 10000.).round() as u16));
                }
                preview.paint_controls(ui.painter(), &self.draft);
                for c in &preview.controls {
                    let color = if c.target.slot() == self.selected {
                        gold
                    } else {
                        Color32::from_white_alpha(85)
                    };
                    ui.painter()
                        .circle_stroke(c.center, c.radius, Stroke::new(2.0_f32, color));
                }
            });
        let mut done = false;
        let mut open = true;
        egui::Window::new("Touch layout")
            .open(&mut open)
            .default_pos(
                Align2::CENTER_CENTER
                    .align_size_within_rect(vec2(296., 223.), bounds)
                    .min,
            )
            .default_size([285., 223.])
            .max_size((bounds.size() - vec2(32., 58.)).max(vec2(130., 100.)))
            .resizable(true)
            .vscroll(true)
            .collapsible(true)
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Save").clicked() {
                        *settings = self.draft;
                        done = true;
                    }
                    if ui.button("Discard").clicked() {
                        done = true;
                    }
                    if ui.button("Reset all").clicked() {
                        self.draft.layout = Layout::default();
                    }
                });
                egui::ScrollArea::vertical()
                    .max_height((bounds.height() - 121.).max(65.))
                    .show(ui, |ui| {
                        ui.label(
                            "Drag a control to move it. Drag this title bar to move the panel.",
                        );
                        ui.horizontal_wrapped(|ui| {
                            ui.selectable_value(&mut self.menus, false, "Gameplay");
                            ui.selectable_value(&mut self.menus, true, "Menus");
                            egui::ComboBox::from_id_salt("button")
                                .selected_text(find(self.selected).unwrap().label)
                                .show_ui(ui, |ui| {
                                    for c in &preview.controls {
                                        ui.selectable_value(
                                            &mut self.selected,
                                            c.target.slot(),
                                            c.label,
                                        );
                                    }
                                });
                        });
                        let control = find(self.selected).unwrap();
                        let placement = &mut self.draft.layout.controls[self.selected];
                        let mut size = if placement.size == 0 {
                            100
                        } else {
                            placement.size
                        };
                        if ui
                            .add(egui::Slider::new(&mut size, 50..=200).text("Size %"))
                            .changed()
                        {
                            placement.size = size;
                        }
                        let mut opacity = if placement.opacity == 0 {
                            self.draft.opacity.clamp(15, 90) as u8
                        } else {
                            placement.opacity
                        };
                        if ui
                            .add(egui::Slider::new(&mut opacity, 5..=100).text("Opacity %"))
                            .changed()
                        {
                            placement.opacity = opacity;
                        }
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Reset control").clicked() {
                                *placement = Placement::default();
                                if let Target::Button(button) = control.target {
                                    self.draft.layout.hold &= !button;
                                }
                            }
                            if let Target::Button(button) = control.target
                                && !self.menus
                            {
                                let mut hold = self.draft.layout.hold & button != 0;
                                if ui.checkbox(&mut hold, "Tap to hold").changed() {
                                    self.draft.layout.hold ^= button;
                                }
                            }
                        });
                    });
            });
        !open || done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_edits_preview_only_and_saved_bounds_drive_hit_testing() {
        let settings = Settings {
            visibility: Visibility::Always,
            ..Default::default()
        };
        let mut live = settings;
        let mut editor = Editor::new(settings);
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(900., 430.));
        let start = Pos2::new(858., 320.);
        let end = Pos2::new(780., 205.);
        let mut frame = |events| {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    assert!(!editor.show(ctx, Controller::Xbox, true, &mut live));
                },
            );
        };
        let press = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        // Let egui measure the floating window and commit its hit regions.
        frame(vec![]);
        frame(vec![]);
        frame(vec![egui::Event::PointerMoved(start), press(start, true)]);
        frame(vec![egui::Event::PointerMoved(end)]);
        frame(vec![press(end, false)]);
        assert_eq!(settings, live);
        let mut overlay = Overlay {
            controller: Controller::Xbox,
            ..Default::default()
        };
        overlay.layout(screen, editor.draft, Mode::Gameplay, false, true);
        let expected = Target::Button(input::CIRCLE.into());
        assert!(overlay.at(end).is_some_and(|c| c.target == expected));
        assert!(overlay.at(start).is_none());
    }
}
