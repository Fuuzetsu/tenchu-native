//! Browser-native editing supplies IME, clipboard and mobile keyboard support.
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/web/host.js")]
extern "C" {
    fn text_edit(value: &str);
    fn text_result() -> String;
}
thread_local! {
    static FOCUS: RefCell<Option<egui::Id>> = const { RefCell::new(None) };
}

pub fn edit(id: egui::Id, text: &str) {
    if FOCUS.with_borrow(Option::is_none) {
        FOCUS.with_borrow_mut(|focus| *focus = Some(id));
        text_edit(text);
    }
}

pub fn events(ctx: &egui::Context) -> Option<Vec<egui::Event>> {
    let result = text_result();
    if result.is_empty() {
        return None;
    }
    let text: Option<String> = serde_json::from_str(&result).ok()?;
    if let Some(id) = FOCUS.with_borrow_mut(Option::take) {
        ctx.memory_mut(|m| m.request_focus(id));
    }
    let mut events = Vec::new();
    if let Some(text) = text {
        for (key, modifiers) in [
            (
                egui::Key::A,
                egui::Modifiers {
                    ctrl: true,
                    command: true,
                    ..Default::default()
                },
            ),
            (egui::Key::Backspace, egui::Modifiers::default()),
        ] {
            for pressed in [true, false] {
                events.push(egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers,
                });
            }
        }
        events.push(egui::Event::Paste(text));
    }
    Some(events)
}

pub fn output(ctx: &egui::Context, output: &mut egui::PlatformOutput) {
    if output.ime.take().is_none() || FOCUS.with_borrow(Option::is_some) {
        return;
    }
    if let Some(text) = output
        .events
        .iter()
        .rev()
        .find_map(|e| e.widget_info().current_text_value.clone())
        && let Some(id) = ctx.memory(|m| m.focused())
    {
        edit(id, &text);
    }
}
