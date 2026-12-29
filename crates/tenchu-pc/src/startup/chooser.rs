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
    let mut menu = Chooser {
        titles,
        buttons,
        controls: Controls::new(),
        cursor: 0,
        selected: None,
    };
    dialog::show(events, "Tenchu Native", size(titles), &mut menu)?;
    Ok(menu.selected)
}

fn size(titles: &[Destination]) -> [f64; 2] {
    [462., 136. + titles.len() as f64 * 62.]
}

struct Chooser<'a> {
    titles: &'a [Destination],
    buttons: MenuButtons,
    controls: Controls,
    cursor: usize,
    selected: Option<Destination>,
}

impl Chooser<'_> {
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

impl dialog::Content for Chooser<'_> {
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
                    let name = match title {
                        Destination::Gaisen => "Shinobi Gaisen",
                        Destination::Tenchu2 => "Tenchu 2",
                        Destination::Darkness => "Return from Darkness",
                        Destination::Kurenai => "Tenchu Kurenai",
                    };
                    let key = [Key::Num1, Key::Num2, Key::Num3, Key::Num4][index];
                    let button = egui::Button::new(RichText::new(name).size(17.).strong())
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
                ui.label(RichText::new("↑ ↓  Select       Enter  Play       Esc  Cancel").strong());
                ui.label("Change this in F1 → General → Game at startup.");
            });
        self.selected.is_some()
    }
}

#[cfg(all(test, target_os = "linux"))]
pub(crate) fn check_dialog(events: &mut EventLoop<()>) -> Result<()> {
    // Present a real chooser frame on the same event loop as the title test.
    struct Preview(Chooser<'static>);
    impl dialog::Content for Preview {
        fn paint(&mut self, ctx: &egui::Context) -> bool {
            self.0.paint(ctx);
            self.0.action(Action::Down);
            self.0.action(Action::Confirm)
        }
    }
    let mut preview = Preview(Chooser {
        titles: &Destination::ALL,
        buttons: MenuButtons::default(),
        controls: Controls::new(),
        cursor: 0,
        selected: None,
    });
    dialog::show(
        events,
        "Tenchu Native",
        size(preview.0.titles),
        &mut preview,
    )?;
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
        let mut menu = Chooser {
            titles: &[Destination::Gaisen, Destination::Darkness],
            buttons: MenuButtons::default(),
            controls: Default::default(),
            cursor: 0,
            selected: None,
        };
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
        assert_eq!(key(Key::Num3), (false, None));
        assert_eq!(key(Key::Escape), (true, None));
        assert_eq!(key(Key::ArrowUp), (false, None));
        assert_eq!(key(Key::Enter), (true, Some(Destination::Darkness)));
        assert_eq!(key(Key::Num1), (true, Some(Destination::Gaisen)));
    }
}
