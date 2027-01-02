mod invites;
use super::*;
use crate::netplay::protocol::Phase;
use tenchu_core::game::arena::{Mode, Summary, TagRule, Winner};

impl Multiplayer {
    pub fn show(
        &mut self,
        context: &egui::Context,
        mut clipboard: impl FnMut() -> Option<String>,
    ) -> Option<Event> {
        if !self.open {
            return None;
        }
        let mut event = None;
        let mut open = true;
        let available = context.screen_rect();
        let max_height = if self.client.is_some() {
            720.0
        } else if available.width() < 500.0 || cfg!(target_os = "android") {
            460.0
        } else {
            390.0
        };
        let can_hide =
            self.title == Title::Gaisen || self.client.as_ref().is_none_or(Client::running);
        let mut window = crate::settings::surface::window(
            context,
            "Network multiplayer",
            "network-multiplayer",
            [640., max_height],
        )
        .vscroll(true);
        if can_hide {
            window = window.open(&mut open);
        }
        window.show(context, |ui| {
                ui.label(format!("{} · one player per device", self.title.name()));
                ui.horizontal(|ui| {
                    ui.label("Your name");
                    ui.add(egui::TextEdit::singleline(&mut self.name).desired_width((ui.available_width()-92.0).clamp(62.0,230.0)));
                    if ui.button("Save name").clicked() { event = Some(Event::Name); }
                });
                if let Some(error) = &self.error { ui.colored_label(egui::Color32::LIGHT_RED, error); }
                if let Some(client) = &self.client {
                    self.room_header(ui);
                    if let Some(lobby) = &client.lobby {
                        ui.label(format!("{} / {} players · {:?}", lobby.members.len(), lobby.capacity, lobby.phase));
                        egui::Grid::new("network-roster").striped(true).show(ui, |ui| {
                            ui.strong("Player"); ui.strong(if self.title == Title::Gaisen { "Team" } else { "Pad" }); ui.strong("Status"); ui.strong("Latency"); ui.end_row();
                            for member in &lobby.members {
                                ui.label(format!("{}{}", member.name, if Some(member.id) == client.id { " (you)" } else { "" }));
                                if self.title != Title::Gaisen { ui.label((member.id+1).to_string()); } else if lobby.configuration.arena.mode.teams() {
                                    if lobby.phase == Phase::Lobby && Some(member.id) == client.id {
                                        ui.horizontal(|ui| {
                                            if ui.selectable_label(member.team == 0,"Red").clicked() { event = Some(Event::Team(0)); }
                                            if ui.selectable_label(member.team == 1,"Blue").clicked() { event = Some(Event::Team(1)); }
                                        });
                                    } else { ui.label(if member.team == 0 { "Red" } else { "Blue" }); }
                                } else { ui.label("—"); }
                                let slot = lobby.roster.iter().position(|&id| id == member.id);
                                let rollback = client.rollback.as_ref();
                                let disconnected = rollback.zip(slot).is_some_and(|(r, slot)| r.disconnected.contains(&(slot as u16)));
                                let interrupted = rollback.zip(slot).is_some_and(|(r, slot)| r.interrupted.contains(&(slot as u16)));
                                ui.label(if disconnected { "Disconnected" } else if interrupted { "Connection interrupted…" } else { match lobby.phase {
                                    Phase::Lobby => "In lobby", Phase::Loading if member.ready => "Loaded", Phase::Loading => "Loading…",
                                    Phase::Playing if client.running() => "Playing",
                                    Phase::Playing => "Synchronizing…",
                                }});
                                let peer_ping = rollback.zip(slot).filter(|(r, slot)| r.local != *slot)
                                    .and_then(|(r, slot)| r.session.network_stats(slot).ok()).map(|s| s.ping);
                                ui.label(if disconnected { "—".into() } else if let Some(ms) = peer_ping {
                                    format!("{ms} ms peer")
                                } else { member.ping_ms.map_or_else(|| "Measuring…".into(), |ms| format!("{ms} ms to room")) });
                                ui.end_row();
                            }
                            for (slot, id) in lobby.roster.iter().enumerate() {
                                if !lobby.members.iter().any(|m| m.id == *id) {
                                    ui.label(client.names.get(slot).map_or("Ninja", String::as_str));
                                    ui.label("—"); ui.label("Left room"); ui.label("—"); ui.end_row();
                                }
                            }
                        });
                        if let Some(notice) = &lobby.notice { ui.colored_label(egui::Color32::YELLOW, notice); }
                        ui.separator();
                        if self.title != Title::Gaisen {
                            if !self.summary.is_empty() { ui.heading(&self.summary); }
                            if let Some(action) = two_player(ui, self.title, &mut self.configuration, &self.missions, client, lobby) {
                                event = Some(action);
                            }
                        } else { match lobby.phase {
                            Phase::Lobby => {
                                let before = self.configuration.clone();
                                mission(ui, &mut self.configuration);
                                if before != self.configuration { event = Some(Event::Configure); }
                                ui.horizontal(|ui| {
                                    if ui.button("Start mission for everyone").clicked() { event = Some(Event::Start); }
                                    if ui.button("Use my gameplay settings").clicked() { event = Some(Event::Settings); }
                                });
                                ui.weak("Any player can choose a mission or start. Everyone loads and verifies the same rules before play.");
                            }
                            Phase::Loading => {
                                ui.label(format!("Loading {} · {} / {} ready", lobby.configuration.mission_label(), client.waiting.1, client.waiting.0));
                                ui.weak("Waiting for every device to load and verify mission content.");
                                if ui.button("Cancel loading for everyone").clicked() { event = Some(Event::Lobby); }
                            }
                            Phase::Playing => {
                                if let Some(r) = &client.rollback {
                                    match r.outcome() {
                                        tenchu_core::game::events::Outcome::Complete => { ui.heading(self.match_info.as_ref().and_then(|s| s.winner).map_or_else(|| "Mission complete".into(), |winner| winner_label(winner,&client.names))); }
                                        tenchu_core::game::events::Outcome::GameOver => { ui.heading("The team has fallen"); }
                                        _ => { ui.label(format!("{} · the mission continues with this panel open", lobby.configuration.mission_label())); }
                                    }
                                    ui.label(format!("{} rollbacks · {} prediction stalls · {} tick prediction window", r.metrics.rollbacks, r.metrics.prediction_stalls, lobby.configuration.prediction));
                                }
                                if let Some(info) = &self.match_info {
                                    score(ui,info,&client.names);
                                    if info.settings.mode == Mode::CaptureTheFlag && ui.button("Reset flags to bases").on_hover_text("Safety reset: returns both flags, including carried flags, without restarting the round.").clicked() { event = Some(Event::ResetFlags); }
                                    if let Some((local,_)) = client.assignment && !info.players[usize::from(local)].alive {
                                        let player = &info.players[usize::from(local)];
                                        if info.settings.respawn { ui.label(format!("Respawn in {} s",player.respawn_in.div_ceil(30))); }
                                        else { ui.label("Eliminated · wait for the next round"); }
                                        if info.settings.spectate {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label("Watch");
                                                for (slot,p) in info.players.iter().enumerate() {
                                                    if p.alive && p.connected && (!info.settings.mode.teams() || info.teammates(usize::from(local),slot)) && ui.selectable_label(self.spectating == Some(slot),client.names.get(slot).map_or("Ninja",String::as_str)).clicked() { event = Some(Event::Spectate(slot)); }
                                                }
                                            });
                                        }
                                    }
                                }
                                ui.horizontal_wrapped(|ui| {
                                    if ui.button("Retry mission together").clicked() { event = Some(Event::Retry); }
                                    if ui.add_enabled(lobby.configuration.randomizer.is_some() || lobby.configuration.options.mission < 10, egui::Button::new(if lobby.configuration.randomizer.is_some() {"Next roll together"} else {"Next stage together"})).clicked() { event = Some(Event::Next); }
                                    if ui.button("Return everyone to lobby").clicked() { event = Some(Event::Lobby); }
                                });
                                ui.collapsing("Switch mission / mode now", |ui| {
                                    mission(ui,&mut self.configuration);
                                    if ui.button("Switch everyone now").clicked() { event = Some(Event::Start); }
                                    ui.weak("Starts a fresh mission with the current group. Scores and equipment reset.");
                                });
                                ui.collapsing("Shared mission rules", |ui| { ui.add_enabled_ui(false, |ui| { let mut c = lobby.configuration.clone(); mission(ui, &mut c); }); });
                            }
                        }
                        }
                    } else { ui.label(if self.direct_since.is_some() { "Connecting to host…" } else { "Connecting to relay…" }); }
                    ui.separator();
                    ui.label("Room log and chat");
                    egui::ScrollArea::vertical().id_salt("room-chat-history").max_height(130.0).stick_to_bottom(true).show(ui, |ui| {
                        for entry in &client.history {
                            if entry.name.is_some() { ui.label(entry.local_label()); }
                            else { ui.weak(entry.local_label()); }
                        }
                    });
                    ui.horizontal(|ui| {
                        let id = ui.make_persistent_id("room-chat-input");
                        if self.chat_focus { ui.memory_mut(|m| m.request_focus(id)); }
                        let input = ui.add(egui::TextEdit::singleline(&mut self.chat).id(id).hint_text("Message the room (1 KiB UTF-8)"));
                        if self.chat_focus {
                            input.request_focus(); input.scroll_to_me(Some(egui::Align::BOTTOM));
                            #[cfg(target_arch = "wasm32")]
                            crate::web::text::edit(input.id, &self.chat);
                            self.chat_focus = false;
                        }
                        if (input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) || ui.add_enabled(crate::netplay::protocol::valid_chat(self.chat.trim()), egui::Button::new("Send")).clicked()) && crate::netplay::protocol::valid_chat(self.chat.trim()) { event = Some(Event::Chat); }
                    });
                    ui.weak(format!("{} / {} bytes · timestamps use your local timezone", self.chat.len(), crate::netplay::protocol::CHAT_LIMIT));
                    ui.horizontal(|ui| {
                        if can_hide && ui.button("Close panel").clicked() { event = Some(Event::Close); }
                        if ui.button("Leave room").clicked() { event = Some(Event::Leave); }
                    });
                } else {
                    if matches!(self.title,Title::Gaisen | Title::Tenchu2 | Title::Kurenai) {
                        ui.weak("Hosting from an active F7 run shares its seed and roll. End the run first for a standard room.");
                    }
                    if let Some(connect) = self.connect_panel(ui, &mut clipboard) {
                        event = Some(connect);
                    }
                }
            });
        if !open {
            event = Some(Event::Close);
        }
        event
    }
}

fn kurenai_equipment(ui: &mut egui::Ui, configuration: &mut Configuration) {
    use tenchu_assets::kurenai::player::Hero;
    let extra = configuration.options.mission > 18;
    if extra && configuration.options.character == 0 {
        configuration.options.character = 1;
    }
    ui.horizontal_wrapped(|ui| {
        ui.label("Player 1");
        for (value, name) in [(0, "Story"), (1, "Rin"), (2, "Ayame")] {
            if extra && value == 0 {
                continue;
            }
            ui.selectable_value(&mut configuration.options.character, value, name);
        }
    });
    let Ok(mut equipment) = configuration.kurenai_equipment() else {
        return;
    };
    let before = equipment;
    ui.horizontal_wrapped(|ui| {
        for hero in [Hero::Rin, Hero::Ayame] {
            let choice = &mut equipment.outfits[hero as usize];
            let list = crate::settings::menu::kurenai_outfits(hero);
            ui.label(format!("{hero:?}"));
            egui::ComboBox::from_id_salt(("kurenai-outfit", hero as u8))
                .selected_text(list[usize::from(*choice)])
                .show_ui(ui, |ui| {
                    for (id, label) in list.iter().enumerate() {
                        ui.selectable_value(choice, id as u8, *label);
                    }
                });
        }
    });
    if equipment.outfits.contains(&2) {
        ui.weak("Armor reduces damage.");
    }
    if extra {
        ui.weak("Both heroes use the stage’s starting supplies.");
    } else if let Ok(request) = configuration.kurenai_request() {
        kurenai_bags(ui, request.hero, request.episode, &mut equipment.bags);
    }
    if equipment != before {
        configuration.set_kurenai_equipment(equipment);
    }
}

fn kurenai_bags(
    ui: &mut egui::Ui,
    lead: tenchu_assets::kurenai::player::Hero,
    episode: u8,
    bags: &mut [tenchu_kurenai::practice::SupplyBag; 2],
) {
    use crate::randomizer::Source;
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::practice::SUPPLIES;
    if Hero::for_episode(episode) != Some(lead) {
        ui.weak("The other hero uses All Missions scene skips.");
    }
    let heroes = [lead, lead.other()];
    let used = heroes.map(|hero| bags[hero as usize].items().len());
    let names = Source::Kurenai.item_names();
    egui::CollapsingHeader::new(format!(
        "Starting items · P1 {}/7 · P2 {}/7",
        used[0], used[1]
    ))
    .id_salt("kurenai-supplies")
    .show(ui, |ui| {
        ui.weak("Each hero can bring five types of supplies plus a grappling hook. Items stay with the hero when you change the lead.");
        for (i, hero) in heroes.into_iter().enumerate() {
            let bag = &mut bags[hero as usize];
            ui.horizontal_wrapped(|ui| {
                ui.strong(format!("P{} {hero:?} · {}/7", i+1, used[i]));
                ui.add_enabled_ui(used[i] < 7,|ui| {
                    egui::ComboBox::from_id_salt(("kurenai-pack",hero as u8))
                        .selected_text("Add supply")
                        .show_ui(ui, |ui|{
                            for id in SUPPLIES {
                                if bag.can_add(hero,id) && ui.selectable_label(false,names[usize::from(id)]).clicked() {
                                    bag.add(hero,id).unwrap();
                                }
                            }
                        });
                });
            });
            let before = *bag;
            egui::Grid::new(("kurenai-bag",hero as u8)).show(ui,|ui|{
                for (id, n) in before.stacks(){
                    ui.label(names[usize::from(id)]);
                    if ui.button("−").clicked(){bag.remove(id);}
                    ui.monospace(n.to_string());
                    if ui.add_enabled(bag.can_add(hero,id),egui::Button::new("+")).clicked(){
                        bag.add(hero,id).unwrap();
                    }
                    ui.end_row();
                }
            });
        }
        if ui.button("Clear both bags").clicked() {
            *bags = Default::default();
        }
    });
}

fn two_player(
    ui: &mut egui::Ui,
    title: Title,
    configuration: &mut Configuration,
    missions: &[(usize, String)],
    client: &Client,
    lobby: &crate::netplay::protocol::Lobby,
) -> Option<Event> {
    let mut event = None;
    if title == Title::Taizen {
        ui.label("Two PSP screens, one per device. After starting, player one hosts in the PSP lobby and player two joins. Choose versus or co-op in the game.");
    } else if title == Title::Darkness {
        ui.label(if configuration.rfd_arena.as_ref().is_some_and(|a| a.mission.is_some()) {
            "Cooperative story mission. Each device has its own full-screen camera."
        } else if configuration.rfd_arena.is_some() {
            "Free-for-all · last survivor wins. Each device has its own full-screen camera."
        } else {
            "Two players, one full-screen camera per device. Choose a co-op mission here or pick a mode in the game."
        });
    } else {
        ui.label("Co-op · two ninjas share one mission. Each player controls a hero with a separate camera.");
    }
    if let Some(run) = &configuration.randomizer {
        randomizer_summary(ui, run);
    }
    match lobby.phase {
        Phase::Lobby => {
            let before = configuration.clone();
            if title == Title::Darkness {
                rfd_arena(ui, configuration, false);
            }
            if title == Title::Taizen {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Room language");
                    for (i, language) in tenchu_taizen::Language::ALL.iter().enumerate() {
                        ui.selectable_value(&mut configuration.options.mission, i, language.name());
                    }
                });
                ui.weak("Both players need the European disc for languages other than Japanese.");
            }
            if matches!(title, Title::Tenchu2 | Title::Kurenai)
                && configuration.randomizer.is_none()
            {
                use tenchu_core::ai::Difficulty;
                let current = &mut configuration.options.mission;
                egui::ComboBox::from_id_salt("coop-mission")
                    .selected_text(
                        missions
                            .iter()
                            .find(|(id, _)| id == current)
                            .map_or("Choose area", |(_, label)| label.as_str()),
                    )
                    .show_ui(ui, |ui| {
                        for (id, label) in missions {
                            ui.selectable_value(current, *id, label);
                        }
                    });
                let fixed = title == Title::Kurenai && *current >= 33;
                if title == Title::Kurenai {
                    if *current > 18 {
                        configuration.options.layout = 1;
                    } else {
                        ui.horizontal(|ui| {
                            ui.label("Layout");
                            for layout in 1..=3 {
                                ui.selectable_value(
                                    &mut configuration.options.layout,
                                    layout,
                                    layout.to_string(),
                                );
                            }
                        });
                    }
                    kurenai_equipment(ui, configuration);
                }
                if fixed {
                    configuration.options.difficulty = Difficulty::Normal;
                } else {
                    ui.horizontal(|ui| {
                        for (choice, name) in [
                            (Difficulty::Easy, "Easy"),
                            (Difficulty::Normal, "Normal"),
                            (Difficulty::Hard, "Hard"),
                        ] {
                            ui.selectable_value(
                                &mut configuration.options.difficulty,
                                choice,
                                name,
                            );
                        }
                    });
                }
            }
            ui.add(egui::Slider::new(&mut configuration.delay, 0..=12).text("Input delay (ticks)"));
            if *configuration != before {
                event = Some(Event::Configure);
            }
            if ui
                .add_enabled(
                    lobby.members.len() == usize::from(configuration.players),
                    egui::Button::new("Start together"),
                )
                .clicked()
            {
                event = Some(Event::Start);
            }
            ui.weak("All devices need matching builds and their own disc. Your offline game and saves are kept separate.");
        }
        Phase::Loading => {
            ui.label(format!(
                "Verifying game · {} / {} ready",
                client.waiting.1, configuration.players
            ));
            if ui.button("Cancel loading").clicked() {
                event = Some(Event::Lobby);
            }
        }
        Phase::Playing => {
            if let Some((slot, _)) = client.assignment {
                ui.label(format!("You control player {}. F1 opens this room. The game continues with your controller idle while the panel is open.",slot + 1));
            }
            if ui.button("Restart together").clicked() {
                event = Some(Event::Retry);
            }
            if configuration.randomizer.is_some() && ui.button("Next roll together").clicked() {
                event = Some(Event::Next);
            }
            if ui.button("Return everyone to lobby").clicked() {
                event = Some(Event::Lobby);
            }
        }
    }
    event
}

fn randomizer_summary(ui: &mut egui::Ui, run: &crate::randomizer::Run) {
    ui.strong(format!(
        "Shared randomizer · {} · Roll {} · {}",
        run.document.seed,
        u64::from(run.round) + 1,
        run.document.fingerprint()
    ));
    ui.weak("Each player needs the same source discs. Retry keeps the roll.");
    ui.collapsing("Seed and sources", |ui| {
        ui.monospace(run.export());
    });
}

fn mission(ui: &mut egui::Ui, configuration: &mut Configuration) {
    let c = configuration;
    if let Some(run) = &c.randomizer {
        randomizer_summary(ui, run);
    } else {
        mission_options(ui, c);
    }
    shared_rules(ui, c);
}
fn mission_options(ui: &mut egui::Ui, c: &mut Configuration) {
    let old = c.arena.mode;
    egui::ComboBox::from_id_salt("network-mode")
        .selected_text(c.arena.mode.name())
        .show_ui(ui, |ui| {
            for mode in Mode::ALL {
                ui.selectable_value(&mut c.arena.mode, mode, mode.name());
            }
        });
    if c.arena.mode != old {
        c.arena.score_limit = match c.arena.mode {
            Mode::CaptureTheFlag => 3,
            Mode::Tag | Mode::KingOfTheHill | Mode::TeamKingOfTheHill => 90,
            _ => 10,
        };
    }
    ui.label(c.arena.mode.description());
    if c.arena.mode == Mode::Escort {
        c.arena.respawn = true;
        ui.horizontal_wrapped(|ui| {
            ui.label("Route");
            ui.selectable_value(&mut c.arena.escort_route, 0, "Long route");
            ui.selectable_value(&mut c.arena.escort_route, 1, "Alternate approach");
            ui.checkbox(&mut c.arena.escort_reverse, "Reverse route");
        });
        ui.horizontal(|ui| {
            ui.label("Escorting team");
            ui.selectable_value(&mut c.arena.escort_attackers, 0, "Red");
            ui.selectable_value(&mut c.arena.escort_attackers, 1, "Blue");
        });
    }
    if c.arena.mode == Mode::CaptureTheFlag {
        ui.checkbox(&mut c.arena.swap_bases, "Swap red / blue starting sides");
        ui.weak("Connected, dry bases use the same pickup radius. Swap sides for a rematch on asymmetric stages.");
    }
    if c.arena.mode == Mode::Tag {
        ui.horizontal_wrapped(|ui| {
            ui.label("Tag by");
            for rule in [TagRule::Touch, TagRule::Sword, TagRule::AnyDamage] {
                ui.selectable_value(&mut c.arena.tag_rule, rule, rule.name());
            }
        });
    }
    if c.arena.mode != Mode::Coop {
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut c.arena.enemy_names, "Enemy nametags");
            ui.checkbox(&mut c.arena.enemy_health, "Enemy health");
        });
        ui.weak("Enemy labels appear only with a clear view. Teammates remain marked on the map.");
        ui.horizontal_wrapped(|ui| {
            ui.add_enabled(
                c.arena.mode != Mode::Escort,
                egui::Checkbox::new(&mut c.arena.respawn, "Respawns"),
            );
            ui.checkbox(&mut c.arena.spectate, "Spectate after death");
            if c.arena.mode != Mode::Escort {
                ui.label("Score to win");
                ui.add(egui::DragValue::new(&mut c.arena.score_limit).range(1..=999));
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Time limit (seconds, 0 = none)");
            ui.add(egui::DragValue::new(&mut c.arena.time_limit).range(0..=3600));
        });
        if c.arena.respawn {
            ui.horizontal_wrapped(|ui| {
                ui.label("Respawn delay (s)");
                ui.add(egui::DragValue::new(&mut c.arena.respawn_seconds).range(0..=60));
                ui.label("Spawn protection (s)");
                ui.add(egui::DragValue::new(&mut c.arena.protection_seconds).range(0..=10));
            });
        }
        ui.weak("Respawns off: last player/team standing wins. Arena modes replace mission objectives. Flag bases and escort routes use connected, dry terrain. Spawn protection prevents attacks and objective scoring.");
    }
    ui.horizontal_wrapped(|ui| {
        ui.label("Mission");
        egui::ComboBox::from_id_salt("coop-mission")
            .selected_text(if c.options.mission == 0 {
                "Training".into()
            } else {
                c.options.mission.to_string()
            })
            .show_ui(ui, |ui| {
                for mission in 0..=10 {
                    ui.selectable_value(
                        &mut c.options.mission,
                        mission,
                        if mission == 0 {
                            "Training".into()
                        } else {
                            format!("Mission {mission}")
                        },
                    );
                }
            });
        ui.selectable_value(&mut c.options.character, 0, "Rikimaru");
        ui.selectable_value(&mut c.options.character, 1, "Ayame");
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("Difficulty");
        for (difficulty, name) in [
            (tenchu_core::ai::Difficulty::Easy, "Easy"),
            (tenchu_core::ai::Difficulty::Normal, "Normal"),
            (tenchu_core::ai::Difficulty::Hard, "Hard"),
        ] {
            ui.selectable_value(&mut c.options.difficulty, difficulty, name);
        }
        ui.label("Layout (0 = random)");
        ui.add(egui::DragValue::new(&mut c.options.layout).range(0..=3));
    });
}
fn shared_rules(ui: &mut egui::Ui, c: &mut Configuration) {
    ui.collapsing("Friendly fire and collision", |ui| {
        ui.checkbox(&mut c.coop.melee, "Teammate melee damage and weapon contact");
        ui.checkbox(&mut c.coop.projectiles, "Teammate projectile damage (shuriken, darts)");
        ui.checkbox(&mut c.coop.explosives, "Teammate explosives and fire damage");
        ui.checkbox(&mut c.coop.effects, "Teammate caltrops, smoke and sleeping gas");
        ui.checkbox(&mut c.coop.self_damage, "Self damage from your own items");
        ui.weak("Applies to teammates in co-op and team modes. Opponents can damage each other. Tag disables weapon damage.");
        ui.separator();
        ui.checkbox(&mut c.coop.player_collision, "Player body collision (all teams)")
            .on_hover_text("Turn off to let all players pass through one another, including opponents. Weapon damage and objective touches are separate rules.");
        ui.weak("Disable body collision to prevent blocking. Applies to every player in every mode; flag pickups and tag touches still work.");
    });
    ui.collapsing("Gameplay rules (shared)", |ui| {
        let s = &mut c.simulation;
        if c.randomizer.is_none(){
        ui.checkbox(&mut s.keep_enemies_active, "Keep all enemies active");
        ui.horizontal(|ui| { ui.label("Enemy sight %"); ui.add(egui::DragValue::new(&mut s.sight_percent).range(0..=400)); });
        }
        ui.checkbox(&mut s.independent_attacks, "Independent enemy attacks");
        ui.checkbox(&mut s.quick_shuriken_dodge, "Quick shuriken dodge");
        ui.checkbox(&mut s.strict_corpse_sight, "Strict corpse sight");
        ui.checkbox(&mut s.guard_controls, "Guard controls");
        ui.checkbox(&mut s.guard_draw, "Guard draws weapon");
        ui.checkbox(&mut s.unarmed_guard, "Unarmed blocking");
        ui.checkbox(&mut s.walking.enabled, "Analog walking");
        ui.checkbox(&mut s.sheathing.enabled, "Draw / sheathe weapon");
        ui.checkbox(&mut s.bleeding.enabled, "Bleeding and bandaging");
        ui.checkbox(&mut s.multi_target_attacks, "Multi-target melee");
        ui.checkbox(&mut s.full_enemy_melee_damage, "Full enemy melee damage");
        ui.checkbox(&mut s.back_special, "Back special attack");
        ui.checkbox(&mut s.corpse_dragging, "Corpse dragging");
        ui.checkbox(&mut s.attack_assist, "Attack assist");
        ui.checkbox(&mut s.behavior_profiles.enabled, "Enemy behavior profiles");
        ui.weak("Use my gameplay settings also copies bleeding, dismemberment, sheathing, execution, escalation and reinforcement tuning. Character/weapon replacements, imported movesets, debug edits and campaign saves are unavailable in rooms. Graphics, audio and camera preferences stay local.");
        ui.collapsing("Complete rule values", |ui| { if let Ok(text) = serde_json::to_string_pretty(s) { ui.monospace(text); } });
    });
    if c.randomizer.is_none() {
        ui.collapsing("Starting equipment (each player)", |ui| {
            egui::Grid::new("network-equipment")
                .num_columns(4)
                .show(ui, |ui| {
                    for (id, name) in [
                        "Grapple",
                        "Shuriken",
                        "Caltrops",
                        "Medicine",
                        "Grenade",
                        "Smoke bomb",
                        "Mine",
                        "Poisoned food",
                        "Colored rice",
                        "Sleeping gas",
                        "Resurrection",
                        "Disguise",
                        "Protection charm",
                        "Speed scroll",
                        "Decoy",
                        "Darts",
                        "Dog",
                        "Fire breath",
                        "Flute",
                        "Armor",
                    ]
                    .iter()
                    .enumerate()
                    {
                        ui.label(*name);
                        ui.add(egui::DragValue::new(&mut c.inventory[id]).range(0..=255));
                        if id % 2 == 1 {
                            ui.end_row();
                        }
                    }
                });
            ui.weak("255 = unlimited. Equipment is replenished at each stage or retry.");
        });
    }
    ui.collapsing("Session timing", |ui| {
        if c.randomizer.is_none() {
            ui.horizontal(|ui| {
                ui.label("Seed");
                ui.add(egui::DragValue::new(&mut c.seed));
            });
        }
        ui.horizontal(|ui| {
            ui.label("Input delay (ticks)");
            ui.add(egui::DragValue::new(&mut c.delay).range(0..=6));
        });
        ui.horizontal(|ui| {
            ui.label("Prediction window (ticks)");
            ui.add(egui::DragValue::new(&mut c.prediction).range(8..=30));
        });
    });
}

fn winner_label(winner: Winner, names: &[String]) -> String {
    match winner {
        Winner::Player(slot) => format!("{} wins", names.get(slot).map_or("Ninja", String::as_str)),
        Winner::Team(team) => format!("{} team wins", if team == 0 { "Red" } else { "Blue" }),
        Winner::Draw => "Round drawn".into(),
    }
}
fn score(ui: &mut egui::Ui, state: &Summary, names: &[String]) {
    ui.strong(format!(
        "{} · {}:{:02}",
        state.settings.mode.name(),
        state.elapsed / 1800,
        state.elapsed / 30 % 60
    ));
    if let Some(escort) = &state.escort {
        ui.add(
            egui::ProgressBar::new(escort.progress() as f32 / 1000.0)
                .text(format!("Escort · {}%", escort.progress() / 10)),
        );
    } else if state.settings.mode.teams() {
        ui.label(format!(
            "Red {} · Blue {} · target {}",
            state.team_scores[0], state.team_scores[1], state.settings.score_limit
        ));
    }
    egui::Grid::new("network-scoreboard")
        .striped(true)
        .show(ui, |ui| {
            ui.strong("Player");
            ui.strong("Score");
            ui.strong("Kills");
            ui.strong("Deaths");
            ui.end_row();
            for (slot, p) in state.players.iter().enumerate() {
                ui.label(format!(
                    "{}{}",
                    names.get(slot).map_or("Ninja", String::as_str),
                    if !p.connected {
                        " (left)"
                    } else if !p.alive {
                        " (dead)"
                    } else {
                        ""
                    }
                ));
                ui.label(p.score.to_string());
                ui.label(p.kills.to_string());
                ui.label(p.deaths.to_string());
                ui.end_row();
            }
        });
}

fn rfd_arena(ui: &mut egui::Ui, configuration: &mut Configuration, creating: bool) {
    use tenchu_assets::darkness::{
        arena::{Arena, FIGHTERS, MAX_PLAYERS},
        campaign::{Hero, Mission, stage_name},
    };
    if creating {
        let previous = configuration
            .rfd_arena
            .as_ref()
            .map_or(0, |a| if a.mission.is_some() { 2 } else { 1 });
        let mut mode = previous;
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut mode, 0, "Two-player Co-op / Versus");
            ui.selectable_value(&mut mode, 1, "Versus arena");
            ui.selectable_value(&mut mode, 2, "Story co-op");
        });
        if mode != previous {
            configuration.rfd_waves = None;
            configuration.options.mission = Options::default().mission;
            configuration.rfd_arena = (mode != 0).then(|| Arena {
                mission: (mode == 2).then(Mission::default),
                ..Default::default()
            });
            configuration.players = if mode == 0 { 2 } else { MAX_PLAYERS as u16 };
        }
    }
    if let Some(mission) = &configuration.rfd_waves {
        waves::summary(ui, mission);
        if creating && ui.button("Use regular co-op").clicked() {
            configuration.rfd_waves = None;
            configuration.options.mission = Options::default().mission;
        }
        return;
    }
    let Some(arena) = &mut configuration.rfd_arena else {
        use tenchu_assets::darkness::campaign::{MULTIPLAYER_STAGES, multiplayer_goal};
        let mission = &mut configuration.options.mission;
        let original = Options::default().mission;
        let label = |id| {
            MULTIPLAYER_STAGES[0]
                .iter()
                .enumerate()
                .find(|&(_, &stage)| usize::from(stage) == id)
                .map_or_else(
                    || "Original mode select".to_owned(),
                    |(row, &stage)| format!("Co-op {} · {}", row + 1, multiplayer_goal(stage)),
                )
        };
        egui::ComboBox::from_label("Start at")
            .selected_text(label(*mission))
            .show_ui(ui, |ui| {
                ui.selectable_value(mission, original, label(original));
                for id in MULTIPLAYER_STAGES[0].map(usize::from) {
                    ui.selectable_value(mission, id, label(id));
                }
            });
        if *mission != original {
            ui.weak(
                "Choose your characters, then confirm or change the highlighted mission together.",
            );
        }
        return;
    };
    if creating {
        ui.add(
            egui::Slider::new(&mut configuration.players, 2..=MAX_PLAYERS as u16)
                .text("Room capacity"),
        );
        let defaults = Arena::default();
        let count = usize::from(configuration.players);
        while arena.fighters.len() < count {
            arena.fighters.push(defaults.fighters[arena.fighters.len()]);
        }
        arena.fighters.truncate(count);
    }
    if let Some(mission) = &mut arena.mission {
        ui.horizontal_wrapped(|ui| {
            ui.label("Story hero / Player 1");
            for hero in Hero::ALL {
                ui.selectable_value(&mut mission.hero, hero, hero.name());
            }
        });
        if !mission.hero.story().contains(&mission.stage) {
            mission.stage = mission.hero.story()[0];
        }
        arena.fighters[0] = mission.hero as u8;
        egui::ComboBox::from_id_salt("rfd-story-stage")
            .selected_text(stage_name(mission.stage))
            .show_ui(ui, |ui| {
                for &stage in mission.hero.story() {
                    ui.selectable_value(&mut mission.stage, stage, stage_name(stage));
                }
            });
        ui.add(egui::Slider::new(&mut mission.layout, 0..=2).text("Enemy layout"));
        ui.horizontal(|ui| {
            for (value, name) in [(0, "Easy"), (1, "Normal"), (2, "Hard")] {
                ui.selectable_value(&mut mission.difficulty, value, name);
            }
        });
        ui.weak("Any player can use keys and trigger passages. The party regroups at shared transitions. Player 1 leads the mission and their defeat ends the attempt. Offline campaign progress is kept separate.");
    } else {
        ui.label("Village versus arena");
        ui.weak("Elimination round. Restart together after the last survivor wins.");
    }
    ui.collapsing("Fighters", |ui| {
        for (slot, fighter) in arena.fighters.iter_mut().enumerate() {
            ui.add_enabled_ui(slot != 0 || arena.mission.is_none(), |ui| {
                egui::ComboBox::from_id_salt(("rfd-arena-fighter", slot))
                    .selected_text(format!(
                        "Player {} · {}",
                        slot + 1,
                        tenchu_assets::darkness::arena::fighter((*fighter).into())
                            .map_or("Unknown", |f| f.name)
                    ))
                    .show_ui(ui, |ui| {
                        for f in FIGHTERS {
                            ui.selectable_value(fighter, f.id, f.name);
                        }
                    });
            });
        }
    });
    ui.weak("Everyone must join before starting.");
}
