//! Return from Darkness has independent selections for the two local players.
use super::*;
use crate::visuals::appearance::picker::Source;

pub(crate) struct Cast {
    pub requested: Option<String>,
    pub portraits: std::collections::BTreeMap<String, Result<egui::TextureHandle, String>>,
    pub status: String,
    pub loading: bool,
    pub body_search: String,
    player: usize,
    source: Source,
    search: String,
}

impl Default for Cast {
    fn default() -> Self {
        Self {
            requested: None,
            portraits: Default::default(),
            status: String::new(),
            loading: false,
            body_search: String::new(),
            player: 0,
            source: Source::Darkness,
            search: String::new(),
        }
    }
}

fn source(id: &str) -> Source {
    if id.contains(':') {
        Source::of(id)
    } else {
        Source::Darkness
    }
}

fn style(id: &str) -> Option<&str> {
    if source(id) == Source::Darkness {
        tenchu_assets::darkness::arena::moveset(id)
            .map(|i| tenchu_assets::darkness::arena::FIGHTERS[i].name)
    } else {
        Some(id)
    }
}

pub(super) fn show(ui: &mut Ui, menu: &mut Menu, settings: &Settings, edits: &mut Vec<Edit>) {
    if menu.reveal_row && menu.row == 0 {
        ui.scroll_to_cursor(Some(egui::Align::TOP));
        menu.reveal_row = false;
    }
    let cast = &mut menu.cast;
    let models = &menu.player_models;
    ui.horizontal_wrapped(|ui| {
        ui.strong("Choose a character");
        ui.selectable_value(&mut cast.player, 0, "Player 1");
        ui.selectable_value(&mut cast.player, 1, "Player 2");
    });
    let slot = cast.player;
    let selected = &settings.rfd_bodies[slot];
    let styles = &menu.moveset_models;
    let moveset = settings.rfd_style(slot);
    let current_moves = styles.iter().position(|(id, _)| id == moveset).unwrap_or(0);
    let current = models
        .iter()
        .position(|(key, _)| key == selected)
        .unwrap_or(0);
    ui.horizontal_wrapped(|ui| {
        for tab in [
            Source::Darkness,
            Source::Gaisen,
            Source::Demo,
            Source::Japan,
            Source::Europe,
        ] {
            if tab == Source::Demo && !models.iter().any(|(id, _)| source(id) == tab) {
                continue;
            }
            if ui
                .selectable_value(&mut cast.source, tab, tab.name())
                .changed()
            {
                cast.search.clear();
            }
        }
    });
    if cast.loading {
        ui.weak("Reading connected PlayStation discs…");
    }
    if !cast.status.is_empty() {
        ui.weak(&cast.status);
    }
    ui.horizontal_wrapped(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut cast.search)
                .hint_text("Search characters…")
                .desired_width(190.),
        );
        if ui.button("Original body").clicked() {
            edits.push(Edit::Reset(Item::RfdBody(slot)));
        }
        if ui.button("Original moves").clicked() {
            edits.push(Edit::Reset(Item::RfdMoveset(slot)));
        }
    });
    let query = cast.search.to_lowercase();
    let mut found = false;
    let mut choices = Vec::new();
    for (index, (id, name)) in models.iter().enumerate() {
        if id.is_empty() || source(id) != cast.source {
            continue;
        }
        found = true;
        let mut add = |label, moves| {
            if query.split_whitespace().all(|term| {
                str::to_lowercase(label).contains(term) || id.to_lowercase().contains(term)
            }) {
                choices.push((index, id, label, moves));
            }
        };
        let primary = style(id);
        add(name, primary);
        // A single body can have several distinct action tables. All rows
        // address the same model selection and portrait.
        for fighter in tenchu_assets::darkness::arena::FIGHTERS {
            if fighter.body == id && Some(fighter.name) != primary {
                add(fighter.name, Some(fighter.name));
            }
        }
    }
    if !found && cast.loading {
        ui.spinner();
    } else if !found {
        ui.label(if cast.source == Source::Gaisen {
            "Open Shinobi Gaisen once from the launcher to add its characters."
        } else {
            "Connect this disc in the launcher to add its characters."
        });
    } else if choices.is_empty() {
        ui.label("No matching characters.");
    } else {
        let height = ui.spacing().interact_size.y;
        let list_height = height * 5.5;
        let preview_width = (ui.available_width() - 234.).clamp(0., list_height * 160. / 208.);
        let portrait = egui::vec2(preview_width, preview_width * 208. / 160.);
        let active = choices.iter().find(|(_, id, _, _)| *id == selected);
        let mut preview = None;
        ui.horizontal_top(|ui| {
            let (frame, _) = ui.allocate_exact_size(portrait, egui::Sense::hover());
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                egui::ScrollArea::vertical()
                    .id_salt(("rfd-characters", cast.source.name(), slot, &query))
                    .max_height(list_height)
                    .auto_shrink([false, true])
                    .show_rows(ui, height, choices.len(), |ui, rows| {
                        for row in rows {
                            let (index, id, name, key) = choices[row];
                            if preview.is_none() {
                                preview = Some(active.map_or(id, |(_, key, _, _)| *key));
                            }
                            let moves =
                                key.and_then(|key| styles.iter().position(|(id, _)| id == key));
                            let mut body = false;
                            let mut attack = false;
                            let line = ui.horizontal(|ui| {
                                let text = name
                                    .split(" · Tenchu 2 (")
                                    .next()
                                    .unwrap_or(name)
                                    .trim_end_matches(" · Shinobi Gaisen");
                                let width = (ui.available_width() - 144.).max(48.);
                                body = ui
                                    .add_sized(
                                        [width, height],
                                        egui::Button::new(text)
                                            .selected(id == selected)
                                            .frame(id == selected)
                                            .truncate(),
                                    )
                                    .on_hover_text(format!("{name} · {id}"))
                                    .clicked();
                                body |= ui.selectable_label(id == selected, "Body").clicked();
                                if let Some(at) = moves {
                                    attack =
                                        ui.selectable_label(at == current_moves, "Moves").clicked();
                                    if ui.button("Both").clicked() {
                                        body = true;
                                        attack = true;
                                    }
                                }
                            });
                            if line.response.contains_pointer() || body || attack {
                                preview = Some(id);
                            }
                            if body {
                                edits.push(Edit::Change(
                                    Item::RfdBody(slot),
                                    index as i32 - current as i32,
                                ));
                            }
                            if let Some(at) = moves
                                && attack
                            {
                                edits.push(Edit::Change(
                                    Item::RfdMoveset(slot),
                                    at as i32 - current_moves as i32,
                                ));
                            }
                        }
                    });
            });
            if let Some(id) = preview
                && frame.width() > 0.
            {
                match cast.portraits.get(id) {
                    Some(Ok(texture)) => {
                        ui.painter().image(
                            texture.id(),
                            frame,
                            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                            Color32::WHITE,
                        );
                    }
                    Some(Err(message)) => {
                        ui.interact(frame, ui.id().with("model-preview"), egui::Sense::hover())
                            .on_hover_text(message);
                    }
                    None => {
                        cast.requested = Some(id.clone());
                        ui.ctx().request_repaint();
                    }
                };
            }
        });
    }
    ui.weak("Bodies change on the next tick. Moves start on the next mission load. Retro hides cosmetic changes.");
    ui.separator();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_tabs_route_model_and_style_to_the_selected_player() {
        let ctx = egui::Context::default();
        ctx.style_mut(|style| style.animation_time = 0.);
        let mut menu = Menu {
            open: true,
            ..Default::default()
        };
        menu.select_page(Page::PlayerModel);
        menu.player_models = [
            ("", "Original"),
            ("bs01", "Tatsumaru"),
            ("disc:0", "Rikimaru"),
            ("tenchu2-jp:tatumaru", "Tatsumaru"),
            ("tenchu2:ayame", "Ayame"),
            ("bs02", "Onikage"),
        ]
        .map(|(id, name)| (id.into(), name.into()))
        .into();
        menu.moveset_models = crate::settings::rfd_movesets()
            .map(|name| (name.into(), name.into()))
            .chain(menu.player_models[2..5].iter().cloned())
            .collect();
        let native = crate::settings::rfd_movesets().count() as i32;
        let tatsumaru = crate::settings::rfd_movesets()
            .position(|n| n == "Tatsumaru")
            .unwrap() as i32;
        assert_eq!(style("pl11"), Some("Ayame"));
        assert_eq!(style("bs03"), Some("Armoured swordsman"));
        let settings = Settings {
            rfd_bodies: ["disc:0".into(), "tenchu2:ayame".into()],
            rfd_movesets: [1, 2],
            rfd_styles: ["disc:0".into(), String::new()],
            ..Default::default()
        };
        let mut frame = 0;
        let mut click = |label: &str| {
            let mut edits = Vec::new();
            let mut pos = egui::Pos2::ZERO;
            for i in 0..5 {
                let mut events = Vec::new();
                if i >= 3 {
                    events.push(egui::Event::PointerMoved(pos));
                    events.push(egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed: i == 3,
                        modifiers: Default::default(),
                    });
                }
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(900., 720.),
                    )),
                    time: Some(f64::from(frame) * 0.1),
                    events,
                    ..Default::default()
                };
                frame += 1;
                let output = ctx.run(input, |ctx| {
                    edits = super::super::show(
                        ctx,
                        &mut menu,
                        State {
                            runtime: Runtime::Darkness,
                            settings: &settings,
                            debug: &Debug::default(),
                            paused: true,
                            lights: 0,
                            samples: &[1],
                        },
                        None,
                        None,
                    );
                });
                if i == 2 {
                    pos = output
                        .shapes
                        .iter()
                        .find_map(|shape| match &shape.shape {
                            egui::Shape::Text(text) if text.galley.job.text == label => {
                                let center = text.pos + text.galley.size() * 0.5;
                                shape.clip_rect.contains(center).then_some(center)
                            }
                            _ => None,
                        })
                        .unwrap_or_else(|| panic!("{label} missing from Player model"));
                }
            }
            edits
        };
        use Item::{RfdBody, RfdMoveset};
        assert!(matches!(
            click("Onikage").as_slice(),
            [Edit::Change(RfdBody(0), 3)]
        ));
        assert!(matches!(
            click("Both").as_slice(),
            [
                Edit::Change(RfdBody(0), -1),
                Edit::Change(RfdMoveset(0), delta)
            ] if *delta == tatsumaru - native
        ));
        assert!(click("Player 2").is_empty());
        assert!(click("Tenchu 2 (JP)").is_empty());
        assert!(matches!(
            click("Both").as_slice(),
            [Edit::Change(RfdBody(1), -1), Edit::Change(RfdMoveset(1), delta)] if *delta == native - 1
        ));
        assert!(click("Shinobi Gaisen").is_empty());
        assert!(matches!(
            click("Moves").as_slice(),
            [Edit::Change(RfdMoveset(1), delta)] if *delta == native - 2
        ));
        assert!(click("Tenchu 2 (EU)").is_empty());
        assert!(matches!(
            click("Body").as_slice(),
            [Edit::Change(RfdBody(1), 0)]
        ));
        assert!(matches!(
            click("Original moves").as_slice(),
            [Edit::Reset(RfdMoveset(1))]
        ));
    }
}
