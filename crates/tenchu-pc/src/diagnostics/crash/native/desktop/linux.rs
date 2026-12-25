//! The portable archive can run without Zenity, which rfd uses for Linux
//! message boxes. Prefer a system dialog even if the GPU caused the crash.
use super::{Command, Dialogs, HEADING, Path, SHARING, TITLE};
use crate::dialog;
use winit::event_loop::EventLoop;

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
        if let Some(events) = &mut self.events
            && let Err(error) = dialog::show(events, TITLE, [580., 300.], &mut Report(path))
        {
            eprintln!("Cannot open report window: {error}");
        }
    }
}

struct Report<'a>(&'a Path);

impl dialog::Content for Report<'_> {
    fn paint(&mut self, ctx: &egui::Context) -> bool {
        let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));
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
                                egui::RichText::new(self.0.to_string_lossy())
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
                        ctx.copy_text(self.0.to_string_lossy().into_owned());
                    }
                    close |= ui.button("Close").clicked();
                });
            });
        close
    }
}
