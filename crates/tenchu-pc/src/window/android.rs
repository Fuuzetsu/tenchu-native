use super::*;

impl Application {
    pub(super) fn poll_android_files(&mut self) {
        let Some(response) = crate::android::poll_file() else {
            return;
        };
        let result = response.and_then(|response| {
            if let Some(error) = response.error {
                return Err(error);
            }
            let Some(path) = response.path else {
                return Ok(());
            };
            match response.kind.as_str() {
                "sky-backdrop" => {
                    if std::fs::metadata(&path).map_err(|e| e.to_string())?.len()
                        > crate::settings::backdrop::LIMIT as u64
                    {
                        return Err("Backdrop exceeds 8 MiB".into());
                    }
                    crate::settings::backdrop::install(
                        response.name.unwrap_or_else(|| "panorama.png".into()),
                        std::fs::read(path).map_err(|e| e.to_string())?,
                    )
                }
                "sound-library" | "sound-pack" => {
                    let editor = if let Some(native) = &mut self.native_tenchu2 {
                        &mut native.menu.panel.combat_sounds.library
                    } else {
                        &mut self.menu.combat_sounds.library
                    };
                    let result =
                        editor.import_path(response.kind == "sound-pack", &path, response.name);
                    self.clock.discard_host_backlog();
                    self.last_frame = Instant::now();
                    if let Some(native) = &mut self.native_tenchu2 {
                        native.transport.discard_backlog();
                    }
                    result
                }
                "combat-block" | "combat-clash" | "native-music" | "native-boss"
                | "native-final" => {
                    use crate::audio::replacements::Slot;
                    let sound = match response.kind.as_str() {
                        "combat-block" => Slot::Block,
                        "combat-clash" => Slot::Clash,
                        "native-boss" => Slot::NativeBoss,
                        "native-final" => Slot::NativeFinal,
                        _ => Slot::NativeMusic,
                    };
                    let editor = if let Some(native) = &mut self.native_tenchu2 {
                        &mut native.menu.panel.combat_sounds
                    } else {
                        &mut self.menu.combat_sounds
                    };
                    let result = editor.import_path(
                        sound,
                        &path,
                        self.audio.as_ref().map(|audio| audio.output()),
                    );
                    self.clock.discard_host_backlog();
                    self.last_frame = Instant::now();
                    if let Some(native) = &mut self.native_tenchu2 {
                        native.transport.discard_backlog();
                    }
                    result
                }
                "tenchu2" => {
                    self.tenchu2.path = path.to_string_lossy().into();
                    self.tenchu2_action(crate::tenchu2::menu::Event::Connect);
                    Ok(())
                }
                "sandbox-theme" => self.import_sandbox_theme_path(&path),
                "recording" => {
                    let bytes = crate::savestate::read(&path)?;
                    if self.native_tenchu2.is_some() {
                        self.load_native_recording(&bytes)
                    } else {
                        self.load_recording(&bytes)
                    }
                }
                "unarmed" => self.install_unarmed(crate::sheathing::imports::from_path(
                    &path,
                    self.settings
                        .sheathing_for(self.campaign.game.player().kind as usize)
                        .unarmed_style,
                )?),
                "trial" => {
                    if path.metadata().map_err(|e| e.to_string())?.len() > 8192 {
                        return Err("Select one .msn or .mcs mission".into());
                    }
                    self.trial.import(
                        &std::fs::read(path).map_err(|e| e.to_string())?,
                        &self.assets,
                    )
                }
                "randomizer" => {
                    if path.metadata().map_err(|e| e.to_string())?.len() > 1024 * 1024 {
                        return Err("Seed document is too large".into());
                    }
                    let run = crate::randomizer::Run::import(
                        &std::fs::read_to_string(path).map_err(|e| e.to_string())?,
                    )?;
                    let library = self
                        .view
                        .as_ref()
                        .and_then(|v| v.model_library.as_ref())
                        .ok_or("Open Randomizer before importing a seed")?;
                    run.document.validate(&crate::randomizer::Catalog::new(
                        library,
                        &self.campaign.stages,
                    ))?;
                    self.randomizer.imported(run);
                    Ok(())
                }
                "export" => {
                    self.menu.notice = "File exported".into();
                    Ok(())
                }
                _ => Err("Unknown Android file request".into()),
            }
        });
        if let Err(error) = result {
            if let Some(native) = &mut self.native_tenchu2 {
                native.menu.notice(error.clone());
            }
            self.tenchu2.notice = error.clone();
            self.menu.notice = error.clone();
            self.randomizer.notice = error.clone();
            self.trial.notice = error;
        }
    }
}
