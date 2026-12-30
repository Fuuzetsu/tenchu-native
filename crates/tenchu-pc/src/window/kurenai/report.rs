//! The same bounded, pre-tick diagnostic history used by the desktop games.
use super::{Campaign, Pad, Pads, Result, Session};
use crate::diagnostics::{self, Recent};
use serde::Serialize;
use serde_json::{Value, json};
use tenchu_kurenai::{character::Character, random::Random, world::World};

#[derive(Clone, Serialize)]
struct Input {
    buttons: u16,
    pressed: u16,
    left: [u8; 2],
    right: [u8; 2],
    walking: bool,
}

#[derive(Clone, Serialize)]
struct Hero {
    position: [f32; 3],
    health: f32,
    action: i32,
}

impl From<&Character> for Hero {
    fn from(actor: &Character) -> Self {
        Self {
            position: actor.position.to_array(),
            health: actor.life,
            action: actor.action,
        }
    }
}

fn players(world: &World) -> [Option<Hero>; 2] {
    [
        Some(Hero::from(&world.player.actor)),
        world.partner.as_ref().map(|p| Hero::from(&p.player.actor)),
    ]
}

#[derive(Clone, Serialize)]
pub(super) struct Frame {
    tick_before: u32,
    stage_ticks: u32,
    rng: Random,
    judgment: i16,
    pads: [Option<Input>; 2],
    players: [Option<Hero>; 2],
}

pub(super) fn record(
    recent: &mut Recent<Frame>,
    campaign: &Campaign,
    pads: &Pads,
    samples: [Option<Pad>; 2],
) {
    let Some(w) = campaign.world() else {
        return;
    };
    let m = &w.mission;
    recent.push(
        u64::from(w.stage.episode),
        u64::from(m.total_count),
        Frame {
            tick_before: m.total_count,
            stage_ticks: m.stage_ticks,
            rng: m.random,
            judgment: m.game.judgment,
            pads: std::array::from_fn(|i| {
                samples[i].map(|p| Input {
                    buttons: p.buttons,
                    pressed: pads.ports[i].digital.pressed,
                    left: p.left,
                    right: p.right,
                    walking: pads.ports[i].walk_modifier,
                })
            }),
            players: players(w),
        },
    );
}

impl Session {
    fn report_state(&self) -> Value {
        let mut game = self.campaign.diagnostic();
        if let Some(world) = self.campaign.world() {
            game["players"] = json!(players(world));
            game["rng"] = json!(world.mission.random);
            game["partner_visible"] = json!(world.partner.as_ref().is_some_and(|p| p.visible));
        }
        let slot = self.network_view();
        json!({
            "engine":"tenchu-kurenai",
            "disc":{"edition":"PS2 SLPS-25384","executable_sha256":tenchu_assets::kurenai::EXECUTABLE},
            "game":game,
            "input_encoding":"PS2 ports before each tick. A disconnected pad is null. Bits 0 to 15 are L2, R2, L1, R1, Triangle, Circle, Cross, Square, Select, L3, R3, Start, Up, Right, Down, Left. Stick axes run from 0 to 255, positive right and down. Online inputs are confirmed pairs.",
            "runtime":{
                "paused":self.paused, "focused":self.focused, "audio_active":self.audio.is_some(),
                "menu_open":self.panel.open, "launcher":self.launcher.is_some(),
                "online_slot":slot, "death_hold":self.holding_death(),
            }
        })
    }

    pub(super) fn report(&self) -> Result<Vec<u8>> {
        let mut report = diagnostics::report(&self.settings, &self.debug, &self.controls);
        if let Value::Object(state) = self.report_state() {
            report.as_object_mut().unwrap().extend(state);
        }
        report["randomizer"] = json!(self.campaign.challenge.as_ref().map(|seed| &seed.run));
        report["runtime"]["performance"] = self.performance.diagnostic_snapshot();
        report["recent_inputs"] = json!(self.recent);
        report["recording_source"] = self.rewind.source_report();
        report["notes"][2] = json!("Positions use PS2 floating point world coordinates.");
        diagnostics::finish(report, &self.settings, self.store.path.parent())
    }

    pub(super) fn crash_frame(&self) {
        let world = self.campaign.world();
        diagnostics::crash::frame(
            (
                "tenchu-kurenai",
                self.campaign.generation,
                world.map(|w| w.stage.episode),
                self.paused,
                self.panel.open,
                self.multiplayer.active(),
            ),
            world.map_or(0, |w| u64::from(w.mission.total_count)),
            &self.settings,
            &self.store.path,
            || (self.report_state(), self.recent.clone()),
        );
    }
}
