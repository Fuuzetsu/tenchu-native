//! Apply codes in the Xbox update order. The skill selectors are latched
//! between polls and can consume a button before pause is considered.
use super::*;
use crate::save::Progress;

pub(super) const FIRST_MENU: u32 = 0x40;
const SECOND_MENU: u32 = 0x80;
const SCORE: u32 = 0x100;
const BONUS: u32 = 0x200;
const ITEMS: u32 = 0x400;
const STOCK: u32 = 0x800;
const ITEM_MENU: u32 = 0x1000;
const CHARACTERS: u32 = 0x2000;
const MISSIONS: u32 = 0x4000;
const LAYOUTS: u32 = 0x8000;
const MULTIPLIER: u32 = 0x10_0000;
const SAVE: u32 = 0x80_0000;
const UNLOCK: u32 = 0x100_0000;
const TITLE: u32 = 0x1000_0000;
const EXTRA: u32 = 0x2000_0000;
const REGION: u32 = 0x4000_0000;

fn unlock(progress: &mut Progress) {
    for (hero, count) in progress.missions.iter_mut().zip([13, 12, 8]) {
        for (i, record) in hero[..count].iter_mut().enumerate() {
            for rank in &mut record.rank {
                *rank = (*rank).max(0);
            }
            if i < 11 {
                record.skill = 1;
            }
        }
    }
    progress.unlocks = 0xfffff;
    for extra in &mut progress.extra {
        extra.rank[0] = extra.rank[0].max(0);
    }
}

impl<S: ReadAt> Tick<'_, '_, S> {
    pub(super) fn read_codes(&mut self) -> Result<()> {
        let io = self.io;
        let held = self.ram.read::<[u32; 2]>(io.held)?;
        let pressed = self.ram.read::<[u32; 2]>(io.pressed)?;
        let menu = self.ram.read::<u32>(io.menu)?;
        self.ram.write(io.local, bytes_of(&menu))?;
        self.ram.write(io.local_edge, bytes_of(&pressed[0]))?;
        self.host.input.console.cheats = if self.blocked()? {
            0
        } else {
            let keys = [
                [held[0], pressed[0]],
                [held[1], pressed[1]],
                [self.ram.read(io.shared)?, self.ram.read(io.shared_edge)?],
            ];
            let mode = u32::from(self.mode()?);
            let flags = self.flags()?;
            // Retail masks out auto-revival, mode, actor and damage codes.
            self.host.input.codes.check(mode, flags, keys) & 0xf1b0fff3
        };
        Ok(())
    }

    fn skill_menu(&mut self, bit: u32, polled: bool, done: bool) -> Result<bool> {
        let io = self.io;
        let mut codes = self.ram.read::<u32>(io.codes)?;
        if codes & bit != 0 {
            if self.mode()? == 3 {
                if !polled {
                    return Ok(true);
                }
                if !done {
                    return Ok(false);
                }
            }
            codes &= !bit;
        } else if self.host.input.console.cheats & bit != 0 {
            codes |= bit;
        } else {
            return Ok(false);
        }
        self.ram.write(io.codes, bytes_of(&codes))?;
        Ok(false)
    }

    fn display_score(&mut self) -> Result<bool> {
        let console = &mut self.host.input.console;
        if console.cheats & SCORE != 0 {
            console.score = !console.score;
            self.connected_start()?;
        }
        Ok(self.host.input.console.score && self.mode()? == 3)
    }

    fn connected_start(&mut self) -> Result<()> {
        if self.flags()? & 1 != 0 {
            self.start(0)?;
        }
        Ok(())
    }
    fn save_flag(&mut self) -> Result<()> {
        let flags = self.ram.read::<u16>(self.io.save_flags)?;
        self.ram.write(self.io.save_flags, bytes_of(&(flags | 1)))
    }

    fn options(&mut self) -> Result<bool> {
        let io = self.io;
        let input = self.host.input.console.cheats;
        if input & BONUS != 0 {
            let uses = self.ram.read::<u16>(io.bonus)?;
            self.ram.write(io.bonus, bytes_of(&uses.wrapping_add(1)))?;
            self.connected_start()?;
        }
        let mut codes = self.ram.read::<u32>(io.codes)?;
        codes |= input & (ITEMS | STOCK | ITEM_MENU | MISSIONS | LAYOUTS);
        if input & CHARACTERS != 0 {
            self.ram.write(io.campaign + 8, bytes_of(&0xfffffu32))?;
            self.sound(77, 8)?;
        }
        for i in 0..2 {
            let mask = MULTIPLIER << i;
            if input & mask != 0 {
                codes ^= mask;
                self.start(i)?;
            }
        }
        if input & SAVE != 0 {
            codes ^= SAVE;
            let enabled = codes & SAVE != 0;
            let flags = self.ram.read::<u8>(io.campaign + 1)? & !1;
            self.sound(if enabled { 47 } else { 46 }, 0)?;
            self.ram
                .write(io.campaign + 1, &[flags | u8::from(enabled)])?;
        }
        if input & UNLOCK != 0 {
            codes |= ITEM_MENU;
        }
        self.ram.write(io.codes, bytes_of(&codes))?;
        Ok(input & UNLOCK != 0)
    }

    fn extras(&mut self) -> Result<()> {
        let io = self.io;
        let input = self.host.input.console.cheats;
        if input & UNLOCK != 0 {
            let mut progress = self.ram.read::<Progress>(io.campaign)?;
            unlock(&mut progress);
            self.ram.write(io.campaign, bytes_of(&progress))?;
            self.save_flag()?;
            self.sound(76, 8)?;
        }
        if input & TITLE != 0 {
            self.sound(29, 8)?;
            let codes = self.ram.read::<u32>(io.codes)?;
            self.ram.write(io.codes, bytes_of(&(codes | TITLE)))?;
        }
        if input & EXTRA != 0 {
            self.sound(45, 8)?;
            let mut progress = self.ram.read::<Progress>(io.campaign)?;
            let rank = &mut progress.missions[0][12].rank[0];
            *rank = (*rank).max(0);
            self.ram.write(io.campaign, bytes_of(&progress))?;
        }
        if matches!(io.language, 1 | 2) && input & REGION != 0 {
            self.save_flag()?;
            self.sound(27, 8)?;
        }
        Ok(())
    }

    pub(super) fn apply_codes(&mut self, mut previous: u32, result: u32) -> Result<Option<u32>> {
        let input = self.host.input.console.cheats;
        if input == 0
            && self.ram.read::<u32>(self.io.codes)? & (FIRST_MENU | SECOND_MENU) == 0
            && !self.host.input.console.score
        {
            return Ok(None);
        }
        loop {
            previous = match previous {
                MENU_SESSION | GAME_SESSION | OPEN_PROMPT | CLOSE_PROMPT => {
                    if input & 1 != 0 {
                        return Ok(Some(HEAL_ONE));
                    }
                    HEAL_ONE
                }
                HEAL_ONE => {
                    if input & 1 != 0 {
                        self.start(0)?;
                    }
                    if input & 2 != 0 {
                        return Ok(Some(HEAL_TWO));
                    }
                    HEAL_TWO
                }
                HEAL_TWO | SKILLS_ONE => {
                    if previous == HEAL_TWO && input & 2 != 0 {
                        self.start(1)?;
                    }
                    if self.skill_menu(FIRST_MENU, previous == SKILLS_ONE, result != 0)? {
                        return Ok(Some(SKILLS_ONE));
                    }
                    if input & 0x10 != 0 {
                        return Ok(Some(STEALTH_ONE));
                    }
                    STEALTH_ONE
                }
                STEALTH_ONE => {
                    if input & 0x10 != 0 {
                        self.connected_start()?;
                    }
                    if input & 0x20 != 0 {
                        self.ram.write(self.io.gauge, bytes_of(&32u16))?;
                        return Ok(Some(STEALTH_FULL));
                    }
                    STEALTH_FULL
                }
                STEALTH_FULL | SKILLS_TWO => {
                    if previous == STEALTH_FULL && input & 0x20 != 0 {
                        self.connected_start()?;
                    }
                    if self.skill_menu(SECOND_MENU, previous == SKILLS_TWO, result != 0)? {
                        return Ok(Some(SKILLS_TWO));
                    }
                    if self.display_score()? {
                        return Ok(Some(DEBUG_SCORE));
                    }
                    DEBUG_SCORE
                }
                DEBUG_SCORE => {
                    if self.options()? {
                        return Ok(Some(ALL_ITEMS));
                    }
                    ALL_ITEMS
                }
                ALL_ITEMS => {
                    self.extras()?;
                    return Ok(None);
                }
                _ => return Err("Invalid RFD code callback".into()),
            };
        }
    }
}

#[test]
fn unlock_code_keeps_scores_and_excludes_unused_slots() {
    let mut save = Progress::default();
    save.missions[0][8].rank = [3, 5, -1];
    save.missions[1][12].rank = [-1; 3];
    save.extra[5].rank = [-1; 3];
    unlock(&mut save);
    assert_eq!(save.missions[0][8].rank, [3, 5, 0]);
    assert_eq!(save.missions[1][12].rank, [-1; 3]);
    assert_eq!(save.extra[5].rank, [0, -1, -1]);
}
