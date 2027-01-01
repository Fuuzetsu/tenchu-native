use egui::{Color32, FontId, Rect, pos2, vec2};
use tenchu_kurenai::menu::Guide;

/// Paint directly so the guide never captures the pointer or gamepad focus.
pub(super) fn draw(
    ctx: &egui::Context,
    hint: Guide,
    fps: bool,
    keyboard: Option<&crate::controls::Controls>,
    buttons: crate::settings::MenuButtons,
) -> Rect {
    let painter = ctx.layer_painter(egui::LayerId::background());
    let screen = ctx.screen_rect();
    let compact = screen.height() < 480. || screen.width() < 540.;
    let max = (screen.width() - 40.).max(1.);
    let gold = Color32::from_rgb(255, 213, 144);
    let title = painter.layout(
        hint.selection,
        FontId::proportional(if compact { 15. } else { 18. }),
        gold,
        max,
    );
    let mut width = title.size().x;
    let mut height = title.size().y;
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut line = 0.;
    let font = FontId::proportional(if compact { 13. } else { 15. });
    let objective = hint.objective.map(|text| {
        let text = painter.layout(text, font.clone(), Color32::from_rgb(239, 226, 205), max);
        width = width.max(text.size().x);
        height += text.size().y + 3.;
        text
    });
    let gap = if compact { 12. } else { 20. };
    // Wrap only between commands so each button stays with its action.
    for &label in hint.controls {
        let label = buttons.kurenai_prompt(label);
        let text = keyboard.map_or_else(|| label.to_string(), |c| c.kurenai_guide_label(&label));
        let text = painter.layout(text, font.clone(), Color32::WHITE, max);
        if !row.is_empty() && line + gap + text.size().x > max {
            rows.push((line, std::mem::take(&mut row)));
            line = 0.;
        }
        if row.is_empty() {
            height += text.size().y + 3.;
        } else {
            line += gap;
        }
        line += text.size().x;
        width = width.max(line);
        row.push(text);
    }
    if !row.is_empty() {
        rows.push((line, row));
    }
    let center = screen.center().x;
    let top = screen.top()
        + if fps && width + 180. > screen.width() {
            38.
        } else {
            8.
        };
    let bounds = Rect::from_min_size(
        pos2(center - width * 0.5 - 12., top),
        vec2(width + 24., height + 12.),
    );
    painter.rect_filled(bounds, 6., Color32::from_black_alpha(218));
    let mut y = top + 6.;
    let title_pos = pos2(center - title.size().x * 0.5, y);
    y += title.size().y + 3.;
    painter.galley(title_pos, title, gold);
    if let Some(text) = objective {
        let pos = pos2(center - text.size().x * 0.5, y);
        y += text.size().y + 3.;
        painter.galley(pos, text, Color32::WHITE);
    }
    for (line, words) in rows {
        let mut x = center - line * 0.5;
        let next = y + words[0].size().y + 3.;
        for word in words {
            let pos = pos2(x, y);
            x += word.size().x + gap;
            painter.galley(pos, word, Color32::WHITE);
        }
        y = next;
    }
    bounds
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{
        Settings,
        menu::{Item, Page, rows_for},
        runtime::Runtime,
    };

    #[test]
    fn kurenai_language_preferences_are_independent() {
        let mut settings: Settings = serde_json::from_str("{}").unwrap();
        let rows = rows_for(
            Runtime::Kurenai,
            Page::General,
            &settings,
            &Default::default(),
            false,
        );
        for item in [Item::KurenaiEnglishMenus, Item::KurenaiEnglishSubtitles] {
            assert!(rows.iter().any(|r| r.item == item));
            assert!(Runtime::Darkness.unavailable(item).is_some());
            assert!(item.change_setting(&mut settings, 1));
        }
        let mut saved: Settings =
            serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
        assert!(
            saved.kurenai_english_menus
                && saved.kurenai_english_subtitles
                && !saved.kurenai_menu_guide
        );
        assert!(Item::KurenaiEnglishMenus.reset_setting(&mut saved));
        assert!(!saved.kurenai_english_menus && saved.kurenai_english_subtitles);
        assert!(Item::KurenaiEnglishSubtitles.reset_setting(&mut saved));
        assert!(!saved.kurenai_english_subtitles);
    }

    #[test]
    fn kurenai_menu_guide_is_a_local_preference() {
        let mut settings: Settings = serde_json::from_str("{}").unwrap();
        let item = Item::KurenaiMenuGuide;
        assert!(!settings.kurenai_menu_guide);
        let rows = rows_for(
            Runtime::Kurenai,
            Page::General,
            &settings,
            &Default::default(),
            false,
        );
        assert!(rows.iter().any(|row| row.item == item));
        assert!(Runtime::Darkness.unavailable(item).is_some());
        assert!(item.change_setting(&mut settings, 1));
        settings = serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
        assert!(settings.kurenai_menu_guide);
        assert!(item.reset_setting(&mut settings) && !settings.kurenai_menu_guide);
    }

    #[test]
    fn kurenai_menu_guide_fits_portrait_and_landscape_without_capturing_input() {
        let ctx = egui::Context::default();
        crate::fonts::install(&ctx);
        let mut heights = Vec::new();
        for size in [vec2(320., 640.), vec2(1024., 576.)] {
            let screen = Rect::from_min_size(egui::Pos2::ZERO, size);
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let output = ctx.run(input, |ctx| {
                let bounds = draw(
                    ctx,
                    Guide {
                        selection: "Mission 12B   /   Rin   /   Normal   /   Layout 3".into(),
                        objective: Some("Defeat Juzo of the Kuroya.".into()),
                        controls: &[
                            "Left / Right  Mission",
                            "Up / Down  Episode",
                            "L1 / R1  Difficulty",
                            "Circle  Select",
                            "Cross  Back",
                        ],
                    },
                    true,
                    Some(&crate::controls::Controls::default()),
                    Default::default(),
                );
                assert!(screen.contains_rect(bounds));
                assert!(!ctx.wants_keyboard_input() && !ctx.wants_pointer_input());
                heights.push(bounds.height());
            });
            assert!(!output.shapes.is_empty());
        }
        assert!(heights[0] > heights[1]);
    }
}
