//! Extra profiles share the two-pad selector. Input and confirmation stay
//! in the simulation, including when each pad comes from a different device.
use super::Session;
use egui::{Align2, Area, Color32, Context, Frame, RichText, vec2};

const GOLD: Color32 = Color32::from_rgb(242, 198, 110);
const VIOLET: Color32 = Color32::from_rgb(206, 167, 249);

fn backing() -> Frame {
    Frame::new()
        .inner_margin(6)
        .corner_radius(5)
        .fill(Color32::from_black_alpha(210))
}

impl Session {
    pub(super) fn fighter_picker(&mut self, ctx: &Context) {
        let Some(picker) = self.game.fighter_picker() else {
            return;
        };
        if self.panel.open || self.launcher || self.randomizer.open() {
            return;
        }
        let screen = ctx.screen_rect();
        let width = (screen.width() * 0.28)
            .min(screen.height() * 0.38)
            .clamp(84., 260.);
        let font = (width * 0.073).clamp(11., 19.);
        for (i, cursor) in picker.cursor.into_iter().enumerate() {
            let Some(row) = cursor else { continue };
            let fighter = picker.choices[row];
            self.load_portrait(ctx, fighter.body);
            let tint = [GOLD, VIOLET][i];
            let x = screen.width() * if i == 0 { -0.337 } else { 0.337 };
            Area::new(egui::Id::new(("fighter-portrait", i)))
                .interactable(false)
                .anchor(Align2::CENTER_CENTER, [x, 0.])
                .show(ctx, |ui| {
                    backing().stroke((1., tint)).show(ui, |ui| {
                        ui.set_width(width);
                        ui.vertical_centered(|ui| {
                            let state = if picker.confirmed[i] {
                                "Ready".into()
                            } else {
                                format!("{} / {}", row + 1, picker.choices.len())
                            };
                            ui.label(
                                RichText::new(format!("P{}   ·   {state}", i + 1))
                                    .strong()
                                    .size(font)
                                    .color(tint),
                            );
                            if let Some(Ok(texture)) = self.panel.cast.portraits.get(fighter.body) {
                                ui.image((texture.id(), vec2(width, width * 1.3)));
                            }
                            ui.label(
                                RichText::new(fighter.name)
                                    .strong()
                                    .size(font)
                                    .color(Color32::WHITE),
                            );
                        });
                    });
                });
        }
        if !picker.confirmed.iter().all(|&ready| ready) {
            Area::new("fighter-help".into())
                .interactable(false)
                .anchor(Align2::CENTER_BOTTOM, [0., -screen.height() * 0.025])
                .show(ctx, |ui| {
                    backing().show(ui, |ui| {
                        let help = if picker.cursor.iter().any(Option::is_some) {
                            "← →  Browse     ↑ ↓  Jump 5     Y  Back to grid"
                        } else {
                            "Y  More fighters"
                        };
                        ui.label(RichText::new(help).strong().size(font).color(GOLD));
                    });
                });
        }
    }
}
