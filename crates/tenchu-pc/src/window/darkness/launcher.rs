mod waves;
use super::Session;
use crate::{campaign::Action, controls};
use egui::{Align2, Color32, FontId, RichText, Stroke, vec2};
use tenchu_rfd::campaign::{
    Hero, MULTIPLAYER_STAGES, Mission, multiplayer_goal, multiplayer_stage, stage_name,
};
use winit::keyboard::KeyCode;

const GOLD: Color32 = Color32::from_rgb(239, 192, 119);
const WHITE: Color32 = Color32::from_rgb(245, 237, 222);
const MUTED: Color32 = Color32::from_rgb(188, 175, 161);
const INK: Color32 = Color32::from_rgb(24, 20, 22);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Row {
    Hero,
    Mode,
    Stage,
    Layout,
    Difficulty,
    #[default]
    Launch,
    Waves,
    WaveSolo,
    WavePair,
    WaveRoom,
    Resume,
    Settings,
    Title,
    Quit,
}

const ROWS: [Row; 11] = [
    Row::Hero,
    Row::Mode,
    Row::Stage,
    Row::Layout,
    Row::Difficulty,
    Row::Launch,
    Row::Waves,
    Row::Resume,
    Row::Settings,
    Row::Title,
    Row::Quit,
];

#[derive(Default)]
pub(super) struct Launcher {
    mission: Mission,
    cursor: Row,
    pub practicing: bool,
    unlocked: bool,
    waves: waves::Editor,
}

fn cycle(index: usize, step: i32, count: usize) -> usize {
    (index as i32 + step).rem_euclid(count as i32) as usize
}

impl Launcher {
    pub(super) fn draft(&self) -> Option<&tenchu_rfd::waves::Mission> {
        let mission = &self.waves.mission;
        mission.validate().is_ok().then_some(mission)
    }

    pub(super) fn back_from_waves(&mut self) -> bool {
        std::mem::take(&mut self.waves.open)
    }

    fn set_unlocked(&mut self, unlocked: bool) {
        self.unlocked = unlocked;
        if !unlocked {
            if multiplayer_stage(self.mission.stage).is_some() {
                self.mission.stage = self.mission.hero.story()[0];
            }
            if self.cursor == Row::Mode {
                self.cursor = Row::Stage;
            }
        }
    }

    pub(super) fn open_solo(&mut self) {
        self.waves.open = false;
        self.set_unlocked(true);
        self.mission.stage = MULTIPLAYER_STAGES[0][0];
        self.mission.layout = 0;
        self.cursor = Row::Stage;
    }

    fn single_layout(&self) -> bool {
        matches!(self.mission.stage, 17 | 26 | 28)
            || multiplayer_stage(self.mission.stage).is_some()
    }

    fn step(&mut self, row: Row, delta: i32) {
        let fixed = self.single_layout();
        let multiplayer = multiplayer_stage(self.mission.stage);
        let m = &mut self.mission;
        match row {
            Row::Hero => {
                m.hero = Hero::ALL[cycle(m.hero as usize, delta, 3)];
                if multiplayer.is_none() {
                    m.stage = m.hero.story()[0];
                }
            }
            Row::Mode if self.unlocked => {
                let mode = multiplayer.map_or(0, |(mode, _)| mode + 1);
                let next = cycle(mode, delta, 3);
                m.stage = if next == 0 {
                    m.hero.story()[0]
                } else {
                    MULTIPLAYER_STAGES[next - 1][multiplayer.map_or(0, |(_, row)| row)]
                };
                m.layout = 0;
            }
            Row::Stage if let Some((mode, row)) = multiplayer => {
                let stages = MULTIPLAYER_STAGES[mode];
                m.stage = stages[cycle(row, delta, stages.len())];
            }
            Row::Stage => {
                let extra: &[u8] = if m.hero == Hero::Rikimaru {
                    &[17, 26, 28]
                } else {
                    &[]
                };
                let mut stages = m.hero.story().iter().chain(extra);
                let index = stages.clone().position(|&s| s == m.stage).unwrap();
                let next = cycle(index, delta, m.hero.story().len() + extra.len());
                m.stage = *stages.nth(next).unwrap();
                if self.single_layout() {
                    self.mission.layout = 0;
                }
            }
            Row::Layout if !fixed => {
                self.mission.layout = cycle(self.mission.layout as usize, delta, 3) as u8
            }
            Row::Difficulty => m.difficulty = cycle(m.difficulty as usize, delta, 3) as u8,
            _ => {}
        }
    }

    fn navigate(&mut self, action: Action) -> Option<Row> {
        let delta = if matches!(action, Action::Left | Action::Up) {
            -1
        } else {
            1
        };
        match action {
            Action::Up | Action::Down => {
                let i = ROWS.iter().position(|&r| r == self.cursor).unwrap();
                self.cursor = ROWS[cycle(i, delta, ROWS.len())];
                if self.cursor == Row::Mode && !self.unlocked {
                    self.cursor = if delta > 0 { Row::Stage } else { Row::Hero };
                }
                if self.cursor == Row::Layout && self.single_layout() {
                    self.cursor = if delta > 0 {
                        Row::Difficulty
                    } else {
                        Row::Stage
                    };
                }
            }
            Action::Left | Action::Right => self.step(self.cursor, delta),
            Action::Confirm => match self.cursor {
                Row::Hero | Row::Mode | Row::Stage | Row::Layout | Row::Difficulty => {
                    self.step(self.cursor, 1)
                }
                row => return Some(row),
            },
            Action::Start => return Some(Row::Launch),
            Action::Back => return Some(Row::Resume),
            Action::Replay => {}
        }
        None
    }

    fn selector(&mut self, ui: &mut egui::Ui, row: Row, name: &str, value: &str) {
        let enabled = row != Row::Layout || !self.single_layout();
        let active = self.cursor == row && enabled;
        let width = ui.available_width();
        let height = ui.spacing().interact_size.y;
        let label = if width < 400. { 76. } else { 104. };
        ui.horizontal(|ui| {
            ui.add_sized(
                [label, height],
                egui::Label::new(RichText::new(name).size(14.).color(if active {
                    GOLD
                } else {
                    MUTED
                }))
                .halign(egui::Align::Min),
            );
            let space = ui.spacing().item_spacing.x;
            let available = ui.available_width();
            ui.add_enabled_ui(enabled, |ui| {
                ui.horizontal(|ui| {
                    let style = &mut ui.style_mut().visuals.widgets;
                    style.inactive.bg_fill = Color32::from_rgb(49, 40, 40);
                    style.inactive.weak_bg_fill = style.inactive.bg_fill;
                    if active {
                        style.inactive.bg_stroke = Stroke::new(1.0_f32, GOLD);
                    }
                    let arrow = |symbol| egui::Button::new(RichText::new(symbol).color(GOLD));
                    let previous = ui.add_sized([32., height], arrow("◀"));
                    let text = egui::Button::new(RichText::new(value).size(14.).color(if active {
                        GOLD
                    } else {
                        WHITE
                    }))
                    .truncate();
                    let center = ui.add_sized([available - 64. - space * 2., height], text);
                    let next = ui.add_sized([32., height], arrow("▶"));
                    let left = previous.clicked_by(egui::PointerButton::Primary);
                    if left
                        || next.clicked_by(egui::PointerButton::Primary)
                        || center.clicked_by(egui::PointerButton::Primary)
                    {
                        self.cursor = row;
                        self.step(row, if left { -1 } else { 1 });
                    }
                });
            });
        });
    }

    fn body(&mut self, ui: &mut egui::Ui, title: bool) -> Option<Row> {
        let width = ui.available_width();
        let mut result = None;
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("Practice mission")
                    .font(FontId::proportional(22.))
                    .color(WHITE),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(if width > 320. {
                        "RETURN FROM DARKNESS"
                    } else {
                        "RFD"
                    })
                    .color(GOLD)
                    .size(11.)
                    .strong(),
                );
            });
        });
        ui.label(
            RichText::new(if title {
                "Start with the grappling hook. Practice won’t change your campaign save."
            } else {
                "Starting practice ends this run. Your campaign save stays unchanged."
            })
            .color(MUTED),
        );
        ui.add_space(3.);
        self.selector(ui, Row::Hero, "Character", self.mission.hero.name());
        if self.unlocked {
            let mode = match multiplayer_stage(self.mission.stage) {
                Some((0, _)) => "Co-op stages · Solo",
                Some(_) => "Versus arenas · Solo",
                None => "Campaign",
            };
            self.selector(ui, Row::Mode, "Mode", mode);
        }
        let m = self.mission;
        if let Some((mode, row)) = multiplayer_stage(m.stage) {
            let goal = multiplayer_goal(m.stage);
            let label = if mode == 0 { "Mission" } else { "Arena" };
            self.selector(ui, Row::Stage, label, &format!("{:02}   {goal}", row + 1));
            if self.mission.stage == 22 {
                ui.label(RichText::new("Stealth kill +30     Regular kill −10").color(MUTED));
            }
        } else {
            let stage = stage_name(m.stage);
            let stage = m
                .hero
                .story()
                .iter()
                .position(|&s| s == m.stage)
                .map_or_else(|| stage.to_owned(), |i| format!("{:02}   {stage}", i + 1));
            self.selector(ui, Row::Stage, "Mission", &stage);
            self.selector(
                ui,
                Row::Layout,
                "Layout",
                ["A", "B", "C"][self.mission.layout as usize],
            );
        }
        self.selector(
            ui,
            Row::Difficulty,
            "Difficulty",
            ["Easy", "Normal", "Hard"][self.mission.difficulty as usize],
        );
        ui.add_space(4.);
        let mut button = |ui: &mut egui::Ui, row, name: &str, w: f32| {
            let selected = self.cursor == row;
            let accent = row == Row::Launch;
            let text = RichText::new(name)
                .size(if accent { 15. } else { 13. })
                .color(if accent {
                    INK
                } else if selected {
                    GOLD
                } else {
                    WHITE
                });
            let mut b = egui::Button::new(text).fill(if accent {
                GOLD
            } else {
                Color32::from_rgb(50, 41, 41)
            });
            if selected {
                b = b.stroke(Stroke::new(1.5_f32, if accent { WHITE } else { GOLD }));
            }
            if ui
                .add_sized(
                    [
                        w,
                        if accent {
                            ui.spacing().interact_size.y + 5.
                        } else {
                            ui.spacing().interact_size.y
                        },
                    ],
                    b,
                )
                .clicked_by(egui::PointerButton::Primary)
            {
                result = Some(row);
            }
        };

        button(ui, Row::Launch, "Start practice", ui.available_width());
        button(
            ui,
            Row::Waves,
            "Custom waves · Solo / Co-op / Online",
            ui.available_width(),
        );
        let n = if width < 395. { 2. } else { 4. };
        let w = (ui.available_width() - (n - 1.) * 6.) / n;
        ui.horizontal_wrapped(|ui| {
            button(
                ui,
                Row::Resume,
                if title { "Play · F6" } else { "Resume · F6" },
                w,
            );
            button(ui, Row::Settings, "Settings · F1", w);
            button(ui, Row::Title, "Title screen", w);
            button(ui, Row::Quit, "Quit", w);
        });
        ui.add_space(2.);
        ui.label(
            RichText::new("↑ ↓ Select     ◀ ▶ Change     Enter Confirm     Esc Back")
                .size(12.)
                .color(MUTED),
        );

        result
    }

    fn show(&mut self, ctx: &egui::Context, title: bool, game: &super::Game) -> Option<Row> {
        let screen = ctx.screen_rect();
        let width = (screen.width() - 48.).clamp(265., if self.waves.open { 710. } else { 510. });
        let compact = screen.height() < 620. || screen.width() < 470.;
        let bottom = if compact || self.waves.open {
            12.
        } else if title {
            (screen.height() * 0.07).max(12.)
        } else {
            ((screen.height() - 354.) * 0.5).max(12.)
        };
        let mut result = None;
        let frame = egui::Frame::new()
            .inner_margin(if compact { 10 } else { 16 })
            .fill(INK)
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(147, 109, 74)))
            .corner_radius(5);
        egui::Area::new("rfd-launcher".into())
            .anchor(Align2::CENTER_BOTTOM, [0., -bottom])
            .movable(false)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                frame.show(ui, |ui| {
                    ui.set_width(width);
                    let height = (screen.height() - bottom - 52.).max(100.);
                    ui.set_max_height(height);
                    ui.spacing_mut().item_spacing = vec2(6., if compact { 2. } else { 5. });
                    ui.spacing_mut().interact_size.y = if compact { 24. } else { 29. };
                    egui::ScrollArea::vertical()
                        .max_height(height)
                        .show(ui, |ui| {
                            result = if self.waves.open {
                                self.waves.show(ui, self.mission, game)
                            } else {
                                self.body(ui, title)
                            };
                        });
                });
            });
        result
    }
}

impl Session {
    pub(super) fn wave_hud(&self, ctx: &egui::Context) {
        let Some((mission, wave)) = self.game.wave_progress() else {
            return;
        };
        if self.launcher
            || self.panel.open
            || self.multiplayer.open
            || self.debug.photo_mode
            || !self.settings.show_hud
        {
            return;
        }
        let state = self.game.state();
        let intro = state.mode == 3 && self.game.wave_intro();
        let text = if intro {
            format!("{}  ·  Wave {wave} / {}", mission.name, mission.waves.len())
        } else if state.mode == 3 {
            format!("Wave {wave} / {}", mission.waves.len())
        } else if matches!(state.mode, 1 | 2 | 7 | 9) {
            format!("{} · Waves {} · Co-op 6", mission.name, mission.waves.len())
        } else {
            return;
        };
        egui::Area::new("custom-wave-progress".into())
            .interactable(false)
            .anchor(
                if intro {
                    Align2::CENTER_CENTER
                } else {
                    Align2::CENTER_TOP
                },
                [0., 12.],
            )
            .show(ctx, |ui| {
                egui::Frame::new()
                    .inner_margin(6)
                    .fill(Color32::from_black_alpha(190))
                    .corner_radius(4)
                    .show(ui, |ui| {
                        ui.set_max_width((ctx.screen_rect().width() - 36.).max(90.));
                        ui.label(RichText::new(text).strong().color(GOLD).size(if intro {
                            24.
                        } else {
                            16.
                        }));
                        if intro {
                            let enemies = mission.waves[wave - 1]
                                .enemies
                                .iter()
                                .filter_map(|enemy| enemy.profile().ok().map(|p| p.name))
                                .collect::<Vec<_>>();
                            ui.label(RichText::new(enemies.join("  ·  ")).color(WHITE));
                        }
                    });
            });
    }

    fn choose(&mut self, row: Row) {
        match row {
            Row::Waves => self.quick.waves.open = true,
            Row::WaveRoom => {
                self.launcher = false;
                self.open_room();
                crate::window::multiplayer::waves::select(
                    &mut self.multiplayer.configuration,
                    &self.quick.waves.mission,
                );
            }
            Row::WaveSolo | Row::WavePair => {
                let m = self.quick.mission;
                let solo = (row == Row::WaveSolo).then_some((m.hero, m.difficulty));
                let result = self.title_game(None).and_then(|mut game| {
                    game.start_waves(self.quick.waves.mission.clone(), solo)?;
                    Ok(game)
                });
                match result {
                    Ok(game) => self.replace_game(game, true),
                    Err(error) => self.notice(error),
                }
            }
            Row::Launch | Row::Title => {
                let mission = (row == Row::Launch).then_some(self.quick.mission);
                if let Err(error) = self.restart(mission) {
                    self.notice(error);
                }
            }
            Row::Resume => {
                self.launcher = false;
                self.reset_input();
            }
            Row::Settings => self.toggle(),
            Row::Quit => self.quit = true,
            _ => {}
        }
    }

    fn quick_action(&mut self, action: Action) {
        if self.quick.waves.open {
            if matches!(action, Action::Back) {
                self.quick.back_from_waves();
            }
            return;
        }
        self.quick
            .set_unlocked(self.settings.rfd_unlock_multiplayer);
        if let Some(row) = self.quick.navigate(action) {
            self.choose(row);
        }
    }

    pub(super) fn quick_pad(&mut self, buttons: u16) {
        if let Some(controls::Command::Menu(action)) =
            controls::gamepad_command(buttons, false, false, self.settings.menu_buttons())
        {
            self.quick_action(action);
        }
    }

    pub(super) fn quick_key(&mut self, key: KeyCode) {
        self.quick_action(match key {
            KeyCode::ArrowUp => Action::Up,
            KeyCode::ArrowDown => Action::Down,
            KeyCode::ArrowLeft => Action::Left,
            KeyCode::ArrowRight => Action::Right,
            KeyCode::Space | KeyCode::Enter | KeyCode::NumpadEnter => Action::Confirm,
            _ => return,
        });
    }

    pub(super) fn launcher(&mut self, ctx: &egui::Context) {
        let title = self.game.state().mode == 1 && self.game.state().title_phase >= 1;
        self.quick
            .set_unlocked(self.settings.rfd_unlock_multiplayer);
        if let Some(row) = self.quick.show(ctx, title, &self.game) {
            self.choose(row);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiplayer_toggle_round_trips_and_all_solo_maps_are_reachable() {
        use crate::settings::{Settings, menu::Item};
        let mut settings: Settings = serde_json::from_str("{}").unwrap();
        assert!(!settings.rfd_unlock_multiplayer);
        assert!(Item::RfdUnlockMultiplayer.change_setting(&mut settings, 1));
        let saved = serde_json::to_vec(&settings).unwrap();
        let restored: Settings = serde_json::from_slice(&saved).unwrap();
        let mut launcher = Launcher {
            cursor: Row::Hero,
            ..Default::default()
        };
        launcher.set_unlocked(restored.rfd_unlock_multiplayer);
        launcher.mission.layout = 2;
        for stages in MULTIPLAYER_STAGES {
            launcher.navigate(Action::Down);
            assert!(launcher.cursor == Row::Mode);
            launcher.navigate(Action::Right);
            launcher.navigate(Action::Down);
            for stage in stages {
                assert_eq!(launcher.mission.stage, stage);
                assert_eq!(launcher.mission.layout, 0);
                launcher.navigate(Action::Right);
            }
            launcher.navigate(Action::Down);
            assert!(launcher.cursor == Row::Difficulty);
            for _ in 0..3 {
                launcher.navigate(Action::Up);
            }
            assert!(launcher.cursor == Row::Hero);
            launcher.navigate(Action::Right);
            assert_eq!(launcher.mission.stage, stages[0]);
        }
        launcher.open_solo();
        launcher.navigate(Action::Up);
        launcher.set_unlocked(false);
        assert!(launcher.cursor == Row::Stage);
        launcher.mission.validate().unwrap();
    }

    #[test]
    #[ignore = "requires TENCHU_RFD_DISC"]
    fn solo_launcher_uses_practice_and_cannot_launch_when_locked() -> tenchu_assets::Result<()> {
        let path = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut session =
            Session::new(path.clone(), crate::source::open_disc(&path)?, false, true)?;
        session.settings = crate::settings::Settings::default();
        let before = super::super::load(&session.save_path)?;
        session.quick.open_solo();
        assert!(session.restart(Some(session.quick.mission)).is_err());
        session.settings.rfd_unlock_multiplayer = true;
        session.quick_action(Action::Start);
        assert!(session.quick.practicing);
        assert!(!session.launcher);
        tenchu_rfd::fixtures::wait_for_mission(&mut session.game, session.quick.mission)?;
        session.choose(Row::Title);
        assert!(!session.quick.practicing);
        assert_eq!(super::super::load(&session.save_path)?, before);
        Ok(())
    }

    #[test]
    #[ignore = "requires TENCHU_RFD_DISC"]
    fn custom_waves_launch_as_practice_without_the_multiplayer_unlock() -> tenchu_assets::Result<()>
    {
        let path = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut session =
            Session::new(path.clone(), crate::source::open_disc(&path)?, false, true)?;
        session.settings = crate::settings::Settings::default();
        let before = super::super::load(&session.save_path)?;
        session.quick.mission.hero = Hero::Ayame;
        session.choose(Row::Waves);
        session.quick.waves.mission.waves.truncate(1);
        session.choose(Row::WaveSolo);
        assert!(session.quick.practicing && !session.launcher);
        tenchu_rfd::fixtures::wait_for_mission(
            &mut session.game,
            Mission {
                stage: tenchu_rfd::waves::STAGE,
                ..session.quick.mission
            },
        )?;
        assert_eq!(
            session.game.wave_progress(),
            Some((&session.quick.waves.mission, 1))
        );
        session.choose(Row::Title);
        assert!(session.game.wave_progress().is_none());
        assert_eq!(super::super::load(&session.save_path)?, before);
        session.choose(Row::WaveRoom);
        assert!(session.multiplayer.open);
        assert_eq!(
            session.multiplayer.configuration.rfd_waves.as_ref(),
            session.quick.draft()
        );
        Ok(())
    }

    #[test]
    fn specials_skip_layout_and_hero_change_reselects_first_mission() {
        let mut launcher = Launcher {
            cursor: Row::Stage,
            ..Default::default()
        };
        launcher.mission.layout = 2;
        launcher.navigate(Action::Left);
        assert!(launcher.single_layout());
        assert_eq!(launcher.mission.layout, 0);
        launcher.navigate(Action::Down);
        assert!(launcher.cursor == Row::Difficulty);
        launcher.navigate(Action::Up);
        launcher.navigate(Action::Up);
        launcher.navigate(Action::Right);
        assert_eq!(
            (launcher.mission.hero, launcher.mission.stage),
            (Hero::Ayame, 1)
        );
        launcher.navigate(Action::Down);
        launcher.navigate(Action::Left);
        assert_eq!(launcher.mission.stage, 9);
        launcher.navigate(Action::Down);
        launcher.navigate(Action::Left);
        assert_eq!(launcher.mission.layout, 2);
        assert!(launcher.navigate(Action::Start) == Some(Row::Launch));
        assert!(launcher.navigate(Action::Back) == Some(Row::Resume));
    }
}
