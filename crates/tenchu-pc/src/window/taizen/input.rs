use super::*;
use crate::settings::{menu::Item, overlay::Edit};
use winit::event::MouseButton;

impl Session {
    fn switch_title(&mut self, input: Input) -> bool {
        let left = input.buttons & 0x80 != 0 || input.x < 64;
        let right = input.buttons & 0x20 != 0 || input.x >= 192;
        let held = std::mem::replace(&mut self.held_title_direction, left || right);
        if !held && left != right && self.title() {
            self.destination = Some(Destination::Taizen.adjacent(right));
            return true;
        }
        false
    }

    pub(super) fn game_key(&mut self, key: KeyCode, down: bool, repeat: bool) {
        use tenchu_kurenai::input::{CIRCLE, CROSS, START};
        if repeat
            || !self.controls.key(key, down)
            || !matches!(key, KeyCode::Enter | KeyCode::Backspace)
        {
            return;
        }
        // Resolve the shortcut once. Holding Enter through the title transition
        // must not generate a second press in the following menu.
        let game = self
            .room
            .as_ref()
            .map_or(&self.game, |room| &room.games[room.slot]);
        let swap = game.menu_controls() && self.settings.taizen.cross_confirm;
        self.controls.tap_button(
            if key == KeyCode::Enter && (game.at_title() || self.media.frame().is_some()) {
                START
            } else if (key == KeyCode::Enter) ^ swap {
                CIRCLE
            } else {
                CROSS
            },
        );
    }
}

impl Application {
    pub(super) fn rate(&self) -> u32 {
        let s = &self.session;
        if s.peer.is_some() {
            100
        } else if s.game.in_scene() || s.media.frame().is_some() {
            u32::from(s.settings.cutscene_speed) * 100
        } else if s.game.menu_controls() {
            100
        } else {
            u32::from(s.debug.speed)
        }
    }

    pub(super) fn advance(&mut self) -> Result<()> {
        let now = Instant::now();
        let s = &mut self.session;
        let elapsed = now.duration_since(s.last);
        s.last = now;
        let dt = elapsed.as_secs_f32();
        if dt > 0. {
            s.fps += (dt.recip() - s.fps) * (dt * 4.).min(1.);
        }
        s.cpu = CpuFrame {
            gameplay: s.game.playing(),
            interval: dt * 1000.,
            ..Default::default()
        };
        s.mission_music.poll();
        if let Some(result) = s.report_save.poll() {
            match result {
                Ok(Some(path)) => s.notify(format!("Saved {path}")),
                Err(e) => s.notify(e),
                _ => {}
            }
            s.controls.clear();
        }
        #[cfg(target_os = "android")]
        s.poll_file();
        s.controls.poll(self.focused);
        if s.multiplayer.active() {
            let ready = self.next <= now;
            let mut input = if !ready || !self.focused || s.multiplayer.open {
                Input::default()
            } else {
                self.inputs()[0]
            };
            let s = &mut self.session;
            if input.buttons & 4 != 0 {
                s.multiplayer.open = true;
                s.controls.clear();
                input = Input::default();
            }
            if let Err(e) = s.advance_room(input, ready) {
                s.room_action(super::super::multiplayer::Event::Leave);
                s.multiplayer.error = Some(e);
            }
            if ready {
                self.next = (self.next + PERIOD).max(now);
            }
            return Ok(());
        }
        let tools = s.tools_open();
        if tools && self.focused {
            let buttons = s.controls.kurenai_pads()[0].unwrap_or_default().buttons;
            let pressed = buttons & !s.held_menu;
            s.held_menu = buttons;
            if let Some(v) = self.view.as_mut()
                && pressed != 0
            {
                s.controller(pressed, &mut v.input.egui_input_mut().events);
            }
        }
        if !tools && self.focused {
            s.move_camera(dt);
        }
        if (!self.focused && s.settings.pause_on_defocus)
            || (tools && (s.settings.pause_in_menu || s.modal() || s.report_save.active()))
        {
            s.media.silence_weather();
            self.next = now + PERIOD;
            return Ok(());
        }
        if s.rewind.preview {
            s.preview(elapsed);
            self.next = now + PERIOD;
            return Ok(());
        }
        for _ in 0..8 {
            if self.next > now {
                break;
            }
            let rate = self.rate();
            if rate != 0 {
                self.next += PERIOD * 100 / rate;
            }
            let [mut input, second] = if tools || !self.focused {
                [Input::default(); 2]
            } else {
                self.inputs()
            };
            let s = &mut self.session;
            if input.buttons & 4 != 0 {
                if s.held_menu & tenchu_kurenai::input::R3 == 0 {
                    s.toggle_settings();
                    s.held_menu = tenchu_kurenai::input::R3;
                }
                self.next = now + PERIOD;
                break;
            }
            if s.switch_title(input) {
                break;
            }
            if !tools {
                s.held_menu = 0;
            }
            if s.paused && !std::mem::take(&mut s.step) {
                s.media.silence_weather();
                self.next = now + PERIOD;
                break;
            }
            if s.debug.camera.is_some() {
                input = Input::default();
            }
            let start = Instant::now();
            s.recent.push(
                u64::from(s.practice_mission.unwrap_or(255)),
                u64::from(s.game.frame()),
                input,
            );
            s.game.set_practice(s.live_rules());
            let was_playing = s.game.playing();
            s.media.advance(
                &mut s.game,
                input,
                &s.settings,
                &s.mission_music,
                rate == 100,
            )?;
            s.loadout();
            if was_playing && !s.game.playing() {
                s.reset_mission_tools();
            }
            if (!s.settings.taizen.imported.is_empty() || !s.settings.taizen.style.is_empty())
                && s.game
                    .player_character()
                    .is_some_and(|id| Some(id) != s.fitted)
                && let Err(e) = s.apply_character()
            {
                s.panel.open = true;
                s.notify(e);
                break;
            }
            if let Some(peer) = &mut s.peer {
                peer.tick(second)?;
                peer.take_movie();
                s.partner_world.tick(peer, &s.settings.graphics);
                if peer.save_request().is_some() {
                    peer.select_save(None);
                }
            }
            if s.media.frame().is_none() {
                s.world.tick(&s.game, &s.settings.graphics);
                s.feedback(rate == 100);
            }
            s.update = true;
            s.persist()?;
            s.cpu.simulation += start.elapsed().as_secs_f32() * 1000.;
            s.record();
            if s.paused || s.game.save_request().is_some() {
                s.controls.clear();
                self.next = now + PERIOD;
                break;
            }
            if rate == 0 && now.elapsed() >= Duration::from_millis(12) {
                break;
            }
        }
        if self.next < now {
            self.next = if self.rate() == 0 {
                now
            } else {
                now + PERIOD * 100 / self.rate()
            };
        }
        Ok(())
    }

    pub(super) fn event(&mut self, event: WindowEvent) {
        let s = &mut self.session;
        let view = self.view.as_mut().unwrap();
        match event {
            WindowEvent::ModifiersChanged(m) => s.ctrl = m.state().control_key(),
            WindowEvent::MouseInput {
                button: MouseButton::Right,
                state,
                ..
            } => s.debug.looking = state == ElementState::Pressed && !s.tools_open(),
            WindowEvent::CursorMoved { position, .. } => {
                let previous = s.practice.cursor.replace(position);
                if let Some(last) = previous
                    && s.debug.looking
                    && !s.tools_open()
                    && let Some(camera) = &mut s.debug.camera
                {
                    let scale = f64::from(s.settings.navigation.mouse_sensitivity) / 100.;
                    camera.mouse_look(
                        (position.x - last.x) * scale,
                        (position.y - last.y) * scale,
                        &s.settings.navigation,
                    );
                    s.update = true;
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(key) = event.physical_key else {
                    return;
                };
                let down = event.state == ElementState::Pressed;
                let pressed = down && !event.repeat;
                if s.controls.editor.open {
                    if pressed {
                        s.controls.editor_key(key);
                    }
                    return;
                }
                if s.multiplayer.active() {
                    if pressed && matches!(key, KeyCode::F1 | KeyCode::Escape) {
                        if !s.multiplayer.open {
                            s.multiplayer.open = true;
                            s.controls.clear();
                        } else if s.multiplayer.client.as_ref().is_none_or(|c| c.running()) {
                            s.room_action(super::super::multiplayer::Event::Close);
                        }
                    } else if !s.multiplayer.open {
                        s.game_key(key, down, event.repeat);
                    }
                    return;
                }
                if pressed && key == KeyCode::Escape {
                    if !view.input.egui_ctx().memory(|m| m.any_popup_open()) {
                        s.back();
                    }
                    return;
                }
                if pressed && key == KeyCode::F1 {
                    s.toggle_settings();
                    return;
                }
                if s.modal() {
                    if pressed && key == KeyCode::F6 && s.dialog == Some(panel::Dialog::Missions) {
                        s.quick();
                    } else if pressed
                        && key == KeyCode::F7
                        && s.dialog == Some(panel::Dialog::Randomizer)
                    {
                        self.session.back();
                    }
                    return;
                }
                if pressed && !view.input.egui_ctx().wants_keyboard_input() {
                    match key {
                        KeyCode::F2 => s.edit(Edit::Change(Item::FreeCamera, 1)),
                        KeyCode::F3 | KeyCode::F4 => {
                            s.pause(key == KeyCode::F4);
                            self.next = Instant::now();
                        }
                        KeyCode::F6 => s.quick(),
                        KeyCode::F7 => s.randomize(),
                        KeyCode::F8 => s.edit(Edit::Change(Item::Retro, 1)),
                        KeyCode::F9 => s.edit(Edit::Change(Item::Screenshot, 1)),
                        KeyCode::F10 => s.edit(Edit::Change(Item::PhotoMode, 1)),
                        KeyCode::F12 if s.ctrl => s.edit(Edit::Change(Item::Rewind, 1)),
                        KeyCode::F11 | KeyCode::F12 => s.state_slot(key == KeyCode::F11),
                        _ => {}
                    }
                }
                if !s.tools_open() {
                    s.game_key(key, down, event.repeat);
                }
            }
            _ => {}
        }
    }
}

#[cfg(target_os = "android")]
impl Session {
    fn poll_file(&mut self) {
        let Some(result) = crate::android::poll_file() else {
            return;
        };
        if let Err(error) = result.and_then(|response| {
            if let Some(error) = response.error {
                return Err(error);
            }
            if let Some(path) = response.path {
                match response.kind.as_str() {
                    "rfd-music" => self.mission_music.import(&path, response.name)?,
                    "recording" => {
                        let bytes = crate::savestate::read(&path)?;
                        let mut r = std::mem::take(&mut self.rewind);
                        let result = r.load(self, &bytes);
                        r.sync(&mut self.debug);
                        self.rewind = r;
                        result?;
                        self.close_tools();
                    }
                    _ => {}
                }
            }
            Ok(())
        }) {
            self.notify(error);
        }
    }
}
