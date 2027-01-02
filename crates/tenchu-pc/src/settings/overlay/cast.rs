//! Player gallery for the skinned character engines.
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
    initialized: bool,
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
            initialized: false,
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

pub(super) fn show(
    ui: &mut Ui,
    menu: &mut Menu,
    settings: &Settings,
    edits: &mut Vec<Edit>,
    runtime: Runtime,
) {
    use crate::visuals::appearance::picker;
    let cast = &mut menu.cast;
    let models = &menu.player_models;
    let styles = &menu.moveset_models;
    let xbox = runtime == Runtime::Darkness;
    let taizen = runtime == Runtime::Taizen;
    if !cast.initialized {
        cast.source = match runtime {
            Runtime::Kurenai => Source::Kurenai,
            Runtime::Taizen => Source::Taizen,
            _ => Source::Darkness,
        };
        cast.initialized = true;
    }
    let previous = (cast.player, cast.source, cast.search.clone());
    let top = ui.cursor().top();
    let body_item = |slot| match runtime {
        Runtime::Kurenai => Item::KurenaiBody(slot),
        Runtime::Taizen => Item::Taizen(PSP::Player),
        _ => Item::RfdBody(slot),
    };
    ui.horizontal_wrapped(|ui| {
        if !taizen {
            let players = if xbox {
                ["Player 1", "Player 2"]
            } else {
                ["Rin", "Ayame"]
            };
            for (i, label) in players.into_iter().enumerate() {
                ui.selectable_value(&mut cast.player, i, label);
            }
        }
        let reset = if runtime == Runtime::Kurenai {
            "Equipped outfit"
        } else {
            "Original body"
        };
        if ui.button(reset).clicked() {
            edits.push(Edit::Reset(body_item(cast.player)));
        }
        if !styles.is_empty() && ui.button("Original moves").clicked() {
            edits.push(Edit::Reset(Item::RfdMoveset(cast.player)));
        }
    });
    let slot = cast.player;
    let selected = match runtime {
        Runtime::Kurenai => settings.kurenai_model(slot),
        Runtime::Taizen => settings.taizen.model(),
        _ => settings.rfd_bodies[slot].clone(),
    };
    let current = models
        .iter()
        .position(|(key, _)| key == &selected)
        .unwrap_or(0);
    let moveset = match runtime {
        Runtime::Kurenai => settings.kurenai_styles[slot].as_str(),
        Runtime::Taizen => settings.taizen.style.as_str(),
        _ => settings.rfd_style(slot),
    };
    let current_moves = styles.iter().position(|(id, _)| id == moveset).unwrap_or(0);
    picker::tabs(ui, &mut cast.source, |tab| {
        models
            .iter()
            .any(|(id, _)| !id.is_empty() && source(id) == tab)
    });
    if cast.source != previous.1 {
        cast.search.clear();
    }
    if cast.loading {
        ui.weak("Reading connected discs…");
        ui.ctx().request_repaint();
    }
    if !cast.status.is_empty() {
        ui.weak(&cast.status);
    }
    picker::search(ui, &mut cast.search);
    let query = cast.search.to_lowercase();
    let mut choices = Vec::new();
    let mut indices = Vec::new();
    for (index, (id, name)) in models.iter().enumerate() {
        if id.is_empty() || source(id) != cast.source {
            continue;
        }
        let mut add = |label: &str, moves: Option<&str>| {
            if picker::matches_query(&query, id, label) {
                choices.push((id.clone(), label.to_owned()));
                indices.push((
                    index,
                    moves.and_then(|key| styles.iter().position(|(id, _)| id == key)),
                ));
            }
        };
        let primary = if xbox && source(id) == Source::Darkness {
            style(id)
        } else {
            #[cfg(not(target_arch = "wasm32"))]
            let id = crate::darkness::movesets::for_body(id).unwrap_or(id);
            #[cfg(target_arch = "wasm32")]
            let id = id.as_str();
            Some(id)
        };
        add(name, primary);
        // Several RfD action tables can share a single body.
        for fighter in tenchu_assets::darkness::arena::FIGHTERS {
            if fighter.body == id.strip_prefix("pack:rfd/").unwrap_or(id)
                && Some(fighter.name) != primary
                && styles.iter().any(|(key, _)| key == fighter.name)
            {
                add(fighter.name, Some(fighter.name));
            }
        }
    }
    ui.weak(format!(
        "{} models · {}",
        choices.len(),
        "Choose a body, moves or both"
    ));
    let mut action = |ui: &mut Ui, index: usize| {
        let (body, moves) = indices[index];
        let mut change = ui.selectable_label(body == current, "Body").clicked();
        let mut attack = false;
        if let Some(at) = moves {
            attack = ui.selectable_label(at == current_moves, "Moves").clicked();
            if ui.button("Both").clicked() {
                change = true;
                attack = true;
            }
        }
        if change {
            edits.push(Edit::Change(body_item(slot), body as i32 - current as i32));
        }
        if let Some(at) = moves
            && attack
        {
            edits.push(Edit::Change(
                Item::RfdMoveset(slot),
                at as i32 - current_moves as i32,
            ));
        }
    };
    let reset = previous.0 != slot || previous.1 != cast.source || previous.2 != cast.search;
    if reset && !menu.model_picker {
        ui.scroll_to_rect(
            egui::Rect::from_min_size(egui::pos2(ui.min_rect().left(), top), egui::Vec2::ZERO),
            Some(egui::Align::TOP),
        );
    }
    let gallery = picker::gallery(
        ui,
        &choices,
        &selected,
        reset,
        menu.model_picker,
        if styles.is_empty() {
            None
        } else {
            Some(&mut action)
        },
    );
    if let Some(id) = gallery.clicked
        && let Some(index) = models.iter().position(|(key, _)| key == &id)
    {
        edits.push(Edit::Change(body_item(slot), index as i32 - current as i32));
    }
    let painter = ui.painter().with_clip_rect(gallery.viewport);
    for (id, rect) in gallery.tiles {
        match cast.portraits.get(&id) {
            Some(Ok(texture)) => {
                let size = texture.size_vec2();
                let scale = (rect.width() / size.x).min(rect.height() / size.y);
                painter.image(
                    texture.id(),
                    egui::Rect::from_center_size(rect.center(), size * scale),
                    egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                    Color32::WHITE,
                );
            }
            Some(Err(message)) => {
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "Unavailable",
                    egui::FontId::proportional(11.),
                    Color32::LIGHT_RED,
                );
                ui.interact(rect, ui.id().with(("preview", &id)), egui::Sense::hover())
                    .on_hover_text(message);
            }
            None if cast.requested.is_none() => {
                cast.requested = Some(id);
                ui.ctx().request_repaint();
            }
            None => {}
        }
    }
    if choices.is_empty() && !cast.loading {
        ui.label("No matching characters.");
    }
    if xbox {
        ui.weak("Bodies change on the next tick. Moves start on the next mission load. Retro hides cosmetic changes.");
    }
    ui.separator();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn driver(
        mut menu: Menu,
        settings: Settings,
        runtime: Runtime,
    ) -> impl FnMut(&str) -> Vec<Edit> {
        let ctx = egui::Context::default();
        ctx.style_mut(|style| style.animation_time = 0.);
        let mut frame = 0;
        move |label: &str| {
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
                            runtime,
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
        }
    }

    #[test]
    fn taizen_gallery_uses_one_selection_across_native_and_connected_tabs() {
        let mut menu = Menu {
            open: true,
            model_picker: true,
            ..Default::default()
        };
        menu.select_page(Page::PlayerModel);
        menu.player_models = [
            ("", "Original"),
            ("pack:taizen/27", "Security Guard"),
            ("pack:taizen/30", "Kumagorou"),
            ("pack:kurenai/0", "Rin Original"),
        ]
        .map(|(id, name)| (id.into(), name.into()))
        .into();
        let mut s = Settings::default();
        s.taizen.wardrobe.player = Some(27);
        let mut click = driver(menu, s, Runtime::Taizen);
        assert!(matches!(
            click("Kumagorou").as_slice(),
            [Edit::Change(Item::Taizen(PSP::Player), 1)]
        ));
        assert!(click("Tenchu Kurenai").is_empty());
        assert!(matches!(
            click("Rin Original").as_slice(),
            [Edit::Change(Item::Taizen(PSP::Player), 2)]
        ));
        assert!(matches!(
            click("Original body").as_slice(),
            [Edit::Reset(Item::Taizen(PSP::Player))]
        ));
    }

    #[test]
    fn kurenai_gallery_routes_hero_and_restores_equipment() {
        let mut menu = Menu {
            open: true,
            model_picker: true,
            ..Default::default()
        };
        menu.select_page(Page::PlayerModel);
        menu.player_models = [
            ("", "Equipped outfit"),
            ("pack:kurenai/0", "Rin Original"),
            ("pack:kurenai/9", "Ayame Alternate 3"),
            ("disc:0", "Rikimaru"),
        ]
        .map(|(id, name)| (id.into(), name.into()))
        .into();
        let settings = Settings {
            kurenai_bodies: [Some(0), None],
            kurenai_imported_bodies: [String::new(), "disc:0".into()],
            ..Default::default()
        };
        let mut click = driver(menu, settings, Runtime::Kurenai);
        use Item::KurenaiBody;
        assert!(matches!(
            click("Ayame Alternate 3").as_slice(),
            [Edit::Change(KurenaiBody(0), 1)]
        ));
        assert!(click("Ayame").is_empty());
        assert!(matches!(
            click("Rin Original").as_slice(),
            [Edit::Change(KurenaiBody(1), -2)]
        ));
        assert!(click("Rin").is_empty());
        assert!(click("Shinobi Gaisen").is_empty());
        assert!(matches!(
            click("Rikimaru").as_slice(),
            [Edit::Change(KurenaiBody(0), 2)]
        ));
        assert!(matches!(
            click("Equipped outfit").as_slice(),
            [Edit::Reset(KurenaiBody(0))]
        ));
    }

    #[test]
    fn source_tabs_route_model_and_style_to_the_selected_player() {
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
        let mut click = driver(menu, settings, Runtime::Darkness);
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
