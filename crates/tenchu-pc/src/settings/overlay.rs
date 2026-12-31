mod actors;
pub(crate) mod cast;
mod rewind;
pub(crate) mod weather;
use super::{
    Settings,
    menu::{self, Item, Menu, Page, Row},
    runtime::Runtime,
};
use crate::debug::Debug;
use egui::{Color32, RichText, Ui};

pub use super::edit::Preference;

pub enum Edit {
    EnemyReplacements(crate::enemy_replacements::Event),
    CombatSound(crate::audio::replacements::Event),
    WeatherPreview(u16),
    Campaign(u64),
    Preference(Preference),
    Change(Item, i32),
    Preset(super::library::Choice),
    GameplayPreset(usize),
    Reset(Item),
    Coordinate(usize, i32),
    Benchmark,
    PresetLibrary,
    Controls,
    Multiplayer,
    Randomizer,
    Diagnostics,
    SeekRewind(u64),
    ResumeRewind,
    PlayRewindForward,
    SelectRewind([u64; 2]),
    ExportRewind,
    ImportRewind,
    ImportUnarmed,
    ImportWang,
    ExportUnarmed,
    RecordedVisuals(bool),
}

#[derive(Clone, Copy)]
pub struct State<'a> {
    pub runtime: Runtime,
    pub settings: &'a Settings,
    pub debug: &'a Debug,
    pub paused: bool,
    pub lights: usize,
    pub samples: &'a [u32],
}

pub fn show(
    ctx: &egui::Context,
    menu: &mut Menu,
    state: State<'_>,
    library: Option<&super::library::Library>,
    models: Option<&mut crate::visuals::appearance::picker::State<'_>>,
) -> Vec<Edit> {
    show_on_screen(
        ctx,
        menu,
        state,
        library,
        models,
        cfg!(target_os = "android"),
    )
}

fn show_on_screen(
    ctx: &egui::Context,
    menu: &mut Menu,
    state: State<'_>,
    library: Option<&super::library::Library>,
    mut models: Option<&mut crate::visuals::appearance::picker::State<'_>>,
    mobile: bool,
) -> Vec<Edit> {
    let State {
        runtime,
        settings,
        debug,
        paused,
        lights,
        samples,
    } = state;
    let mut edits = Vec::new();
    if let Some(image) = super::backdrop::poll() {
        let mut sky = settings.graphics.sky.clone();
        sky.image = Some(image);
        sky.backdrop = 4;
        edits.push(Edit::Preference(Preference::Sky(sky)));
    }
    if menu.campaigns.open {
        if let Some(id) = menu.campaigns.show(ctx, &menu.notice) {
            edits.push(Edit::Campaign(id));
        }
        return edits;
    }
    if crate::online::ui::artwork_changed(&mut menu.artwork_generation) {
        edits.push(Edit::Change(Item::ReloadAssets, 1));
    }
    menu.hovered = None;
    if !menu.open {
        menu.mix_editor = None;
        if menu.combat_sounds.open {
            menu.combat_sounds.open = false;
            edits.push(Edit::CombatSound(crate::audio::replacements::Event::Stop));
        }
        if runtime.unavailable(Item::Rewind).is_none() {
            rewind::overlay(ctx, debug, &mut edits);
        }
        return edits;
    }
    if menu.combat_sounds.open {
        edits.extend(
            menu.combat_sounds
                .show(ctx)
                .into_iter()
                .map(Edit::CombatSound),
        );
        return edits;
    }
    if menu.enemy_replacements.open && runtime != Runtime::Tenchu2 {
        if let Some(models) = &mut models {
            edits.extend(menu.enemy_replacements.show(
                ctx,
                models,
                &settings.enemy_replacements,
                &menu.notice,
            ));
        }
        return edits;
    }
    if let Some(editor) = &mut menu.mix_editor {
        if editor.show(ctx, settings, &mut edits) {
            menu.mix_editor = None;
        }
        return edits;
    }
    let cast_picker = matches!(runtime, Runtime::Darkness | Runtime::Kurenai);
    if menu.model_picker
        && menu.page == Page::PlayerModel
        && (cast_picker || runtime.unavailable(Item::PlayerModel).is_none())
    {
        egui::Modal::new("player-model-gallery".into()).show(ctx, |ui| {
            ui.set_width((ctx.screen_rect().width() - 48.0).min(640.0));
            ui.horizontal(|ui| {
                ui.heading("Player model");
                if ui.button("Done").clicked() {
                    menu.model_picker = false;
                }
            });
            if cast_picker {
                cast::show(ui, menu, settings, &mut edits, runtime == Runtime::Kurenai);
            } else if let Some(models) = &mut models {
                models.show(ui, menu, settings, &mut edits);
            }
        });
        return edits;
    }
    if menu.touch_controls {
        let mut value = settings.touch;
        if let Some(editor) = &mut menu.layout_editor {
            if editor.show(
                ctx,
                match runtime {
                    Runtime::Darkness => crate::touch::Controller::Xbox,
                    Runtime::Kurenai => crate::touch::Controller::Ps2,
                    _ => crate::touch::Controller::Ps1,
                },
                runtime == Runtime::Gaisen,
                &mut value,
            ) {
                menu.layout_editor = None;
            }
        } else {
            egui::Modal::new("touch-settings".into()).show(ctx, |ui| {
                let screen = ctx.screen_rect();
                ui.set_max_width((screen.width() - 48.0).min(440.0));
                ui.heading("Touch controls");
                egui::ScrollArea::vertical().max_height((screen.height() - 90.).max(64.)).show(ui, |ui| {
                    use crate::touch::{Style, Visibility};
                    ui.horizontal_wrapped(|ui| {
                        for (mode, label) in [(Visibility::Auto, "Automatic"), (Visibility::Always, "Always"), (Visibility::Hidden, "Hidden")] {
                            ui.selectable_value(&mut value.visibility, mode, label);
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Buttons");
                        for (style, label) in [(Style::Classic, "Classic"), (Style::Xbox, "Xbox"), (Style::PlayStation, "PlayStation")] {
                            ui.selectable_value(&mut value.style, style, label);
                        }
                    });
                    ui.add(egui::Slider::new(&mut value.size, 70..=140).text("Size %"));
                    ui.add(egui::Slider::new(&mut value.opacity, 15..=90).text("Opacity %"));
                    ui.checkbox(&mut value.left_handed, "Mirror gameplay controls");
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Edit layout…").clicked() {
                            menu.layout_editor = Some(crate::touch::Editor::new(value));
                        }
                        if ui.button("Reset touch controls").clicked() {
                            value = Default::default();
                        }
                        if ui.button("Done").clicked() {
                            menu.touch_controls = false;
                        }
                    });
                    ui.label("Edit layout to move controls and adjust their size, opacity or tap-to-hold behavior.");
                    ui.label(if runtime == Runtime::Darkness {
                        "Touch uses Xbox port 1. Change assignments in the game’s Options menu."
                    } else if runtime == Runtime::Kurenai {
                        "Touch operates PS2 port 1. The directional buttons select items independently of the left stick."
                    } else if runtime == Runtime::Tenchu2 {
                        "Hold the left stick with one finger and actions with others. Native JP uses the original camera controls."
                    } else {
                        "Enable camera-relative movement for the right camera stick. Settings remains accessible when controls are hidden."
                    });
                });
            });
        }
        if value != settings.touch {
            edits.push(Edit::Preference(Preference::Touch(value)));
        }
        return edits;
    }
    let mut open = true;
    let screen = ctx.screen_rect();
    let compact = screen.height() < 560.0 || screen.width() < 720.0;
    let window = egui::Window::new("Settings & tools")
        .open(&mut open)
        .default_pos(if mobile { [12.0, 64.0] } else { [24.0, 24.0] })
        .default_size([
            610.0_f32.min(screen.width() - 40.0),
            (screen.height() - 80.0).max(64.0),
        ])
        .min_width(280.0_f32.min(screen.width() - 40.0))
        .min_height(64.0)
        .max_height(screen.height() - if mobile { 80.0 } else { 24.0 })
        .vscroll(false)
        .constrain_to(screen.shrink(8.0))
        .max_width(screen.width() - 32.0)
        .resizable(true)
        .collapsible(false);
    let window = if mobile {
        window
            .fixed_pos([12.0, 64.0])
            .fixed_size([screen.width() - 40.0, (screen.height() - 112.0).max(120.0)])
    } else {
        window
    };
    window.show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.weak(if paused || settings.pause_in_menu {
                    "Paused"
                } else {
                    "Game running"
                });
                ui.weak(if mobile { "Back: close · Swipe to scroll" } else { "F1 / Esc: close · Tab / Shift+Tab: category" });
            });
            crate::online::ui::update_notice(ui);
            if runtime==Runtime::Darkness {ui.weak("Return from Darkness · Xbox");}
            if runtime==Runtime::Kurenai {ui.weak("Tenchu Kurenai · PS2 Japan · F6 quick launch");}
            if ui.button("Campaign saves…").clicked() {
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
                if let Err(error) = menu.campaigns.open(game) { menu.notice = error; }
            }
            if runtime == Runtime::Tenchu2 {
                ui.weak("Native Tenchu 2 JP · Dimmed controls are unavailable here; hover or select one for details.");
            }
            if settings.retro {
                ui.label("Retro comparison is on. F8 restores your selected graphics; edits below are kept for that view.");
            }
            ui.separator();
            let narrow = ui.available_width() < 570.0;
            if narrow {
                egui::ComboBox::from_id_salt("settings-category")
                    .selected_text(menu.page.title())
                    .width(ui.available_width().min(280.0))
                    .show_ui(ui, |ui| {
                        for &page in runtime.pages() {
                            if ui.selectable_label(menu.page == page, page.title()).clicked() {
                                menu.select_page(page);
                            }
                        }
                    });
                ui.separator();
            }
            let body_height = ui.available_height().max(24.0);
            ui.horizontal_top(|ui| {
                if !narrow { ui.vertical(|ui| {
                    ui.set_width(if compact { 110.0 } else { 126.0 });
                    egui::ScrollArea::vertical().id_salt("settings-categories").max_height(body_height).show(ui, |ui| {
                    for &page in runtime.pages() {
                        let response = ui.selectable_label(menu.page == page, page.title());
                        if menu.page == page && menu.reveal_row {
                            response.scroll_to_me(Some(egui::Align::Center));
                        }
                        if response.clicked() {
                            menu.select_page(page);
                            ctx.memory_mut(|m| m.surrender_focus(ui.id()));
                        }
                    }
                    });
                });
                ui.add_space(10.0);
                }
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::vertical()
                        .id_salt(("settings-page", menu.page))
                        .drag_to_scroll(mobile || menu.page!=Page::PlayerModel || ctx.input(|i|i.any_touches()))
                        .max_height(body_height)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                    ui.spacing_mut().slider_width = 140.0_f32.min((ui.available_width() - 80.0).max(60.0));
                    if menu.page == Page::Sky && settings.graphics.sky.enabled {
                        super::backdrop::colors(ui, &settings.graphics.sky, &mut edits);
                    }
                    if menu.page == Page::Time {
                        super::backdrop::show(ui, &settings.graphics.sky, &mut menu.notice, &mut edits);
                    }
                    if menu.page == Page::PersistentEffects {
                        super::blood_palette::show(ui, &settings.graphics.blood, &mut edits);
                    }
                    if matches!(menu.page,Page::General|Page::Simulation) && settings.cutscene_speed!=1 {
                        let speed=if settings.cutscene_speed==0 {"Max".into()} else {format!("{}×",settings.cutscene_speed)};
                        ui.horizontal_wrapped(|ui|{
                            ui.label(format!("Cutscenes at {speed} mute audio."));
                            if ui.button("Restore 1× with sound").clicked() {
                                edits.push(Edit::Preference(Preference::FastPresetCutscenes(false)));
                            }
                        });
                    }
                    if menu.page==Page::Simulation && !(runtime==Runtime::Kurenai && debug.kurenai.seeded) {
                        let mut fast=settings.fast_preset_cutscenes;
                        if ui.checkbox(&mut fast,"Use 4× cutscenes with guard presets").on_hover_text("Living world, Keen guards and Relaxed stealth normally select 1×. Enable this to accelerate and mute their cutscenes.").changed() {
                            edits.push(Edit::Preference(Preference::FastPresetCutscenes(fast)));
                        }
                    }
                    if menu.page == Page::General {
                        crate::online::ui::update_settings(ui, settings.check_for_updates, &mut edits);
                        ui.horizontal_wrapped(|ui| {
                            action_button(ui, "Benchmarks…", Edit::Benchmark, runtime, &mut edits);
                            action_button(ui, "Presets / save as…", Edit::PresetLibrary, runtime, &mut edits);
                            action_button(ui, "Controls…", Edit::Controls, runtime, &mut edits);
                            action_button(ui, "Network multiplayer…", Edit::Multiplayer, runtime, &mut edits);
                            if ui.button("Custom audio…").clicked() { menu.combat_sounds.open(runtime==Runtime::Darkness); }
                            action_button(ui, "Randomizer… (F7)", Edit::Randomizer, runtime, &mut edits);
                            if ui.button("Touch controls…").clicked() { menu.layout_editor = None; menu.touch_controls = true; }
                            action_button(ui, "Save diagnostic report…", Edit::Diagnostics, runtime, &mut edits)
                                .on_hover_text("Save settings, version, hardware, recent inputs/timings and gameplay state as readable JSON. No game assets or raw memory. Personal paths are redacted; review before sharing.");
                            action_button(ui, "Import rewind recording…", Edit::ImportRewind, runtime, &mut edits);
                        });
                        if runtime == Runtime::Tenchu2 {
                            ui.weak("Presets are shared with Gaisen. Only available graphics apply here; disabled values are kept for Gaisen.");
                        }
                        ui.separator();
                    }
                    if menu.page == Page::Tenchu2 {
                        ui.label("Native JP mission selection and integration tools.");
                        ui.weak("Cutscene speed is in Simulation. Display, artwork, post-processing and controls use the shared categories.");
                    }
                    if menu.page == Page::Simulation && !matches!(runtime,Runtime::Darkness|Runtime::Kurenai)
                        && let Some(rules) = settings.environment_sight.controls(ui) {
                        edits.push(Edit::Preference(Preference::EnvironmentSight(rules)));
                    }
                    if menu.page == Page::PlayerModel && matches!(runtime, Runtime::Gaisen | Runtime::Tenchu2) {
                        let mut enabled = settings.model_transitions;
                        if ui.add_enabled(!settings.model_moveset, egui::Checkbox::new(&mut enabled, "Use model’s draw and sheathe animations")).changed() {
                            edits.push(Edit::Preference(Preference::ModelTransitions(enabled)));
                        }
                        ui.weak("Uses playable transitions when available. A selected moveset or custom mix takes priority.");
                    }
                    if menu.page == Page::Weather {
                        if settings.graphics.weather.mode == super::WeatherMode::Random
                            && let Some(forecast) = settings.graphics.weather.forecast.controls(ui) {
                            edits.push(Edit::Preference(Preference::Forecast(forecast)));
                        }
                        ui.add_enabled_ui(settings.graphics.weather.mode != super::WeatherMode::Original, |ui| {
                            if let Some(seconds) = weather::preview(ui, &mut menu.weather_preview_seconds) {
                                edits.push(Edit::WeatherPreview(seconds));
                            }
                        });
                        ui.separator();
                    }
                    if menu.page == Page::Assets {
                        ui.label(&menu.artwork_status);
                        crate::online::ui::artwork(ui, runtime);
                        ui.separator();
                    }
                    if menu.page == Page::PlayerModel && (cast_picker || runtime.unavailable(Item::PlayerModel).is_none()) {
                        if menu.reveal_row && menu.row==0 {
                            ui.scroll_to_cursor(Some(egui::Align::TOP));
                            menu.reveal_row=false;
                        }
                        if ui.button("Choose player model…").clicked() {
                            menu.model_picker=true;
                        }
                        if !compact {
                            if cast_picker {
                                cast::show(ui, menu, settings, &mut edits, runtime==Runtime::Kurenai);
                            } else if let Some(models)=&mut models {
                                models.show(ui, menu, settings, &mut edits);
                            }
                        }
                    }
                    if matches!(runtime, Runtime::Gaisen | Runtime::Tenchu2) && menu.page == Page::PlayerModel {
                        available_ui(ui, runtime, Item::PlayerModel, |ui| {
                            if let Some(library) = models.as_ref().and_then(|m| m.library)
                                && ui.button("Mix fighting styles…").clicked()
                            {
                                menu.mix_editor = Some(super::mix::Editor::new(library, &menu.moveset_models, settings));
                            }
                            available_ui(ui, runtime, Item::ReloadModels, |ui| {
                                ui.label("Model folder (optional)");
                                ui.add(
                                    egui::TextEdit::singleline(&mut menu.model_directory)
                                        .desired_width(f32::INFINITY)
                                        .hint_text("Path to an exported or custom model pack"),
                                );
                                ui.weak("Folder edits apply on Load / reload.");
                            });
                            if runtime == Runtime::Tenchu2 {
                                ui.weak("Bodies also apply to 3D cutscenes. Moveset and equipment swaps apply when standing or crouching during gameplay. Weapons and voices can follow the moveset or use independent choices. Items, paired kills and unsupported scripted attacks retain host behavior.");
                            }
                        });
                        ui.separator();
                    }
                    if menu.page == Page::Movement && runtime != Runtime::Darkness {
                        ui.horizontal_wrapped(|ui| {
                            action_button(ui, "Import Tatsumaru moves…", Edit::ImportUnarmed, runtime, &mut edits);
                            action_button(ui, "Import Wang Xiaohai moves…", Edit::ImportWang, runtime, &mut edits);
                            action_button(ui, if runtime == Runtime::Tenchu2 { "Export selected T2 moves…" } else { "Export imported moves…" }, Edit::ExportUnarmed, runtime, &mut edits);
                        });
                        ui.weak(if runtime == Runtime::Tenchu2 {
                            "Native T2 reads Tatsumaru and Wang Xiaohai from this JP disc. Select an unarmed style, then export it for personal use in T1 on your other devices."
                        } else if cfg!(any(target_arch = "wasm32", target_os = "android")) {
                            "Import a .t2moves file exported from the desktop port."
                        } else {
                            "Import your Tenchu 2 Europe/Japan disc (CUE, folder or archive), or a .t2moves file."
                        });
                        ui.separator();
                    }
                    let mut rows = menu::rows_for(runtime,menu.page, settings, debug, paused);
                    if runtime == Runtime::Kurenai && !menu.player_models.is_empty() {
                        for row in &mut rows {
                            if let Item::KurenaiBody(hero)=row.item { row.value=settings.kurenai_model(hero); }
                        }
                    }
                    if runtime == Runtime::Kurenai && let Some(row) = rows.iter_mut().find(|r|r.item == Item::Antialiasing) {
                        row.value = menu::sample_label(super::edit::supported_samples(samples, settings.graphics.samples));
                    }
                    if menu.page == Page::Lighting && runtime.unavailable(Item::Lighting).is_none() {
                        let light = &settings.graphics.lighting;
                        let shadowed = if light.enabled && (runtime == Runtime::Kurenai || light.shadows) {
                            lights.min(light.shadow_count as usize)
                        } else {
                            0
                        };
                        ui.label(format!("{lights} scene lights · up to {} per region · {shadowed} shadowed", light.count));
                        if runtime == Runtime::Kurenai && shadowed > 0 {
                            let size = light.kurenai_shadow_resolution(false);
                            let gl = light.kurenai_shadow_resolution(true);
                            if size != gl {
                                ui.weak(format!("Up to {size} px per face · {gl} px on GL"));
                            } else {
                                ui.weak(format!("Up to {size} px per face"));
                            }
                        }
                        if lights > shadowed {
                            ui.colored_label(
                                Color32::from_rgb(231, 179, 104),
                                "Unshadowed lights can shine through walls.",
                            );
                        }
                        ui.separator();
                    }
                            ui.vertical(|ui| {
                                if menu.page == Page::Actor {
                                    actors::show(ui, menu, models.as_deref(), runtime, &mut edits);
                                }
                                for (index, row) in rows.iter().enumerate() {
                                    ui.push_id(index, |ui| {
                                        available_ui(ui, runtime, row.item, |ui| { ui.allocate_ui_with_layout(
                                            egui::vec2(ui.available_width(), 25.0),
                                            if ui.available_width() < 380.0 && row.value != "On" && row.value != "Off" { egui::Layout::top_down(egui::Align::Min) }
                                            else { egui::Layout::left_to_right(egui::Align::Center) }, |ui| {
                                            ui.set_min_height(25.0);
                                            let selected = menu.row == index;
                                            let text =
                                                RichText::new(match (runtime, row.item) {
                                                    (Runtime::Darkness|Runtime::Kurenai, Item::GiveItems) => "Pack six supplies",
                                                    (Runtime::Darkness, Item::BlobShadows) => "Xbox stencil shadows",
                                                    _ => row.label,
                                                }).color(if selected {
                                                    Color32::from_rgb(234, 198, 133)
                                                } else {
                                                    ui.visuals().text_color()
                                                });
                                            let label = ui.allocate_ui_with_layout(
                                                    egui::vec2(190.0_f32.min(ui.available_width()), 22.0),
                                                    egui::Layout::top_down(egui::Align::Min),
                                                    |ui| ui.add(egui::Label::new(text).wrap()),
                                                ).inner
                                                .on_hover_text(runtime.help(row.item, row.help));
                                            let response = if row.item == Item::Preset && let Some(library) = library {
                                                preset_widget(ui, library, settings, &mut edits)
                                            } else {
                                                widget(ui, row, menu, samples, runtime, &mut edits)
                                            };
                                            let rect = label.rect.union(response.rect);
                                            if label.contains_pointer() || response.contains_pointer() {
                                                menu.hovered = Some(row.item);
                                            }
                                            if ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO)
                                                && (label.contains_pointer() || response.contains_pointer())
                                            {
                                                menu.row = index;
                                            }
                                            if menu.reveal_row && selected {
                                                ui.scroll_to_rect(rect, Some(egui::Align::Center));
                                                menu.reveal_row = false;
                                            }
                                            response
                                                .on_hover_text(format!(
                                                    "{}\nR or right-click: reset this value",
                                                    runtime.help(row.item, row.help)
                                                ))
                                                .context_menu(|ui| {
                                                    if ui.add_enabled(runtime.unavailable(row.item).is_none(), egui::Button::new("Reset to default")).clicked() {
                                                        edits.push(Edit::Reset(row.item));
                                                        ui.close_menu();
                                                    }
                                                });
                                        }); });
                                    });
                                }
                            });
                    ui.separator();
                    let selected = &rows[menu.row.min(rows.len() - 1)];
                    let help = runtime.unavailable(selected.item).unwrap_or(runtime.help(selected.item, selected.help));
                    ui.add(
                        egui::Label::new(RichText::new(help)
                            .small()
                            .color(Color32::from_rgb(167, 188, 204))).wrap(),
                    );
                    if menu.page == Page::Simulation && runtime.unavailable(Item::Rewind).is_none() && (settings.rewind_seconds > 0 || debug.rewind.is_some()) {
                        if let Some(timeline) = debug.rewind {
                            rewind::timeline(ui, timeline, &mut edits);
                        } else {
                            ui.weak("Rewind history will fill during play.");
                        }
                        ui.weak(format!("{:.1} MiB stored", debug.rewind_bytes as f64 / 1048576.0));
                    }
                    if menu.page == Page::PlayerModel && runtime.unavailable(Item::PlayerModel).is_none() {
                        ui.separator();
                        if let Some(models) = &mut models {
                            models.show_deaths(ui, settings);
                        }
                    }
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                let rows = menu::rows_for(runtime,menu.page, settings, debug, paused);
                action_button(ui, if mobile { "Reset selected" } else { "Reset selected (R)" }, Edit::Reset(rows[menu.row.min(rows.len()-1)].item), runtime, &mut edits);
                if !mobile { ui.weak("Arrows / D-pad: select & change · Double-click numbers to type"); }
            });
            if !menu.notice.is_empty() {
                ui.label(
                    RichText::new(&menu.notice)
                        .small()
                        .color(Color32::from_rgb(231, 179, 104)),
                );
            }
                    });
                });
            });
        });
    menu.open &= open;
    edits.retain(|edit| runtime.unavailable_edit(edit).is_none());
    edits
}

fn available_ui<R>(ui: &mut Ui, runtime: Runtime, item: Item, contents: impl FnOnce(&mut Ui) -> R) {
    let reason = runtime.unavailable(item);
    let response = ui.add_enabled_ui(reason.is_none(), contents).response;
    if let Some(reason) = reason {
        response
            .on_hover_text(reason)
            .on_disabled_hover_text(reason);
    }
}

fn action_button(
    ui: &mut Ui,
    label: &str,
    edit: Edit,
    runtime: Runtime,
    edits: &mut Vec<Edit>,
) -> egui::Response {
    let reason = runtime.unavailable_edit(&edit);
    let mut response = ui.add_enabled(reason.is_none(), egui::Button::new(label));
    if let Some(reason) = reason {
        response = response.on_disabled_hover_text(reason);
    }
    if response.clicked() {
        edits.push(edit);
    }
    response
}

fn preset_widget(
    ui: &mut Ui,
    library: &super::library::Library,
    settings: &Settings,
    edits: &mut Vec<Edit>,
) -> egui::Response {
    let choices = library.choices();
    let current = library.current(settings);
    let name = choices
        .iter()
        .find(|(choice, _)| Some(*choice) == current)
        .map_or("Custom", |(_, name)| name.as_str());
    egui::ComboBox::from_id_salt("visual-preset")
        .width(143.0)
        .selected_text(name)
        .show_ui(ui, |ui| {
            for (choice, name) in choices {
                if ui.selectable_label(Some(choice) == current, name).clicked() {
                    edits.push(Edit::Preset(choice));
                }
            }
        })
        .response
}

fn widget(
    ui: &mut Ui,
    row: &Row,
    menu: &mut Menu,
    samples: &[u32],
    runtime: Runtime,
    edits: &mut Vec<Edit>,
) -> egui::Response {
    let item = row.item;
    if matches!(
        item,
        Item::MovesetModel
            | Item::CombatStyle(_)
            | Item::WeaponModel
            | Item::VoiceModel
            | Item::RfdBody(_)
            | Item::RfdMoveset(_)
    ) || (matches!(item, Item::KurenaiBody(_)) && !menu.player_models.is_empty())
    {
        let styles;
        let (choices, search, fallback) = match item {
            Item::RfdBody(_) | Item::KurenaiBody(_) => (
                &menu.player_models,
                &mut menu.cast.body_search,
                "Unavailable body",
            ),
            Item::RfdMoveset(_) => (
                &menu.moveset_models,
                &mut menu.moveset_search,
                "Unavailable moveset",
            ),
            Item::CombatStyle(_) => {
                styles = super::styles::choices(&menu.moveset_models);
                (&styles, &mut menu.moveset_search, "Unavailable style")
            }
            Item::WeaponModel => (
                &menu.weapon_models,
                &mut menu.weapon_search,
                "Follow moveset",
            ),
            Item::VoiceModel => (&menu.voice_models, &mut menu.voice_search, "Follow moveset"),
            _ => (
                &menu.moveset_models,
                &mut menu.moveset_search,
                if row.value.is_empty() {
                    "Selected player body"
                } else {
                    "Unavailable style"
                },
            ),
        };

        let selected = choices
            .iter()
            .find(|(id, _)| id == &row.value)
            .map_or(fallback, |(_, name)| name.as_str());
        return egui::ComboBox::from_id_salt(("character-source", &row.label))
            .selected_text(selected)
            .width(ui.available_width().min(240.0))
            .truncate()
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show_ui(ui, |ui| {
                ui.add(
                    egui::TextEdit::singleline(search)
                        .hint_text("Search characters…")
                        .desired_width(220.0),
                );
                let query = search.to_lowercase();
                for (position, (id, name)) in choices.iter().enumerate() {
                    if query
                        .split_whitespace()
                        .all(|word| name.to_lowercase().contains(word) || id.contains(word))
                        && ui.selectable_label(id == &row.value, name).clicked()
                    {
                        edits.push(match item {
                            Item::RfdBody(_) | Item::RfdMoveset(_) | Item::KurenaiBody(_) => {
                                let current = choices
                                    .iter()
                                    .position(|(id, _)| *id == row.value)
                                    .unwrap_or(0);
                                Edit::Change(item, position as i32 - current as i32)
                            }
                            Item::CombatStyle(slot) => Edit::Preference(Preference::CombatStyle(
                                slot,
                                (id != super::styles::UNUSED).then(|| id.clone()),
                            )),
                            Item::WeaponModel => {
                                Edit::Preference(Preference::WeaponModel(id.clone()))
                            }
                            Item::VoiceModel => {
                                Edit::Preference(Preference::VoiceModel(id.clone()))
                            }
                            _ => Edit::Preference(Preference::MovesetModel(id.clone())),
                        });
                        ui.memory_mut(|memory| memory.close_popup());
                    }
                }
            })
            .response;
    }
    if item == Item::PlayerModel {
        let selected = menu
            .player_models
            .iter()
            .find(|(id, _)| id == &row.value)
            .map_or("Original / unavailable", |(_, label)| label.as_str());
        return ui
            .add_sized(
                [ui.available_width().min(240.0), 25.0],
                egui::Label::new(selected).truncate(),
            )
            .on_hover_text(selected);
    }
    if item.button() {
        let response = ui.button(if row.value == "Enter" {
            "Apply"
        } else {
            &row.value
        });
        if response.clicked() {
            edits.push(Edit::Change(item, 1));
        }
        return response;
    }
    if (row.value == "On" || row.value == "Off")
        && !matches!(
            item,
            Item::Antialiasing
                | Item::SurfaceDetail
                | Item::BloodHit
                | Item::BloodDrips
                | Item::BloodDeath
                | Item::BloodGround
                | Item::GushStyle
                | Item::SeveredStyle
        )
    {
        let mut on = row.value == "On";
        let response = ui.checkbox(&mut on, "");
        if response.changed() {
            edits.push(Edit::Change(item, 1));
        }
        return response;
    }
    if let Item::Target(axis) = item {
        if menu
            .edit
            .as_ref()
            .is_some_and(|(item, _)| *item == row.item)
        {
            let (_, text) = menu.edit.as_mut().unwrap();
            let response = ui.add(egui::TextEdit::singleline(text).desired_width(145.0));
            response.request_focus();
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                menu.edit = None;
                response.surrender_focus();
            } else if !response.gained_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                if let Ok(value) = text.parse::<i32>()
                    && (-320_000..=320_000).contains(&value)
                {
                    edits.push(Edit::Coordinate(axis, value));
                    menu.edit = None;
                    response.surrender_focus();
                } else {
                    menu.notice = "Enter a coordinate within +/-320000".into();
                }
            }
            return response;
        }
        let mut value = row.value.parse::<i32>().unwrap_or(0);
        let response = ui.add(
            egui::DragValue::new(&mut value)
                .speed(100.0)
                .range(-320_000..=320_000),
        );
        if response.changed() {
            edits.push(Edit::Coordinate(axis, value));
        }
        return response;
    }
    if let Some(mut slider) = item.slider() {
        if matches!(runtime, Runtime::Darkness | Runtime::Kurenai)
            && matches!(item, Item::Inventory(_))
        {
            slider.max = 25;
        } else if matches!(runtime, Runtime::Darkness | Runtime::Kurenai)
            && item == Item::ReinforcementLimit
        {
            slider.max = i32::from(if runtime == Runtime::Darkness {
                tenchu_assets::darkness::layout::ACTOR_SLOTS
            } else {
                tenchu_kurenai::enemy::REINFORCEMENT_LIMIT
            });
            slider.step = 1;
        }
        let (min, max, step, scale) = (
            f64::from(slider.min),
            f64::from(slider.max),
            f64::from(slider.step),
            f64::from(slider.scale),
        );
        let current = if item == Item::TimeOfDay {
            clock_minutes(&row.value).unwrap_or(0.0)
        } else if item == Item::PoolingSpeed {
            number(&row.value) * 100.0
        } else {
            number(&row.value) / scale
        };
        let mut value = current;
        let response = ui.add(
            egui::Slider::new(&mut value, min..=max)
                .clamping(if matches!(item, Item::BloodMarks | Item::BloodMemory) {
                    egui::SliderClamping::Never
                } else {
                    egui::SliderClamping::Edits
                })
                .step_by(if matches!(item, Item::BloodMarks | Item::BloodMemory) {
                    1.0
                } else {
                    step
                })
                .logarithmic(matches!(item, Item::BloodMarks | Item::BloodMemory))
                .custom_formatter(move |v, _| {
                    if matches!(item, Item::BloodMarks | Item::BloodMemory) {
                        return if v <= 0.0 {
                            "Unlimited".into()
                        } else if item == Item::BloodMemory {
                            format!("{} MiB", v.round() as u32)
                        } else {
                            (v.round() as u32).to_string()
                        };
                    }
                    let value = (v * scale).round() as i32;
                    if item == Item::TimeOfDay {
                        format!("{:02}:{:02}", value / 60, value % 60)
                    } else if matches!(
                        item,
                        Item::ReinforcementLimit | Item::BloodMarks | Item::BloodMemory
                    ) && value == 0
                    {
                        "Unlimited".into()
                    } else if item == Item::PoolingSpeed {
                        format!("{:.2}x", v / 100.0)
                    } else {
                        value.to_string()
                    }
                })
                .custom_parser(move |text| {
                    if item == Item::TimeOfDay {
                        clock_minutes(text)
                    } else if matches!(
                        item,
                        Item::ReinforcementLimit | Item::BloodMarks | Item::BloodMemory
                    ) && text.trim().eq_ignore_ascii_case("unlimited")
                    {
                        Some(0.0)
                    } else if item == Item::BloodMemory {
                        text.trim().trim_end_matches("MiB").trim().parse().ok()
                    } else if item == Item::PoolingSpeed {
                        text.trim_end_matches('x')
                            .parse::<f64>()
                            .ok()
                            .map(|v| v * 100.0)
                    } else {
                        text.parse().ok()
                    }
                }),
        );
        if response.changed() {
            if matches!(item, Item::BloodMarks | Item::BloodMemory) {
                edits.push(Edit::Preference(Preference::BloodLimit {
                    memory: item == Item::BloodMemory,
                    value: value.round().clamp(0.0, f64::from(u32::MAX)) as u32,
                }));
                return response;
            }
            let delta = ((value - current) / step).round() as i32;
            if delta != 0 {
                edits.push(Edit::Change(item, delta));
            }
        }
        return response;
    }
    let choices: Vec<String> = match item {
        Item::RfdWeapon(_) => (0..tenchu_assets::darkness::characters::WEAPON_CHOICES)
            .map(tenchu_assets::darkness::characters::weapon_label)
            .collect(),
        Item::RfdVoice(_) => (0..tenchu_assets::darkness::sounds::bank_count(true))
            .map(super::menu::rfd_voice)
            .collect(),
        Item::SubtitleLanguage if runtime == Runtime::Darkness => {
            tenchu_assets::darkness::events::Subtitles::ALL
                .into_iter()
                .map(|s| s.label().into())
                .collect()
        }
        Item::ExecutionAnimations if runtime == Runtime::Darkness => {
            super::RFD_EXECUTIONS.map(String::from).into()
        }
        Item::ExecutionAnimations => tenchu_core::game::executions::Animations::ALL
            .map(|s| s.name().into())
            .into(),
        Item::ExecutionVariants => strings(&["Rear only", "All animations"]),
        Item::Tenchu2Difficulty => strings(&["Easy", "Normal", "Hard"]),
        Item::Tenchu2Cinematics => strings(&["Japanese · Original", "English · Europe"]),
        Item::DeathSource => crate::visuals::death::Source::ALL
            .map(|s| s.name().into())
            .into(),
        Item::HeadRest => tenchu_core::game::dismemberment::HeadRest::ALL
            .iter()
            .map(|s| s.name().into())
            .collect(),
        Item::UnarmedStyle => tenchu_core::game::sheathing::UnarmedStyle::ALL
            .map(|s| s.name().into())
            .into(),
        Item::HeroUnarmedStyle(_) => std::iter::once("Follow default")
            .chain(tenchu_core::game::sheathing::UnarmedStyle::ALL.map(|style| style.name()))
            .map(String::from)
            .collect(),
        Item::BehaviorCombat | Item::ActorCombat => (item == Item::ActorCombat)
            .then_some("Follow global")
            .into_iter()
            .chain(
                tenchu_core::ai::profiles::Combat::ALL
                    .into_iter()
                    .map(|p| p.name()),
            )
            .map(String::from)
            .collect(),
        Item::BehaviorIdle | Item::ActorIdle => (item == Item::ActorIdle)
            .then_some("Follow global")
            .into_iter()
            .chain(
                tenchu_core::ai::profiles::Idle::ALL
                    .into_iter()
                    .map(|p| p.name()),
            )
            .map(String::from)
            .collect(),
        Item::BloodHit
        | Item::BloodDrips
        | Item::BloodDeath
        | Item::BloodGround
        | Item::GushStyle
        | Item::SeveredStyle => super::BloodStyle::ALL
            .iter()
            .map(|s| s.label().into())
            .collect(),
        Item::GameplayPreset => super::gameplay::PRESETS
            .iter()
            .map(|p| p.name.to_string())
            .collect(),
        Item::Preset => super::presets::NAMES[..super::presets::CUSTOM as usize]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        Item::Filtering => strings(&runtime.filters()),
        Item::Weather => super::WeatherMode::ALL
            .iter()
            .map(|mode| mode.name().into())
            .collect(),
        Item::WaterDetail => strings(&["Original", "Curved", "Fine curves"]),
        Item::CharacterRefinement => strings(&["Original", "Refined", "Fine"]),
        Item::FoliageDetail => strings(&[
            "Original",
            "Fuller",
            "Dense",
            "Botanical",
            "Botanical dense",
        ]),
        Item::KurenaiVoice(_) => strings(&super::menu::KURENAI_VOICES),
        Item::KurenaiWeapon(_) => strings(&super::menu::KURENAI_WEAPONS.map(|(_, label)| label)),
        Item::KurenaiBody(_) => strings(&super::menu::KURENAI_BODIES.map(|(_, label)| label)),
        Item::KurenaiSplit => strings(&super::KurenaiSplit::ALL.map(super::KurenaiSplit::label)),
        Item::WeatherQuality => strings(&["Low", "Medium", "High"]),
        Item::SurfaceDetail => strings(&["Off", "Bump", "Parallax"]),
        Item::Magnification => strings(&["Smooth", "Crisp", "Cubic", "Pixel"]),
        Item::Upscale => strings(&["Original", "Scale2x", "Scale4x"]),
        Item::ModelDetail => strings(&["Original", "Subtle", "Rounded"]),
        Item::SightStance => strings(&["Player", "Stand", "Sneak"]),
        Item::Speed => strings(&["25%", "50%", "100%", "200%", "400%", "Unlimited"]),
        Item::CutsceneSpeed => strings(&["1x", "2x", "4x", "8x", "16x", "Max"]),
        Item::LightCount => strings(&["0", "1", "2", "4", "8", "16"]),
        Item::ShadowCount => strings(&["0", "1", "2", "3", "4", "6", "8"]),
        Item::LightResolution => strings(&["256", "512", "1024", "2048"]),
        Item::DirectionalResolution => strings(&["512", "1024", "2048", "4096"]),
        Item::DirectionalColor => strings(&["Neutral", "Cool moon", "Warm sun"]),
        Item::FogTint => strings(&["Original black", "Night blue", "Warm dusk", "Gray mist"]),
        Item::Antialiasing => samples.iter().copied().map(menu::sample_label).collect(),
        _ => Vec::new(),
    };
    if !choices.is_empty() {
        return egui::ComboBox::from_id_salt("choice")
            .width(143.0)
            .selected_text(&row.value)
            .show_ui(ui, |ui| {
                let current = choices.iter().position(|c| *c == row.value);
                for (index, choice) in choices.iter().enumerate() {
                    if ui
                        .selectable_label(current == Some(index), choice)
                        .clicked()
                    {
                        edits.push(if item == Item::Preset {
                            Edit::Preset(super::library::Choice::Builtin(index as u16))
                        } else if item == Item::GameplayPreset {
                            Edit::GameplayPreset(index)
                        } else {
                            Edit::Change(item, index as i32 - current.unwrap_or(0) as i32)
                        });
                    }
                }
            })
            .response;
    }
    ui.horizontal(|ui| {
        if ui.small_button("−").clicked() {
            edits.push(Edit::Change(item, -1));
        }
        ui.label(&row.value);
        if ui.small_button("+").clicked() {
            edits.push(Edit::Change(item, 1));
        }
    })
    .response
}

fn clock_minutes(text: &str) -> Option<f64> {
    if let Some((hours, minutes)) = text.trim().split_once(':') {
        let hours: u16 = hours.parse().ok()?;
        let minutes: u16 = minutes.parse().ok()?;
        (hours < 24 && minutes < 60).then_some(f64::from(hours * 60 + minutes))
    } else {
        text.parse().ok()
    }
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).into()).collect()
}
fn number(text: &str) -> f64 {
    text.trim_end_matches(|c: char| !c.is_ascii_digit())
        .parse()
        .unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn phone_context() -> egui::Context {
        let ctx = egui::Context::default();
        crate::fonts::install(&ctx);
        ctx.style_mut(|style| {
            style.spacing.interact_size.y = 32.0;
            style.visuals.override_text_color = Some(Color32::from_rgb(222, 229, 238));
            style.visuals.window_fill = Color32::from_rgb(23, 27, 33);
        });
        ctx
    }

    #[test]
    fn portrait_experiment_toggles_fit_without_oversized_rows() {
        let ctx = phone_context();
        let mut settings = Settings::default();
        settings.experiment.remember_items = true;
        let debug = Debug::default();
        let mut menu = Menu {
            open: true,
            page: Page::Experiment,
            ..Default::default()
        };
        let mut output = Default::default();
        for frame in 0..5 {
            output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(360.0, 740.0),
                    )),
                    time: Some(f64::from(frame) / 10.0),
                    ..Default::default()
                },
                |ctx| {
                    show_on_screen(
                        ctx,
                        &mut menu,
                        State {
                            runtime: Runtime::Gaisen,
                            settings: &settings,
                            debug: &debug,
                            paused: false,
                            lights: 0,
                            samples: &[1],
                        },
                        None,
                        None,
                        true,
                    );
                },
            );
        }
        let mut previous = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text == "Experiment" => {
                    Some(text.pos.y + text.galley.size().y)
                }
                _ => None,
            })
            .expect("Category selector is visible");
        for row in menu::rows(Page::Experiment, &settings, &debug, false) {
            let rect = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.job.text == row.label => {
                        let rect = egui::Rect::from_min_size(text.pos, text.galley.size());
                        shape.clip_rect.contains_rect(rect).then_some(rect)
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{} is not visible", row.label));
            assert!(
                rect.top() - previous < 65.0,
                "Oversized row before {}",
                row.label
            );
            previous = rect.bottom();
        }
    }

    #[test]
    fn phone_swipes_reach_the_bottom_without_editing_settings() {
        for size in [egui::vec2(640.0, 360.0), egui::vec2(360.0, 740.0)] {
            let ctx = phone_context();
            let settings = Settings::default();
            let debug = Debug::default();
            let mut menu = Menu {
                open: true,
                page: Page::EnemyBehavior,
                ..Default::default()
            };
            let last = menu::rows(menu.page, &settings, &debug, false)
                .last()
                .unwrap()
                .label;
            let mut time = 0.0;
            let mut frame = |events| {
                time += 0.1;
                ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                        time: Some(time),
                        events,
                        ..Default::default()
                    },
                    |ctx| {
                        assert!(
                            show_on_screen(
                                ctx,
                                &mut menu,
                                State {
                                    runtime: Runtime::Gaisen,
                                    settings: &settings,
                                    debug: &debug,
                                    paused: false,
                                    lights: 0,
                                    samples: &[1, 4],
                                },
                                None,
                                None,
                                true
                            )
                            .is_empty(),
                            "A swipe edited a control"
                        );
                    },
                )
            };
            for _ in 0..4 {
                frame(Vec::new());
            }
            let start = egui::pos2(size.x - 45.0, size.y - 65.0);
            let end = egui::pos2(start.x, 190.0);
            let touch = |phase, pos| egui::Event::Touch {
                device_id: egui::TouchDeviceId(0),
                id: egui::TouchId(1),
                phase,
                pos,
                force: None,
            };
            for _ in 0..60 {
                frame(vec![
                    touch(egui::TouchPhase::Start, start),
                    egui::Event::PointerMoved(start),
                    egui::Event::PointerButton {
                        pos: start,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: Default::default(),
                    },
                ]);
                for step in 1..=6 {
                    let pos = start.lerp(end, step as f32 / 6.0);
                    frame(vec![
                        touch(egui::TouchPhase::Move, pos),
                        egui::Event::PointerMoved(pos),
                    ]);
                }
                frame(vec![
                    touch(egui::TouchPhase::End, end),
                    egui::Event::PointerButton {
                        pos: end,
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        modifiers: Default::default(),
                    },
                    egui::Event::PointerGone,
                ]);
            }
            let output = frame(Vec::new());
            assert!(
                output.shapes.iter().any(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.job.text == last => {
                        shape
                            .clip_rect
                            .contains_rect(egui::Rect::from_min_size(text.pos, text.galley.size()))
                    }
                    _ => false,
                }),
                "Swiping could not reach {last} at {size}"
            );
        }
    }

    #[test]
    #[ignore = "requires graphics adapter and TENCHU_SETTINGS_REVIEW; captures actual small-screen settings layout"]
    fn small_settings_screenshots() {
        let path = std::path::PathBuf::from(std::env::var_os("TENCHU_SETTINGS_REVIEW").unwrap());
        std::fs::create_dir_all(&path).unwrap();
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::from_env_or_default());
        let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
        let settings = Settings::default();
        let debug = Debug::default();
        let format = wgpu::TextureFormat::Rgba8Unorm;
        for size in [[640, 360], [360, 740], [1280, 720]] {
            let mut renderer = pollster::block_on(crate::renderer::Renderer::new(
                &adapter,
                format,
                size,
                &tenchu_assets::texture::Vram::default(),
            ))
            .unwrap();
            for (page, last) in [
                (Page::Experiment, false),
                (Page::Experiment, true),
                (Page::General, true),
                (Page::EnemyBehavior, true),
                #[cfg(not(target_arch = "wasm32"))]
                (Page::Actor, false),
            ] {
                let ctx = phone_context();
                ctx.style_mut(|style| style.animation_time = 0.0);
                let mut menu = Menu {
                    open: true,
                    page,
                    ..Default::default()
                };
                if last {
                    menu.row = menu::rows(page, &settings, &debug, false).len() - 1;
                }
                #[cfg(not(target_arch = "wasm32"))]
                if page == Page::Actor {
                    use crate::enemy_replacements::{Lineup, Replacement, kurenai::Editor};
                    let guards = Lineup::from([(
                        2,
                        Replacement {
                            original: 16,
                            model: "kurenai:guard:17".to_owned(),
                        },
                    )]);
                    menu.kurenai_patrols = Editor::new(
                        "kurenai:3:0:1".to_owned(),
                        "Episode 03 · Layout 1 · Normal".to_owned(),
                        [(16, 20, 35), (17, 19, 40)]
                            .map(|(id, weapon, hp)| {
                                (
                                    id,
                                    (
                                        format!("kurenai:guard:{id}"),
                                        format!(
                                            "Guard {id} · model 23 · weapon {weapon} · {hp} HP"
                                        ),
                                    ),
                                )
                            })
                            .into(),
                        vec![(2, 16), (3, 17)],
                        &guards,
                        Some(&guards),
                    );
                }
                let mut overlay =
                    egui_wgpu::Renderer::new(&renderer.device, format, None, 1, false);
                let mut free = Vec::new();
                let mut jobs = Vec::new();
                for frame in 0..8 {
                    menu.reveal_row = page != Page::Actor;
                    let output = ctx.run(
                        egui::RawInput {
                            screen_rect: Some(egui::Rect::from_min_size(
                                egui::Pos2::ZERO,
                                egui::vec2(size[0] as f32, size[1] as f32),
                            )),
                            time: Some(f64::from(frame) / 10.0),
                            ..Default::default()
                        },
                        |ctx| {
                            show_on_screen(
                                ctx,
                                &mut menu,
                                State {
                                    runtime: if page == Page::Actor {
                                        Runtime::Kurenai
                                    } else {
                                        Runtime::Gaisen
                                    },
                                    settings: &settings,
                                    debug: &debug,
                                    paused: false,
                                    lights: 0,
                                    samples: &[1, 4],
                                },
                                None,
                                None,
                                size[0] < 1000,
                            );
                        },
                    );
                    renderer.update_overlay_textures(
                        &mut overlay,
                        &mut free,
                        output.textures_delta,
                    );
                    jobs = ctx.tessellate(output.shapes, 1.0);
                }
                let screen = egui_wgpu::ScreenDescriptor {
                    size_in_pixels: size,
                    pixels_per_point: 1.0,
                };
                crate::capture::render_to_png(
                    &mut renderer,
                    size,
                    format,
                    &path.join(format!("{page:?}-{}x{}-last-{last}.png", size[0], size[1])),
                    |renderer, view| {
                        renderer.draw_overlay(view, &mut overlay, &jobs, &screen);
                        Ok(())
                    },
                )
                .unwrap();
            }
        }
    }

    #[test]
    fn phone_settings_can_reveal_the_last_control_on_every_page() {
        let settings = Settings::default();
        let debug = Debug::default();
        for runtime in [Runtime::Gaisen, Runtime::Tenchu2] {
            for size in [
                egui::vec2(640.0, 360.0),
                egui::vec2(800.0, 360.0),
                egui::vec2(360.0, 740.0),
                egui::vec2(320.0, 480.0),
            ] {
                for page in Page::ALL {
                    let ctx = phone_context();
                    ctx.style_mut(|style| style.animation_time = 0.0);
                    let rows = menu::rows(page, &settings, &debug, false);
                    let last = rows.last().unwrap();
                    let mut menu = Menu {
                        open: true,
                        page,
                        row: rows.len() - 1,
                        ..Default::default()
                    };
                    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
                    let mut output = Default::default();
                    for frame in 0..8 {
                        menu.reveal_row = true;
                        output = ctx.run(
                            egui::RawInput {
                                screen_rect: Some(screen),
                                time: Some(f64::from(frame) / 10.0),
                                ..Default::default()
                            },
                            |ctx| {
                                assert!(
                                    show_on_screen(
                                        ctx,
                                        &mut menu,
                                        State {
                                            runtime,
                                            settings: &settings,
                                            debug: &debug,
                                            paused: false,
                                            lights: 0,
                                            samples: &[1, 4],
                                        },
                                        None,
                                        None,
                                        true
                                    )
                                    .is_empty()
                                );
                            },
                        );
                    }
                    let visible = output.shapes.iter().any(|shape| {
                        if let egui::Shape::Text(text) = &shape.shape {
                            let rect = egui::Rect::from_min_size(text.pos, text.galley.size());
                            text.galley.job.text == last.label
                                && screen.contains_rect(rect)
                                && shape.clip_rect.expand(1.0).contains_rect(rect)
                        } else {
                            false
                        }
                    });
                    assert!(
                        visible,
                        "{}: {} is clipped at {size}",
                        page.title(),
                        last.label
                    );
                }
            }
        }
    }

    #[test]
    fn native_menu_browsing_preserves_preferences_and_explains_disabled_controls() {
        let ctx = egui::Context::default();
        let settings = Settings::default();
        let debug = Debug::default();
        let mut menu = Menu {
            open: true,
            ..Default::default()
        };
        let input = |time, size, events| egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            time: Some(time),
            events,
            ..Default::default()
        };
        for size in [egui::vec2(1280.0, 720.0), egui::vec2(640.0, 360.0)] {
            for page in Page::ALL {
                menu.page = page;
                let _ = ctx.run(input(page as usize as f64, size, Vec::new()), |ctx| {
                    let edits = show(
                        ctx,
                        &mut menu,
                        State {
                            runtime: Runtime::Tenchu2,
                            settings: &settings,
                            debug: &debug,
                            paused: false,
                            lights: 0,
                            samples: &[1, 4],
                        },
                        None,
                        None,
                    );
                    assert!(
                        edits.is_empty(),
                        "Opening {} changed a setting",
                        page.title()
                    );
                });
            }
        }

        let ctx = egui::Context::default();
        let mut rect = egui::Rect::NOTHING;
        let mut edits = Vec::new();
        let paint = |ctx: &egui::Context, rect: &mut egui::Rect, edits: &mut Vec<Edit>| {
            egui::CentralPanel::default().show(ctx, |ui| {
                available_ui(ui, Runtime::Tenchu2, Item::BehaviorQuickTurns, |ui| {
                    *rect = ui.button("Patrol quick turns").rect;
                });
                action_button(
                    ui,
                    "Reset",
                    Edit::Reset(Item::BehaviorQuickTurns),
                    Runtime::Tenchu2,
                    edits,
                );
            });
        };
        let _ = ctx.run(input(0.0, egui::vec2(640.0, 360.0), Vec::new()), |ctx| {
            paint(ctx, &mut rect, &mut edits)
        });
        let pos = rect.center();
        let _ = ctx.run(
            input(
                0.1,
                egui::vec2(640.0, 360.0),
                vec![egui::Event::PointerMoved(pos)],
            ),
            |ctx| paint(ctx, &mut rect, &mut edits),
        );
        let output = ctx.run(input(2.0, egui::vec2(640.0, 360.0), Vec::new()), |ctx| {
            paint(ctx, &mut rect, &mut edits)
        });
        fn has_reason(shape: &egui::Shape) -> bool {
            match shape {
                egui::Shape::Text(text) => text.galley.job.text.contains(
                    Runtime::Tenchu2
                        .unavailable(Item::BehaviorQuickTurns)
                        .unwrap(),
                ),
                egui::Shape::Vec(shapes) => shapes.iter().any(has_reason),
                _ => false,
            }
        }
        assert!(
            output.shapes.iter().any(|s| has_reason(&s.shape)),
            "Disabled controls must expose the unavailable reason on hover"
        );
        assert!(edits.is_empty());
    }

    #[test]
    fn displaying_sliders_preserves_values_between_steps_or_outside_drag_range() {
        for (item, value) in [
            (Item::BloodMarks, "Unlimited"),
            (Item::BloodMarks, "4294967295"),
            (Item::BloodMemory, "65536 MiB"),
            (Item::BloodMemory, "Unlimited"),
            (Item::SkyTint, "15%"),
            (Item::SkyTint, "25%"),
            (Item::SkyTint, "55%"),
            (Item::DirectionalIntensity, "25%"),
            (Item::DirectionalAzimuth, "359 deg"),
            (Item::Exposure, "135%"),
            (Item::Temperature, "-8"),
            (Item::Volume, "37%"),
            (Item::TimeOfDay, "08:07"),
            (Item::TimeOfDay, "23:59"),
            (Item::PoolingSpeed, "0.25x"),
            (Item::PoolingSpeed, "10.00x"),
        ] {
            let ctx = egui::Context::default();
            let mut menu = Menu::default();
            let row = Row {
                item,
                label: "Test",
                value: value.into(),
                help: "",
            };
            for _ in 0..3 {
                let mut edits = Vec::new();
                let _ = ctx.run(Default::default(), |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        widget(ui, &row, &mut menu, &[1, 4], Runtime::Gaisen, &mut edits);
                    });
                });
                assert!(edits.is_empty(), "Displaying {value} changed the setting");
            }
        }
    }

    #[test]
    fn off_msaa_opens_supported_modes_instead_of_behaving_like_a_toggle() {
        for (item, value) in [(Item::Fps, "Off"), (Item::Antialiasing, "Off")] {
            let ctx = egui::Context::default();
            let mut menu = Menu::default();
            let row = Row {
                item,
                label: "Test",
                value: value.into(),
                help: "",
            };
            let mut rect = egui::Rect::NOTHING;
            let mut edits = Vec::new();
            let input = |events| egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(640.0, 480.0),
                )),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input(Vec::new()), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    rect = widget(ui, &row, &mut menu, &[1, 4], Runtime::Gaisen, &mut edits).rect;
                });
            });
            let point = rect.center();
            let _ = ctx.run(
                input(vec![
                    egui::Event::PointerMoved(point),
                    egui::Event::PointerButton {
                        pos: point,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: egui::Modifiers::NONE,
                    },
                    egui::Event::PointerButton {
                        pos: point,
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        modifiers: egui::Modifiers::NONE,
                    },
                ]),
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        widget(ui, &row, &mut menu, &[1, 4], Runtime::Gaisen, &mut edits);
                    });
                },
            );
            if item == Item::Fps {
                assert!(matches!(edits.as_slice(), [Edit::Change(Item::Fps, 1)]));
            } else {
                assert!(edits.is_empty());
                assert!(ctx.memory(|m| m.any_popup_open()));
            }
        }
    }
}
