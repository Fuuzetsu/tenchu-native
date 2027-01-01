//! Shared sizing for native tools. Each window keeps its own position and size.
use egui::{Context, Id, Ui, Vec2, Window, vec2};

// A desktop resize must survive switching to a portrait or short screen and back.
pub(crate) fn id_for_screen(ctx: &Context, id: &str) -> Id {
    let size = ctx.screen_rect().size();
    Id::new((id, size.x < 650., size.y < 480.))
}

pub(crate) fn window<'a>(
    ctx: &Context,
    title: &str,
    id: &'static str,
    size: [f32; 2],
) -> Window<'a> {
    let screen = ctx.screen_rect();
    let max = (screen.size() - vec2(34., 70.)).max(vec2(100., 80.));
    let size = Vec2::from(size).min(max);
    Window::new(title)
        .id(id_for_screen(ctx, id))
        .default_pos(screen.center() - size * 0.5 - vec2(7., 19.))
        .default_size(size)
        .min_size(vec2(300., 180.).min(max))
        .max_size(max)
        .constrain_to(screen.shrink(4.))
        .collapsible(false)
        .resizable(true)
}

/// Returns true when the title-bar close button was pressed.
pub(crate) fn editor(
    ctx: &Context,
    title: &str,
    id: &'static str,
    size: [f32; 2],
    show: impl FnOnce(&mut Ui),
) -> bool {
    let layer = egui::LayerId::new(egui::Order::Foreground, id_for_screen(ctx, id));
    ctx.memory_mut(|m| m.set_modal_layer(layer));
    ctx.layer_painter(layer).rect_filled(
        ctx.screen_rect(),
        0.,
        egui::Color32::from_black_alpha(105),
    );
    let mut open = true;
    window(ctx, title, id, size)
        .order(layer.order)
        .open(&mut open)
        .show(ctx, |ui| {
            style(ui);
            ui.set_min_size(ui.available_size());
            show(ui);
        });
    !open
}

pub(crate) fn filter(ui: &mut Ui, text: &mut String, hint: &str, enabled: bool) -> egui::Response {
    let available = ui.available_width();
    let width = (available - if text.is_empty() { 0. } else { 54. }).max(56.);
    let mut input = ui.add_enabled(
        enabled,
        egui::TextEdit::singleline(text)
            .hint_text(hint)
            .char_limit(100)
            .desired_width(width - 10.)
            .min_size(vec2(48., ui.spacing().interact_size.y.max(24.))),
    );
    if enabled
        && ui.memory(|m| {
            m.top_modal_layer()
                .is_none_or(|layer| layer == ui.layer_id())
        })
        && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F))
    {
        input.request_focus();
    }
    if !text.is_empty()
        && ui
            .add_enabled(enabled, egui::Button::new("Clear"))
            .clicked()
    {
        text.clear();
        input.mark_changed();
        input.surrender_focus();
    }
    input
}

pub(crate) fn style(ui: &mut Ui) {
    let y = ui.spacing().interact_size.y.max(26.);
    crate::ui::theme::style(ui);
    let spacing = ui.spacing_mut();
    spacing.interact_size.y = y;
    spacing.scroll = egui::style::ScrollStyle {
        floating_width: 3.,
        foreground_color: true,
        dormant_handle_opacity: 0.45,
        ..egui::style::ScrollStyle::thin()
    };
    spacing.item_spacing = vec2(8., 4.);
    spacing.button_padding = vec2(6., 4.);
}
