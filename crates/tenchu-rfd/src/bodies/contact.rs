//! Stage actors push against the first qualifying cylinder. Players test
//! the other controller first, enemies can also touch both players.
use super::{Contacts, Id, bridge::read};
use crate::actors::fall::offset_point as offset;
use crate::{actors::flags, host::Memory, math::wrap};
use bytemuck::bytes_of;
use tenchu_assets::Result;

const COMBAT: u32 = 1228;
const PLAYER: u32 = 0x1000000;
const OTHER: u32 = 0x2000000;
const HEAD_ON: u32 = 0x4000000;
const MOVE: u32 = 632;

fn priority(ram: &Memory<'_>, actor: Id) -> Result<u8> {
    let kind = ram.read::<u32>(actor + 816)?;
    Ok(2 * u8::from(ram.read::<i16>(kind + 92)? == 2)
        + u8::from(crate::arena::is_player(ram.read::<u8>(actor + 915)?)))
}

fn push(ram: &mut Memory<'_>, a: Id, b: Id) -> Result<()> {
    let resist = priority(ram, a)? > priority(ram, b)?;
    let mut movement = ram.read::<[f32; 4]>(a + MOVE)?;
    if ram.read::<u32>(a + 800)? & 12 != 0 {
        movement[0] = 0.;
        movement[2] = 0.;
        return ram.write(a + MOVE, bytes_of(&movement));
    }
    let [x, y, z] = ram.read::<[f32; 3]>(a + 32)?;
    let [bx, by, bz] = ram.read::<[f32; 3]>(b + 32)?;
    let (dx, dy, dz) = (bx - x, by - y, bz - z);
    let ar = ram.read::<f32>(a + 64)?;
    let br = ram.read::<f32>(b + 64)?;
    let separation = dx * dx + dy * dy + dz * dz - (br * br + ar * ar);
    let strength = separation.abs().sqrt() * 0.05;
    let flags = ram.read::<u32>(a + 796)?;
    let delta = if flags & 16 != 0 {
        let mut previous = ram.read::<[f32; 4]>(a + 616)?;
        // The yielding path discards the adjusted previous position.
        if resist && flags & 64 != 0 {
            offset(ram, a, &mut previous)?;
        }
        [x - previous[0], z - previous[2]]
    } else {
        [movement[0], movement[2]]
    };
    if resist && strength > 2. {
        movement[0] -= delta[0] * 0.6;
        movement[2] -= delta[1] * 0.6;
    } else {
        let angle = wrap(dx.atan2(dz));
        let force = [-angle.sin() * strength, -angle.cos() * strength];
        for i in 0..2 {
            movement[2 * i] -= if resist {
                0. - force[i] + delta[i] * 0.6
            } else {
                delta[i] * 0.8 - force[i]
            };
        }
    }
    ram.write(a + MOVE, bytes_of(&movement))
}

fn mark_player(ram: &mut Memory<'_>, a: Id) -> Result<()> {
    if ram.read::<u32>(a + COMBAT)? & 0x8000000 == 0 {
        flags(ram, a + COMBAT, 0, PLAYER)?;
    }
    Ok(())
}

impl Contacts {
    fn player_indices(&self, split: bool) -> std::ops::Range<usize> {
        let expanded = self.players[3..].iter().any(|&p| p != 0) || !split && self.players[1] != 0;
        0..if expanded {
            self.players.len()
        } else {
            1 + usize::from(split)
        }
    }

    pub(super) fn player_contact(
        &self,
        ram: &Memory<'_>,
        a: Id,
        index: usize,
    ) -> Result<Option<(Id, i16)>> {
        let player = self.players[index];
        if player == 0 {
            return Ok(None);
        }
        let body = read(ram, player)?;
        Ok(
            (body.category != 0 && read(ram, a)?.overlaps(&body))
                .then_some((player, body.category)),
        )
    }

    pub(crate) fn item_contact(
        &self,
        ram: &Memory<'_>,
        item: Id,
        players: u32,
        split: bool,
    ) -> Result<Id> {
        for index in self.player_indices(split) {
            let player = ram.read::<u32>(players + index as u32 * 4)?;
            if player != 0
                && ram.read::<u32>(player + 800)? & 0x200000 == 0
                && let Some((other, _)) = self.player_contact(ram, item, index)?
            {
                return Ok(other);
            }
        }
        Ok(self
            .find(item, true, |id| read(ram, id))?
            .map_or(0, |(id, _)| id))
    }

    fn touch_player(&self, ram: &mut Memory<'_>, a: Id, index: usize) -> Result<bool> {
        let player = self.players[index];
        if player != 0
            && ram.read::<u32>(player + 800)? & 0x200000 == 0
            && let Some((other, _)) = self.player_contact(ram, a, index)?
        {
            push(ram, a, other)?;
            mark_player(ram, a)?;
            return Ok(true);
        }
        Ok(false)
    }

    pub(crate) fn resolve(
        &self,
        ram: &mut Memory<'_>,
        a: Id,
        player: bool,
        split: bool,
    ) -> Result<()> {
        let disabled = ram.read::<u32>(a + COMBAT)? & 64 != 0;
        if disabled && !player {
            return Ok(());
        }
        let [x, y, z] = ram.read::<[f32; 3]>(a + 600)?;
        let [dx, dy, dz] = ram.read::<[f32; 3]>(a + MOVE)?;
        let mut position = [x + dx, y + dy, z + dz, 1.];
        if player && ram.read::<u32>(a + 796)? & 64 != 0 {
            offset(ram, a, &mut position)?;
        }
        ram.write(a + 32, bytes_of(&position))?;
        if player {
            flags(ram, a + COMBAT, OTHER | PLAYER, 0)?;
            if disabled {
                return Ok(());
            }
            for index in self.player_indices(split) {
                if self.players[index] != a && self.touch_player(ram, a, index)? {
                    return Ok(());
                }
            }
        }
        if let Some((other, 100..=9999)) = self.find(a, !player, |id| read(ram, id))? {
            push(ram, a, other)?;
            if player {
                mark_player(ram, other)?;
            } else {
                let delta = (ram.read::<f32>(other + 52)? - ram.read::<f32>(a + 52)?).abs();
                let head_on = (2.792527..=3.4906585).contains(&delta);
                flags(
                    ram,
                    a + COMBAT,
                    HEAD_ON,
                    OTHER | if head_on { HEAD_ON } else { 0 },
                )?;
            }
        }
        if !player {
            for index in self.player_indices(split) {
                self.touch_player(ram, a, index)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_resisting_actor_includes_the_previous_forward_offset() -> Result<()> {
        let mut ram = Memory(&mut [0; 4096]);
        let a = 64;
        let b = 1664;
        ram.write(a + 816, bytes_of(&3300u32))?;
        ram.write(b + 816, bytes_of(&3500u32))?;
        ram.write(a + 64, bytes_of(&3f32))?;
        ram.write(b + 64, bytes_of(&4f32))?;
        ram.write(b + 32, bytes_of(&[0f32, 0., 5., 1.]))?;
        ram.write(a + 796, bytes_of(&80u32))?;
        ram.write(a + 852, bytes_of(&10f32))?;
        ram.write(a + 616, bytes_of(&[0f32, 0., -10., 1.]))?;
        push(&mut ram, a, b)?;
        assert_eq!(ram.read::<f32>(a + MOVE + 8)?, -8.);
        ram.write(3300 + 92, bytes_of(&2i16))?;
        ram.write(a + MOVE, &[0; 16])?;
        push(&mut ram, a, b)?;
        assert_eq!(ram.read::<f32>(a + MOVE + 8)?, -12.);
        Ok(())
    }
}
