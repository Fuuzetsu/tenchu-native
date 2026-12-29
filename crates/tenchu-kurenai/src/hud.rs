//! Cockpit and inventory tasks. Tick these at their original priorities.
//! Rebuilding the draw list has no effect on timers, inputs, score or RNG.
use crate::{
    Assets,
    enemy::Roster,
    mission::{HitEvent, Mission},
    player::Player,
    projection::Projection,
};
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{
        hud::HudData,
        items::Items,
        ui::{Blend, Quad},
    },
};

mod fire;
mod inventory;
mod life;
mod sensor;

#[derive(serde::Serialize)]
pub struct Hud {
    #[serde(skip)]
    pub data: HudData,
    pub(crate) scrolls: crate::particles::Scrolls,
    visible: bool,
    frames: u8,
    life: life::PlayerLife,
    enemies: life::Enemies,
    sensor: sensor::Sensor,
    items: inventory::ItemsDisplay,
}

#[derive(serde::Deserialize)]
pub(crate) struct HudSnapshot {
    scrolls: crate::particles::Scrolls,
    visible: bool,
    frames: u8,
    life: life::PlayerLife,
    enemies: life::Enemies,
    sensor: sensor::Sensor,
    items: inventory::ItemsDisplay,
}

impl Hud {
    pub(crate) fn restore(&mut self, state: HudSnapshot) {
        self.scrolls = state.scrolls;
        self.visible = state.visible;
        self.frames = state.frames;
        self.life = state.life;
        self.enemies = state.enemies;
        self.sensor = state.sensor;
        self.items = state.items;
    }
}

fn visible(m: &Mission, show: bool) -> bool {
    show && m.game.cutscene_status & 1 == 0
}

impl Hud {
    pub fn load(assets: &Assets<impl ReadAt>, maximum_life: f32) -> Result<Self> {
        Ok(Self {
            data: assets.hud()?,
            scrolls: Default::default(),
            visible: false,
            frames: 0,
            life: life::PlayerLife::new(maximum_life),
            enemies: Default::default(),
            sensor: Default::default(),
            items: Default::default(),
        })
    }

    /// Call after damage handling, before the next tick clears hit_events.
    pub fn queue(&mut self, m: &Mission, roster: &Roster) {
        for &event in &m.hit_events {
            if let HitEvent::LifeGauge { actor, reset } = event
                && let Some(enemy) = actor.checked_sub(0x100).and_then(|id| roster.get(id))
            {
                self.enemies
                    .request(enemy.state.placement as u16, &enemy.unit.actor, reset);
            }
        }
    }

    pub(crate) fn reset_life(&mut self, maximum: f32) {
        self.life = life::PlayerLife::new(maximum);
    }

    pub fn reset_enemies(&mut self) {
        self.enemies = Default::default();
    }

    /// GameItemSelectDispTask reads this tick's g_padRepeat, but the player's
    /// preceding held and newly pressed buttons.
    pub fn tick_items(
        &mut self,
        m: &mut Mission,
        player: &mut Player,
        items: &Items,
        show: bool,
        repeat: u16,
    ) -> Result<()> {
        self.items.tick(m, player, items, visible(m, show), repeat)
    }

    pub fn tick(&mut self, m: &mut Mission, show: bool, timer: &mut impl FnMut() -> u16) {
        self.visible = visible(m, show);
        if m.game.paused {
            return;
        }
        self.frames = self.frames.saturating_add(1);
        if self.visible {
            self.life.tick(&m.player_life);
        }
        self.enemies.tick(self.visible);
        self.sensor.tick(m, self.visible, timer);
    }

    pub fn quads(
        &self,
        m: &Mission,
        player: &Player,
        roster: &Roster,
        projection: &Projection,
    ) -> Vec<Quad> {
        if m.stealth.hide_hud() {
            return Vec::new();
        }
        self.quads_with_lock(&m.lock_gauge, player, roster, projection)
    }

    pub(crate) fn quads_with_lock(
        &self,
        gauge: &crate::player::LockGauge,
        player: &Player,
        roster: &Roster,
        projection: &Projection,
    ) -> Vec<Quad> {
        let mut output = Vec::new();
        self.items.draw(&self.data, player, &mut output);
        if !self.visible {
            return output;
        }
        // InitializeCockpitTask switches to CockpitMainTask on its second tick.
        if self.frames > 2 {
            output.push(sprite(
                2,
                [16., 181., 154., 213.],
                [0., 0., 173., 63.],
                [128; 4],
            ));
        }
        life::lock(&self.data, gauge, roster, projection, &mut output);
        self.enemies.draw(&self.data, &mut output);
        self.life.draw(&mut output);
        self.sensor.draw(&self.data, &mut output);
        output.extend_from_slice(&self.scrolls.quads);
        output
    }
}

fn sprite(page: usize, xy: [f32; 4], uv: [f32; 4], color: [u8; 4]) -> Quad {
    Quad::rect(page, xy, uv, color, Blend::Alpha)
}

fn number(
    output: &mut Vec<Quad>,
    data: &HudData,
    [x, y]: [i32; 2],
    mut value: i32,
    tall: bool,
    color: [u8; 4],
) {
    let mut previous = 0;
    for (i, divisor) in [100, 10, 1].into_iter().enumerate() {
        let digit = value / divisor;
        value -= digit * divisor;
        if i != 2 && previous == 0 && digit == 0 {
            continue;
        }
        let digits: &[_] = if tall { &data.tall } else { &data.small };
        let Some(&uv) = digits.get(digit as usize) else {
            continue;
        };
        let left = x + i as i32 * 8;
        let height = if tall { 10 } else { 6 };
        output.push(sprite(
            0,
            [left, y, left + 8, y + height].map(|v| v as f32),
            uv,
            color,
        ));
        // DispCockpitNumber reuses the digit register for screen X.
        previous = left + 0x700;
    }
}
