//! The list orders the existing (page, row) targets. All four input paths still
//! edit the exact same items as when browsing an individual section.
use super::{Edit, Item, Menu, Page, Row, Runtime, Settings, State, Ui, label, menu, tools::Tool};
use crate::{campaign::Action, ui::theme};
use egui::{Color32, RichText};

#[derive(Default, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum View {
    #[default]
    Section,
    All,
    Pinned,
    Changed,
    Tools,
}

impl View {
    pub(super) fn title(self, page: Page) -> &'static str {
        match self {
            Self::Section => page.title(),
            Self::All => "All settings",
            Self::Pinned => "Pinned",
            Self::Changed => "Changed",
            Self::Tools => "Tools",
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sort {
    #[default]
    Natural,
    Name,
    Section,
}

#[derive(Default)]
pub(crate) struct Index {
    pub(super) view: View,
    pub(super) sort: Sort,
    order: Vec<(Page, usize)>,
    changed: std::collections::HashSet<(&'static str, Page, &'static str)>,
    links: Vec<Link>,
    focus: Option<usize>,
    activate: bool,
}

impl Index {
    pub(crate) fn all() -> Self {
        Self {
            view: View::All,
            ..Self::default()
        }
    }

    pub(crate) fn tools_only(&self) -> bool {
        self.view == View::Tools
    }

    pub(crate) fn empty(&self) -> bool {
        matches!(self.view, View::Changed | View::Pinned | View::Tools) && self.order.is_empty()
    }

    pub(crate) fn navigate(&self, action: Action, page: &mut Page, row: &mut usize) -> bool {
        if self.view == View::Tools || self.view == View::Section || matches!(action, Action::Back)
        {
            return false;
        }
        if self.order.is_empty() {
            return self.empty();
        }
        let n = self.order.len();
        let i = self
            .order
            .iter()
            .position(|&target| target == (*page, *row))
            .unwrap_or(0);
        let next = match action {
            Action::Up => (i + n - 1) % n,
            Action::Down => (i + 1) % n,
            _ => return false,
        };
        (*page, *row) = self.order[next];
        true
    }

    pub(super) fn select(menu: &mut Menu, view: View) {
        if view == View::Changed && menu.index.view == view {
            menu.index.leave_sidebar();
            return;
        }
        menu.select_page(Page::General);
        menu.index.view = view;
        menu.reveal_top = true;
        if view == View::Tools {
            menu.tools.select(None);
        }
    }

    pub(super) fn filter(menu: &mut Menu, runtime: Runtime, rows: &mut Vec<Entry>) {
        match menu.index.view {
            View::Changed => rows.retain(|r| {
                if r.default.is_none() || runtime.unavailable(r.row.item).is_some() {
                    return false;
                }
                // Keep membership for this visit, but rebuild values and targets every frame.
                let key = (runtime.title(), r.page, label(runtime, &r.row));
                if r.changed() {
                    menu.index.changed.insert(key);
                    true
                } else {
                    menu.index.changed.contains(&key)
                }
            }),
            View::Pinned => rows.retain(|r| r.pinned),
            _ => {}
        }
        if matches!(menu.index.view, View::Changed | View::Pinned) {
            let mut seen = std::collections::HashSet::new();
            rows.retain(|r| seen.insert(label(runtime, &r.row)));
        }
        rows.sort_by_key(|entry| {
            let key = match menu.index.sort {
                Sort::Name => label(runtime, &entry.row),
                Sort::Section => entry.page.title(),
                Sort::Natural => "",
            };
            (runtime.unavailable(entry.row.item).is_some(), key)
        });
        menu.index.order.clear();
        menu.index.order.extend(rows.iter().map(Entry::target));
        if !menu.index.order.contains(&(menu.page, menu.row))
            && let Some(&target) = menu.index.order.first()
        {
            (menu.page, menu.row) = target;
        }
    }
}

pub(super) struct Entry {
    pub page: Page,
    pub slot: usize,
    pub row: Row,
    pub default: Option<String>,
    pub pinned: bool,
}

impl Entry {
    pub fn target(&self) -> (Page, usize) {
        (self.page, self.slot)
    }
    pub fn changed(&self) -> bool {
        self.default.as_ref().is_some_and(|v| *v != self.row.value)
    }
    pub fn key(runtime: Runtime, row: &Row) -> String {
        format!("{} / {}", runtime.title(), label(runtime, row))
    }
    pub fn help(&self, runtime: Runtime) -> &'static str {
        runtime
            .unavailable(self.row.item)
            .unwrap_or_else(|| runtime.help(self.row.item, self.row.help))
    }
    pub fn rows(page: Page, state: State<'_>, defaults: &Settings) -> Vec<Self> {
        let State {
            runtime,
            settings,
            debug,
            paused,
            ..
        } = state;
        // Use the live mission context on both sides. A new target or a change
        // of hero is not itself a change to a saved preference.
        let build = |settings: &Settings| {
            let mut rows = menu::rows_for(runtime, page, settings, debug, paused);
            if runtime == Runtime::Kurenai {
                for row in &mut rows {
                    match row.item {
                        Item::KurenaiBody(hero) => row.value = settings.kurenai_model(hero),
                        Item::Antialiasing => {
                            row.value = menu::sample_label(super::super::edit::supported_samples(
                                state.samples,
                                settings.graphics.samples,
                            ))
                        }
                        _ => {}
                    }
                }
            }
            rows
        };
        let baseline = build(defaults);
        let rows = build(settings);
        rows.into_iter()
            .enumerate()
            .map(|(slot, row)| {
                let default = if row.item.button()
                    || matches!(
                        row.item,
                        Item::Actor | Item::Target(_) | Item::LightAxis(_) | Item::Inventory(_)
                    ) {
                    None
                } else {
                    baseline
                        .get(slot)
                        .filter(|r| r.item == row.item)
                        .or_else(|| baseline.iter().find(|r| r.item == row.item))
                        .map(|r| r.value.clone())
                };
                let pinned = !settings.pinned_settings.is_empty()
                    && settings.pinned_settings.contains(&Self::key(runtime, &row));
                Self {
                    page,
                    slot,
                    row,
                    default,
                    pinned,
                }
            })
            .collect()
    }
}

pub(super) fn style(ui: &mut Ui, mobile: bool) {
    super::super::surface::style(ui);
    let spacing = ui.spacing_mut();
    spacing.item_spacing = egui::vec2(6., 3.);
    spacing.interact_size.y = if mobile { 32. } else { 25. };
    let v = ui.visuals_mut();
    v.override_text_color = Some(theme::WARM_WHITE);
    v.selection.bg_fill = Color32::from_rgb(75, 53, 35);
    v.selection.stroke = egui::Stroke::new(1.0_f32, theme::AMBER);
    v.widgets.hovered.bg_stroke.color = theme::AMBER;
    v.widgets.active.bg_stroke.color = theme::AMBER;
    v.widgets.active.bg_fill = Color32::from_rgb(92, 65, 37);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(40, 41, 43);
    v.widgets.noninteractive.bg_stroke.color = Color32::from_rgb(64, 60, 55);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Link {
    Collection(View),
    Section(Page),
    Editor(Tool),
}

impl Link {
    fn list(runtime: Runtime) -> Vec<Self> {
        let mut links = vec![
            Self::Collection(View::All),
            Self::Collection(View::Pinned),
            Self::Collection(View::Changed),
            Self::Collection(View::Tools),
        ];
        for &page in runtime.pages() {
            links.push(Self::Section(page));
            for (parent, editor) in Tool::EDITORS {
                if page == parent {
                    links.push(Self::Editor(editor));
                }
            }
        }
        links
    }
    fn title(self) -> &'static str {
        match self {
            Self::Section(page) => page.title(),
            Self::Collection(view) => view.title(Page::General),
            Self::Editor(tool) => tool.name(),
        }
    }
    fn group(self) -> &'static str {
        match self {
            Self::Section(page) => page.group(),
            Self::Editor(tool) => tool.location(),
            Self::Collection(_) => "",
        }
    }
    fn open(self, menu: &mut Menu, runtime: Runtime, edits: &mut Vec<Edit>) {
        menu.index.focus = None;
        match self {
            Self::Section(page) => {
                menu.select_page(page);
                menu.reveal_top = true;
            }
            Self::Collection(view) => Index::select(menu, view),
            Self::Editor(tool) => tool.open(runtime, menu, edits),
        }
    }
}

impl Index {
    pub(super) fn leave_sidebar(&mut self) {
        self.focus = None;
        self.activate = false;
    }
    pub(crate) fn in_sidebar(&self) -> bool {
        self.focus.is_some()
    }

    fn current(&self, page: Page) -> Link {
        if self.view == View::Section {
            Link::Section(page)
        } else {
            Link::Collection(self.view)
        }
    }

    pub(crate) fn sidebar(
        &mut self,
        action: Action,
        page: Page,
        row: usize,
        first_tool: bool,
    ) -> bool {
        if self.links.is_empty() {
            return false;
        }
        if let Some(i) = self.focus {
            let n = self.links.len();
            self.focus = match action {
                Action::Up => Some((i + n - 1) % n),
                Action::Down => Some((i + 1) % n),
                Action::Start | Action::Confirm => {
                    self.activate = true;
                    Some(i)
                }
                Action::Back | Action::Left | Action::Right => None,
                Action::Replay => Some(i),
            };
            return true;
        }
        let first = match self.view {
            View::Tools => first_tool,
            View::Section => row == 0,
            _ => self
                .order
                .first()
                .is_none_or(|&target| target == (page, row)),
        };
        if first && matches!(action, Action::Up) {
            self.focus = self.links.iter().position(|&v| v == self.current(page));
            return true;
        }
        false
    }
}

pub(super) fn navigation(
    ui: &mut Ui,
    menu: &mut Menu,
    runtime: Runtime,
    edits: &mut Vec<Edit>,
    narrow: bool,
) {
    if menu.index.links.is_empty() {
        menu.index.links = Link::list(runtime);
    }
    let index = &mut menu.index;
    let active = index.current(menu.page);
    let selected = index.focus.map(|i| index.links[i]);
    let mut go = if std::mem::take(&mut index.activate) {
        selected
    } else {
        None
    };
    let mut choices = |ui: &mut Ui| {
        let mut group = "";
        for &link in &index.links {
            if group != link.group() {
                group = link.group();
                ui.add_space(5.);
                ui.label(
                    RichText::new(group.to_uppercase())
                        .size(11.)
                        .color(theme::AMBER),
                );
            }
            let here = selected.unwrap_or(active) == link && !menu.search.active();
            let mut title = link.title().to_owned();
            let mut reason = None;
            if let Link::Editor(tool) = link {
                title.push_str("  ›");
                reason = tool.unavailable(runtime);
            }
            let button = egui::SelectableLabel::new(
                here,
                RichText::new(title).color(if here {
                    theme::AMBER
                } else {
                    theme::WARM_WHITE
                }),
            );
            let response = ui.add_enabled(reason.is_none(), button);
            if here && (menu.reveal_row || menu.reveal_top || selected.is_some()) {
                response.scroll_to_me(Some(egui::Align::Center));
            }
            if response.clicked() {
                go = Some(link);
                if narrow {
                    ui.close_menu()
                }
            }
            if let Some(reason) = reason {
                response.on_disabled_hover_text(reason);
            }
        }
    };
    if narrow {
        let title = selected.unwrap_or(active).title();
        let color = if selected.is_some() {
            theme::AMBER
        } else {
            theme::WARM_WHITE
        };
        egui::ComboBox::from_id_salt("settings-category")
            .selected_text(RichText::new(title).color(color))
            .width((ui.available_width() * 0.42).min(192.))
            .truncate()
            .show_ui(ui, choices);
    } else {
        ui.with_layout(
            egui::Layout::top_down_justified(egui::Align::Min),
            &mut choices,
        );
    }
    if let Some(link) = go {
        link.open(menu, runtime, edits);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{debug::Debug, settings::overlay::Preference};
    use egui::{Event, PointerButton, Pos2, Rect, vec2};

    fn state<'a>(runtime: Runtime, settings: &'a Settings, debug: &'a Debug) -> State<'a> {
        State {
            runtime,
            settings,
            debug,
            paused: false,
            lights: 0,
            samples: &[1, 4],
        }
    }

    #[test]
    fn a_sorted_or_filtered_list_edits_the_original_setting_in_the_right_game() {
        let defaults = Settings::default();
        let debug = Debug::default();
        let mut settings = defaults.clone();
        let mut menu = Menu::indexed();
        let runtime = Runtime::Kurenai;
        let list = |menu: &mut Menu, game: Runtime, settings: &Settings| {
            let state = state(game, settings, &debug);
            let mut entries = game
                .pages()
                .iter()
                .flat_map(|&p| Entry::rows(p, state, &defaults))
                .collect();
            Index::filter(menu, game, &mut entries);
            entries
        };
        let all = list(&mut menu, runtime, &settings);
        for item in [Item::Fps, Item::InvertCameraX] {
            let entry = all.iter().find(|e| e.row.item == item).unwrap();
            Preference::IndexPin(Entry::key(runtime, &entry.row), true).apply(&mut settings);
        }
        let mut settings: Settings =
            serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
        Index::select(&mut menu, View::Pinned);
        menu.index.sort = Sort::Name;
        let pins = list(&mut menu, runtime, &settings);
        assert_eq!(pins.len(), 2);
        assert_ne!(pins[0].page, pins[1].page);
        let current = |menu: &Menu, settings: &Settings| {
            menu::rows_for(runtime, menu.page, settings, &debug, false)[menu.row].item
        };
        assert!(current(&menu, &settings) == pins[0].row.item);
        menu.action(Action::Down, 1);
        assert!(current(&menu, &settings) == pins[1].row.item);
        menu.action(Action::Up, 1);
        assert!(current(&menu, &settings) == pins[0].row.item);
        assert!(list(&mut menu, Runtime::Darkness, &settings).is_empty());
        assert!(menu.action(Action::Confirm, 1).is_none() && !menu.can_reset_selected());

        Index::select(&mut menu, View::Changed);
        settings.show_fps = true;
        let changes = list(&mut menu, runtime, &settings);
        assert_eq!(changes.len(), 1);
        assert!(menu.can_reset_selected() && current(&menu, &settings) == Item::Fps);
        assert!(current(&menu, &settings).reset_setting(&mut settings));
        menu.index.sort = Sort::Section;
        let reset = list(&mut menu, runtime, &settings);
        assert_eq!(reset.len(), 1);
        assert!(!reset[0].changed() && !settings.show_fps);
        assert!(current(&menu, &settings) == Item::Fps);
        Index::select(&mut menu, View::Changed);
        settings.navigation.invert_x = !settings.navigation.invert_x;
        assert_eq!(list(&mut menu, runtime, &settings).len(), 2);
        settings.navigation.invert_x = defaults.navigation.invert_x;
        assert_eq!(list(&mut menu, runtime, &settings).len(), 2);
        menu.select_row(reset[0].page, reset[0].slot);
        assert!(menu.index.view == View::Section && menu.reveal_row);
        assert!(current(&menu, &settings) == Item::Fps);
        Index::select(&mut menu, View::Changed);
        assert!(list(&mut menu, runtime, &settings).is_empty());
        assert!(!settings.show_fps && !menu.can_reset_selected());
    }

    #[test]
    fn title_drag_and_resize_survive_filtering_on_desktop_and_touch_layouts() {
        let settings = Settings::default();
        let debug = Debug::default();
        for (size, mobile) in [
            (vec2(1450., 970.), false),
            (vec2(640., 360.), true),
            (vec2(360., 740.), true),
        ] {
            let ctx = egui::Context::default();
            crate::fonts::install(&ctx);
            let mut menu = Menu {
                open: true,
                ..Menu::indexed()
            };
            let screen = Rect::from_min_size(Pos2::ZERO, size);
            let frame = |menu: &mut Menu, events| {
                let _ = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        events,
                        ..Default::default()
                    },
                    |ctx| {
                        let edits = super::super::show_on_screen(
                            ctx,
                            menu,
                            state(Runtime::Kurenai, &settings, &debug),
                            None,
                            None,
                            mobile,
                        );
                        assert!(edits.is_empty());
                    },
                );
                let id = crate::settings::surface::id_for_screen(&ctx, "settings-tools");
                ctx.memory(|m| m.area_rect(id).unwrap())
            };
            let drag = |menu: &mut Menu, p: Pos2, q: Pos2| {
                let pointer = |pos, pressed| Event::PointerButton {
                    pos,
                    pressed,
                    button: PointerButton::Primary,
                    modifiers: Default::default(),
                };
                frame(menu, vec![Event::PointerMoved(p)]);
                frame(menu, vec![pointer(p, true)]);
                frame(menu, vec![Event::PointerMoved(q)]);
                frame(menu, vec![pointer(q, false)]);
                frame(menu, vec![])
            };
            for _ in 0..4 {
                frame(&mut menu, vec![]);
            }
            let initial = frame(&mut menu, vec![]);
            let corner = initial.right_bottom() - vec2(4., 4.);
            let resized = drag(&mut menu, corner, corner - vec2(88., 65.));
            assert!(
                resized.height() < initial.height() - 36.,
                "{size} {initial:?} -> {resized:?}"
            );
            let title = resized.center_top() + vec2(0., 14.);
            let moved = drag(&mut menu, title, title + vec2(20., 38.));
            assert!(
                moved.top() > resized.top() + 24. && screen.contains_rect(moved),
                "{size} {resized:?} -> {moved:?}"
            );
            menu.search.query = "camera".into();
            for _ in 0..3 {
                frame(&mut menu, vec![]);
            }
            let filtered = frame(&mut menu, vec![]);
            assert!(
                (moved.min - filtered.min).length() < 2.,
                "{size} {moved:?} -> {filtered:?}"
            );
            let title = filtered.center_top() + vec2(0., 14.);
            let clamped = drag(&mut menu, title, Pos2::ZERO);
            assert!(screen.contains_rect(clamped), "{size} {clamped:?}");
        }
    }
}
