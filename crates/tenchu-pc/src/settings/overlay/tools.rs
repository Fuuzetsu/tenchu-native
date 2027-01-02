use super::{Edit, Menu, Page, Runtime, Ui};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tool {
    Title,
    Jump,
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
    const ACTIONS: &[Self] = &[
        Title,
        Jump,
        Saves,
        Multiplayer,
        Benchmark,
        Recording,
        Diagnostics,
    ];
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
            .chain(Self::ACTIONS.iter().copied())
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Title => "Back to title menu",
            Jump => "Jump to another game",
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
            Title => "return main menu quit exit mission title screen",
            Jump => {
                "quick switch game title menu shinobi gaisen tenchu 2 kurenai taizen return from darkness rfd"
            }
            Controls => {
                "controller gamepad keyboard buttons key bindings mapping remap rebind pad connection input test SDL XInput"
            }
            Touch => "mobile android screen controller layout size opacity mirror tap hold",
            Audio => {
                "sounds music mission soundtrack episodes tracks replacements voices audio packs"
            }
            Saves => "save files profiles slots new load rename duplicate switch campaign progress",
            Multiplayer => "online netplay coop co-op connect lobby host join room",
            Presets => {
                "visual presets graphics library save as custom create clone duplicate edit rename delete per game"
            }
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
            Touch | Audio | Saves | Title | Jump => return None,
        })
    }

    pub(super) fn unavailable(self, runtime: Runtime) -> Option<&'static str> {
        #[cfg(target_arch = "wasm32")]
        if self == Jump {
            return Some("The browser build only runs Shinobi Gaisen.");
        }
        self.edit().and_then(|edit| runtime.unavailable_edit(&edit))
    }

    pub(super) fn open(self, runtime: Runtime, menu: &mut Menu, edits: &mut Vec<Edit>) {
        if self.unavailable(runtime).is_some() {
            return;
        }
        match self {
            Title | Jump => {
                menu.tools.prompt = Some(self);
                menu.tools.selected = 0;
                menu.tools.scroll = true;
            }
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
                    #[cfg(not(target_arch = "wasm32"))]
                    Runtime::Taizen => Game::Taizen,
                    _ => Game::Tenchu1,
                };
                if let Err(error) = menu.campaigns.open(game) {
                    menu.notice = error;
                }
            }
            Audio if runtime == Runtime::Taizen => edits.push(Edit::Change(
                super::Item::Taizen(crate::settings::taizen::Control::Audio),
                1,
            )),
            Audio => menu.combat_sounds.open(runtime == Runtime::Darkness),
            Touch => {
                menu.layout_editor = None;
                menu.touch_controls = true;
            }
            _ => edits.extend(self.edit()),
        }
    }

    pub(super) fn needs_selection(self) -> bool {
        matches!(self, Diagnostics | Recording | Title | Jump)
    }
}

#[derive(Default)]
pub(crate) struct Focus {
    selected: usize,
    prompt: Option<Tool>,
    activate: bool,
    scroll: bool,
}

impl Focus {
    pub(super) fn select(&mut self, action: Option<Tool>) {
        self.prompt = None;
        self.selected = action
            .and_then(|a| Tool::ACTIONS.iter().position(|&tool| tool == a))
            .unwrap_or(0);
        self.scroll = true;
        self.activate = false;
    }

    pub(crate) fn at_top(&self) -> bool {
        self.selected == 0 && self.prompt.is_none()
    }

    pub(crate) fn navigate(&mut self, action: crate::campaign::Action) {
        use crate::campaign::Action;
        let end = match self.prompt {
            Some(Title) => 2,
            Some(Jump) => 5,
            _ => Tool::ACTIONS.len(),
        };
        let i = self.selected;
        self.selected = match action {
            Action::Up | Action::Left => (i + end - 1) % end,
            Action::Down | Action::Right => (i + 1) % end,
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
    let focus = &mut menu.tools;
    let scroll = std::mem::take(&mut focus.scroll);
    let activate = std::mem::take(&mut focus.activate);
    let sidebar = menu.index.in_sidebar();
    let row = |ui: &mut Ui, i: usize, label: &str, reason: Option<&str>| {
        let selected = !sidebar && focus.selected == i;
        let response = ui.add_enabled(
            reason.is_none(),
            egui::Button::new(label)
                .min_size(egui::vec2(ui.available_width(), 35.))
                .selected(selected),
        );
        if scroll && selected {
            response.scroll_to_me(Some(egui::Align::Center));
        }
        if let Some(reason) = reason {
            response.on_disabled_hover_text(reason);
            false
        } else {
            response.clicked() || selected && activate
        }
    };
    if let Some(tool) = focus.prompt {
        super::heading(ui, tool.name());
        ui.label("Leaving ends the current session. Unsaved progress will be lost.");
        let mut done = row(ui, 0, "Cancel", None);
        if tool == Title {
            if row(
                ui,
                1,
                &format!("Return to {} title menu", runtime.title()),
                None,
            ) {
                edits.push(Edit::Title(runtime));
                done = true;
            }
        } else {
            for (i, target) in other_games(runtime).enumerate() {
                if row(ui, i + 1, target.title(), None) {
                    edits.push(Edit::Title(target));
                    done = true;
                }
            }
        }
        if done {
            focus.select(Some(tool));
        }
        return;
    }
    let mut open = None;
    for (i, &tool) in Tool::ACTIONS.iter().enumerate() {
        if tool == Title {
            super::heading(ui, "Game navigation");
        }
        if tool == Saves {
            super::heading(ui, "Saves & multiplayer");
        }
        if tool == Benchmark {
            super::heading(ui, "Performance & diagnostics");
        }
        let mark = if tool.needs_selection() {
            "…"
        } else {
            "  ›"
        };
        if row(
            ui,
            i,
            &format!("{}{mark}", tool.name()),
            tool.unavailable(runtime),
        ) {
            open = Some(tool);
        }
    }
    ui.weak("Diagnostic reports include settings, hardware, recent inputs, timings and game state. Review the file before sharing it.");
    if let Some(tool) = open {
        tool.open(runtime, menu, edits);
    }
}

fn other_games(runtime: Runtime) -> impl Iterator<Item = Runtime> {
    [
        Runtime::Gaisen,
        Runtime::Tenchu2,
        Runtime::Darkness,
        Runtime::Kurenai,
        Runtime::Taizen,
    ]
    .into_iter()
    .filter(move |&game| game != runtime)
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
            menu.action(Action::Confirm, count);
            assert!(draw(&mut menu).is_empty());
            menu.action(Action::Down, count);
            menu.action(Action::Confirm, count);
            assert!(matches!(&*draw(&mut menu),[Edit::Title(game)] if *game==runtime));
            for (i, game) in other_games(runtime).enumerate() {
                menu.tools.select(Some(Jump));
                menu.action(Action::Confirm, count);
                assert!(draw(&mut menu).is_empty());
                for _ in 0..=i {
                    menu.action(Action::Down, count);
                }
                menu.action(Action::Confirm, count);
                assert!(
                    matches!(&*draw(&mut menu),[Edit::Title(target)] if *target==game&&*target!=runtime)
                );
            }
            menu.tools.select(Some(Saves));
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
