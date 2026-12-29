//! Group 3 tasks advance while actor callbacks are suspended.
mod name;
use super::Stealth;
use crate::input::{CIRCLE, Mapping, Port};
use name::Name;
use tenchu_assets::kurenai::ui::{Blend, Quad, SOLID};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Presentation {
    names: Vec<Name>,
    pub(super) trim: bool,
    pub(super) flash: bool,
}

impl Stealth {
    pub(crate) fn technique(&mut self, technique: u16, definition: u16) {
        self.presentation
            .names
            .push(Name::new(technique, definition));
    }

    pub(crate) fn tick_names(&mut self, port: &Port, mapping: Mapping) {
        let held = mapping.apply(port.digital.held) & CIRCLE != 0;
        self.presentation.names.retain_mut(|n| n.tick(held));
    }

    pub(crate) fn draw_stealth(&self, index: usize, paused: bool, out: &mut Vec<Quad>) {
        let p = &self.presentation;
        if !paused && p.trim {
            trim(out);
        }
        if !paused && p.flash {
            out.push(Quad::rect(
                SOLID,
                [0., 0., 512., 224.],
                [0.; 4],
                [128, 128, 128, 64],
                Blend::Add,
            ));
        }
        for name in &p.names {
            name.draw(index, out);
        }
    }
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
