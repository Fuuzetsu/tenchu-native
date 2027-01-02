//! Search the index using the same controls, plus links to sections and tools.
use super::{Edit, Item, Menu, Page, Runtime, State, Ui, index::Entry, rows::Table, tools::Tool};
use crate::campaign::Action;
use egui::{Align, Key};

#[derive(Default)]
pub(crate) struct Search {
    pub(crate) query: String,
    previous: String,
    selected: usize,
    count: usize,
    accept: bool,
    reveal: bool,
}

impl Search {
    pub(crate) fn active(&self) -> bool {
        !self.query.trim().is_empty()
    }

    pub(crate) fn clear(&mut self) -> bool {
        let active = self.active();
        *self = Self::default();
        active
    }

    pub(crate) fn navigate(&mut self, action: Action) -> bool {
        if !self.active() {
            return false;
        }
        let count = self.count.max(1);
        match action {
            Action::Back => {
                self.clear();
            }
            Action::Up => self.selected = (self.selected + count - 1) % count,
            Action::Down => self.selected = (self.selected + 1) % count,
            Action::Confirm | Action::Start => self.accept = true,
            _ => {}
        }
        self.reveal = true;
        true
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    Tool(Tool),
    Page(Page),
    Row(Page, usize),
}

struct Hit {
    label: &'static str,
    target: Target,
    location: &'static str,
    entry: Option<Entry>,
    reason: Option<&'static str>,
    score: usize,
}

impl Hit {
    fn row(&self, ui: &mut Ui, selected: bool) -> egui::Response {
        use egui::{Align2, Color32, FontId, Sense, vec2};
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 44.), Sense::click());
        if !ui.is_rect_visible(rect) {
            return response;
        }
        let style = ui.style().interact_selectable(&response, selected);
        let painter = ui.painter();
        if selected || response.hovered() {
            painter.rect_filled(rect, 4., style.weak_bg_fill);
            painter.rect_stroke(rect, 4., style.bg_stroke, egui::StrokeKind::Inside);
        } else {
            painter.hline(
                rect.x_range(),
                rect.bottom(),
                ui.visuals().widgets.noninteractive.bg_stroke,
            );
        }
        let data = if self.reason.is_some() {
            "Unavailable"
        } else {
            ""
        };
        let content = rect.shrink2(vec2(10., 5.));
        let gold = crate::ui::theme::AMBER;
        let color = if self.reason.is_some() {
            Color32::GRAY
        } else {
            ui.visuals().text_color()
        };
        let painter = painter.with_clip_rect(content);
        let mut name = content;
        if !data.is_empty() {
            let mut value = content;
            value.min.x = content.right() - content.width().min(480.) * 0.36;
            let bounds = painter.with_clip_rect(value).text(
                value.right_center(),
                Align2::RIGHT_CENTER,
                data,
                FontId::proportional(13.),
                color,
            );
            name.max.x = bounds.min.x.max(value.min.x) - 8.;
        }
        painter.with_clip_rect(name).text(
            name.left_top(),
            Align2::LEFT_TOP,
            self.label,
            FontId::proportional(14.),
            color,
        );
        let group = match self.target {
            Target::Page(_) => format!("{}  /  Section", self.location),
            Target::Tool(tool) if tool.location() == "Tools" => "Tools".to_owned(),
            Target::Tool(_) => format!("{}  /  Settings", self.location),
            Target::Row(..) => self.location.to_owned(),
        };
        painter.text(
            content.left_bottom(),
            Align2::LEFT_BOTTOM,
            group,
            FontId::proportional(12.),
            gold,
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), self.label)
        });
        response.on_hover_text(format!("{}  ·  {}    {}", self.location, self.label, data))
    }
}

fn aliases(item: Item) -> &'static str {
    match item {
        Item::InvertCameraX => "invert x axis left right stick mouse",
        Item::InvertCameraY => "invert y axis up down stick mouse",
        Item::StealthBlur => "stealth kill motion blur trails execution",
        Item::MenuButtons => "confirm cancel back swap cross circle triangle x o",
        Item::KurenaiCompactFlames => "light rays glares fire torch",
        Item::AssetPack => "texture pack hd textures mods",
        Item::Volume => "sound audio",
        Item::Vibration => "rumble haptics",
        Item::Fullscreen => "full screen borderless",
        Item::Retro => "original retro f8",
        Item::RenderResolution => "native resolution render scale height widescreen",
        Item::Antialiasing => "anti aliasing msaa",
        Item::Fps => "frame rate framerate",
        _ => "",
    }
}

fn matches(state: State<'_>, query: &str) -> Vec<Hit> {
    let query = query.trim().to_lowercase();
    let words: Vec<_> = query.split_whitespace().collect();
    let mut hits = Vec::new();
    let mut add = |mut hit: Hit, aliases: &str, help: &str| {
        let label = hit.label.to_lowercase();
        let all = |s: &str| {
            words.iter().all(|w| {
                if w.len() == 1 {
                    s.split(|c: char| !c.is_alphanumeric())
                        .any(|token| token == *w)
                } else {
                    s.contains(*w)
                }
            })
        };
        hit.score = if label == query {
            0
        } else if label.starts_with(&query) {
            1
        } else if all(&label) {
            2
        } else {
            let terms = format!("{label} {} {aliases}", hit.location).to_lowercase();
            if all(&terms) {
                3
            } else if all(&format!("{terms} {}", help.to_lowercase())) {
                4
            } else {
                return;
            }
        };
        hits.push(hit);
    };
    let runtime = state.runtime;
    for tool in Tool::all() {
        add(
            Hit {
                label: tool.name(),
                target: Target::Tool(tool),
                location: tool.location(),
                entry: None,
                reason: tool.unavailable(runtime),
                score: 0,
            },
            tool.keywords(),
            "",
        );
    }
    let defaults = super::Settings::default();
    for &page in runtime.pages() {
        let extra = match page {
            Page::General => "startup check for game updates",
            Page::Assets => "hd artwork pack download and install import use local pack",
            Page::PlayerModel => {
                "choose player model gallery outfits skins preview mix fighting styles model folder weapons voices"
            }
            Page::Actor => "spawn patrols enemy replacements",
            Page::PersistentEffects => "blood color palette",
            Page::Time => "sky backdrop image",
            Page::Sky => "sky colors",
            Page::Simulation => "guard presets fast cutscenes rewind timeline sight",
            Page::Weather => "forecast preview",
            Page::Movement if matches!(runtime, Runtime::Gaisen | Runtime::Tenchu2) => {
                "tatsumaru wang xiaohai import export moves"
            }
            _ => "",
        };
        add(
            Hit {
                label: page.title(),
                target: Target::Page(page),
                location: page.group(),
                entry: None,
                reason: None,
                score: 0,
            },
            extra,
            "",
        );
        for entry in Entry::rows(page, state, &defaults) {
            let item = entry.row.item;
            let help = runtime.help(item, entry.row.help);
            add(
                Hit {
                    label: super::label(runtime, &entry.row),
                    target: Target::Row(page, entry.slot),
                    location: page.title(),
                    reason: runtime.unavailable(item),
                    entry: Some(entry),
                    score: 0,
                },
                aliases(item),
                help,
            );
        }
    }
    hits.sort_by_key(|hit| (hit.reason.is_some(), hit.score));
    hits
}

fn jump(menu: &mut Menu, state: State<'_>, target: Target, edits: &mut Vec<Edit>) {
    let query = std::mem::take(&mut menu.search.query);
    match target {
        Target::Tool(tool) if !tool.needs_selection() => {
            menu.search.clear();
            tool.open(state.runtime, menu, edits);
        }
        Target::Page(page) => {
            menu.select_page(page);
            menu.reveal_top = true;
        }
        Target::Row(page, index) => menu.select_row(page, index),
        Target::Tool(tool) => {
            super::index::Index::select(menu, super::index::View::Tools);
            menu.tools.select(Some(tool));
        }
    }
    menu.search.previous = query;
}

pub(super) fn show(
    ui: &mut Ui,
    menu: &mut Menu,
    table: &Table<'_>,
    edits: &mut Vec<Edit>,
    narrow: bool,
) -> bool {
    let state = table.state;
    let mobile = table.mobile;
    let field = ui
        .horizontal(|ui| {
            if !menu.search.previous.is_empty()
                && !menu.search.active()
                && ui
                    .button("‹ Results")
                    .on_hover_text(&menu.search.previous)
                    .clicked()
            {
                menu.search.query = std::mem::take(&mut menu.search.previous);
                menu.search.reveal = true;
            }
            if narrow && !menu.search.active() && ui.available_width() >= 175. {
                super::index::navigation(ui, menu, state.runtime, edits, true);
            }
            let hint = if mobile || ui.available_width() < 280. {
                "Search…"
            } else {
                "Search settings and tools    Ctrl+F"
            };
            super::super::surface::filter(ui, &mut menu.search.query, hint, true)
        })
        .inner;
    if field.changed() {
        menu.index.leave_sidebar();
        menu.search.selected = 0;
        menu.search.reveal = true;
        menu.search.previous.clear();
    }
    if !menu.search.active() {
        return false;
    }
    let hits = matches(state, &menu.search.query);
    let search = &mut menu.search;
    search.count = hits.len();
    search.selected = search.selected.min(hits.len().saturating_sub(1));
    ui.input_mut(|i| {
        for (key, action) in [
            (Key::ArrowDown, Action::Down),
            (Key::ArrowUp, Action::Up),
            (Key::Enter, Action::Confirm),
            (Key::Escape, Action::Back),
        ] {
            if i.consume_key(egui::Modifiers::NONE, key) {
                search.navigate(action);
            }
        }
    });
    if !search.active() {
        field.surrender_focus();
        return false;
    }
    let mut go = std::mem::take(&mut search.accept);
    let reveal = std::mem::take(&mut search.reveal);
    ui.separator();
    if hits.is_empty() {
        ui.label("No matching settings. Try fewer words or clear the search.");
        return true;
    }
    if ui.available_height() > 245. {
        ui.horizontal_wrapped(|ui| {
            ui.strong(format!("{} matches", hits.len()));
            ui.weak("Adjust a value here or select its name to open the section.");
        });
    }
    let selected = search.selected;
    if hits.iter().any(|hit| hit.entry.is_some()) {
        table.columns.header(ui, menu, false);
    }
    egui::ScrollArea::vertical()
        .id_salt("settings-results")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (idx, hit) in hits.iter().enumerate() {
                let (response, open) = if let Some(entry) = &hit.entry {
                    table.entry(ui, menu, entry, idx == selected, edits)
                } else {
                    let response = hit.row(ui, idx == selected);
                    let open = response.clicked();
                    (response, open)
                };
                if idx == selected && reveal {
                    response.scroll_to_me(Some(Align::Center));
                }
                if open {
                    menu.search.selected = idx;
                    go = true;
                }
                if let Some(reason) = hit.reason {
                    response.on_hover_text(reason);
                }
            }
        });
    if go {
        field.surrender_focus();
        let hit = &hits[menu.search.selected];
        jump(menu, state, hit.target, edits);
        ui.ctx().request_repaint();
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::menu;
    use super::*;
    use crate::{debug::Debug, settings::Settings};

    #[test]
    fn find_settings_and_tools_across_games() {
        let settings = Settings::default();
        let debug = Debug::default();
        for runtime in [
            Runtime::Gaisen,
            Runtime::Tenchu2,
            Runtime::Kurenai,
            Runtime::Darkness,
        ] {
            let state = State {
                settings: &settings,
                debug: &debug,
                runtime,
                lights: 0,
                paused: false,
                samples: &[1, 4],
            };
            let mut menu = Menu::default();
            let mut edits = Vec::new();
            for (term, expected) in [
                ("invert x", Item::InvertCameraX),
                ("confirm cancel", Item::MenuButtons),
                ("hd textures", Item::AssetPack),
            ] {
                let result = &matches(state, term)[0];
                assert!(
                    result.reason.is_none(),
                    "{}: {term} selected {}",
                    runtime.title(),
                    result.label
                );
                jump(&mut menu, state, result.target, &mut edits);
                let rows = menu::rows_for(runtime, menu.page, &settings, &debug, false);
                assert!(
                    rows[menu.row].item == expected,
                    "{}: {term} selected {}",
                    runtime.title(),
                    result.label
                );
                assert!(edits.is_empty());
            }
            assert!(matches(state, "controller remap")[0].target == Target::Tool(Tool::Controls));
            assert!(matches(state, "hd artwork download")[0].target == Target::Page(Page::Assets));
            assert!(matches(state, "zzzzzz").is_empty());
            if matches!(runtime, Runtime::Kurenai | Runtime::Darkness) {
                assert!(matches(state, "mission music")[0].target == Target::Tool(Tool::Audio));
                let blur = &matches(state, "stealth blur")[0];
                assert_eq!(blur.label, "Stealth-kill motion blur");
            }
            jump(
                &mut menu,
                state,
                matches(state, "Save diagnostic report")[0].target,
                &mut edits,
            );
            assert!(menu.index.tools_only() && edits.is_empty());
        }
    }

    #[test]
    fn keyboard_find_only_navigates_until_a_value_is_explicitly_changed() {
        let ctx = egui::Context::default();
        let settings = Settings::default();
        let debug = Debug::default();
        let state = State {
            settings: &settings,
            debug: &debug,
            runtime: Runtime::Kurenai,
            lights: 0,
            paused: false,
            samples: &[1, 4],
        };
        let mut menu = Menu {
            open: true,
            ..Default::default()
        };
        let key = |key, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let run = |menu: &mut Menu, events| {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(800., 600.),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    assert!(super::super::show(ctx, menu, state, None, None).is_empty());
                },
            );
        };
        run(&mut menu, vec![]);
        run(&mut menu, vec![key(Key::F, egui::Modifiers::COMMAND)]);
        run(&mut menu, vec![egui::Event::Text("torch flames".into())]);
        assert!(menu.search.active());
        assert!(menu.page == Page::General);
        run(&mut menu, vec![key(Key::Enter, egui::Modifiers::NONE)]);
        assert!(!menu.search.active());
        assert!(menu.page == Page::Graphics);
        assert!(
            menu::rows_for(state.runtime, menu.page, &settings, &debug, false)[menu.row].item
                == Item::KurenaiCompactFlames
        );
        run(&mut menu, vec![]);
        assert!(menu.open && !ctx.wants_keyboard_input());
    }
}
