use super::*;
use crate::netplay::protocol::Phase;

impl Multiplayer {
    pub fn show(&mut self, context: &egui::Context) -> Option<Event> {
        if !self.open {
            return None;
        }
        let mut event = None;
        let mut open = true;
        egui::Window::new("Network co-op").id(egui::Id::new("network-coop"))
            .open(&mut open).collapsible(false).resizable(true).default_width(480.0)
            .vscroll(true).show(context, |ui| {
                ui.label("Tenchu 1 · one player per device");
                ui.horizontal(|ui| {
                    ui.label("Your name");
                    ui.text_edit_singleline(&mut self.name);
                    if ui.button("Save name").clicked() { event = Some(Event::Name); }
                });
                if let Some(client) = &self.client {
                    ui.label(format!("Room: {}", self.room));
                    if let Some(lobby) = &client.lobby {
                        ui.label(format!("{} / {} players · {:?}", lobby.members.len(), lobby.capacity, lobby.phase));
                        egui::Grid::new("network-roster").striped(true).show(ui, |ui| {
                            ui.strong("Player"); ui.strong("Status"); ui.strong("Latency"); ui.end_row();
                            for member in &lobby.members {
                                ui.label(format!("{}{}", member.name, if Some(member.id) == client.id { " (you)" } else { "" }));
                                let slot = lobby.roster.iter().position(|&id| id == member.id);
                                let rollback = client.rollback.as_ref();
                                let disconnected = rollback.zip(slot).is_some_and(|(r, slot)| r.disconnected.contains(&(slot as u16)));
                                let interrupted = rollback.zip(slot).is_some_and(|(r, slot)| r.interrupted.contains(&(slot as u16)));
                                ui.label(if disconnected { "Disconnected" } else if interrupted { "Connection interrupted…" } else { match lobby.phase {
                                    Phase::Lobby => "In lobby", Phase::Loading if member.ready => "Loaded", Phase::Loading => "Loading…",
                                    Phase::Playing if rollback.is_some_and(|r| r.session.current_state() == ggrs::SessionState::Running) => "Playing",
                                    Phase::Playing => "Synchronizing…",
                                }});
                                let peer_ping = rollback.zip(slot).filter(|(r, slot)| r.local != *slot)
                                    .and_then(|(r, slot)| r.session.network_stats(slot).ok()).map(|s| s.ping);
                                ui.label(if disconnected { "—".into() } else if let Some(ms) = peer_ping {
                                    format!("{ms} ms peer")
                                } else { member.ping_ms.map_or_else(|| "Measuring…".into(), |ms| format!("{ms} ms relay")) });
                                ui.end_row();
                            }
                            for (slot, id) in lobby.roster.iter().enumerate() {
                                if !lobby.members.iter().any(|m| m.id == *id) {
                                    ui.label(client.names.get(slot).map_or("Ninja", String::as_str));
                                    ui.label("Left room"); ui.label("—"); ui.end_row();
                                }
                            }
                        });
                        if let Some(notice) = &lobby.notice { ui.colored_label(egui::Color32::YELLOW, notice); }
                        ui.separator();
                        match lobby.phase {
                            Phase::Lobby => {
                                let before = self.configuration;
                                mission(ui, &mut self.configuration);
                                if before != self.configuration { event = Some(Event::Configure); }
                                ui.horizontal(|ui| {
                                    if ui.button("Start mission for everyone").clicked() { event = Some(Event::Start); }
                                    if ui.button("Use my gameplay settings").clicked() { event = Some(Event::Settings); }
                                });
                                ui.weak("Any player can choose a mission or start. Everyone loads and verifies the same rules before play.");
                            }
                            Phase::Loading => {
                                ui.label(format!("Loading mission {} · {} / {} ready", lobby.configuration.options.mission, client.waiting.1, client.waiting.0));
                                ui.weak("Waiting for every device to load and verify mission content.");
                                if ui.button("Cancel loading for everyone").clicked() { event = Some(Event::Lobby); }
                            }
                            Phase::Playing => {
                                if let Some(r) = &client.rollback {
                                    match r.outcome() {
                                        tenchu_core::game::events::Outcome::Complete => { ui.heading("Mission complete"); }
                                        tenchu_core::game::events::Outcome::GameOver => { ui.heading("The team has fallen"); }
                                        _ => { ui.label(format!("Mission {} · the mission continues with this panel open", lobby.configuration.options.mission)); }
                                    }
                                    ui.label(format!("{} rollbacks · {} prediction stalls · {} tick prediction window", r.metrics.rollbacks, r.metrics.prediction_stalls, lobby.configuration.prediction));
                                }
                                ui.horizontal_wrapped(|ui| {
                                    if ui.button("Retry mission together").clicked() { event = Some(Event::Retry); }
                                    if ui.add_enabled(lobby.configuration.options.mission < 10, egui::Button::new("Next stage together")).clicked() { event = Some(Event::Next); }
                                    if ui.button("Return everyone to lobby").clicked() { event = Some(Event::Lobby); }
                                });
                                ui.collapsing("Shared mission rules", |ui| { ui.add_enabled_ui(false, |ui| { let mut c = lobby.configuration; mission(ui, &mut c); }); });
                            }
                        }
                    } else { ui.label("Connecting to relay…"); }
                    ui.separator();
                    ui.label("Room log and chat");
                    egui::ScrollArea::vertical().id_salt("room-chat-history").max_height(130.0).stick_to_bottom(true).show(ui, |ui| {
                        for entry in &client.history {
                            if let Some(name) = &entry.name { ui.label(format!("{name}: {}", entry.text)); }
                            else { ui.weak(&entry.text); }
                        }
                    });
                    ui.horizontal(|ui| {
                        let input = ui.add(egui::TextEdit::singleline(&mut self.chat).hint_text("Message the room (240 characters)").char_limit(240));
                        if self.chat_focus { input.request_focus(); self.chat_focus = false; }
                        if (input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) || ui.button("Send").clicked()) && !self.chat.trim().is_empty() { event = Some(Event::Chat); }
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Close panel").clicked() { event = Some(Event::Close); }
                        if ui.button("Leave room").clicked() { event = Some(Event::Leave); }
                    });
                } else {
                    ui.label("Join from the main menu or a mission; stay together between stages.");
                    ui.label("Relay address"); ui.text_edit_singleline(&mut self.url);
                    ui.label("Room code"); ui.text_edit_singleline(&mut self.room);
                    ui.horizontal(|ui| {
                        ui.label("Room capacity");
                        ui.add(egui::DragValue::new(&mut self.configuration.players).range(2..=crate::netplay::protocol::PLAYER_LIMIT));
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Create lobby").clicked() { event = Some(Event::Create); }
                        if ui.button("Join lobby").clicked() { event = Some(Event::Join); }
                    });
                    ui.weak("Capacity is a maximum. Start with whoever is present; additional players can join between missions.");
                }
                if let Some(error) = &self.error { ui.colored_label(egui::Color32::LIGHT_RED, error); }
            });
        if !open {
            event = Some(Event::Close);
        }
        event
    }
}

fn mission(ui: &mut egui::Ui, configuration: &mut Configuration) {
    let c = configuration;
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
    ui.collapsing("Co-op rules / friendly fire", |ui| {
        ui.checkbox(&mut c.coop.melee, "Teammate melee damage and weapon contact");
        ui.checkbox(&mut c.coop.projectiles, "Teammate projectile damage (shuriken, darts)");
        ui.checkbox(&mut c.coop.explosives, "Teammate explosives and fire damage");
        ui.checkbox(&mut c.coop.effects, "Teammate caltrops, smoke and sleeping gas");
        ui.checkbox(&mut c.coop.self_damage, "Self damage from your own items");
        ui.checkbox(&mut c.coop.player_collision, "Players collide with each other");
        ui.weak("One death does not end the mission. Retry or start the next stage to restore the whole team.");
    });
    ui.collapsing("Gameplay rules (shared)", |ui| {
        let s = &mut c.simulation;
        ui.checkbox(&mut s.keep_enemies_active, "Keep all enemies active");
        ui.horizontal(|ui| { ui.label("Enemy sight %"); ui.add(egui::DragValue::new(&mut s.sight_percent).range(0..=400)); });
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
    ui.collapsing("Session timing", |ui| {
        ui.horizontal(|ui| {
            ui.label("Seed");
            ui.add(egui::DragValue::new(&mut c.seed));
        });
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
