use super::{Edit, Menu, Page, Runtime, Ui};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tool {
    Controls,
    Touch,
    Audio,
    Saves,
    Multiplayer,
    Presets,
    Benchmark,
    Diagnostics,
    Recording,
}

use Tool::*;

impl Tool {
    const ACTIONS: [Self; 5] = [Saves, Multiplayer, Benchmark, Recording, Diagnostics];
    pub(super) const EDITORS: [(Page, Self); 4] = [
        (Page::General, Audio),
        (Page::Graphics, Presets),
        (Page::Movement, Controls),
        (Page::Movement, Touch),
    ];

    pub(super) fn location(self) -> &'static str {
        Self::EDITORS
            .iter()
            .find(|(_, editor)| *editor == self)
            .map_or("Tools", |(page, _)| page.group())
    }

    pub(super) fn all() -> impl Iterator<Item = Self> {
        Self::EDITORS
            .into_iter()
            .map(|(_, editor)| editor)
            .chain(Self::ACTIONS)
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Controls => "Controls",
            Touch => "Touch controls",
            Audio => "Custom audio",
            Saves => "Campaign saves",
            Multiplayer => "Network multiplayer",
            Presets => "Presets / save as",
            Benchmark => "Benchmarks",
            Diagnostics => "Save diagnostic report",
            Recording => "Import rewind recording",
        }
    }

    pub(super) fn keywords(self) -> &'static str {
        match self {
            Controls => {
                "controller gamepad keyboard buttons key bindings mapping remap rebind pad connection input test SDL XInput"
            }
            Touch => "mobile android screen controller layout size opacity mirror tap hold",
            Audio => {
                "sounds music mission soundtrack episodes tracks replacements voices audio packs"
            }
            Saves => "save files profiles slots new load rename duplicate switch campaign progress",
            Multiplayer => "online netplay coop co-op connect lobby host join room",
            Presets => "visual presets graphics library save as custom create delete",
            Benchmark => "performance fps compare presets",
            Diagnostics => "diagnostics export bug report controller hardware log",
            Recording => "load replay history",
        }
    }

    fn edit(self) -> Option<Edit> {
        Some(match self {
            Controls => Edit::Controls,
            Multiplayer => Edit::Multiplayer,
            Presets => Edit::PresetLibrary,
            Benchmark => Edit::Benchmark,
            Diagnostics => Edit::Diagnostics,
            Recording => Edit::ImportRewind,
            Touch | Audio | Saves => return None,
        })
    }

    pub(super) fn unavailable(self, runtime: Runtime) -> Option<&'static str> {
        self.edit().and_then(|edit| runtime.unavailable_edit(&edit))
    }

    pub(super) fn open(self, runtime: Runtime, menu: &mut Menu, edits: &mut Vec<Edit>) {
        if self.unavailable(runtime).is_some() {
            return;
        }
        match self {
            Saves => {
                menu.notice.clear();
                use crate::campaign_saves::Game;
                let game = match runtime {
                    #[cfg(not(target_arch = "wasm32"))]
                    Runtime::Tenchu2 => Game::Tenchu2,
                    #[cfg(not(target_arch = "wasm32"))]
                    Runtime::Darkness => Game::Darkness,
                    #[cfg(not(target_arch = "wasm32"))]
                    Runtime::Kurenai => Game::Kurenai,
                    _ => Game::Tenchu1,
                };
                if let Err(error) = menu.campaigns.open(game) {
                    menu.notice = error;
                }
            }
            Audio => menu.combat_sounds.open(runtime == Runtime::Darkness),
            Touch => {
                menu.layout_editor = None;
                menu.touch_controls = true;
            }
            _ => edits.extend(self.edit()),
        }
    }

    pub(super) fn file_action(self) -> bool {
        matches!(self, Diagnostics | Recording)
    }
}

#[derive(Default)]
pub(crate) struct Focus {
    selected: usize,
    columns: usize,
    activate: bool,
    scroll: bool,
}

impl Focus {
    pub(super) fn select(&mut self, action: Option<Tool>) {
        self.selected = action
            .and_then(|a| Tool::ACTIONS.iter().position(|&tool| tool == a))
            .unwrap_or(0);
        self.scroll = true;
        self.activate = false;
    }

    pub(crate) fn at_top(&self) -> bool {
        self.selected < self.columns.max(1)
    }

    pub(crate) fn navigate(&mut self, action: crate::campaign::Action) {
        use crate::campaign::Action;
        let end = Tool::ACTIONS.len();
        let i = self.selected;
        let columns = self.columns.max(1);
        self.selected = match action {
            Action::Up => i.saturating_sub(columns),
            Action::Down if i + columns < end => i + columns,
            Action::Left => (i + end - 1) % end,
            Action::Right => (i + 1) % end,
            Action::Confirm | Action::Start => {
                self.activate = true;
                i
            }
            _ => i,
        };
        self.scroll = true;
    }
}

pub(super) fn shortcuts(ui: &mut Ui, menu: &mut Menu, runtime: Runtime, edits: &mut Vec<Edit>) {
    let width = ui.available_width();
    let columns = if width >= 556. {
        3
    } else if width >= 310. {
        2
    } else {
        1
    };
    let gap = ui.spacing().item_spacing.x;
    let cell = (width + gap) / columns as f32 - gap;
    let focus = &mut menu.tools;
    focus.columns = columns;
    let scroll = std::mem::take(&mut focus.scroll);
    let activate = std::mem::take(&mut focus.activate);
    let mut open = None;
    for (row_index, row) in Tool::ACTIONS.chunks(columns).enumerate() {
        ui.horizontal(|ui| {
            for (column, &tool) in row.iter().enumerate() {
                let i = row_index * columns + column;
                let selected = focus.selected == i && !menu.index.in_sidebar();
                let reason = tool.unavailable(runtime);
                let mark = if tool.file_action() { "…" } else { "  ›" };
                let name = match tool {
                    Recording if cell < 180. => "Import recording",
                    Diagnostics if cell < 180. => "Save diagnostics",
                    _ => tool.name(),
                };
                let button = egui::Button::new(format!("{name}{mark}"))
                    .min_size(egui::vec2(cell, 32.))
                    .selected(selected);
                let response = ui.add_enabled(reason.is_none(), button);
                if scroll && selected {
                    response.scroll_to_me(Some(egui::Align::Center));
                }
                if let Some(reason) = reason {
                    response.on_disabled_hover_text(reason);
                } else {
                    if response.clicked() || selected && activate {
                        open = Some(tool);
                    }
                    if tool == Diagnostics {
                        response.on_hover_text("Save a JSON file with settings, version, hardware, recent inputs, timings and game state. Personal paths are redacted. Review before sharing.");
                    }
                }
            }
        });
    }
    if let Some(tool) = open {
        tool.open(runtime, menu, edits);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        campaign::Action,
        debug::Debug,
        settings::{Settings, overlay},
    };

    #[test]
    fn controller_can_open_settings_from_the_sidebar_and_use_tools() {
        let settings = Settings::default();
        let debug = Debug::default();
        for runtime in [
            Runtime::Gaisen,
            Runtime::Tenchu2,
            Runtime::Darkness,
            Runtime::Kurenai,
        ] {
            let ctx = egui::Context::default();
            let mut menu = Menu {
                open: true,
                ..Default::default()
            };
            let state = overlay::State {
                settings: &settings,
                debug: &debug,
                runtime,
                lights: 0,
                paused: false,
                samples: &[1, 4],
            };
            let draw = |menu: &mut Menu| {
                let mut edits = Vec::new();
                let _ = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1200., 800.),
                        )),
                        ..Default::default()
                    },
                    |ctx| {
                        edits = overlay::show(ctx, menu, state, None, None);
                    },
                );
                edits
            };
            for _ in 0..3 {
                assert!(draw(&mut menu).is_empty());
            }
            let count =
                crate::settings::menu::rows_for(runtime, menu.page, &settings, &debug, false).len();
            // Up from General focuses the sidebar. All four runtimes have
            // the same route through Audio, Graphics, Presets and Overlays.
            assert!(menu.action(Action::Up, count).is_none());
            assert!(menu.index.in_sidebar());
            for _ in 0..6 {
                assert!(menu.action(Action::Down, count).is_none());
            }
            assert!(menu.action(Action::Confirm, count).is_none());
            assert!(matches!(&*draw(&mut menu), [Edit::Controls]));
            assert!(draw(&mut menu).is_empty());
            super::super::index::Index::select(&mut menu, super::super::index::View::Tools);
            draw(&mut menu);
            menu.action(Action::Right, count);
            menu.action(Action::Confirm, count);
            let edits = draw(&mut menu);
            if runtime.unavailable_edit(&Edit::Multiplayer).is_none() {
                assert!(matches!(&*edits, [Edit::Multiplayer]));
            } else {
                assert!(edits.is_empty());
            }
            assert!(menu.row == 0);
        }
    }
}
