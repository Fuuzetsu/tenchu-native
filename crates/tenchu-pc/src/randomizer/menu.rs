use super::*;
use egui::{Color32, RichText, Ui};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, path::PathBuf};

pub enum Event {
    Start(Box<Run>),
    End,
}

impl Event {
    pub fn start(run: Run) -> Self {
        Self::Start(Box::new(run))
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Saved {
    setup: Run,
    current: Option<Run>,
}

pub struct Editor {
    pub open: bool,
    pub setup: Run,
    pub current: Option<Run>,
    pub notice: String,
    tab: usize,
    search: String,
    share: String,
    path: PathBuf,
}

impl Editor {
    pub fn stage_showcase(&mut self, run: &Run, tab: Option<usize>) {
        self.open = tab.is_some();
        if let Some(tab) = tab {
            self.setup = run.clone();
            self.current = None;
            self.tab = tab;
            self.share = run.export();
            self.notice.clear();
        }
    }
    pub fn new(path: PathBuf) -> Self {
        Self::for_source(path, Source::Gaisen)
    }

    pub fn for_source(path: PathBuf, source: Source) -> Self {
        let mut editor = Self {
            open: false,
            setup: Run::new(Document::for_source(source)),
            current: None,
            notice: String::new(),
            tab: 0,
            search: String::new(),
            share: String::new(),
            path,
        };
        match crate::storage::read(&editor.path) {
            Ok(bytes) => match serde_json::from_slice::<Saved>(&bytes) {
                Ok(saved)
                    if bytes.len() <= 131072
                        && saved.setup.document.source() == Ok(source)
                        && saved
                            .current
                            .as_ref()
                            .is_none_or(|run| run.document.source() == Ok(source)) =>
                {
                    editor.setup = saved.setup;
                    editor.current = saved.current;
                }
                _ => editor.notice = "Could not read randomizer preferences; using defaults".into(),
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
            Err(error) => editor.notice = format!("Randomizer preferences: {error}"),
        }
        editor
    }

    pub fn save(&mut self) {
        let saved = Saved {
            setup: self.setup.clone(),
            current: self.current.clone(),
        };
        if let Err(error) = serde_json::to_vec_pretty(&saved)
            .map_err(|e| e.to_string())
            .and_then(|bytes| crate::storage::atomic_write(&self.path, &bytes))
        {
            self.notice = format!("Could not save randomizer preferences: {error}");
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn imported(&mut self, run: Run) {
        self.share = run.export();
        self.setup = run;
        self.notice = "Imported seed file".into();
    }

    pub fn started(&mut self, run: &Run) {
        self.current = Some(run.clone());
        self.save();
        self.open = false;
    }

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        catalog: Option<&Catalog>,
        active: Option<(&Run, &Plan)>,
        persist: bool,
    ) -> Option<Event> {
        if !self.open {
            return None;
        }
        let before = self.setup.clone();
        let mut open = true;
        let mut event = None;
        let screen = ctx.screen_rect();
        egui::Window::new("Randomizer")
            .open(&mut open)
            .collapsible(false)
            .default_size([750.0, 620.0])
            .default_pos([24.0, 24.0])
            .min_width(480.0)
            .max_width((screen.width() - 24.0).max(480.0))
            .max_height((screen.height() - 30.0).max(250.0))
            .vscroll(true)
            .show(ctx, |ui| {
                ui.label(
                    "A separate seeded run. Normal campaign saves and visual preferences are kept.",
                );
                if catalog.is_some_and(|c|c.source.darkness()) {
                    ui.weak("Each RFD mission starts from a fresh copy of the game. Open F7 to retry, advance or resume your previous session.");
                }
                if catalog.is_some_and(|c| c.source == Source::Kurenai) {
                    ui.weak("Each roll starts an All Missions game with your F6 player setting. End randomizer restores your previous game.");
                }
                if active.is_some() && catalog.is_some_and(|c| !c.source.darkness()) {
                    ui.weak("Host a room in F1 → General → Network multiplayer to play this roll together.");
                }
                if catalog.is_some_and(|c| c.source == Source::Tenchu2) {
                    ui.weak("Native JP missions keep their story hero and authored area order. Seeds choose the player body independently. Start a native seed before loading its savestate; End returns to your normal session.");
                }
                if let Some((run, plan)) = active {
                    ui.group(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "Playing {} · round {} · {} · {}",
                                run.document.seed,
                                u64::from(run.round) + 1,
                                catalog.map_or_else(
                                    || format!("Mission {}", plan.mission),
                                    |catalog| stage_name(catalog, plan.mission)
                                ),
                                run.document.fingerprint()
                            ))
                            .strong(),
                        );
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Retry same roll").clicked() {
                                event = Some(Event::start(run.clone()));
                            }
                            if ui.button("Next roll").clicked() {
                                match run.next() {
                                    Ok(next) => event = Some(Event::start(next)),
                                    Err(error) => self.notice = error,
                                }
                            }
                            if ui.button("Copy current run").clicked() {
                                self.share = run.export();
                                ctx.copy_text(self.share.clone());
                                self.tab = 6;
                            }
                            if ui.button("End randomizer").clicked() {
                                event = Some(Event::End);
                            }
                        });
                    });
                } else if let Some(run) = &self.current {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!(
                            "Saved run: {} · round {}",
                            run.document.seed,
                            u64::from(run.round) + 1
                        ));
                        if ui.button("Resume mission from start").clicked() {
                            event = Some(Event::start(run.clone()));
                        }
                    });
                }
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    for (index, label) in [
                        "Setup",
                        "Player",
                        "Enemies",
                        "Stages",
                        "Items",
                        "Preview",
                        "Share seed",
                    ]
                    .iter()
                    .enumerate()
                    {
                        if ui.selectable_label(self.tab == index, *label).clicked() {
                            self.tab = index;
                            self.search.clear();
                        }
                    }
                });
                ui.separator();
                let Some(catalog) = catalog else {
                    if self.notice.is_empty() {
                        ui.spinner();
                        ui.label("Loading the full disc catalog… Browser assets may still be prefetching.");
                    } else {
                        ui.colored_label(Color32::from_rgb(240, 193, 120), &self.notice);
                    }
                    return;
                };
                egui::ScrollArea::vertical()
                    .id_salt("randomizer-body")
                    .max_height((screen.height() - 300.0).clamp(180.0, 480.0))
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.tab {
                        0 => self.setup(ui, catalog),
                        1 => self.player(ui, catalog),
                        2 => self.enemies(ui, catalog),
                        3 => self.stages(ui, catalog),
                        4 => self.items(ui, catalog),
                        5 => preview(ui, &self.setup, catalog),
                        _ => self.share(ui, ctx, catalog),
                    });
                ui.separator();
                let valid = self.setup.plan(catalog);
                if let Err(error) = &valid {
                    ui.colored_label(Color32::from_rgb(240, 174, 120), error);
                }
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(
                            valid.is_ok(),
                            egui::Button::new(if active.is_some() {
                                "Start edited setup (replaces this attempt)"
                            } else {
                                "Start randomized run"
                            }),
                        )
                        .clicked()
                    {
                        event = Some(Event::start(self.setup.clone()));
                    }
                    ui.weak(format!(
                        "Version 1 · {} · Esc / F7 closes",
                        self.setup.document.fingerprint()
                    ));
                });
                if !self.notice.is_empty() {
                    ui.colored_label(Color32::from_rgb(240, 193, 120), &self.notice);
                }
            });
        self.open &= open;
        if persist && before != self.setup {
            self.save();
        }
        event
    }

    fn setup(&mut self, ui: &mut Ui, catalog: &Catalog) {
        ui.horizontal(|ui| {
            ui.label("Seed phrase");
            ui.add(
                egui::TextEdit::singleline(&mut self.setup.document.seed)
                    .char_limit(128)
                    .desired_width(290.0),
            );
            if ui.button("New seed").clicked() {
                let time = web_time::SystemTime::now()
                    .duration_since(web_time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos();
                self.setup.document.seed = format!("ninja-{time:x}");
                self.setup.round = 0;
            }
        });
        ui.horizontal(|ui| {
            ui.label("Roll index (0 = first)");
            ui.add(egui::DragValue::new(&mut self.setup.round).range(0..=u32::MAX - 1));
        });
        ui.weak("The same seed, rules and roll reproduce the same start. Each category uses its own rolls.");
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.label("Quick setups:");
            let patrol = if catalog.source.native_patrols() {
                "Uniform patrols"
            } else {
                "Boss patrols"
            };
            for name in ["Balanced", "Wild", patrol, "Scavenger"] {
                if ui.button(name).clicked() {
                    let mut rules = Document::for_source(catalog.source).rules;
                    match name {
                        "Wild" => {
                            if !catalog.source.native_patrols() {
                                rules.player = Player::Models;
                                rules.enemy_pool = Pool::all();
                                rules.replace_civilians = true;
                            }
                            rules.stages = Stages::Tour;
                            rules.health = Some(Range::new(25, 250));
                            rules.random_facing = true;
                            rules.item_types = Range::new(1, catalog.source.limits().0.min(12));
                        }
                        "Uniform patrols" => {
                            rules.stages = Stages::Random;
                            rules.enemies = Enemies::Uniform;
                            rules.enemy_health = Range::new(125, 175);
                            let count = catalog.source.limits().0.min(6);
                            rules.item_types = Range::new(count, count);
                        }
                        "Boss patrols" => {
                            rules.player = Player::Models;
                            rules.player_pool.groups = [Group::Bosses].into();
                            rules.enemy_pool.groups = [Group::Bosses].into();
                            rules.enemies = Enemies::Uniform;
                            rules.health = Some(Range::new(150, 250));
                            rules.item_types = Range::new(6, 10);
                        }
                        "Scavenger" => {
                            rules.item_types = Range::new(0, 1);
                            rules.item_count = Range::new(1, 2);
                            rules.stages = Stages::Tour;
                        }
                        _ => (),
                    }
                    self.setup.document.rules = rules;
                    self.notice = format!("{name} rules applied; the seed is unchanged");
                }
            }
        });
        let r = &mut self.setup.document.rules;
        ui.separator();
        if !catalog.source.native_patrols() {
            choice(
                ui,
                if catalog.source == Source::Tenchu2 {
                    "Imported T1 dialogue"
                } else {
                    "Language"
                },
                &mut r.language,
                &[
                    (Language::English, "English"),
                    (Language::French, "French"),
                    (Language::Italian, "Italian"),
                    (Language::Japanese, "Japanese"),
                ],
            );
        }
        if catalog.source == Source::Tenchu2 {
            ui.weak("Native T2 missions use their original Japanese dialogue and authored areas.");
        }
        choice(
            ui,
            "Difficulty",
            &mut r.difficulty,
            &[
                (Some(0), "Easy"),
                (Some(1), "Normal"),
                (Some(2), "Hard"),
                (None, "Random per roll"),
            ],
        );
        choice(
            ui,
            if catalog.source == Source::Tenchu2 {
                "Imported T1 layout"
            } else {
                "Layout"
            },
            &mut r.layout,
            &[(0, "Random"), (1, "1"), (2, "2"), (3, "3")],
        );
        if catalog.source != Source::Kurenai {
            range(ui, "Enemy sight distance (%)", &mut r.sight, 0, 400);
            ui.checkbox(
                &mut r.keep_active,
                "Keep enemies loaded and thinking across the map",
            );
        }
        ui.weak("Graphics remain yours. F1 visual presets and retro mode still work.");
    }

    fn player(&mut self, ui: &mut Ui, catalog: &Catalog) {
        let r = &mut self.setup.document.rules;
        if catalog.source.native_patrols() {
            choice(
                ui,
                "Player selection",
                &mut r.player,
                &[
                    (Player::Chosen, "Chosen protagonist"),
                    (Player::Protagonists, "Random eligible protagonist"),
                ],
            );
            if catalog.source == Source::Kurenai {
                ui.weak(
                    "Ayame and Rin use their own moves. Both can play all 18 episode variants.",
                );
            } else {
                ui.weak("Rikimaru, Ayame and Tesshu use their own missions and moves. A tour skips stages unavailable to the selected heroes.");
            }
        } else {
            choice(
                ui,
                "Player selection",
                &mut r.player,
                &[
                    (Player::Chosen, "Chosen protagonist"),
                    (
                        Player::Protagonists,
                        if catalog.source == Source::Tenchu2 {
                            "Random Rikimaru / Ayame / Tatsumaru"
                        } else {
                            "Random Rikimaru / Ayame"
                        },
                    ),
                    (Player::Models, "Any allowed model"),
                ],
            );
        }
        let heroes: Vec<_> = catalog
            .source
            .heroes()
            .iter()
            .enumerate()
            .map(|(id, name)| (id as i16, *name))
            .collect();
        choice(
            ui,
            if catalog.source.native_patrols() {
                "Chosen protagonist"
            } else if catalog.source == Source::Tenchu2 {
                "Chosen / fallback protagonist"
            } else {
                "Story / fallback protagonist"
            },
            &mut r.character,
            &heroes,
        );
        if catalog.source == Source::Tenchu2 {
            ui.weak("Native missions retain their story hero. The chosen body and moveset override that hero; imported T1 stages use the fallback hero's campaign.");
        }
        let mut random_health = r.health.is_some();
        if ui
            .checkbox(&mut random_health, "Randomize maximum HP")
            .changed()
        {
            r.health = random_health.then_some(Range::new(75, 150));
        }
        if let Some(health) = &mut r.health {
            range(ui, "Player HP", health, 1, 999);
        }
        if catalog.source.native_patrols() {
            ui.separator();
            ui.label("Allowed protagonists");
            for actor in catalog.actors.iter().filter(|a| a.player) {
                allowed(
                    ui,
                    &mut r.player_pool.blocked,
                    actor.id.clone(),
                    &actor.name,
                );
            }
            if catalog.source == Source::Kurenai {
                ui.separator();
                ui.label("Allowed costumes");
                for (id, name) in kurenai::OUTFITS.into_iter().enumerate() {
                    allowed(
                        ui,
                        &mut r.player_pool.blocked,
                        kurenai::costume(id as u8),
                        name,
                    );
                }
            }
            return;
        }
        ui.checkbox(&mut r.model_moveset, "Use the selected model's moveset");
        ui.checkbox(
            &mut r.player_movement,
            "Keep player walking, running, jumping and grappling",
        );
        ui.checkbox(
            &mut r.no_idle_taunts,
            "Disable idle taunts that lock movement",
        );
        ui.weak("Non-player bodies retain a protagonist's mission scripts and missing actions. Animal rigs and unusual movesets can look strange.");
        ui.separator();
        pool(ui, &mut self.search, &mut r.player_pool, catalog, None);
    }

    fn enemies(&mut self, ui: &mut Ui, catalog: &Catalog) {
        let r = &mut self.setup.document.rules;
        choice(
            ui,
            "Enemy selection",
            &mut r.enemies,
            &[
                (Enemies::Original, "Keep original bodies"),
                (Enemies::Mixed, "Roll each actor"),
                (Enemies::Uniform, "One model per mission"),
            ],
        );
        let sources = &mut self.setup.document.sources;
        if r.enemies != Enemies::Original && catalog.source != Source::Kurenai {
            games(
                ui,
                "Enemy games",
                &mut sources.enemies,
                |g| catalog.source.default_enemies(g),
                |g| {
                    catalog
                        .actors
                        .iter()
                        .filter(|a| a.enemy && a.game() == g)
                        .count()
                },
            );
            if !catalog.source.native_patrols() {
                ui.weak("T3 supplies compatible humanoid guards. AI and weapons use the host’s guard types.");
            }
        }
        range(ui, "Enemy HP (%)", &mut r.enemy_health, 1, 400);
        ui.checkbox(&mut r.random_facing, "Randomize starting facing");
        if catalog.source.native_patrols() {
            if catalog.source == Source::Kurenai {
                ui.weak("Only ordinary patrols change. Replacements come from this layout and difficulty. Empty local pools keep the original guards. Bosses, scripted roles, civilians, animals and guards with loot stay intact.");
            } else {
                ui.weak("Connected T1/T2 humanoid bodies use RFD guard AI, weapons and attacks. Native replacements use profiles present in this layout and difficulty. Only ordinary patrols change: bosses, events, civilians, animals, routes and loot keep their roles. Connect discs in F6 to add bodies.");
            }
            ui.separator();
            pool(
                ui,
                &mut self.search,
                &mut r.enemy_pool,
                catalog,
                Some(sources),
            );
            return;
        }
        ui.checkbox(&mut r.replace_civilians, "Also replace ordinary civilians");
        ui.checkbox(
            &mut r.protect_story,
            "Protect story actors, bosses and mission objectives",
        );
        if !r.protect_story {
            ui.colored_label(Color32::YELLOW, "Story actors use the rolled bodies and combat moves. Cutscenes keep their original choreography; unusual rigs can look strange.");
        }
        ui.weak("Original positions and patrol routes remain. Story roles stay attached to their original slots.");
        ui.separator();
        pool(
            ui,
            &mut self.search,
            &mut r.enemy_pool,
            catalog,
            Some(sources),
        );
    }

    fn stages(&mut self, ui: &mut Ui, catalog: &Catalog) {
        let r = &mut self.setup.document.rules;
        choice(
            ui,
            "Stage selection",
            &mut r.stages,
            &[
                (Stages::Chosen, "Chosen stage"),
                (Stages::Random, "Random per roll"),
                (Stages::Tour, "Shuffled tour (no repeats)"),
            ],
        );
        let sources = &mut self.setup.document.sources;
        if !catalog.source.native_patrols() {
            if games(
                ui,
                "Stage games",
                &mut sources.stages,
                |game| catalog.source.default_stages(game),
                |game| {
                    catalog
                        .stages
                        .iter()
                        .filter(|(id, _)| catalog.source.stage_game(*id) == game)
                        .count()
                },
            ) && !sources.stage(catalog.source, r.mission)
                && let Some((id, _)) = catalog.stages.iter().find(|(id, _)| {
                    sources.stage(catalog.source, *id) && !r.blocked_stages.contains(id)
                })
            {
                r.mission = *id;
            }
            ui.weak("Connect more discs in F6. Imported T2 and T3 maps are sandboxes. Use Next roll in F7 to move on.");
        } else if catalog.source.darkness() {
            ui.weak("RFD runs use RFD maps. Choose connected T1/T2 bodies in Enemy games; they retain RFD guard behavior.");
        }
        let stages = || {
            catalog
                .stages
                .iter()
                .filter(|(id, _)| sources.stage(catalog.source, *id))
        };
        egui::ComboBox::from_label("Chosen stage")
            .selected_text(stage_name(catalog, r.mission))
            .show_ui(ui, |ui| {
                for (id, _) in stages() {
                    ui.selectable_value(&mut r.mission, *id, stage_name(catalog, *id));
                }
            });
        if catalog.source == Source::Kurenai {
            ui.weak("A tour visits every allowed episode variant once before reshuffling. Each roll starts a new mission.");
        } else if catalog.source.darkness() {
            ui.weak("A tour visits each eligible stage once before reshuffling. Training, the prologue and the bonus mission use Rikimaru and layout 1. Use F7 for the next roll.");
        } else {
            ui.weak("A tour visits every allowed mission once before shuffling again. Completing a mission offers the next roll, including campaign finales.");
        }
        ui.separator();
        ui.label("Allowed stages (uncheck to blacklist)");
        ui.horizontal(|ui| {
            if ui.small_button("All").clicked() {
                r.blocked_stages.clear();
            }
            if ui.small_button("None").clicked() {
                r.blocked_stages.extend(stages().map(|s| s.0));
            }
            if catalog.source != Source::Kurenai && ui.small_button("Skip training").clicked() {
                r.blocked_stages = stages()
                    .filter_map(|(id, _)| {
                        let training = if catalog.source.darkness() {
                            matches!(*id, 26 | 28)
                        } else if *id >= sources::RFD {
                            *id % 100 == 26
                        } else if catalog.source == Source::Gaisen {
                            *id == 0
                        } else if *id < 100 {
                            id % 11 == 0
                        } else {
                            *id == 100
                        };
                        training.then_some(*id)
                    })
                    .collect();
            }
        });
        for (id, _) in stages() {
            allowed(ui, &mut r.blocked_stages, *id, stage_name(catalog, *id));
        }
    }

    fn items(&mut self, ui: &mut Ui, catalog: &Catalog) {
        let r = &mut self.setup.document.rules;
        let sources = &mut self.setup.document.sources;
        if catalog.source != Source::Kurenai {
            games(
                ui,
                "Item games",
                &mut sources.items,
                |g| g == catalog.source.game(),
                |g| {
                    catalog
                        .source
                        .items()
                        .filter(|(id, _)| catalog.source.item_from(*id, g))
                        .count()
                },
            );
            ui.weak("Includes items with a matching action in this game. Shared items appear once and use the host’s controls, visuals and effects.");
        }
        ui.checkbox(&mut r.equipment, "Randomize starting loadout");
        let (types, quantity) = catalog.source.limits();
        range(ui, "Different item types", &mut r.item_types, 0, types);
        ui.weak("The guaranteed grapple is extra; it does not count toward this range.");
        range(ui, "Quantity per item", &mut r.item_count, 1, quantity);
        if catalog.source != Source::Kurenai {
            ui.checkbox(
                &mut r.infinite_items,
                "Unlimited quantities for selected consumables",
            );
        }
        if !catalog.source.native_patrols() {
            ui.checkbox(&mut r.keep_grapple, "Guaranteed grapple (unlimited)");
        }
        ui.checkbox(&mut r.pickups, "Randomize ordinary ground pickups");
        if catalog.source == Source::Tenchu2 {
            ui.weak("Randomizes starting loose pickups on imported stages. Native item drops and corpse loot retain their source rules.");
        }
        if catalog.source == Source::Kurenai {
            ui.weak("The hook stays equipped. The other five slots use items compatible with your hero. Pickups change only loose supplies. Bundles and mission objects stay in place.");
        } else if catalog.source.darkness() {
            ui.weak("The hook always occupies the first slot. Keys, bundles, funds and traps stay in place. Tesshu starts the Limestone Caverns with his supplies scattered around the stage.");
        } else {
            ui.weak("Armour is equipment, not a ground pickup. Special mission objects stay intact. Without a grapple some routes may be unreachable.");
        }
        ui.separator();
        ui.label("Allowed items (uncheck to blacklist)");
        ui.horizontal(|ui| {
            if ui.small_button("All").clicked() {
                r.blocked_items.clear();
            }
            if ui.small_button("Grapple only").clicked() {
                r.blocked_items = catalog
                    .source
                    .items()
                    .map(|(id, _)| id)
                    .filter(|&id| id != 0)
                    .collect();
                r.item_types = Range::new(0, 0);
                r.pickups = false;
            }
        });
        egui::Grid::new("randomizer-items")
            .num_columns(2)
            .show(ui, |ui| {
                for (column, (id, name)) in catalog
                    .source
                    .items()
                    .filter(|(i, _)| {
                        (*i != 0 || !catalog.source.native_patrols())
                            && sources.item(catalog.source, *i)
                    })
                    .enumerate()
                {
                    allowed(ui, &mut r.blocked_items, id, name);
                    if column % 2 == 1 {
                        ui.end_row();
                    }
                }
            });
    }

    fn share(&mut self, ui: &mut Ui, ctx: &egui::Context, catalog: &Catalog) {
        ui.label("Share the complete seed document, not just the phrase: it includes rules, exclusions, algorithm version and roll index.");
        ui.horizontal_wrapped(|ui| {
            if ui.button("Export setup / copy").clicked() {
                self.share = self.setup.export();
                ctx.copy_text(self.share.clone());
                self.notice = "Seed document copied; it is also available below".into();
            }
            if ui.button("Import text below").clicked() {
                match Run::import(&self.share).and_then(|run| {
                    run.document.validate(catalog)?;
                    Ok(run)
                }) {
                    Ok(run) => {
                        self.setup = run;
                        self.notice =
                            "Imported seed and all rules. Preview or start when ready.".into();
                    }
                    Err(error) => self.notice = error,
                }
            }
            #[cfg(target_os = "android")]
            {
                if ui.button("Save file…").clicked()
                    && let Err(error) = crate::android::export(
                        "tenchu-randomizer.json",
                        self.setup.export().as_bytes(),
                    )
                {
                    self.notice = error;
                }
                if ui.button("Open file…").clicked()
                    && let Err(error) = crate::android::import("randomizer")
                {
                    self.notice = error;
                }
            }
            #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
            {
                if ui.button("Save file…").clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .add_filter("Randomizer seed", &["json"])
                        .set_file_name(format!("{}.json", catalog.source.format()))
                        .save_file()
                {
                    match std::fs::write(path, self.setup.export()) {
                        Ok(()) => self.notice = "Seed file saved".into(),
                        Err(e) => self.notice = e.to_string(),
                    }
                }
                if ui.button("Open file…").clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .add_filter("Randomizer seed", &["json"])
                        .pick_file()
                {
                    match std::fs::read_to_string(path)
                        .map_err(|e| e.to_string())
                        .and_then(|text| Run::import(&text))
                        .and_then(|run| {
                            run.document.validate(catalog)?;
                            Ok(run)
                        }) {
                        Ok(run) => {
                            self.imported(run);
                        }
                        Err(error) => self.notice = error,
                    }
                }
            }
        });
        egui::ScrollArea::vertical()
            .id_salt("randomizer-seed-text")
            .max_height(280.0)
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut self.share)
                        .code_editor()
                        .desired_width(f32::INFINITY)
                        .desired_rows(12)
                        .char_limit(65536)
                        .hint_text("Paste an exported randomizer JSON document here"),
                );
            });
        ui.weak("You can select/copy/paste this text even if the browser blocks clipboard access. Share both the seed document and the game version for an exact gameplay replay.");
    }
}

fn games(
    ui: &mut Ui,
    label: &str,
    selection: &mut sources::Selection,
    default: impl Fn(Origin) -> bool,
    count: impl Fn(Origin) -> usize,
) -> bool {
    let before = selection.clone();
    let mut enabled = selection.clone().unwrap_or_else(|| {
        Origin::ALL
            .into_iter()
            .filter(|&g| default(g) && count(g) > 0)
            .collect()
    });
    ui.horizontal_wrapped(|ui| {
        ui.strong(label);
        for game in Origin::ALL {
            let n = count(game);
            let mut on = enabled.contains(&game);
            let row = ui.add_enabled(
                n > 0 || on,
                egui::Checkbox::new(&mut on, format!("{} ({n})", game.label())),
            );
            if row.changed() {
                if on {
                    enabled.insert(game);
                } else {
                    enabled.remove(&game);
                }
                *selection = Some(enabled.clone());
            }
            if n == 0 {
                row.on_hover_text("Connect this game in F6 to include its assets.");
            }
        }
        if ui.small_button("Reset sources").clicked() {
            *selection = None;
        }
    });
    *selection != before
}

fn choice<T: Copy + PartialEq>(ui: &mut Ui, label: &str, value: &mut T, choices: &[(T, &str)]) {
    egui::ComboBox::from_label(label)
        .selected_text(
            choices
                .iter()
                .find(|(v, _)| v == value)
                .map_or("Invalid", |(_, name)| *name),
        )
        .show_ui(ui, |ui| {
            for &(candidate, name) in choices {
                ui.selectable_value(value, candidate, name);
            }
        });
}

fn range(ui: &mut Ui, label: &str, value: &mut Range, min: u16, max: u16) {
    ui.horizontal(|ui| {
        ui.label(label);
        if ui
            .add(
                egui::DragValue::new(&mut value.min)
                    .range(min..=max)
                    .prefix("min "),
            )
            .changed()
        {
            value.max = value.max.max(value.min);
        }
        if ui
            .add(
                egui::DragValue::new(&mut value.max)
                    .range(min..=max)
                    .prefix("max "),
            )
            .changed()
        {
            value.min = value.min.min(value.max);
        }
    });
}

fn allowed<T: Ord + Clone>(
    ui: &mut Ui,
    blocked: &mut BTreeSet<T>,
    id: T,
    name: impl Into<egui::WidgetText>,
) {
    let mut enabled = !blocked.contains(&id);
    if ui.checkbox(&mut enabled, name).changed() {
        if enabled {
            blocked.remove(&id);
        } else {
            blocked.insert(id);
        }
    }
}

fn pool(
    ui: &mut Ui,
    search: &mut String,
    pool: &mut Pool,
    catalog: &Catalog,
    sources: Option<&Sources>,
) {
    let visible = |a: &Entry| sources.map_or(a.player, |s| a.enemy && s.enemy(catalog.source, a));
    ui.label(format!(
        "Eligible classes · {} allowed models across the full disc",
        catalog
            .actors
            .iter()
            .filter(|a| visible(a) && pool.allows(a))
            .count()
    ));
    ui.horizontal_wrapped(|ui| {
        for group in Group::ALL {
            if catalog.source.native_patrols() && group != Group::Guards {
                continue;
            }
            let mut enabled = pool.groups.contains(&group);
            if ui.checkbox(&mut enabled, group.name()).changed() {
                if enabled {
                    pool.groups.insert(group);
                } else {
                    pool.groups.remove(&group);
                }
            }
        }
    });
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(search)
                .hint_text("Search model names…")
                .desired_width(280.0),
        );
        if ui.small_button("Allow all").clicked() {
            *pool = Pool::all();
        }
        if ui.small_button("Block all").clicked() {
            pool.blocked.extend(
                catalog
                    .actors
                    .iter()
                    .filter(|a| visible(a))
                    .map(|a| a.id.clone()),
            );
        }
    });
    ui.weak("Uncheck a model to blacklist it. Search only filters this list; it does not change the pool.");
    let query = search.to_lowercase();
    let mut entries: Vec<_> = catalog
        .actors
        .iter()
        .filter(|a| visible(a))
        .filter(|a| a.name.to_lowercase().contains(&query))
        .collect();
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    egui::Grid::new("randomizer-actors")
        .num_columns(2)
        .spacing([18.0, 3.0])
        .show(ui, |ui| {
            for (i, entry) in entries.iter().enumerate() {
                ui.add_enabled_ui(pool.groups.contains(&entry.group), |ui| {
                    allowed(ui, &mut pool.blocked, entry.id.clone(), &entry.name);
                });
                if i % 2 == 1 {
                    ui.end_row();
                }
            }
        });
}

fn stage_name(catalog: &Catalog, id: usize) -> String {
    if catalog.source != Source::Gaisen || id >= sources::T2_JP {
        return catalog
            .stages
            .iter()
            .find(|stage| stage.0 == id)
            .map_or_else(|| "Unavailable mission".into(), |stage| stage.1.clone());
    }
    format!(
        "{} · {}",
        if id == 0 {
            "Training".into()
        } else {
            format!("Mission {id}")
        },
        catalog
            .stages
            .iter()
            .find(|s| s.0 == id)
            .map_or("Unknown", |s| s.1.as_str())
    )
}

fn starting_items(ui: &mut Ui, source: Source, items: &[u8]) {
    for (i, &count) in items.iter().enumerate().filter(|(_, n)| **n != 0) {
        ui.label(format!(
            "{} × {}",
            source.item_names()[i],
            if count == 255 {
                "unlimited".into()
            } else {
                count.to_string()
            }
        ));
    }
}

fn preview(ui: &mut Ui, run: &Run, catalog: &Catalog) {
    match run.plan(catalog) {
        Ok(plan) => {
            ui.heading(stage_name(catalog, plan.mission));
            ui.label(format!(
                "{} stage · {} rules · {} eligible items",
                catalog.source.stage_game(plan.mission).label(),
                catalog.source.game().label(),
                run.document
                    .items(catalog.source)
                    .filter(|&id| catalog.source != Source::Kurenai
                        || catalog.source.allows_extra(plan.character, id))
                    .count()
            ));
            ui.label(format!(
                "Roll {} · {} · {} difficulty",
                u64::from(run.round) + 1,
                if plan.layout == 0 {
                    "Authored native areas".into()
                } else {
                    format!("Layout {}", plan.layout)
                },
                ["Easy", "Normal", "Hard"][plan.difficulty as usize]
            ));
            if catalog.source == Source::Kurenai {
                let costume = run.kurenai_costume(plan.character);
                ui.label(format!(
                    "{} · {}",
                    catalog.source.heroes()[plan.character as usize],
                    kurenai::OUTFITS[costume as usize]
                ));
            } else {
                ui.label(format!(
                    "Player: {} · story: {}",
                    plan.player_model
                        .as_ref()
                        .map_or(catalog.source.heroes()[plan.character as usize], |id| {
                            catalog.name(id)
                        }),
                    if catalog.source == Source::Tenchu2 && plan.mission < 100 {
                        catalog.source.heroes()[plan.mission / 11]
                    } else {
                        catalog.source.heroes()[plan.character as usize]
                    }
                ));
            }
            let health = plan.health.map_or("Original".into(), |hp| hp.to_string());
            if catalog.source == Source::Kurenai {
                ui.label(format!("Maximum HP {health}"));
            } else {
                ui.label(format!("Maximum HP: {health} · detection: {}%", plan.sight));
            }
            ui.separator();
            if catalog.source.darkness() && plan.mission == 4 && plan.character == 2 {
                ui.label("Scattered supplies (the grapple stays equipped)");
            } else {
                ui.label("Starting equipment");
            }
            starting_items(ui, catalog.source, &plan.inventory);
            if catalog.source == Source::Kurenai {
                let partner = 1 - plan.character;
                let costume = run.kurenai_costume(partner);
                ui.collapsing(
                    format!(
                        "Co-op partner · {} · {}",
                        catalog.source.heroes()[partner as usize],
                        kurenai::OUTFITS[costume as usize]
                    ),
                    |ui| {
                        starting_items(
                            ui,
                            catalog.source,
                            &run.starting_items(catalog.source, plan.mission, partner),
                        );
                    },
                );
            }
            ui.separator();
            let count = run.document.enemies(catalog).len();
            if catalog.source == Source::Kurenai {
                if run.document.rules.enemies == Enemies::Original {
                    ui.label("Original patrol profiles");
                } else {
                    ui.label(format!(
                        "{count} patrol profiles allowed before mission and difficulty restrictions"
                    ));
                }
                ui.label("Scripted roles and objectives protected");
            } else {
                ui.label(format!(
                    "{count} enemy models eligible · {}",
                    if run.document.rules.protect_story {
                        "Story objectives protected"
                    } else {
                        "Story actors may change"
                    }
                ));
            }
            ui.weak("Exact enemies and pickups are rolled from the mission's authored slots when it loads. Retrying retains them.");
        }
        Err(error) => {
            ui.colored_label(Color32::YELLOW, error);
        }
    }
}
