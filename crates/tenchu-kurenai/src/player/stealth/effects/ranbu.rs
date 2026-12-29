//! Four independently timed pieces use the victim-specific tile origins.
mod motion;
use super::{GameControl, Sound, layer::Layer};
use crate::save::mission_number;
use tenchu_assets::kurenai::{
    stealth::{Tables, Tile},
    ui::{Quad, RANBU, RELOADED},
};

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Ranbu {
    player: bool,
    frames: i16,
    pieces: Vec<Piece>,
    played: bool,
    restricted: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Piece {
    id: u8,
    timers: [i16; 4],
    uv: [f32; 4],
    layer: Layer,
}

impl Ranbu {
    pub(super) fn new(
        tables: &Tables,
        episode: i16,
        enemy: u16,
        sequence: u8,
        restricted: bool,
    ) -> Self {
        let sequence = if sequence <= 24 { sequence } else { 0 };
        let variant = if episode == 32 {
            0
        } else {
            tables.enemies[usize::from(mission_number(episode as u8))]
                .iter()
                .position(|&id| id == i32::from(enemy))
                .map_or(0, |i| i % 3)
        };
        let pieces = tables.sequences[usize::from(sequence)]
            .iter()
            .copied()
            .filter(|&id| id >= 0)
            .map(|id| Piece::new(id as u8, &tables.tiles[id as usize], variant))
            .collect();
        Self {
            player: sequence == 24,
            frames: 30,
            pieces,
            played: false,
            restricted,
        }
    }

    pub(super) fn tick(
        &mut self,
        game: &mut GameControl,
        released: bool,
        effects: &mut Vec<u16>,
    ) -> bool {
        if self.frames == 0 || (!self.player && released) {
            return false;
        }
        self.frames -= 1;
        for part in &mut self.pieces {
            if part.layer.phase == 0
                && !self.restricted
                && let Some(effect) = part.effect()
            {
                effects.push(effect);
            }
            if let Some(sound) = part.tick()
                && !self.played
            {
                game.sound(Sound::Sound(sound));
                self.played = true;
            }
        }
        true
    }

    pub(super) fn draw(&self, index: usize, out: &mut Vec<Quad>) {
        let page = if self.player {
            RELOADED + 8
        } else {
            RANBU[index]
        };
        for part in &self.pieces {
            let mut uv = part.uv;
            if part.id == 40 && self.frames < 25 {
                let width = uv[2] - uv[0] + 1.;
                uv[0] += width;
                uv[2] += width;
            }
            let mut quad = part.layer.quad(page, uv, part.layer.scale);
            if part.id == 13 && self.frames < 26 {
                quad.xy[1][1] += 16. * f32::from((25 - self.frames).min(2));
                quad.xy[0][1] = quad.xy[1][1];
            }
            out.push(quad);
        }
    }
}

impl Piece {
    fn new(id: u8, tile: &Tile, variant: usize) -> Self {
        let [u, v] = tile.origin[variant];
        let mut uv = [u, v, u + tile.width - 1., v + tile.height - 1.];
        if matches!(id, 7 | 10 | 14 | 17 | 29 | 33) {
            uv.swap(0, 2);
        }
        if id == 26 {
            uv.swap(1, 3);
        }
        let layer = Layer {
            w: 0.5 * tile.width,
            h: 0.75 * (0.5 * tile.height),
            scale: tile.scale,
            ..Default::default()
        };
        Self {
            id,
            timers: tile.timers,
            uv,
            layer,
        }
    }

    fn effect(&self) -> Option<u16> {
        Some(match self.id {
            1 => 0xdd,
            4 | 17 => 0xd6,
            7 | 20 => 0xd5,
            10 | 23 => 0xd3,
            12 => 0xdc,
            14 => 0xd7,
            26 => 0xd4,
            29 => 0xdb,
            30 => 0xda,
            33 => 0xd8,
            34 => 0xd9,
            39 => 0xde,
            _ => return None,
        })
    }

    fn tick(&mut self) -> Option<u16> {
        let p = &mut self.layer;
        let cue = motion::move_part(p, self.id);
        // A movement phase also runs on its zero frame.
        if p.phase != 0 && p.timer != 0 {
            p.timer -= 1;
        } else if p.phase < 5 {
            if p.phase < 4 {
                p.timer = self.timers[usize::from(p.phase)];
            }
            p.phase += 1;
        }
        cue
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Request;
    fn tables() -> Tables {
        let tile = Tile {
            width: 128.,
            height: 128.,
            origin: [[0.5, 0.5], [12.5, 7.5], [20.5, 30.5]],
            scale: 4.,
            timers: [1, 2, 2, 25],
        };
        let mut tables = Tables {
            tiles: [tile; 44],
            sequences: [[-1; 4]; 25],
            enemies: [[0; 9]; 14],
            xray: [Default::default(); 8],
        };
        tables.sequences[0] = [1, 2, -1, -1];
        tables.sequences[24] = [40, 41, 42, 43];
        tables.enemies[1][2] = 28;
        tables
    }

    #[test]
    fn player_cut_ignores_release_swaps_atlas_and_plays_one_cue() {
        let mut r = Ranbu::new(&tables(), 0, 0, 24, false);
        let mut game = GameControl::default();
        for t in 1..=30 {
            let mut out = Vec::new();
            assert!(r.tick(&mut game, true, &mut Vec::new()));
            r.draw(0, &mut out);
            assert_eq!(out.len(), 4);
            assert_eq!(out[0].slot(), Some(8));
            assert_eq!(out[0].uv[0][0], if t <= 5 { 0.5 } else { 128.5 });
        }
        assert!(!r.tick(&mut game, false, &mut Vec::new()));
        assert_eq!(game.requests, [Request::Audio(Sound::Sound(0x11))]);
    }

    #[test]
    fn enemy_variant_and_zero_countdown_precede_phase_switch() {
        let mut r = Ranbu::new(&tables(), 0, 28, 0, false);
        let mut game = GameControl::default();
        let mut effects = Vec::new();
        for _ in 0..3 {
            assert!(r.tick(&mut game, false, &mut effects));
        }
        let mut out = Vec::new();
        r.draw(1, &mut out);
        assert_eq!(out[0].uv[0], [20.5, 30.5]);
        assert_eq!(out[0].slot(), Some(203));
        assert_eq!(effects, [0xdd]);
        assert!(game.requests.is_empty());
        assert!(r.tick(&mut game, false, &mut effects));
        assert_eq!(game.requests, [Request::Audio(Sound::Sound(0x10))]);
        assert!(!r.tick(&mut game, true, &mut effects));
    }
}
