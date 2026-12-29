//! Group 3 tasks advance while actor callbacks are suspended.
mod cut;
mod layer;
mod name;
mod ranbu;
mod sparks;
mod xray;
use super::Stealth;
use crate::{
    audio::Event as Sound,
    character::Character,
    enemy::Roster,
    game::{GameControl, Screen},
    input::{CIRCLE, Mapping, Port},
    mission::{GameMode, Mission},
    player::{Player, Resources},
};
use cut::Cut;
use name::Name;
use tenchu_assets::kurenai::ui::{Blend, Quad, SOLID};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Presentation {
    names: Vec<Name>,
    pauses: Vec<Pause>,
    impacts: u32,
    negates: Vec<Negate>,
    negative: bool,
    columns: Vec<i16>,
    cuts: Vec<Cut>,
    effects: Vec<u16>,
    sparks: sparks::Sparks,
    hidden: bool,
    pub(super) trim: bool,
    pub(super) flash: bool,
    pub(super) blur: u8,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Pause {
    frames: i16,
    letterbox: bool,
    drawn: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Negate {
    remaining: i16,
    actor: usize,
    action: i32,
}

impl GameControl {
    fn freeze(&mut self, acquire: bool) {
        if acquire {
            self.player_pauses = self.player_pauses.wrapping_add(1);
        }
        self.timer_stopped = true;
    }

    fn release(&mut self) {
        self.player_pauses = self.player_pauses.wrapping_sub(1).max(0);
        // The HSync bit isn't reference counted.
        self.timer_stopped = false;
    }
}

impl Mission {
    fn pause_allowed(&self) -> bool {
        if self.in_cutscene || self.game.continuing || self.game.screen != Screen::Playing {
            return false;
        }
        match self.mode {
            GameMode::BossPractice => matches!(self.game.episode_step, 50 | 51),
            GameMode::Survival if self.episode == 33 => self.game.episode_step == 16,
            GameMode::Survival => self.game.episode_step == 14,
            GameMode::Preview => false,
            _ => true,
        }
    }

    pub(crate) fn stealth_pause(&mut self, frames: i16, letterbox: bool) {
        self.game.freeze(self.pause_allowed());
        self.stealth.presentation.pauses.push(Pause {
            frames,
            letterbox,
            drawn: false,
        });
    }

    pub(crate) fn negate(&mut self, actor: &Character, remaining: i16) {
        self.game.freeze(true);
        let p = &mut self.stealth.presentation;
        p.negative = true;
        p.negates.push(Negate {
            remaining,
            actor: actor.id,
            action: actor.action,
        });
    }

    fn start_cut(&mut self, cut: Cut) {
        self.game.freeze(self.pause_allowed());
        self.stealth.presentation.hidden = true;
        self.stealth.presentation.cuts.insert(0, cut);
    }

    pub(crate) fn xray(&mut self, data: &Resources, kind: i16) {
        if kind != 3 || !self.particles.no_blood {
            self.start_cut(Cut::Xray(Box::new(xray::Xray::new(&data.stealth, kind))));
        }
    }

    pub(crate) fn cut_player(&mut self, data: &Resources) {
        if !self.particles.no_blood {
            self.ranbu(data, 0, 24);
        }
    }

    pub(crate) fn ranbu(&mut self, data: &Resources, enemy: u16, sequence: u8) {
        let task = ranbu::Ranbu::new(
            &data.stealth,
            self.episode,
            enemy,
            sequence,
            self.particles.no_blood,
        );
        self.start_cut(Cut::Ranbu(Box::new(task)));
    }

    pub(crate) fn cut_enemy(&mut self, side: i16, frames: i16, timer: &mut impl FnMut() -> u16) {
        if let Some(cut) = Cut::enemy(side, frames, &mut self.random, timer) {
            self.start_cut(cut);
        }
    }

    pub(crate) fn sword_slash(&mut self, kind: i16) {
        match kind {
            0 => self.start_cut(Cut::Slash(27)),
            1 => self.start_cut(Cut::Vertical(32)),
            2 => self.stealth.presentation.columns.insert(0, 164),
            _ => (),
        }
    }

    /// ZansatuStealthEnsyutu plays its cue at priority 20000, then
    /// schedules a priority 10 pause on the following tick.
    pub(crate) fn tick_assassinations(&mut self) {
        let count = std::mem::take(&mut self.stealth_effects);
        for _ in 0..self.stealth.presentation.impacts {
            self.stealth_pause(30, false);
        }
        for _ in 0..count {
            self.game.sound(Sound::Sound(0x14));
        }
        self.stealth.presentation.impacts = count;
    }
}

impl Stealth {
    pub fn blur(&self) -> u8 {
        self.presentation.blur
    }

    pub fn negate(&self) -> bool {
        self.presentation.negative
    }

    pub(crate) fn hide_hud(&self) -> bool {
        self.presentation.hidden
    }

    pub(crate) fn technique(&mut self, technique: u16, definition: u16) {
        self.presentation
            .names
            .insert(0, Name::new(technique, definition));
    }

    /// Priorities 10 to 12. A newly released pause resumes later tasks
    /// on the same tick, without revisiting the priority 9 event.
    pub fn tick_early(&mut self, game: &mut GameControl, port: &Port, mapping: Mapping) {
        let held = mapping.apply(port.digital.held) & CIRCLE != 0;
        let p = &mut self.presentation;
        if game.player_pauses != 0 {
            p.trim = false;
            p.flash = false;
        }
        p.pauses.retain_mut(|pause| {
            if held || pause.frames == 0 {
                game.release();
                return false;
            }
            pause.frames = pause.frames.wrapping_sub(1);
            pause.drawn = pause.letterbox;
            true
        });
        p.names.retain_mut(|n| n.tick(held));
        p.columns.retain_mut(|frames| {
            if *frames == 0 {
                return false;
            }
            *frames -= 1;
            if *frames == 156 {
                game.sound(Sound::Sound(0xc02));
            }
            true
        });
    }

    /// Priority 150, after the player and before GameCtrlTask.
    pub fn tick_negate(&mut self, game: &mut GameControl, player: &Player, roster: &Roster) {
        let p = &mut self.presentation;
        p.negates.retain_mut(|n| {
            n.remaining = n.remaining.wrapping_sub(1);
            if n.remaining <= 0
                || roster
                    .actor(Some(n.actor), player)
                    .is_none_or(|a| a.actor.action != n.action)
            {
                p.negative = false;
                game.release();
                return false;
            }
            true
        });
    }

    /// Priority 23002, after actor callbacks and particle updates.
    pub fn tick_cuts(&mut self, game: &mut GameControl, port: &Port, mapping: Mapping) {
        let held = mapping.apply(port.digital.held) & CIRCLE != 0;
        let released = mapping.apply(port.released) & CIRCLE != 0;
        let p = &mut self.presentation;
        p.cuts.retain_mut(|cut| {
            if !cut.tick(game, held, released, &mut p.effects) {
                game.release();
                p.hidden = false;
                return false;
            }
            true
        });
    }

    pub(crate) fn draw_stealth(
        &self,
        episode: i16,
        index: usize,
        paused: bool,
        out: &mut Vec<Quad>,
    ) {
        let p = &self.presentation;
        if !paused && p.trim {
            trim(out);
        }
        if !paused && p.flash {
            plate(out, [128, 128, 128, 64], Blend::Add);
        }
        if !paused && p.pauses.iter().any(|pause| pause.drawn) {
            trim(out);
        }
        for name in &p.names {
            name.draw(index, out);
        }
        for &frames in &p.columns {
            cut::columns(episode, frames, out);
        }
    }

    pub(crate) fn draw_cuts(&self, episode: i16, index: usize, visible: bool, out: &mut Vec<Quad>) {
        self.presentation
            .sparks
            .before(index, visible && !self.hide_hud(), out);
        for cut in &self.presentation.cuts {
            cut.draw(episode, index, out);
        }
        self.presentation.sparks.after(index, out);
    }
}

fn plate(out: &mut Vec<Quad>, color: [u8; 4], blend: Blend) {
    out.push(Quad::rect(
        SOLID,
        [0., 0., 512., 224.],
        [0.; 4],
        color,
        blend,
    ));
}

fn trim(out: &mut Vec<Quad>) {
    for (t, b) in [(0., 24.), (184., 250.)] {
        out.push(Quad::rect(
            SOLID,
            [0., t, 640., b],
            [0.; 4],
            [0, 0, 0, 255],
            Blend::Opaque,
        ));
    }
}

fn transform(q: &mut Quad, [cx, cy]: [f32; 2], angle: f32) {
    let (s, c) = angle.sin_cos();
    let fixed = |v: f32| (v * 16.) as i32 as f32 / 16.;
    q.xy = q.xy.map(|[x, y]| {
        [
            fixed(1792. + (c * x - s * y) + cx) - 1792.,
            fixed(1936. + (s * x + c * y) / 2. + cy) - 1936.,
        ]
    });
}

#[cfg(test)]
mod tests;
