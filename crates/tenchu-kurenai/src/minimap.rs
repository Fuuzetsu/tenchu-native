//! The 25000 map task runs once per game tick, after stage and actor tasks.
//! Each player has their own Select toggle, search contacts and floor.
mod area;
mod draw;

use crate::{enemy::Roster, input::SELECT, mission::Mission, player::Player, world::World};
use tenchu_assets::kurenai::{minimap::Transform, ui::Quad};

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Phase {
    #[default]
    Closed,
    Opening,
    Open,
    Closing,
}

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
struct Contact {
    position: [f32; 2],
    found: bool,
    fading: bool,
    alpha: u8,
}

impl Contact {
    fn update(&mut self, position: Option<[f32; 2]>) {
        if let Some(position) = position {
            self.position = position;
            self.found = true;
            self.fading = false;
            self.alpha = self.alpha.saturating_add(4).min(128);
        } else {
            self.fading = (self.found || self.fading) && self.alpha != 0;
            self.found = false;
            if self.fading {
                self.alpha = self.alpha.saturating_sub(4);
            }
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Map {
    phase: Phase,
    alpha: u8,
    automatic: bool,
    visible: bool,
    radius: f32,
    angle: f32,
    pulse: f32,
    wave: u8,
    #[serde(with = "serde_big_array::BigArray")]
    contacts: [Contact; 64],
    // Cursor, rice and radar are projected before minimapSetBGAlpha
    // selects a new floor. Goals and episode markers use that new floor.
    transform: Transform,
    previous: Transform,
    frame: Cursor,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Cursor {
    position: [f32; 2],
    heading: f32,
    radius: f32,
    angle: f32,
    pulse: f32,
    wave: u8,
    search: bool,
}

impl Map {
    pub(crate) fn new(transform: Transform) -> Self {
        Self {
            phase: Phase::Closed,
            alpha: 0,
            automatic: false,
            visible: false,
            radius: 0.,
            angle: 0.,
            pulse: 1.,
            wave: 0,
            contacts: [Contact::default(); 64],
            transform,
            previous: transform,
            frame: Cursor::default(),
        }
    }

    pub(crate) fn close(&mut self) {
        self.phase = Phase::Closed;
        self.alpha = 0;
        self.visible = false;
    }

    fn toggle(&mut self, select: bool, search: bool) {
        match self.phase {
            Phase::Closed if select || search => {
                self.phase = Phase::Opening;
                self.alpha = 0;
                self.radius = 512.;
                self.automatic = search;
            }
            Phase::Opening => {
                self.alpha += 4;
                if self.alpha >= 128 {
                    self.alpha = 128;
                    self.phase = Phase::Open;
                }
            }
            Phase::Open if (select || self.automatic) && !search => {
                self.phase = Phase::Closing;
            }
            Phase::Closing => {
                if self.alpha == 0 {
                    self.phase = Phase::Closed;
                } else {
                    self.alpha -= 4;
                }
                if select || search {
                    self.phase = Phase::Opening;
                    self.radius = 512.;
                }
            }
            _ => {}
        }
    }

    fn scan(&mut self, player: &Player, m: &Mission, roster: &Roster) {
        if !self.frame.search {
            for marker in &mut self.contacts {
                marker.found = false;
                marker.fading = false;
            }
            return;
        }
        let mut found = [None; 64];
        if m.master.precaution < 8 {
            for slot in 0..roster.slot_count() {
                let Some(enemy) = roster.get(slot) else {
                    continue;
                };
                let c = &enemy.unit.actor;
                if c.flags & 0x4000 == 0
                    && matches!(c.motion, 10 | 9 | 144 | 262 | 73 | 70 | 75 | 77 | 79)
                    && c.stage_position
                        .distance_squared(player.actor.stage_position)
                        < 4_000_000.
                {
                    found[(slot + 1).min(63)] = Some([c.stage_position.x, c.stage_position.z]);
                }
            }
        }
        for (marker, position) in self.contacts.iter_mut().zip(found) {
            marker.update(position);
        }
    }

    fn tick(&mut self, player: &Player, m: &Mission, roster: &Roster, present: bool) {
        let paused = m.game.paused;
        self.visible = false;
        let search = player.searching_map();
        if present && !paused {
            self.toggle(player.input.buttons.pressed & SELECT != 0, search);
        }
        if self.phase == Phase::Closed
            || matches!(m.game.cutscene_shift(&player.actor), 5 | 7 | 2 | 4)
        {
            return;
        }
        // A shared scene may hide P2 before the map task runs. Its close
        // command still applies, even when this pad and cursor are inactive.
        if m.game.cutscene_status & 0xb7 != 0 {
            if !paused {
                self.close();
                self.radius = 0.;
            }
            return;
        }
        if !present {
            return;
        }
        self.visible = true;
        if paused {
            self.frame.pulse = self.pulse;
            return;
        }
        self.previous = self.transform;
        let p = player.actor.position;
        self.frame = Cursor {
            position: [p.x, p.z],
            heading: player.actor.rotation.y,
            radius: self.radius,
            angle: self.angle,
            pulse: self.pulse,
            wave: self.wave,
            search,
        };
        self.radius *= 0.92;
        self.angle += 0.08;
        if self.angle > std::f32::consts::TAU {
            self.angle -= std::f32::consts::TAU;
        }
        self.wave = (self.wave + 1) & 63;
        self.pulse *= 0.96;
        if self.pulse < 0.1 {
            self.pulse = 0.5;
        }
        self.scan(player, m, roster);
    }
}

impl World {
    pub(crate) fn tick_maps(&mut self) {
        let Some(layout) = &self.display.map_layout else {
            return;
        };
        for (index, map) in self.display.maps.iter_mut().enumerate() {
            let (player, hud, present) = if index == 0 {
                (&self.player, &mut self.display.hud, true)
            } else if let Some(partner) = self.partner.as_deref_mut() {
                if !partner.visible && map.is_none() {
                    continue;
                }
                (&partner.player, &mut partner.hud, partner.visible)
            } else {
                if let Some(map) = map {
                    map.visible = false;
                }
                continue;
            };
            let map = map.get_or_insert_with(|| Box::new(Map::new(layout.transform)));
            map.tick(player, &self.mission, &self.roster, present);
            if map.visible || (present && self.mission.game.paused) {
                let part = area::part(&self.stage, &self.mission, player.actor.stage_position);
                let background = area::background(
                    layout.transform,
                    &self.mission,
                    part,
                    self.streaming.markers_left == 0,
                    map.alpha,
                );
                map.transform = background.transform;
                if self.stage.episode == 32 {
                    map.visible &= self.tutorial.as_ref().is_some_and(|t| t.map_visible());
                }
                if map.visible {
                    hud.scrolls.refresh();
                }
            }
        }
    }

    pub fn minimap_quads(&self, index: usize, show_partner: bool) -> Vec<Quad> {
        let Some(layout) = self.display.map_layout.as_ref() else {
            return Vec::new();
        };
        let Some(map) = self
            .display
            .maps
            .get(index)
            .and_then(Option::as_deref)
            .filter(|m| m.visible)
        else {
            return Vec::new();
        };
        let pair = self
            .partner
            .as_deref()
            .filter(|p| p.separate_view(&self.mission));
        let (player, other) = match (index, pair) {
            (0, Some(p)) => (&self.player, Some(&p.player)),
            (1, Some(p)) => (&p.player, Some(&self.player)),
            (0, None) => (&self.player, None),
            _ => return Vec::new(),
        };
        let part = area::part(&self.stage, &self.mission, player.actor.stage_position);
        map.draw(self, layout, part, other.filter(|_| show_partner))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_map_can_reopen_during_close_and_resumes_search_fade() {
        let mut map = Map::new(Transform {
            offset: [0.; 2],
            origin: [0.; 2],
            scale: [1.; 2],
        });
        map.toggle(false, true);
        for _ in 0..32 {
            map.toggle(false, false);
        }
        assert_eq!(map.phase, Phase::Open);
        map.toggle(false, false);
        map.toggle(true, false);
        assert_eq!(map.alpha, 124);
        map.toggle(false, false);
        map.toggle(false, false);
        assert_eq!(map.phase, Phase::Closing);

        let contact = &mut map.contacts[1];
        for _ in 0..12 {
            contact.update(Some([512., -240.]));
        }
        contact.update(None);
        assert_eq!(contact.position, [512., -240.]);
        assert!(contact.fading);
        contact.update(Some([520., -240.]));
        assert_eq!(contact.alpha, 48);
        assert!(!contact.fading);
    }
}
