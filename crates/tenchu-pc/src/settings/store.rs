use super::Settings;
use std::path::PathBuf;
use tenchu_assets::Result;

pub struct Store {
    pub path: PathBuf,
}

impl Store {
    pub fn new() -> Result<Self> {
        Ok(Self {
            path: crate::storage::UserFile::Settings.path()?,
        })
    }

    fn initial() -> Settings {
        let mut settings = Settings::default();
        settings.set_visual_preset(super::presets::MODERN_LOW);
        settings.fullscreen =
            std::env::var_os("RECOMPLAUNCHER_MODE").as_deref() == Some("bigpicture".as_ref());
        settings
    }

    fn decode(bytes: &[u8], launcher: bool) -> serde_json::Result<Settings> {
        if !launcher {
            return serde_json::from_slice(bytes);
        }
        // Easy Setup can write just one setting before the game first
        // starts. Seed the missing graphics keys with the first-run preset.
        let mut file = serde_json::from_slice::<serde_json::Map<String, serde_json::Value>>(bytes)?;
        let initial = Self::initial();
        file.entry("fullscreen")
            .or_insert(initial.fullscreen.into());
        file.entry("sharp_text")
            .or_insert(initial.sharp_text.into());
        let graphics = file
            .entry("graphics")
            .or_insert_with(|| serde_json::json!({}));
        if let Some(values) = graphics.as_object_mut()
            && let serde_json::Value::Object(defaults) = serde_json::to_value(initial.graphics)?
        {
            for (key, value) in defaults {
                values.entry(key).or_insert(value);
            }
        }
        serde_json::from_value(serde_json::Value::Object(file))
    }

    pub fn load(&self) -> Result<Settings> {
        match crate::storage::read(&self.path) {
            Ok(bytes) => {
                let mut settings = Self::decode(&bytes, crate::storage::launcher_data().is_some())
                    .map_err(|e| format!("{}: {e}", self.path.display()))?;
                settings.validate();
                Ok(settings)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::initial()),
            Err(error) => Err(format!("{}: {error}", self.path.display())),
        }
    }

    pub fn load_for(&self, game: super::runtime::Runtime) -> Result<Settings> {
        let mut settings = self.load()?;
        settings.enter_graphics(game);
        Ok(settings)
    }

    pub fn write(&self, settings: &Settings) -> Result<()> {
        let settings = settings.for_storage();
        let bytes = serde_json::to_vec_pretty(settings.as_ref()).map_err(|e| e.to_string())?;
        crate::storage::atomic_write(&self.path, &bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launcher_edits_keep_first_run_graphics_and_existing_custom_settings() {
        let mut expected = Store::initial();
        expected.volume = 37;
        expected.graphics.samples = 4;
        let first = Store::decode(br#"{"volume":37,"graphics":{"samples":4}}"#, true).unwrap();
        assert_eq!(first, expected);

        expected.set_visual_preset(super::super::presets::MODERN_ULTRA);
        expected.graphics.asset_pack = false;
        expected.sharp_text = false;
        let bytes = serde_json::to_vec(&expected).unwrap();
        assert_eq!(Store::decode(&bytes, true).unwrap(), expected);
    }
}
