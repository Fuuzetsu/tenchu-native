use super::{Blood, Style};
use crate::settings::overlay::{Edit, Preference};

pub fn uniform(blood: &Blood, source: [f32; 3]) -> [f32; 4] {
    let modern = blood.ground == Style::Modern || blood.death == Style::Modern;
    let source_mode =
        blood.palette == 1 || blood.palette == 0 && blood.hit.uses_original() && modern;
    if source_mode {
        [source[0], source[1], source[2], 1.0]
    } else if blood.palette == 3 {
        [
            f32::from(blood.color[0]) / 255.0,
            f32::from(blood.color[1]) / 255.0,
            f32::from(blood.color[2]) / 255.0,
            2.0,
        ]
    } else {
        [0.0; 4]
    }
}

pub fn source(
    vram: &tenchu_assets::texture::Vram,
    image: tenchu_assets::texture::Image,
) -> [f32; 3] {
    let pixels = crate::visuals::catalog::Region::sprite(vram, image).pixels(vram);
    let color = pixels
        .chunks_exact(4)
        .filter(|p| p[3] > 0 && u16::from(p[0]) > u16::from(p[1]) + u16::from(p[2]))
        .max_by_key(|p| p[0])
        .map_or([128, 0, 0], |p| [p[0], p[1], p[2]]);
    color.map(|v| f32::from(v) / 255.0)
}

pub fn show(ui: &mut egui::Ui, blood: &Blood, edits: &mut Vec<Edit>) {
    ui.collapsing("Modern pool and ground blood color", |ui| {
        let mut value = *blood;
        let names = [
            "Automatic · match Original splatter",
            "Original red",
            "Modern crimson (previous)",
            "Custom color",
        ];
        egui::ComboBox::from_id_salt("blood-palette")
            .selected_text(names[usize::from(value.palette.min(3))])
            .show_ui(ui, |ui| {
                for (index, name) in names.iter().enumerate() {
                    ui.selectable_value(&mut value.palette, index as u16, *name);
                }
            });
        if value.palette == 3 {
            ui.color_edit_button_srgb(&mut value.color);
        }
        ui.small("Automatic keeps the Modern pool shape while using the original red palette and unlit shading when hit splatter is Original or Original HD. Modern-only effects retain their crimson color. Original effects themselves are unchanged.");
        if value != *blood {
            edits.push(Edit::Preference(Preference::Blood(value)));
        }
    });
}
