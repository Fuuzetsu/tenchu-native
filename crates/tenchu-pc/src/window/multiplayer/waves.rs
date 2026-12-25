//! Portable share codes contain the same checked rules as the two-player room.
use crate::netplay::protocol::{self, Configuration};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use tenchu_assets::{
    Result,
    darkness::waves::{Mission, STAGE},
};

const PREFIX: &str = "RFD1-";

pub fn select(configuration: &mut Configuration, mission: &Mission) {
    configuration.players = 2;
    configuration.options.mission = STAGE.into();
    configuration.rfd_arena = None;
    configuration.rfd_waves = Some(mission.clone());
}

pub fn code(mission: &Mission) -> Result<String> {
    mission.validate()?;
    Ok(format!(
        "{PREFIX}{}",
        URL_SAFE_NO_PAD.encode(protocol::encode(mission)?)
    ))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn parse(text: &str) -> Result<Mission> {
    let data = text
        .trim()
        .strip_prefix(PREFIX)
        .filter(|text| text.len() <= 8192)
        .ok_or("Expected an RFD1- mission code")?;
    let bytes = URL_SAFE_NO_PAD
        .decode(data)
        .map_err(|_| "Damaged wave mission code")?;
    let mission: Mission = protocol::decode(&bytes)?;
    mission.validate()?;
    Ok(mission)
}

pub(super) fn summary(ui: &mut egui::Ui, mission: &Mission) {
    ui.strong(format!(
        "{} · Waves {} · Enemies {}",
        mission.name,
        mission.waves.len(),
        mission.total()
    ));
    ui.weak("Both players receive this mission. Choose fighters, then confirm Co-op 6.");
    ui.horizontal_wrapped(|ui| {
        if ui.button("Copy mission code").clicked()
            && let Ok(code) = code(mission)
        {
            ui.ctx().copy_text(code);
        }
        ui.label(format!(
            "HP {}%   Damage {}%",
            mission.scale.hp, mission.scale.damage
        ));
    });
    ui.collapsing("Wave lineup", |ui| {
        for (n, wave) in mission.waves.iter().enumerate() {
            let names = wave
                .enemies
                .iter()
                .filter_map(|enemy| enemy.profile().ok().map(|p| p.name))
                .collect::<Vec<_>>();
            ui.label(format!("{} · {}", n + 1, names.join(", ")));
        }
    });
}
