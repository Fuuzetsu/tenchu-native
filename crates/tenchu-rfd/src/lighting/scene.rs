//! A cutscene can attach a flame without changing the corresponding lamp.
use super::bank::{Bank, Light};
use crate::flames::Lists;
use bytemuck::{Pod, Zeroable};
use tenchu_assets::Result;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Command {
    tag: u32,
    position: [f32; 3],
    color: [f32; 3],
    radius: f32,
}

impl Command {
    pub fn apply(self, bank: &mut Bank, lists: &mut Lists) -> Result<()> {
        let slot = (self.tag >> 16) & 255;
        let flags = match self.tag & 0xffff {
            1 => {
                lists.groups[1].add(self.position.into(), slot as i16)?;
                0x8000
            }
            2 => {
                lists.groups[2].add(self.position.into(), 0)?;
                0x4000
            }
            _ => 0,
        };
        if self.tag >> 24 != 0 {
            bank.set(
                slot as usize,
                Light::new(self.position, self.color, self.radius, true, flags),
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_the_attachment_alone_keeps_the_previous_lamp() {
        let mut bank = Bank::default();
        let mut lists = Lists::default();
        let mut command = Command {
            tag: 0x01060002,
            position: [12., 10., 9.],
            color: [0.5, 1., 0.],
            radius: 3.,
        };
        command.apply(&mut bank, &mut lists).unwrap();
        command.position[1] = 25.;
        command.tag = 0x00060001;
        command.apply(&mut bank, &mut lists).unwrap();
        assert_eq!(bank.lights[6].position[1], 10.);
        assert_eq!(bank.lights[6].flags, 0x4000);
        assert_eq!(lists.groups[1].positions[0].y, 25.);
        assert_eq!(lists.groups[1].lights[0], 6);
    }
}
