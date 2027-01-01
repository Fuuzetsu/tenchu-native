use super::{
    Edit, Item, Menu, Page, Row, State, available_ui, heading, label, preset_widget, widget,
};
use egui::{Align, Layout, RichText, Ui, vec2};

fn section(page: Page, item: Item) -> &'static str {
    use Item::*;
    match page {
        Page::Graphics => match item {
            WallOverlap | RecoverEyes | HudArt | StealthCamera | StealthBlur
            | HideCinematicBars => "Camera & presentation",
            Preset | Retro => "Presets & comparison",
            Fog | FogDistance | DistantDoors => "Visibility",
            Textures | Shading | Exposure | Filtering | Magnification | SurfaceDetail
            | SurfaceStrength => "Materials & textures",
            Interpolation | Antialiasing => "Motion & edges",
            KurenaiStageBlur | KurenaiCompactFlames | KurenaiCharacterShadows => "Scene effects",
            _ => "Display & HUD",
        },
        Page::Movement => match item {
            AnalogWalking | WalkThreshold => "Walking",
            CameraRelative | AlignAim | MouseSensitivity | StickSensitivity | StickDeadzone
            | InvertCameraX | InvertCameraY | FollowDistance | RecenterOrbit => "Camera & aiming",
            CircleAction | GuardControls | GuardDraw | UnarmedGuard | CorpseDragging
            | BackSpecial | StealthChoice | NativeStealthTerrain => "Actions & guard",
            _ => "Weapons & unarmed combat",
        },
        Page::Simulation => match item {
            Pause | Step | Speed | CutsceneSpeed => "Timing",
            ReinforcementsPerCall
            | RandomReinforcements
            | WitnessedKillReinforcements
            | ReinforcementLimit => "Reinforcements",
            RewindHistory | RewindSpeed | Rewind => "Rewind",
            StateSlot | SaveState | LoadState | Screenshot | ResetTweaks => "Save states & tools",
            RfdUnlockMultiplayer | RfdFastLoading => "Return from Darkness",
            _ => "Enemies & combat",
        },
        Page::EnemyBehavior => match item {
            EnemyExecutions
            | ExecutionPolearmDemon
            | ExecutionRange
            | ExecutionVariants
            | ExecutionAnimations
            | ExecutionDecapitation => "Executions",
            Actor | ActorCombat | ActorIdle | InspectActor | FocusActor => "Selected actor",
            _ => "Behavior profiles",
        },
        Page::Weather => match item {
            Weather | ClearWeather | WeatherAmount | WeatherWind => "Conditions",
            StormLightning | StormBolts | StormInterval | WindVolume | RainVolume
            | ThunderStyle | StormThunder => "Storms & sound",
            WeatherHeading | WeatherQuality | WeatherDistance => "Direction & quality",
            SnowCover | SnowDrift | Footprints | BakedSnowFootprints | FootprintSeconds
            | ClearFootprints => "Snow & footprints",
            _ => "Rain & wet surfaces",
        },
        Page::General => match item {
            SubtitleLanguage
            | KurenaiEnglishMenus
            | KurenaiEnglishSubtitles
            | KurenaiMenuGuide
            | MenuButtons => "Language & menus",
            #[cfg(not(target_arch = "wasm32"))]
            StartupGame => "Language & menus",
            Randomizer | Preset | GameplayPreset | Retro => "Presets & modes",
            Fps | Performance => "Performance",
            Focus | MenuPause | MusicWhilePaused => "Pausing",
            MissionHints | T2GameOver | WaitAfterDeath | LiveDeathScene | ShopLighting => {
                "Missions"
            }
            Fullscreen | Vsync | Hud | TrialTimer => "Display",
            Volume | BurningSpatial | BurningVolume | BurningRange => "Sound",
            EnglishShuriken => "Item names",
            Reset => "Defaults",
            _ => "More settings",
        },
        _ => "",
    }
}

pub(super) fn show(
    ui: &mut Ui,
    menu: &mut Menu,
    state: State<'_>,
    rows: &[Row],
    library: Option<&super::super::library::Library>,
    edits: &mut Vec<Edit>,
) {
    let runtime = state.runtime;
    let mut group = "";
    for (index, row) in rows.iter().enumerate() {
        let name = section(menu.page, row.item);
        if group != name {
            group = name;
            heading(ui, group);
        }
        ui.push_id((menu.page, index), |ui| {
            let help = runtime
                .unavailable(row.item)
                .unwrap_or_else(|| runtime.help(row.item, row.help));
            let selected = menu.row == index && !menu.tools.active();
            let stacked =
                ui.available_width() < 380. && !matches!(row.value.as_str(), "On" | "Off");
            let layout = if stacked {
                Layout::top_down(Align::Min)
            } else {
                Layout::left_to_right(Align::Center)
            };
            let height = ui.spacing().interact_size.y;
            let area =
                ui.allocate_ui_with_layout(vec2(ui.available_width(), height), layout, |ui| {
                    let mut text = RichText::new(label(runtime, row));
                    if selected {
                        text = text.color(crate::ui::theme::GOLD);
                    } else if runtime.unavailable(row.item).is_some() {
                        text = text.weak();
                    }
                    let width = if stacked {
                        ui.available_width()
                    } else {
                        (ui.available_width() * 0.44).clamp(125., 275.)
                    };
                    let response = ui
                        .allocate_ui_with_layout(
                            vec2(width, if stacked { 20. } else { height }),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.set_width(width);
                                ui.add(egui::Label::new(text).wrap().sense(egui::Sense::click()))
                            },
                        )
                        .inner
                        .on_hover_text(help);
                    if response.clicked() {
                        menu.tools.clear();
                        menu.row = index;
                        menu.details = (menu.details != Some(row.item)).then_some(row.item);
                    }
                    available_ui(ui, runtime, row.item, |ui| {
                        let control = if row.item == Item::Preset
                            && let Some(library) = library
                        {
                            preset_widget(ui, library, state.settings, edits)
                        } else {
                            widget(ui, row, menu, state.samples, runtime, edits)
                        };
                        if response.contains_pointer() || control.contains_pointer() {
                            menu.hovered = Some(row.item);
                            if !menu.reveal_row
                                && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO)
                            {
                                menu.tools.clear();
                                menu.row = index;
                            }
                        }
                        control
                            .on_hover_text(format!("{help}\nR or right-click to reset this value"))
                            .context_menu(|ui| {
                                if ui.button("Reset to default").clicked() {
                                    edits.push(Edit::Reset(row.item));
                                    ui.close_menu();
                                }
                            });
                    });
                });
            if menu.reveal_row && selected {
                ui.scroll_to_rect(area.response.rect, Some(Align::Center));
                menu.reveal_row = false;
            }
            if menu.details == Some(row.item) {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.label(help);
                    ui.horizontal_wrapped(|ui| {
                        super::action_button(
                            ui,
                            "Reset to default",
                            Edit::Reset(row.item),
                            runtime,
                            edits,
                        );
                        if ui.button("Hide help").clicked() {
                            menu.details = None;
                        }
                    });
                });
            }
        });
    }
}
