//! The pause codes open a selector for each player. Rows reflect the
//! previous selection, but the cursor moves on the same draw as the input.
use super::*;
use crate::{graphics::text::Style, results::Stats};

const NINJA: [u16; 11] = [8, 0x10, 0x20, 1, 0x100, 2, 4, 0x80, 0x2000, 0x4000, 0x200];
const TESSHU: [u16; 8] = [0x40, 0x400, 1, 0x100, 2, 0x2000, 0x4000, 0x800];

fn select(cursor: &mut i32, skills: &mut u16, masks: &[u16], repeat: u32, pressed: u32) {
    *cursor -= i32::from(repeat & u32::from(Pad::UP) != 0);
    *cursor += i32::from(repeat & u32::from(Pad::DOWN) != 0);
    // Selection precedes wrapping. At either edge a simultaneous A
    // press can address the word outside the game's mask array.
    if pressed & u32::from(Pad::A) != 0
        && let Some(&mask) = masks.get(*cursor as usize)
    {
        *skills ^= mask;
    }
    if *cursor >= masks.len() as i32 {
        *cursor = 0;
    } else if *cursor < 0 {
        *cursor = masks.len() as i32 - 1;
    }
}

impl<S: ReadAt> Tick<'_, '_, S> {
    pub(super) fn abilities(&mut self, player: usize) -> Result<bool> {
        let io = self.io;
        let flags = self.flags()?;
        let character = self.ram.read::<[Stats; 2]>(io.stats)?[player].character as usize;
        let masks: &[u16] = match character {
            0 | 1 => &NINJA,
            2 => &TESSHU,
            _ => return Ok(true),
        };
        let x = if flags & SPLIT == 0 {
            164
        } else if player == 0 {
            40
        } else {
            344
        };
        let y = if flags & 0x0800_0000 == 0 { 60 } else { 68 };
        let addr = io.skills + 2 * player as u32;
        let mut skills = self.ram.read::<u16>(addr)?;
        let hud = &self.host.files.hud;
        let labels = &hud.abilities;
        let g = &mut self.host.graphics;
        let mut draw = |x, y, bytes: &[u8], color| {
            g.text.colored(
                &mut g.queue,
                &hud.font,
                bytes,
                Style {
                    x,
                    y,
                    size: 3,
                    color,
                },
                false,
                io.language == 0,
            )
        };
        draw(x, y - 24, &labels.title, 0x80703070)?;
        for (i, &mask) in masks.iter().enumerate() {
            let enabled = skills & mask != 0;
            let color = if enabled { 0x80608060 } else { 0x80103010 };
            let row = y + i as i32 * 12;
            draw(x, row, &labels.names[character][i], color)?;
            draw(x + 200, row, &labels.state[usize::from(enabled)], color)?;
        }
        let cursor = &mut self.host.input.console.skill_cursor[player];
        let buttons = |base: u32| self.ram.read::<u32>(base + 4 * player as u32);
        let released = buttons(io.released)?;
        select(
            cursor,
            &mut skills,
            masks,
            buttons(io.repeat)?,
            buttons(io.pressed)?,
        );
        self.ram.write(addr, bytes_of(&skills))?;
        draw(x - 18, y + *cursor * 12, &labels.cursor, 0x80808080)?;
        Ok(released & u32::from(Pad::B) != 0 || flags & PAUSED == 0)
    }

    pub(super) fn score_overlay(&mut self) -> Result<()> {
        let score = self.ram.read::<Stats>(self.io.stats)?.total();
        let frames = self.ram.read::<i32>(self.io.clock.frames + 8)?;
        let g = &mut self.host.graphics;
        g.text.page = 1;
        g.text.debug(
            &mut g.queue,
            format!("SCORE:{score}").as_bytes(),
            [16, 148, 0x80008],
        )?;
        let time = format!("TIME {:03}:{:02}", frames / 3600, frames % 3600 / 60);
        g.text
            .debug(&mut g.queue, time.as_bytes(), [16, 156, 0x80008])?;
        g.text.page = 0;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ability_selection_wraps_after_toggling_and_preserves_unlisted_skills() {
        let mut cursor = 0;
        let mut skills = 8;
        select(&mut cursor, &mut skills, &TESSHU, Pad::UP.into(), 0);
        assert_eq!(cursor, 7);
        select(&mut cursor, &mut skills, &TESSHU, 0, Pad::A.into());
        assert_eq!(skills, 0x808);
        select(&mut cursor, &mut skills, &TESSHU, Pad::DOWN.into(), 0);
        assert_eq!(cursor, 0);
        select(
            &mut cursor,
            &mut skills,
            &TESSHU,
            Pad::DOWN.into(),
            Pad::A.into(),
        );
        assert_eq!(skills, 0xc08);
        select(
            &mut cursor,
            &mut skills,
            &NINJA,
            (Pad::UP | Pad::DOWN).into(),
            Pad::A.into(),
        );
        assert_eq!(skills, 0xc18);
    }
}
