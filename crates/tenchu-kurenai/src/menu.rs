//! Front-end updates with resident textures. The host clocks and presents these
//! separately, including any requested sound or movie.
mod title;
use crate::{input::Port, random::Random, save::Save};
use tenchu_assets::kurenai::{
    menu::{Art, Sprite},
    save::Tables,
    ui::{Blend, Quad},
};
pub use title::{Choice, Title};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Music { id: u8, repeat: bool },
    StopMusic,
    Sound(u16, u8),
}

pub struct Tick<'a> {
    pub save: &'a mut Save,
    pub tables: &'a Tables,
    pub art: &'a Art,
    pub port: &'a Port,
    pub flags: &'a mut u32,
    pub random: &'a mut Random,
    pub timer: &'a mut dyn FnMut() -> u16,
    pub events: &'a mut Vec<Event>,
}

impl Tick<'_> {
    fn sound(&mut self, id: u16) {
        self.events.push(Event::Sound(id, 2));
    }

    fn fraction(&mut self) -> f32 {
        self.random.fraction((self.timer)())
    }

    fn integer(&mut self, n: i32) -> i32 {
        self.random.integer(n, (self.timer)())
    }
}

fn tint(alpha: f32) -> [u8; 4] {
    [128, 128, 128, alpha as u8]
}

fn sprite(page: usize, s: Sprite, at: [i16; 2], color: [u8; 4]) -> Quad {
    let [x, y] = at.map(f32::from);
    let [u, v] = s.uv.map(f32::from);
    let [w, h] = s.size.map(f32::from);
    Quad::rect(
        page,
        [x, y * 0.5, x + w, (y + h) * 0.5],
        [u + 0.5, v + 0.5, u + w - 1., v + h - 1.],
        color,
        Blend::Alpha,
    )
}
