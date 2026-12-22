//! Reuse the F6 stage loaders and F1 resource disc rigs. Paths stay local.
use super::{
    Catalog, Entry, Group, Plan, Source,
    sources::{RFD, T2_EU, T2_JP, WOH},
};
use crate::{
    darkness,
    source::{DiscSource, open_disc},
    visuals::appearance::library::{Body, Library},
};
use std::sync::Arc;
use tenchu_assets::{
    Result,
    darkness::{layout, stages},
    game::GameAssets,
    script::Language,
    stage::MissionAssets,
    tenchu2::{Edition, layout::Layout},
};

#[derive(Default)]
pub(crate) struct Imports {
    stages: Vec<(usize, String)>,
    pub guards: Vec<Body>,
}

fn t2_base(edition: Edition) -> usize {
    match edition {
        Edition::Japan => T2_JP,
        Edition::Europe => T2_EU,
    }
}

fn resource_base(edition: darkness::Edition) -> usize {
    match edition {
        darkness::Edition::Xbox => RFD,
        darkness::Edition::Ps2 => WOH,
    }
}

impl Imports {
    fn read(library: &Library) -> Self {
        let mut out = Self::default();
        for (edition, path) in crate::tenchu2::menu::known_discs() {
            if !path.exists() {
                continue;
            }
            if let Ok(layouts) = open_disc(&path).and_then(|d| Layout::available(&d)) {
                out.stages.extend(layouts.into_iter().map(|l| {
                    (
                        t2_base(edition) + l.sequence,
                        format!("{} · Map {} · Area {}", edition.name(), l.map, l.sequence),
                    )
                }));
            }
        }
        let Some((edition, path)) = darkness::active() else {
            return out;
        };
        let Ok(disc) = open_disc(&path) else {
            return out;
        };
        out.stages
            .extend(stages::available(&disc).into_iter().map(|stage| {
                (
                    resource_base(edition) + usize::from(stage),
                    format!("T3 {} · {}", edition.name(), darkness::stages::label(stage)),
                )
            }));
        let Ok(pack) = darkness::connected_models() else {
            return out;
        };
        let Some(swordsman) = library.get("disc:16") else {
            return out;
        };
        for (id, body) in &pack.player_models {
            let Some((_, code)) = id.split_once('/') else {
                continue;
            };
            let guard = match edition {
                darkness::Edition::Xbox => {
                    code.starts_with("em") && darkness::catalog::humanoid(code)
                }
                darkness::Edition::Ps2 => {
                    let Ok(offset) = usize::from_str_radix(code, 16) else {
                        continue;
                    };
                    matches!(offset, 0x02226620..=0x0299ed30 | 0x02b0ea90 | 0x02bd95b0 | 0x02ed0350..=0x03011560 | 0x03392230 | 0x0344a180 | 0x037410b0)
                        && darkness::catalog::ps2::name(offset).is_some()
                }
            };
            if !guard {
                continue;
            }
            let mut actor = if body.name.to_lowercase().contains("ninja")
                || body.name.to_lowercase().contains("kunoichi")
            {
                library.get("disc:32").unwrap_or(swordsman)
            } else {
                swordsman
            }
            .clone();
            actor.id.clone_from(id);
            actor.resource = format!("player/{id}");
            actor.name = format!("{} · {}", body.name, edition.name());
            actor.parts = body.rig();
            out.guards.push(actor);
        }
        out.guards.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }
}

impl Catalog {
    pub(crate) fn add_imports(&mut self, library: &Library) {
        let extra = library.imports.get_or_init(|| Imports::read(library));
        self.stages.extend(
            extra
                .stages
                .iter()
                .filter(|(id, _)| self.source == Source::Gaisen || *id >= RFD)
                .cloned(),
        );
        self.stages.sort_by_key(|s| s.0);
        self.actors.extend(extra.guards.iter().map(|body| Entry {
            id: body.id.clone(),
            name: body.name.clone(),
            group: Group::Guards,
            player: false,
            enemy: true,
        }));
    }
}

pub(crate) fn resource_stage(
    assets: &GameAssets<DiscSource>,
    plan: &Plan,
    language: Language,
) -> Result<Arc<MissionAssets>> {
    let (edition, path) =
        darkness::active().ok_or("Connect the T3 resource disc used by this seed")?;
    let stage = plan
        .mission
        .checked_sub(resource_base(edition))
        .and_then(|n| u8::try_from(n).ok())
        .ok_or("Select the same T3 resource disc used by this seed")?;
    let mut options = plan.options(language);
    options.character = i16::from(plan.character == 1);
    darkness::stages::prepare(
        &path,
        layout::Selection {
            stage,
            route: (plan.character as usize).min(layout::routes(stage) - 1),
            layout: (plan.layout - 1) % layout::layout_count(stage),
            entry: 0,
        },
        32,
        assets,
        options,
    )
}

pub(super) fn imported_game(
    assets: &GameAssets<DiscSource>,
    plan: &Plan,
    language: Language,
    original: bool,
) -> Result<tenchu_core::game::Game> {
    if plan.mission >= RFD {
        let mission = resource_stage(assets, plan, language)?;
        let mut game = tenchu_core::game::Game::new(
            Arc::unwrap_or_clone(mission),
            &tenchu_assets::executable::Executable::new(&assets.executable)?,
            plan.character,
            plan.seed,
        )?;
        game.camera.snap_pending = true;
        return Ok(game);
    }
    let edition = if plan.mission >= T2_EU {
        Edition::Europe
    } else {
        Edition::Japan
    };
    let (_, path) = crate::tenchu2::menu::known_discs()
        .into_iter()
        .find(|(e, _)| *e == edition)
        .ok_or("Connect the Tenchu 2 disc used by this seed")?;
    let mut stage = crate::tenchu2::Sandbox::open(
        &path,
        None,
        Some(plan.mission - t2_base(edition)),
        Some(0x10),
    )?;
    stage.source_models = original;
    stage.load_seeded(assets, plan.options(language), plan.seed)
}
