use super::Destination;
use crate::{
    campaign::Action,
    controls::{self, Command, Controls},
    dialog,
    settings::MenuButtons,
};
use egui::{Key, RichText};
use std::time::{Duration, Instant};
use tenchu_assets::Result;
use winit::{
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::Window,
};

pub(crate) fn show(
    events: &mut EventLoop<()>,
    titles: &[Destination],
    buttons: MenuButtons,
) -> Result<Option<Destination>> {
    let mut menu = Chooser::new(titles, buttons);
    dialog::show(events, "Tenchu Native", menu.size(), &mut menu)?;
    Ok(menu.selected)
}

struct Chooser {
    titles: Vec<Destination>,
    connected: usize,
    buttons: MenuButtons,
    controls: Controls,
    cursor: usize,
    selected: Option<Destination>,
}

impl Chooser {
    fn new(connected: &[Destination], buttons: MenuButtons) -> Self {
        // Keep the number keys of connected games stable when offering new discs.
        let mut titles = connected.to_vec();
        titles.extend(
            Destination::ALL
                .into_iter()
                .filter(|title| !connected.contains(title)),
        );
        Self {
            titles,
            connected: connected.len(),
            buttons,
            controls: Controls::new(crate::settings::runtime::Runtime::Gaisen),
            cursor: 0,
            selected: None,
        }
    }

    fn size(&self) -> [f64; 2] {
        [462., 136. + self.titles.len() as f64 * 62.]
    }

    fn action(&mut self, action: Action) -> bool {
        let len = self.titles.len();
        match action {
            Action::Up => self.cursor = (self.cursor + len - 1) % len,
            Action::Down => self.cursor = (self.cursor + 1) % len,
            Action::Confirm | Action::Start => {
                self.selected = Some(self.titles[self.cursor]);
                return true;
            }
            Action::Back => return true,
            _ => {}
        }
        false
    }
}

impl dialog::Content for Chooser {
    fn about_to_wait(&mut self, window: &Window, events: &ActiveEventLoop) {
        if events.exiting() {
            return;
        }
        let focused = window.has_focus();
        let pressed = self.controls.poll(focused).menu_pressed;
        if let Some(Command::Menu(action)) =
            controls::gamepad_command(pressed, false, false, self.buttons)
        {
            if self.action(action) {
                events.exit();
                return;
            }
            window.request_redraw();
        }
        events.set_control_flow(if focused {
            ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(16))
        } else {
            ControlFlow::Wait
        });
    }

    fn paint(&mut self, ctx: &egui::Context) -> bool {
        for (key, action) in [
            (Key::Escape, Action::Back),
            (Key::ArrowUp, Action::Up),
            (Key::ArrowDown, Action::Down),
            (Key::Enter, Action::Confirm),
            (Key::Space, Action::Start),
        ] {
            if ctx.input(|i| i.key_pressed(key)) && self.action(action) {
                return true;
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(20))
            .show(ctx, |ui| {
                ui.heading(RichText::new("Choose a game").size(21.).strong());
                ui.spacing_mut().button_padding.x = 14.;
                ui.add_space(10.);
                for (index, &title) in self.titles.iter().enumerate() {
                    let name = title.name();
                    let key = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5][index];
                    let label = if index < self.connected {
                        RichText::new(name).size(17.).strong()
                    } else {
                        RichText::new(format!("Connect {name}…")).size(16.)
                    };
                    let button = egui::Button::new(label)
                        .shortcut_text(RichText::new((index + 1).to_string()).size(15.).strong())
                        .selected(index == self.cursor);
                    let response = ui
                        .add_sized([ui.available_width(), 42.], button)
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    if response.hovered() && ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO) {
                        self.cursor = index;
                    }
                    if response.clicked() || ctx.input(|i| i.key_pressed(key)) {
                        self.selected = Some(title);
                    }
                    ui.add_space(4.);
                }
                ui.add_space(6.);
                ui.label(RichText::new("↑ ↓  Select       Enter  Open       Esc  Cancel").strong());
                ui.label("Change this in F1 → General → Game at startup.");
            });
        self.selected.is_some()
    }
}

#[cfg(all(test, target_os = "linux"))]
pub(crate) fn check_dialog(events: &mut EventLoop<()>) -> Result<()> {
    // Present a real chooser frame on the same event loop as the title test.
    struct Preview(Chooser);
    impl dialog::Content for Preview {
        fn paint(&mut self, ctx: &egui::Context) -> bool {
            self.0.paint(ctx);
            self.0.action(Action::Down);
            self.0.action(Action::Confirm)
        }
    }
    let mut preview = Preview(Chooser::new(&Destination::ALL[..3], MenuButtons::default()));
    dialog::show(events, "Tenchu Native", preview.0.size(), &mut preview)?;
    assert_eq!(preview.0.selected, Some(Destination::Tenchu2));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialog::Content;

    #[test]
    fn keyboard_chooses_visible_rows_and_escape_cancels() {
        let ctx = egui::Context::default();
        let mut menu = Chooser::new(
            &[Destination::Gaisen, Destination::Darkness],
            MenuButtons::default(),
        );
        let mut key = |key| {
            let input = egui::RawInput {
                events: vec![egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default(),
                }],
                ..Default::default()
            };
            let mut close = false;
            let _ = ctx.run(input, |ctx| close = menu.paint(ctx));
            (close, menu.selected.take())
        };
        assert_eq!(key(Key::Num3), (true, Some(Destination::Tenchu2)));
        assert_eq!(key(Key::Num2), (true, Some(Destination::Darkness)));
        assert_eq!(key(Key::Escape), (true, None));
        assert_eq!(key(Key::ArrowUp), (false, None));
        assert_eq!(key(Key::Enter), (true, Some(Destination::Taizen)));
        assert_eq!(key(Key::Num4), (true, Some(Destination::Kurenai)));
        assert_eq!(key(Key::Num1), (true, Some(Destination::Gaisen)));
    }
}
