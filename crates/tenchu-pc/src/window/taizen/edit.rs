use super::*;
use crate::settings::{
    edit::cycle,
    menu::Item,
    overlay::Edit,
    runtime::Runtime,
    taizen::{Control, Options},
};
use panel::Dialog;

impl Session {
    pub(super) fn edit(&mut self, edit: Edit) {
        self.panel.notice.clear();
        self.update = true;
        if let Err(e) = self.apply_edit(edit) {
            self.notify(e);
        }
    }

    fn apply_edit(&mut self, edit: Edit) -> Result<()> {
        use Item::*;
        if let Some(reason) = Runtime::Taizen.unavailable_edit(&edit) {
            return Err(reason.into());
        }
        match edit {
            Edit::WeatherPreview(seconds) => {
                self.world
                    .preview(seconds, &self.game, &self.settings.graphics);
                if let Some(peer) = &self.peer {
                    self.partner_world
                        .preview(seconds, peer, &self.settings.graphics);
                }
            }
            Edit::Change(item @ (ClearWeather | ClearBlood | ClearFootprints), _) => {
                for world in [&mut self.world, &mut self.partner_world] {
                    if item == ClearBlood {
                        world.clear_blood();
                    } else {
                        world.tracks.clear();
                        if item == ClearWeather {
                            world.weather = Default::default();
                        }
                    }
                }
            }
            Edit::PresetLibrary => self.presets.open(&self.settings),
            Edit::Controls => {
                self.controls.clear();
                self.controls.editor.open = true;
            }
            Edit::Campaign(id) => self.activate(id)?,
            Edit::Title(Runtime::Taizen) => self.restart(None)?,
            Edit::Title(runtime) => self.destination = Some(runtime.destination()),
            Edit::Multiplayer => self.open_room(),
            Edit::Diagnostics => self
                .report_save
                .start("tenchu-taizen.json".into(), self.report()?),
            Edit::Randomizer | Edit::Change(Randomizer, _) => self.randomize(),
            Edit::Benchmark => self.dialog = Some(Dialog::Benchmark),
            Edit::GameplayPreset(index) => {
                let p = settings::gameplay::PRESETS
                    .get(index)
                    .ok_or("Invalid gameplay preset")?;
                if self.peer.is_some() {
                    return Err("Gameplay presets require solo play.".into());
                }
                self.settings.keep_enemies_active = p.active;
                self.settings.cutscene_speed = p.cutscene_speed(&self.settings);
                self.settings.bleeding.enabled = false;
                self.settings.walking.enabled = false;
                self.settings.quick_shuriken_dodge = false;
                self.settings.independent_attacks = false;
                self.settings.behavior_profiles.enabled = false;
                self.settings.damage_escalation = Default::default();
                self.settings.environment_sight.enabled = false;
                self.debug.sight_percent = p.sight;
                self.debug.speed = 100;
                self.debug.god_mode = p.practice;
                self.debug.stealth = p.practice;
                self.debug.click_teleport = p.practice;
                self.debug.click_kill = false;
                self.settings.experiment.capture(
                    Runtime::Taizen,
                    &mut self.debug,
                    GameplayPreset,
                    false,
                );
                self.save_common()?;
            }
            Edit::Change(GameplayPreset, delta) => {
                let index =
                    settings::gameplay::current_for(Runtime::Taizen, &self.settings, &self.debug)
                        .unwrap_or(0);
                self.apply_edit(Edit::GameplayPreset(
                    (index as i32 + delta).rem_euclid(settings::gameplay::PRESETS.len() as i32)
                        as usize,
                ))?;
            }
            Edit::Reset(GameplayPreset) => self.apply_edit(Edit::GameplayPreset(0))?,
            Edit::Change(Pause, _) => self.pause(false),
            Edit::Change(Step, _) => self.pause(true),
            Edit::Change(Screenshot, _) => {
                self.capture = true;
                self.close_tools();
            }
            Edit::Change(PhotoMode, _) => {
                self.debug.photo_mode = !self.debug.photo_mode;
                self.close_tools();
            }
            Edit::Reset(PhotoMode) => self.debug.photo_mode = false,
            Edit::Change(SaveState, _) => self.state_slot(true),
            Edit::Change(LoadState, _) => self.state_slot(false),
            Edit::Change(Rewind, _)
            | Edit::SeekRewind(_)
            | Edit::ResumeRewind
            | Edit::PlayRewindForward
            | Edit::SelectRewind(_)
            | Edit::ExportRewind
            | Edit::ImportRewind
            | Edit::RecordedVisuals(_) => self.rewind_action(edit)?,
            Edit::Change(StateSlot, _) | Edit::Reset(StateSlot) => {
                self.settings.taizen.slot = if let Edit::Change(_, delta) = edit {
                    (i32::from(self.debug.state_slot) + delta).rem_euclid(5) as u8
                } else {
                    0
                };
                self.debug.state_slot = self.settings.taizen.slot;
                self.settings_changed()?;
            }
            Edit::Coordinate(axis, value) => self.debug.target[axis] = value,
            Edit::Change(Speed, delta) => {
                self.debug.speed = cycle(self.debug.speed, &[25, 50, 100, 200, 400, 0], delta)
            }
            Edit::Reset(Speed) => self.debug.speed = 100,
            Edit::Change(ResetTweaks, _) => {
                self.debug.speed = 100;
                self.debug.god_mode = false;
                self.debug.stealth = false;
                self.debug.sight_percent = 100;
                self.debug.click_teleport = false;
                self.debug.click_kill = false;
                self.settings.experiment.capture(
                    Runtime::Taizen,
                    &mut self.debug,
                    ResetTweaks,
                    true,
                );
                self.settings.cutscene_speed = 1;
                self.settings.independent_attacks = false;
                self.settings.keep_enemies_active = false;
                self.settings.walking = Default::default();
                self.settings.damage_escalation = Default::default();
                self.settings.environment_sight = Default::default();
                self.settings.bleeding = Default::default();
                self.settings.quick_shuriken_dodge = false;
                self.settings.behavior_profiles = Default::default();
                self.world.overrides.clear();
                self.save_common()?;
            }
            Edit::Change(Reset, _) => {
                let old = std::mem::take(&mut self.settings).taizen;
                self.settings.taizen = Options {
                    language: self.game.language(),
                    european: old.european,
                    tracks: old.tracks,
                    artwork: old.artwork,
                    ..Default::default()
                };
                self.reset_mission_tools();
                self.debug = Default::default();
                self.apply_outfits()?;
                self.settings_changed()?;
            }
            Edit::Change(ReloadAssets, _) => {
                self.artwork = artwork::load(self.settings.taizen.artwork.as_deref())?;
                self.artwork
                    .equip(self.roster.discs.as_ref(), &self.settings.taizen.imported);
                self.panel.artwork_status = self.artwork.status();
                self.notify(self.panel.artwork_status.clone());
            }
            Edit::Change(RfdMoveset(0), _) | Edit::Reset(RfdMoveset(0)) => {
                let style = &mut self.settings.taizen.style;
                let id = if let Edit::Change(_, delta) = edit {
                    self.panel.cycle_moveset(style, delta)?
                } else {
                    String::new()
                };
                let previous = std::mem::replace(style, id);
                if let Err(e) = self.apply_outfits() {
                    self.settings.taizen.style = previous;
                    return Err(e);
                }
                self.settings_changed()?;
            }
            Edit::Change(Taizen(control), delta) => self.change(control, Some(delta))?,
            Edit::Reset(Taizen(control)) => self.change(control, None)?,
            Edit::Change(Preset, delta) => {
                let library = &self.presets.library;
                let list = library
                    .choices()
                    .into_iter()
                    .map(|(key, _)| key)
                    .collect::<Vec<_>>();
                let selected = library
                    .current(&self.settings)
                    .map(|choice| cycle(choice, &list, delta))
                    .unwrap_or_else(|| {
                        if delta < 0 {
                            list[list.len() - 1]
                        } else {
                            list[0]
                        }
                    });
                self.apply_edit(Edit::Preset(selected))?;
            }
            Edit::Preset(choice) => {
                self.presets.library.apply(choice, &mut self.settings)?;
                self.save_common()?;
            }
            Edit::Preference(change) => {
                change.apply(&mut self.settings);
                self.save_common()?;
            }
            Edit::Change(item, _) | Edit::Reset(item) => {
                let delta = if let Edit::Change(_, v) = edit {
                    Some(v)
                } else {
                    None
                };
                if self.practice_edit(item, delta)? {
                    return Ok(());
                }
                match item {
                    AnalogWalking | WalkThreshold => item.change_walking(
                        &mut self.settings.walking,
                        delta.unwrap_or(0),
                        delta.is_none(),
                    ),
                    DetectionDamage | DetectionDamageLimit => item.change_escalation(
                        &mut self.settings.damage_escalation,
                        delta.unwrap_or(0),
                        delta.is_none(),
                    ),
                    IndependentAttacks => {
                        self.settings.independent_attacks =
                            delta.is_some() && !self.settings.independent_attacks
                    }
                    BehaviorProfiles | BehaviorCombat | BehaviorIdle | BehaviorSeed
                    | BehaviorQuickTurns => settings::behavior::change(
                        &mut self.settings.behavior_profiles,
                        item,
                        delta.unwrap_or(0),
                        delta.is_none(),
                    ),
                    QuickShurikenDodge => {
                        self.settings.quick_shuriken_dodge =
                            delta.is_some() && !self.settings.quick_shuriken_dodge
                    }
                    _ => {
                        let changed = if let Some(delta) = delta {
                            item.change_setting(&mut self.settings, delta)
                        } else {
                            item.reset_setting(&mut self.settings)
                        };
                        if changed {
                            if item == RewindHistory && self.settings.rewind_seconds == 0 {
                                self.clear_history();
                            }
                            if item == RememberItems {
                                self.remember_counts();
                            }
                            if matches!(item, RememberExperiment | RememberItems) {
                                self.settings.experiment.capture(
                                    Runtime::Taizen,
                                    &mut self.debug,
                                    item,
                                    delta.is_none(),
                                );
                            }
                            self.save_common()?;
                        }
                        return Ok(());
                    }
                }
                self.save_common()?;
            }
            _ => return Err("This tool is unavailable in Shinobi Taizen.".into()),
        }
        Ok(())
    }

    fn change(&mut self, control: Control, delta: Option<i32>) -> Result<()> {
        let s = &mut self.settings.taizen;
        let by = delta.unwrap_or(0);
        let toggle = |value: bool| delta.is_some() && !value;
        let volume = |value: u16| {
            if delta.is_some() {
                (i32::from(value) + by * 5).clamp(0, 100) as u16
            } else {
                100
            }
        };
        if control.button() && delta.is_none() {
            return Ok(());
        }
        match control {
            Control::Missions => {
                self.quick();
                return Ok(());
            }
            Control::Audio => {
                self.dialog = Some(Dialog::Audio);
                return Ok(());
            }
            Control::Textures => {
                self.dialog = Some(Dialog::Assets);
                return Ok(());
            }
            Control::Quit => {
                self.dialog = Some(Dialog::Exit);
                return Ok(());
            }
            Control::Heal => {
                self.require_solo()?;
                return self.game.refill_health();
            }
            Control::Connect => {
                #[cfg(not(target_os = "android"))]
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("UMD image", source::DISC_EXTENSIONS)
                    .pick_file()
                {
                    self.game.connect(import(&path)?);
                    s.european = true;
                    self.panel.notice =
                        "Connected Time of the Assassins. Select a language and apply it.".into();
                }
                #[cfg(target_os = "android")]
                {
                    self.panel.notice =
                        "Select Time of the Assassins in the disc launcher to connect it.".into();
                }
                return Ok(());
            }
            Control::Language => {
                let new = if delta.is_none() {
                    Language::Japanese
                } else {
                    cycle(s.language, &Language::ALL, by)
                };
                if !self.game.assets().languages().contains(&new) {
                    return Err("Connect the European Time of the Assassins disc first.".into());
                }
                s.language = new;
                if new != self.game.language() {
                    self.panel.notice =
                        "Save first. Apply language to restart at the title.".into();
                }
                return Ok(());
            }
            Control::Apply => {
                self.restart(None)?;
            }
            Control::Swap => s.cross_confirm = toggle(s.cross_confirm),
            Control::Mute => s.muted = toggle(s.muted),
            Control::Music => s.music = volume(s.music),
            Control::Effects => s.effects = volume(s.effects),
            Control::Movies => s.movies = volume(s.movies),
            Control::Smooth => s.smooth = toggle(s.smooth),
            Control::Integer => s.integer_scale = toggle(s.integer_scale),
            Control::Resolution => {
                s.resolution = if delta.is_some() {
                    (s.resolution_index() as i32 + by)
                        .rem_euclid(settings::taizen::SIZES.len() as i32) as u8
                } else {
                    1
                }
            }
            Control::Player | Control::Others => {
                let previous = s.clone();
                if control == Control::Player {
                    let choices = &self.panel.player_models;
                    let current = s.model();
                    let i = choices
                        .iter()
                        .position(|(id, _)| *id == current)
                        .unwrap_or(0);
                    let next = if delta.is_some() {
                        (i as i32 + by).rem_euclid(choices.len() as i32) as usize
                    } else {
                        0
                    };
                    s.select_model(&choices[next].0);
                } else {
                    let id = &mut s.wardrobe.others;
                    let n = (id.map_or(0, |i| i32::from(i) + 1) + by).rem_euclid(34);
                    *id = if n == 0 || delta.is_none() {
                        None
                    } else {
                        Some((n - 1) as u8)
                    };
                }
                if let Err(error) = self.apply_outfits() {
                    self.settings.taizen = previous;
                    self.apply_outfits()?;
                    return Err(error);
                }
            }
        }
        self.settings_changed()
    }
    fn apply_outfits(&mut self) -> Result<()> {
        self.game.set_wardrobe(self.settings.taizen.wardrobe)?;
        if let Some(peer) = &mut self.peer {
            peer.set_wardrobe(self.settings.taizen.wardrobe)?;
        }
        self.apply_character()
    }
}
