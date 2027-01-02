use super::index::{Entry, Sort, View};
use super::{Edit, Item, Menu, Page, Preference, State, Ui, heading, label, preset_widget, widget};
use crate::ui::theme::{AMBER, MUTED, WARM_WHITE};
use egui::{Align, Color32, Layout, RichText, Stroke, UiBuilder, vec2};

// Reserve control width first. Below that, put larger controls under their
// labels instead of squeezing them horizontally.
#[derive(Clone, Copy)]
pub(super) struct Columns {
    name: f32,
    section: f32,
    value: f32,
    default: f32,
    stacked: bool,
    height: f32,
}
impl Columns {
    pub fn new(ui: &Ui, width: f32, section: bool) -> Self {
        let height = ui.spacing().interact_size.y.max(26.);
        let stacked = width < 452.;
        let section = if section && width >= 584. {
            (width * 0.17).clamp(99., 162.)
        } else {
            0.
        };
        let default = if width - section > 604. {
            ((width - section) * 0.22).min(205.)
        } else {
            0.
        };
        let usable = width - 2. * height - 8. - section - default;
        let value = if stacked {
            usable * 0.36
        } else {
            (usable * 0.48).clamp(196., 300.)
        };
        Self {
            name: usable - value,
            section,
            value,
            default,
            stacked,
            height,
        }
    }

    fn cell<T>(ui: &mut Ui, width: f32, height: f32, f: impl FnOnce(&mut Ui) -> T) -> T {
        ui.allocate_ui_with_layout(
            vec2(width, height),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.x = 4.;
                f(ui)
            },
        )
        .inner
    }

    pub fn header(self, ui: &mut Ui, menu: &mut Menu, sortable: bool) {
        let mut sort = menu.index.sort;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.;
            ui.spacing_mut().interact_size.y = 17.;
            ui.add_space(self.height + 4.);
            let mut col = |name: &str, width: f32, key: Sort| {
                if width <= 0. {
                    return;
                }
                let enabled = sortable && key != Sort::Natural;
                let name = if enabled && sort == key {
                    format!("{name}  ↑")
                } else {
                    name.into()
                };
                Self::cell(ui, width, 18., |ui| {
                    let label = egui::Label::new(RichText::new(name).size(11.).color(AMBER));
                    if enabled {
                        if ui
                            .add(label.sense(egui::Sense::click()))
                            .on_hover_text(
                                "Sort by this column. Select again for the original order.",
                            )
                            .clicked()
                        {
                            sort = if sort == key { Sort::Natural } else { key };
                            menu.reveal_top = true;
                        }
                    } else {
                        ui.add(label);
                    }
                });
            };
            col("SETTING", self.name, Sort::Name);
            col("SECTION", self.section, Sort::Section);
            col("VALUE", self.value, Sort::Natural);
            col("DEFAULT", self.default, Sort::Natural);
        });
        menu.index.sort = sort;
    }
}

pub(super) struct Table<'a> {
    pub state: State<'a>,
    pub library: Option<&'a super::super::library::Library>,
    pub columns: Columns,
    pub compact: bool,
    pub mobile: bool,
}

pub(super) fn toggle(ui: &mut Ui, row: &super::Row) -> egui::Response {
    let on = row.value == "On";
    let height = ui.spacing().interact_size.y;
    let (rect, mut response) = ui.allocate_exact_size(vec2(63., height), egui::Sense::click());
    if response.clicked() {
        response.mark_changed();
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), on, row.label)
    });
    let track = egui::Rect::from_center_size(rect.left_center() + vec2(15., 0.), vec2(30., 15.));
    let ink = crate::ui::theme::INK;
    let tint = if on {
        AMBER
    } else {
        Color32::from_rgb(95, 102, 108)
    };
    let stroke = if response.hovered() || response.has_focus() {
        Stroke::new(1.0_f32, WARM_WHITE)
    } else {
        Stroke::NONE
    };
    let painter = ui.painter();
    painter.rect(track, 8, tint, stroke, egui::StrokeKind::Outside);
    painter.circle_filled(
        track.center() + vec2(if on { 7.5 } else { -7.5 }, 0.),
        5.,
        if on { ink } else { WARM_WHITE },
    );
    painter.text(
        rect.left_center() + vec2(37., 0.),
        egui::Align2::LEFT_CENTER,
        &row.value,
        egui::TextStyle::Button.resolve(ui.style()),
        if on { AMBER } else { MUTED },
    );
    response
}

fn pin(ui: &mut Ui, selected: bool, size: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), egui::Sense::click());
    let color = if selected || response.hovered() {
        AMBER
    } else {
        MUTED.gamma_multiply(0.65)
    };
    let points = (0..10)
        .map(|n| {
            let angle = n as f32 * std::f32::consts::TAU / 10. - std::f32::consts::FRAC_PI_2;
            rect.center() + egui::Vec2::angled(angle) * if n % 2 == 0 { 7.6 } else { 3.8 }
        })
        .collect();
    let mut path = egui::epaint::PathShape::closed_line(points, Stroke::new(1.2_f32, color));
    if selected {
        path.fill = color;
    }
    ui.painter().add(path);
    let text = if selected {
        "Unpin setting"
    } else {
        "Pin setting"
    };
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, selected, text));
    response.on_hover_text(text)
}

impl Table<'_> {
    fn value(&self, ui: &mut Ui, menu: &mut Menu, entry: &Entry, edits: &mut Vec<Edit>) -> bool {
        let row = &entry.row;
        let runtime = self.state.runtime;
        let mut jump = false;
        let reason = runtime.unavailable(row.item);
        let mut choose = false;
        // Model and actor choices are loaded by the host on entering the
        // dedicated section. Keep those selectors tied to that live catalog.
        let needs_page = (menu.index.view != View::Section || menu.search.active())
            && entry.page.uses_models()
            && matches!(
                row.item,
                Item::PlayerModel
                    | Item::Taizen(crate::settings::taizen::Control::Imported)
                    | Item::MovesetModel
                    | Item::CombatStyle(_)
                    | Item::VoiceModel
                    | Item::WeaponModel
                    | Item::RfdBody(_)
                    | Item::RfdMoveset(_)
                    | Item::KurenaiBody(_)
                    | Item::SpawnActor
            );
        ui.add_enabled_ui(reason.is_none(), |ui| {
            ui.spacing_mut().slider_width = (ui.available_width() - 84.).clamp(48., 156.);
            let response = if needs_page {
                let open = ui.button("Open section  ›");
                jump = open.clicked();
                open
            } else if row.item == Item::Preset
                && let Some(library) = self.library
            {
                preset_widget(ui, library, self.state.settings, edits)
            } else {
                widget(ui, row, menu, self.state.samples, runtime, edits)
            };
            choose = response.clicked() || response.changed() || response.dragged();
            response
                .on_hover_text(entry.help(runtime))
                .on_disabled_hover_text(entry.help(runtime))
                .context_menu(|ui| {
                    if ui.button("Reset to default").clicked() {
                        edits.push(Edit::Reset(row.item));
                        ui.close_menu();
                    }
                });
        });
        if choose && !menu.search.active() {
            select(menu, entry);
        }
        jump
    }

    // The returned response spans the full row, including wrapped touch controls.
    pub fn entry(
        &self,
        ui: &mut Ui,
        menu: &mut Menu,
        entry: &Entry,
        selected: bool,
        edits: &mut Vec<Edit>,
    ) -> (egui::Response, bool) {
        let runtime = self.state.runtime;
        let row = &entry.row;
        let help = entry.help(runtime);
        let columns = self.columns;
        let height = columns.height;
        let changed = entry.changed();
        let disabled = runtime.unavailable(row.item).is_some();
        let mut jump = false;
        let name = label(runtime, row);
        let selected_color = Color32::from_rgb(64, 49, 38);
        let callback = |ui: &mut Ui| {
            let bg = ui.painter().add(egui::Shape::Noop);
            let stacked = columns.stacked && !super::is_toggle(row);
            let response = ui
                .vertical(|ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.;
                        ui.add_space(4.);
                        if pin(ui, entry.pinned, height).clicked() {
                            edits.push(Edit::Preference(Preference::IndexPin(
                                Entry::key(runtime, row),
                                !entry.pinned,
                            )));
                        }
                        let name_width = columns.name + if stacked { columns.value } else { 0. };
                        let click = Columns::cell(ui, name_width, height, |ui| {
                            let color = if disabled {
                                MUTED.gamma_multiply(0.72)
                            } else if selected {
                                AMBER
                            } else {
                                WARM_WHITE
                            };
                            let text = egui::Label::new(RichText::new(name).color(color))
                                .sense(egui::Sense::click());
                            ui.add(
                                if columns.stacked
                                    || menu.index.view == View::Section
                                    || menu.search.active()
                                {
                                    text.wrap()
                                } else {
                                    text.truncate()
                                },
                            )
                            .on_hover_text(help)
                        });
                        let click = if menu.index.view == View::Changed {
                            click.on_hover_text(format!("Open {}  ›", entry.page.title()))
                        } else {
                            click
                        };
                        if click.clicked() {
                            if menu.search.active() || menu.index.view == View::Changed {
                                jump = true;
                            } else {
                                select(menu, entry);
                                if self.compact {
                                    menu.details =
                                        (menu.details != Some(row.item)).then_some(row.item);
                                }
                            }
                        }
                        if columns.section > 0. {
                            Columns::cell(ui, columns.section, height, |ui| {
                                jump |= ui
                                    .add(
                                        egui::Label::new(
                                            RichText::new(entry.page.title())
                                                .size(12.)
                                                .color(MUTED),
                                        )
                                        .truncate()
                                        .sense(egui::Sense::click()),
                                    )
                                    .on_hover_text("Open full section")
                                    .clicked();
                            });
                        }
                        if !stacked {
                            jump |= Columns::cell(ui, columns.value, height, |ui| {
                                self.value(ui, menu, entry, edits)
                            });
                        }
                        if columns.default > 0. {
                            Columns::cell(ui, columns.default, height, |ui| {
                                ui.add_space(6.);
                                let text = entry
                                    .default
                                    .as_deref()
                                    .filter(|v| !v.is_empty())
                                    .unwrap_or("—");
                                ui.add(
                                    egui::Label::new(RichText::new(text).color(MUTED)).truncate(),
                                )
                                .on_hover_text(text);
                            });
                        }
                        if changed
                            && !disabled
                            && ui
                                .add_sized(
                                    [height, height],
                                    egui::Button::new(RichText::new("↺").color(AMBER)).frame(false),
                                )
                                .on_hover_text("Reset to default")
                                .clicked()
                        {
                            edits.push(Edit::Reset(row.item));
                        }
                    });
                    if stacked {
                        ui.horizontal(|ui| {
                            ui.add_space(height - 2.);
                            jump |= self.value(ui, menu, entry, edits);
                        });
                    }
                })
                .response;
            let rect = response.rect;
            if response.contains_pointer() {
                menu.hovered = Some(row.item);
                if menu.index.view == View::Section
                    && !menu.reveal_row
                    && !menu.search.active()
                    && ui.input(|i| {
                        i.pointer.delta() != egui::Vec2::ZERO
                            && !i.pointer.any_down()
                            && !i.any_touches()
                    })
                {
                    select(menu, entry);
                }
            }
            if selected || response.contains_pointer() {
                let color = if selected {
                    selected_color
                } else {
                    Color32::from_rgb(44, 42, 38)
                };
                ui.painter()
                    .set(bg, egui::Shape::rect_filled(rect, 0., color));
                if selected {
                    ui.painter().vline(
                        rect.left() + 1.,
                        rect.y_range(),
                        Stroke::new(2.0_f32, AMBER),
                    );
                }
            }
            ui.painter().hline(
                rect.x_range(),
                rect.bottom() + 1.,
                Stroke::new(1.0_f32, Color32::from_rgb(54, 53, 51)),
            );
            if self.compact && menu.details == Some(row.item) && !menu.search.active() {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.label(help);
                    ui.horizontal_wrapped(|ui| {
                        if let Some(default) = &entry.default {
                            ui.label(format!("Default  {default}"));
                        }
                        if menu.index.view != View::Section
                            && ui
                                .button(format!("Open {}  ›", entry.page.title()))
                                .clicked()
                        {
                            jump = true;
                        }
                        super::action_button(ui, "Reset", Edit::Reset(row.item), runtime, edits);
                        if ui.button("Hide help").clicked() {
                            menu.details = None;
                        }
                    });
                });
            }
            response
        };
        let response = ui
            .scope_builder(UiBuilder::new().id_salt(entry.target()), callback)
            .inner;
        (response, jump)
    }
}

fn select(menu: &mut Menu, entry: &Entry) {
    menu.index.leave_sidebar();
    if (menu.page, menu.row) != entry.target() {
        menu.details = None;
        menu.edit = None;
    }
    (menu.page, menu.row) = entry.target();
}

fn section(page: Page, item: Item) -> &'static str {
    use crate::settings::taizen::Control as PSP;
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
            Taizen(PSP::Language | PSP::Apply | PSP::Connect | PSP::Swap)
            | SubtitleLanguage
            | KurenaiEnglishMenus
            | KurenaiEnglishSubtitles
            | KurenaiMenuGuide
            | MenuButtons => "Language & menus",
            #[cfg(not(target_arch = "wasm32"))]
            StartupGame => "Language & menus",
            Randomizer | Preset | GameplayPreset | Retro => "Presets & modes",
            Fps | Performance => "Performance",
            Focus | MenuPause | MusicWhilePaused => "Pausing",
            UsTitle | OpeningMovie | RnkCredits | RnkItems | RnkOptions | MissionHints => {
                "T1 menu artwork"
            }
            T2GameOver | WaitAfterDeath | LiveDeathScene | ShopLighting => "Missions",
            Fullscreen | Vsync | Hud | TrialTimer => "Display",
            Taizen(PSP::Mute | PSP::Music | PSP::Effects | PSP::Movies | PSP::Audio)
            | Volume
            | BurningSpatial
            | BurningVolume
            | BurningRange => "Sound",
            EnglishShuriken => "Item names",
            Taizen(PSP::Missions | PSP::Quit) => "Game navigation",
            Reset => "Defaults",
            _ => "More settings",
        },
        _ => "",
    }
}

impl Table<'_> {
    pub fn list(&self, ui: &mut Ui, menu: &mut Menu, entries: &[Entry], edits: &mut Vec<Edit>) {
        let mut group = "";
        let mut goto = None;
        for entry in entries {
            if menu.index.view == View::Section {
                let name = section(entry.page, entry.row.item);
                if group != name {
                    group = name;
                    heading(ui, group);
                }
            }
            let selected = entry.target() == (menu.page, menu.row) && !menu.index.in_sidebar();
            // Only the wide index has single-line rows. Leave wrapped mobile
            // controls and the variable-height sections to egui's layout.
            let size = vec2(ui.available_width(), self.columns.height);
            let rect = if menu.index.view != View::Section
                && !self.columns.stacked
                && !selected
                && menu.details != Some(entry.row.item)
                && !ui.is_rect_visible(egui::Rect::from_min_size(ui.next_widget_position(), size))
            {
                ui.allocate_space(size).1
            } else {
                let (response, jump) = self.entry(ui, menu, entry, selected, edits);
                if jump {
                    goto = Some(entry.target());
                }
                response.rect
            };
            if menu.reveal_row && selected {
                ui.scroll_to_rect(rect, Some(Align::Center));
                menu.reveal_row = false;
            }
        }
        if let Some((page, slot)) = goto {
            menu.select_row(page, slot);
        }
    }

    pub fn inspector(
        &self,
        ui: &mut Ui,
        menu: &mut Menu,
        entries: &[Entry],
        edits: &mut Vec<Edit>,
    ) {
        let runtime = self.state.runtime;
        ui.separator();
        if !menu.notice.is_empty() {
            ui.label(RichText::new(&menu.notice).small().color(AMBER));
        }
        if let Some(entry) = entries.iter().find(|r| r.target() == (menu.page, menu.row))
            && !menu.index.in_sidebar()
        {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(label(runtime, &entry.row))
                        .strong()
                        .color(AMBER),
                );
                if menu.index.view == View::Changed {
                    if ui
                        .button(format!("Open {}  ›", entry.page.title()))
                        .clicked()
                    {
                        menu.select_row(entry.page, entry.slot);
                    }
                } else {
                    ui.weak(entry.page.title());
                }
                if let Some(default) = &entry.default {
                    ui.weak(format!("Default   {default}"));
                }
                super::action_button(
                    ui,
                    if self.mobile {
                        "Reset selected"
                    } else {
                        "Reset selected (R)"
                    },
                    Edit::Reset(entry.row.item),
                    runtime,
                    edits,
                );
            });
            ui.label(entry.help(runtime));
        }
    }
}
