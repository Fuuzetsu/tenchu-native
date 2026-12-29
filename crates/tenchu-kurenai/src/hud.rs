//! Cockpit and inventory tasks. Tick these at their original priorities.
//! Rebuilding the draw list has no effect on timers, inputs, score or RNG.
use crate::{
    Assets,
    camera::Camera,
    enemy::Roster,
    mission::{HitEvent, Mission},
    player::Player,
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
mod wounds;

/// A display-only adjustment in native 512 by 224 coordinates. A wider
/// frame extends equally far beyond the left and right edges.
#[derive(Clone, Copy)]
pub struct Layout {
    pub margin: f32,
    pub scale: f32,
    pub bleeding_details: bool,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            margin: 0.,
            scale: 1.,
            bleeding_details: false,
        }
    }
}

impl Layout {
    fn place(self, quads: &mut [Quad], [x, y]: [f32; 2], shift: f32) {
        if self.scale == 1. && shift == 0. {
            return;
        }
        for p in quads.iter_mut().flat_map(|q| &mut q.xy) {
            p[0] += shift + (p[0] - x) * (self.scale - 1.);
            p[1] += (p[1] - y) * (self.scale - 1.);
        }
    }
}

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
    // The 0x30 startup read has glbInfoDispCtrl set until CUTMAN resumes play.
    show && m.game.cutscene_status & 0x31 == 0 && !m.stealth.hide_hud()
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
            if let HitEvent::LifeGauge {
                actor,
                life,
                previous,
                poison,
            } = event
                && let Some(enemy) = actor.checked_sub(0x100).and_then(|id| roster.get(id))
            {
                // Placement and maximum are constant for a running enemy.
                // Damage and poison may have changed since the request.
                self.enemies.request(
                    enemy.state.placement as u16,
                    enemy.unit.actor.maximum_life,
                    life,
                    previous.unwrap_or(life),
                    poison,
                );
            }
        }
    }

    pub(crate) fn reset_life(&mut self, maximum: f32) {
        self.life = life::PlayerLife::new(maximum);
    }

    pub(crate) fn reset_enemies(&mut self, m: &mut Mission) {
        // ResetEnemyLifeGame clears the fresh requests as well as the past list.
        m.hit_events
            .retain(|e| !matches!(e, HitEvent::LifeGauge { .. }));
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
        if m.game.paused || m.game.player_pauses != 0 {
            // player_pause submits the actor and shadow without any aiming mark.
            player.reticle = None;
        }
        self.items.tick(m, player, items, visible(m, show), repeat)
    }

    pub(crate) fn tick_lock(&self, m: &mut Mission, roster: &Roster, camera: &Camera) {
        let paused = m.game.paused || m.game.player_pauses != 0;
        m.lock_gauge.tick(roster, paused, self.data.lock_point, || {
            camera.projection(&m.quake)
        });
    }

    pub(crate) fn suspend(&mut self) {
        self.visible = false;
        self.items.suspend();
    }

    pub fn tick(&mut self, m: &mut Mission, show: bool, timer: &mut impl FnMut() -> u16) {
        self.visible = visible(m, show);
        if m.game.paused || m.game.player_pauses != 0 {
            if self.visible {
                self.life.pause(&m.player_life);
                self.sensor.pause(m);
            }
            return;
        }
        self.frames = self.frames.saturating_add(1);
        if self.visible {
            self.life.tick(&m.player_life);
        }
        self.enemies.tick(self.visible);
        self.sensor.tick(m, self.visible, timer);
    }

    pub fn quads(&self, m: &Mission, player: &Player) -> Vec<Quad> {
        self.placed(m, player, Layout::default())
    }

    pub fn placed(&self, m: &Mission, player: &Player, layout: Layout) -> Vec<Quad> {
        if m.stealth.hide_hud() {
            return Vec::new();
        }
        self.quads_with_lock(&m.lock_gauge, player, layout)
    }

    pub(crate) fn quads_with_lock(
        &self,
        gauge: &crate::player::LockGauge,
        player: &Player,
        layout: Layout,
    ) -> Vec<Quad> {
        let mut output = Vec::new();
        self.items
            .draw(&self.data, &player.actor.wound, &mut output);
        layout.place(&mut output, [512., 224.], layout.margin);
        if !self.visible {
            return output;
        }
        let frame = output.len();
        // InitializeCockpitTask switches to CockpitMainTask on its second tick.
        if self.frames > 2 {
            output.push(sprite(
                2,
                [16., 181., 154., 213.],
                [0., 0., 173., 63.],
                [128; 4],
            ));
        }
        layout.place(&mut output[frame..], [0., 224.], -layout.margin);
        life::lock(gauge, layout, &mut output);
        let bars = output.len();
        self.enemies.draw(&self.data, &mut output);
        // Up to five consecutive enemy bars share the same row.
        let mut fit = layout;
        if fit.scale > 1. {
            let right = output[bars..].iter().map(|q| q.xy[1][0]).fold(0., f32::max);
            fit.scale = fit.scale.min((512. + 2. * layout.margin) / (right + 8.));
        }
        fit.place(&mut output[bars..], [0., 0.], -layout.margin);
        let life = output.len();
        self.life.draw(&mut output);
        if let Some(state) = player.actor.wound.state() {
            wounds::status(&mut output, &self.data, state, layout.bleeding_details);
        }
        layout.place(&mut output[life..], [0., 224.], -layout.margin);
        // Priority 11 visits the newer lock and life tasks before the cursor.
        let cursor = output.len();
        if !player.actor.wound.selected() {
            self.items.draw_cursor(&mut output);
        }
        layout.place(&mut output[cursor..], [512., 224.], layout.margin);
        let sensor = output.len();
        self.sensor.draw(&self.data, &mut output);
        layout.place(&mut output[sensor..], [0., 224.], -layout.margin);
        if let Some(hit) = player.reticle {
            let value = if hit { 208 } else { 80 };
            let mut q = sprite(
                4,
                [240., 104., 272., 120.],
                [225., 33., 255., 63.],
                [value, value, value, 198],
            );
            layout.place(std::slice::from_mut(&mut q), [256., 112.], 0.);
            output.push(q);
        }
        let scrolls = output.len();
        output.extend_from_slice(&self.scrolls.quads);
        layout.place(&mut output[scrolls..], [512., 0.], layout.margin);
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
        output.push(
            sprite(
                0,
                [left, y, left + 8, y + height].map(|v| v as f32),
                uv,
                color,
            )
            .glyph(),
        );
        // DispCockpitNumber reuses the digit register for screen X.
        previous = left + 0x700;
    }
}
