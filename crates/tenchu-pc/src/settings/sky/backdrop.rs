use crate::{
    level_editor::custom::{Asset, Kind},
    settings::overlay::{Edit, Preference},
};
use std::sync::{Arc, Mutex};
use tenchu_assets::Result;

pub const LIMIT: usize = if cfg!(target_arch = "wasm32") {
    1024 * 1024
} else {
    8 * 1024 * 1024
};
pub const NAMES: [&str; 5] = [
    "Off",
    "Distant mountains",
    "Forest hills",
    "Coastal islands",
    "My panorama",
];
static IMPORTED: Mutex<Option<Arc<Asset>>> = Mutex::new(None);

pub(crate) fn install(name: String, bytes: Vec<u8>) -> Result<()> {
    if bytes.len() > LIMIT {
        return Err(format!("Backdrop exceeds {} MiB", LIMIT / (1024 * 1024)));
    }
    let asset = Arc::new(Asset::import(name, Kind::Texture, bytes)?);
    *IMPORTED.lock().unwrap() = Some(asset);
    Ok(())
}

pub(crate) fn poll() -> Option<Arc<Asset>> {
    IMPORTED.lock().unwrap().take()
}

fn import() -> Result<()> {
    #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
    if let Some(path) = rfd::FileDialog::new()
        .set_title("Import a panoramic PNG backdrop")
        .add_filter("PNG panorama", &["png"])
        .pick_file()
    {
        if std::fs::metadata(&path).map_err(|e| e.to_string())?.len() > LIMIT as u64 {
            return Err(format!("Backdrop exceeds {} MiB", LIMIT / (1024 * 1024)));
        }
        install(
            path.file_name()
                .ok_or("Missing filename")?
                .to_string_lossy()
                .into_owned(),
            std::fs::read(path).map_err(|e| e.to_string())?,
        )?;
    }
    #[cfg(target_arch = "wasm32")]
    crate::web::recording::start(crate::web::recording::Kind::Backdrop)?;
    #[cfg(target_os = "android")]
    crate::android::import("sky-backdrop")?;
    Ok(())
}

pub(crate) fn colors(ui: &mut egui::Ui, sky: &super::Sky, edits: &mut Vec<Edit>) {
    let mut value = sky.clone();
    ui.label("Sun / moon cycle");
    ui.checkbox(&mut value.custom_lights, "Custom sun and moon colors");
    if value.custom_lights {
        ui.horizontal_wrapped(|ui| {
            ui.label("Sun");
            ui.color_edit_button_srgb(&mut value.sun_rgb);
            ui.label("Moon");
            ui.color_edit_button_srgb(&mut value.moon_rgb);
        });
    }
    ui.checkbox(&mut value.custom_fog, "Cycle distance fog colors");
    if value.custom_fog {
        ui.horizontal_wrapped(|ui| {
            for (label, color) in ["Midnight", "Dawn", "Noon", "Dusk"]
                .into_iter()
                .zip(&mut value.fog_rgb)
            {
                ui.label(label);
                ui.color_edit_button_srgb(color);
            }
        });
        ui.small("The horizon and distance fog blend between these four colors over 24 hours.");
    }
    if value != *sky {
        edits.push(Edit::Preference(Preference::Sky(value)));
    }
    ui.separator();
}

pub(crate) fn show(
    ui: &mut egui::Ui,
    sky: &super::Sky,
    notice: &mut String,
    edits: &mut Vec<Edit>,
) {
    ui.collapsing("Stars and distant backdrops", |ui| {
        let mut value = sky.clone();
        ui.small("Optional scenery behind the stage. No collision or gameplay changes. Stars follow the night cycle when enabled; otherwise they use a fixed night sky.");
        ui.add(egui::Slider::new(&mut value.stars, 0..=100).text("Star brightness"));
        ui.add(egui::Slider::new(&mut value.star_density, 1..=100).text("Star density"));
        ui.add(egui::Slider::new(&mut value.twinkle, 0..=100).text("Twinkle strength"));
        ui.add(egui::Slider::new(&mut value.meteor_interval, 0..=600).text("Shooting stars").custom_formatter(|v,_| if v<1. {"Off".into()} else {format!("~{v:.0} s")}));
        ui.small("Set star brightness above zero. Shooting stars cross a random part of the night sky. Try 90 seconds for rare sightings.");
        egui::ComboBox::from_id_salt("sky-backdrop").selected_text(NAMES[usize::from(value.backdrop.min(4))]).show_ui(ui, |ui| {
            for (index, name) in NAMES.iter().enumerate() { ui.selectable_value(&mut value.backdrop, index as u16, *name); }
        });
        ui.add(egui::Slider::new(&mut value.backdrop_heading, 0..=359).text("Backdrop rotation"));
        ui.add(egui::Slider::new(&mut value.horizon, 10..=100).text("Horizon height"));
        ui.horizontal_wrapped(|ui| {
            if ui.button("Import panorama PNG…").clicked() && let Err(error) = import() { *notice = error; }
            if value.image.is_some() && ui.button("Remove imported image").clicked() { value.image = None; if value.backdrop == 4 { value.backdrop = 0; } }
        });
        if let Some(image) = &value.image { ui.label(format!("{} · {}", image.name, image.description())); }
        if value.backdrop == 4 && value.image.is_none() { ui.weak("Import an image to use My panorama. The original background remains until one is available."); }
        ui.small(format!("PNG up to 2048 × 2048 and {} MiB. A seamless 2:1 panorama wraps around you; transparent areas reveal the sky. Stored with your graphics preferences.", LIMIT / (1024 * 1024)));
        if value != *sky { edits.push(Edit::Preference(Preference::Sky(value))); }
    });
}
