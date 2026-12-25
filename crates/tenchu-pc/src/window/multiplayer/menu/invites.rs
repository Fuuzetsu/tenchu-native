use super::*;

impl Multiplayer {
    pub(super) fn connect_panel(
        &mut self,
        ui: &mut egui::Ui,
        clipboard: &mut impl FnMut() -> Option<String>,
    ) -> Option<Event> {
        let mut event = None;
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.separator();
        ui.heading("Join a friend");
        let input = ui.add(
            egui::TextEdit::singleline(&mut self.invite)
                .hint_text("Paste the host’s invite code")
                .char_limit(128)
                .desired_width(f32::INFINITY),
        );
        if input.changed() {
            self.error = None;
        }
        let enter = input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    !self.invite.trim().is_empty(),
                    egui::Button::new("Join by code"),
                )
                .clicked()
                || enter
            {
                event = Some(Event::Connect(Connection::Invite));
            }
            if cfg!(not(any(target_os = "android", target_arch = "wasm32")))
                && ui.button("Paste & join").clicked()
            {
                if let Some(code) = clipboard().filter(|s| Invite::parse(s).is_ok()) {
                    self.invite = code;
                    event = Some(Event::Connect(Connection::Invite));
                } else {
                    self.error = Some("Copy a valid invite code first.".into());
                }
            }
        });
        if let Ok(invite) = Invite::parse(&self.invite) {
            ui.weak(format!("Host · {}", invite.address));
        }
        #[cfg(target_arch = "wasm32")]
        ui.weak("Host from desktop or Android. HTTPS pages need a secure wss:// relay.");
        ui.separator();
        #[cfg(not(target_arch = "wasm32"))]
        ui.heading("Host a game");
        if self.title == Title::Darkness {
            rfd_arena(ui, &mut self.configuration, true);
            if self.configuration.rfd_arena.is_none() && self.configuration.rfd_waves.is_none() {
                if let Some(draft) = &self.wave_draft
                    && ui
                        .button(format!("Use custom waves · {}", draft.name))
                        .clicked()
                {
                    waves::select(&mut self.configuration, draft);
                }
                ui.weak("Create or import a wave mission in F6 → Custom waves.");
            }
        }
        ui.horizontal_wrapped(|ui| {
            if self.title == Title::Darkness {
                return;
            }
            if self.title != Title::Gaisen {
                ui.label("Two-player room");
                return;
            }
            ui.label("Room capacity");
            ui.add(
                egui::DragValue::new(&mut self.configuration.players)
                    .range(2..=crate::netplay::protocol::PLAYER_LIMIT),
            );
        });
        #[cfg(not(target_arch = "wasm32"))]
        {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Host online").clicked() {
                    event = Some(Event::Connect(Connection::Host { online: true }));
                }
                if ui.button("Host on LAN").clicked() {
                    event = Some(Event::Connect(Connection::Host { online: false }));
                }
            });
            ui.label("Online requests temporary TCP forwarding via UPnP and may contact a public STUN service to find your IP. LAN skips both.");
            ui.weak("Share codes privately. They include your IP and room key. Direct play uses unencrypted WebSockets.");
            ui.collapsing("Host network and port", |ui| {
                egui::ComboBox::from_id_salt("host-interface")
                    .selected_text(
                        self.host_ip
                            .map_or_else(|| "Automatic".into(), |ip| ip.to_string()),
                    )
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.host_ip, None, "Automatic");
                        for ip in direct::addresses() {
                            ui.selectable_value(&mut self.host_ip, Some(ip), ip.to_string());
                        }
                    });
                ui.horizontal(|ui| {
                    ui.label("TCP port");
                    ui.add(egui::DragValue::new(&mut self.port).range(1024..=65535));
                });
                ui.weak("For a virtual LAN, pick your VPN address and choose Host on LAN.");
            });
        }
        let relay = |ui: &mut egui::Ui| {
            ui.label("Relay address");
            ui.text_edit_singleline(&mut self.url);
            ui.label("Room code");
            ui.text_edit_singleline(&mut self.room);
            ui.horizontal_wrapped(|ui| {
                if ui.button("Create lobby").clicked() {
                    event = Some(Event::Connect(Connection::RelayCreate));
                }
                if ui.button("Join lobby").clicked() {
                    event = Some(Event::Connect(Connection::RelayJoin));
                }
            });
        };
        egui::CollapsingHeader::new("Use a separate relay")
            .default_open(cfg!(target_arch = "wasm32"))
            .show(ui, relay);
        event
    }

    pub(super) fn room_header(&self, ui: &mut egui::Ui) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(host) = &self.host {
            use direct::Access;
            ui.strong("Hosting · leaving closes the room for everyone");
            if self
                .client
                .as_ref()
                .is_some_and(|c| c.lobby.as_ref().is_some_and(|l| l.phase == Phase::Lobby))
            {
                let local = host.local;
                let lan = |ui: &mut egui::Ui| share(ui, "LAN invite", local);
                match &host.access {
                    Access::Lan => lan(ui),
                    Access::Public => {
                        ui.label("Public address · allow incoming TCP through your firewall.");
                        share(ui, "Internet invite", local);
                    }
                    Access::Checking => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Checking router and public address…");
                        });
                        ui.collapsing("Friends on the same network", lan);
                    }
                    Access::Mapped(ip) => {
                        ui.label(format!(
                            "Router confirmed TCP port {}. Allow the game through your firewall.",
                            local.address.port()
                        ));
                        share(ui, "Internet invite", external(local, *ip));
                        ui.collapsing("Friends on the same network", lan);
                    }
                    Access::Manual(ip, reason) => {
                        ui.colored_label(
                            egui::Color32::YELLOW,
                            format!("{reason}. LAN play is available."),
                        );
                        ui.label(format!("For internet play, forward TCP {} to {}. With carrier NAT, use a virtual LAN or separate relay.", local.address.port(), local.address.ip()));
                        lan(ui);
                        if let Some(ip) = ip {
                            ui.collapsing("Internet invite for manual forwarding", |ui| {
                                ui.weak("Incoming connections have not been verified.");
                                share(ui, "Internet invite", external(local, *ip));
                            });
                        }
                    }
                }
                ui.weak("Only share with friends. Everyone needs the same build.");
            }
            return;
        }
        if self.direct_since.is_some() {
            ui.strong("Direct room · the host must stay connected");
        } else {
            ui.label(format!("Room: {}", self.room));
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn external(mut invite: Invite, ip: std::net::Ipv4Addr) -> Invite {
    invite.address.set_ip(ip);
    invite
}

#[cfg(not(target_arch = "wasm32"))]
fn share(ui: &mut egui::Ui, label: &str, invite: Invite) {
    let code = invite.code();
    ui.push_id(label, |ui| {
        ui.label(label);
        ui.add(egui::Label::new(egui::RichText::new(&code).monospace().strong()).selectable(true));
        let id = ui.id().with(&code);
        let now = ui.input(|i| i.time);
        let copied = ui
            .data(|d| d.get_temp::<f64>(id))
            .is_some_and(|t| now - t < 2.0);
        if ui
            .button(if copied { "Copied!" } else { "Copy code" })
            .clicked()
        {
            ui.ctx().copy_text(code.clone());
            ui.data_mut(|d| d.insert_temp(id, now));
        }
        let qr_panel = ui.collapsing("Show QR code", |ui| {
            let qr = ui.data_mut(|d| {
                d.get_temp_mut_or_insert_with(id.with("qr"), || {
                    std::sync::Arc::new(
                        qrcode::QrCode::new(&code).expect("fixed-size invite fits a QR code"),
                    )
                })
                .clone()
            });
            let scale = ui.ctx().pixels_per_point();
            let width = (qr.width() + 8) as f32;
            let step = (ui.available_width().min(216.0) * scale / width)
                .floor()
                .max(1.0)
                / scale;
            let (area, _) =
                ui.allocate_exact_size(egui::Vec2::splat(step * width), egui::Sense::hover());
            ui.painter().rect_filled(area, 0.0, egui::Color32::WHITE);
            for y in 0..qr.width() {
                for x in 0..qr.width() {
                    if qr[(x, y)] == qrcode::Color::Dark {
                        let min = area.min + egui::vec2((x + 4) as f32, (y + 4) as f32) * step;
                        ui.painter().rect_filled(
                            egui::Rect::from_min_size(min, egui::Vec2::splat(step)),
                            0.0,
                            egui::Color32::BLACK,
                        );
                    }
                }
            }
            ui.weak("Scan with a phone camera, then paste the text into Join a friend.");
        });
        if qr_panel.header_response.clicked()
            && let Some(body) = qr_panel.body_response
        {
            body.scroll_to_me(Some(egui::Align::Center));
        }
    });
}
