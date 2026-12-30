use super::{Ability, Phase, Results};
use crate::mission::GameMode;
use tenchu_assets::kurenai::{
    menu::{Art, Screen},
    ui::{Blend, Quad, SOLID},
};

mod abilities;
pub(crate) use abilities::{ability_background, explanation};
mod panel;
mod rewards;

const FRAME: [f32; 4] = [0., 0., 512., 224.];

fn rect(page: usize, xy: [f32; 4], uv: [f32; 4]) -> Quad {
    Quad::rect(page, xy, uv, [128; 4], Blend::Alpha)
}

fn fixed(n: f32) -> f32 {
    (n * 16.).trunc() / 16.
}

fn button(out: &mut Vec<Quad>, art: &Art, index: usize, x: f32) {
    if index > 11 {
        out.push(art.results.abilities[index].quad(art, 20, 0));
    } else {
        let v = index as f32 * 20. + 0.5;
        out.push(rect(
            art.page(7),
            [x, 205., x + 128., 215.],
            [0., v, 128., v + 19.5],
        ));
    }
}

impl Results {
    pub fn screen(&self, costume: u8) -> Screen {
        match self.phase() {
            Phase::Score | Phase::Items => Screen::Results {
                hero: self.hero,
                rank: self.score.rank(),
                costume,
            },
            _ => Screen::Abilities {
                hero: self.hero,
                id: self.abilities.art_id,
            },
        }
    }

    pub fn draw(&self, art: &Art) -> Vec<Quad> {
        let mut out = Vec::new();
        match art.screen {
            Screen::Results { costume, .. } if self.screen(costume) == art.screen => {
                if self.panel.visible() {
                    self.score_panel(&mut out, art);
                }
                if self.rewards.active {
                    self.item_panel(&mut out, art);
                }
            }
            Screen::Abilities { .. } if self.screen(0) == art.screen => {
                if self.abilities.visible() {
                    self.ability_panel(&mut out, art);
                }
                if matches!(self.step, 703 | 999) {
                    match self.mode {
                        GameMode::AllMissions => {
                            for i in 0..4 {
                                button(&mut out, art, i, i as f32 * 128.);
                            }
                        }
                        GameMode::Story if self.next_episode != 100 => {
                            for i in 12..=14 {
                                button(&mut out, art, i, 0.);
                            }
                        }
                        _ => button(&mut out, art, 10, 204.),
                    }
                }
            }
            _ => (),
        }
        out
    }
}
