//! The two-pad dialog runs its opening animation before checking whether
//! the players reconnected. The single-pad warning checks immediately.
use super::*;
use crate::graphics::{dialog::Dialog, packet::Sprite};
use tenchu_assets::darkness::hud::SpriteLayout;

impl<S: ReadAt> Tick<'_, '_, S> {
    fn hidden(&self, flags: u32) -> Result<bool> {
        Ok(self.ram.read::<u16>(self.io.controller)? & 1 != 0
            || self.ram.read::<i32>(self.io.force)? == 0
                && (flags & LOADING != 0
                    || self.ram.read::<u32>(self.io.mission)? & 1 != 0
                    || self.host.tasks.gameplay_suspended()))
    }

    pub(super) fn warn(&self, player: usize, flags: u32) -> Result<bool> {
        Ok(!matches!(self.mode()?, 0 | 2 | 10)
            && !self.hidden(flags)?
            && (player == 0 || flags & SPLIT != 0 || self.ram.read::<i32>(self.io.both)? != 0))
    }

    pub(super) fn open_warning(&mut self) -> Result<()> {
        if !self.host.input.console.warning {
            self.host.input.console.warning = true;
            Dialog::open(self.ram, self.io.dialog, self.io.art, 0x8fffffd, 10)?;
        }
        Ok(())
    }

    fn pad_message(&mut self, port: i32, row: Option<i32>) -> Result<()> {
        if !(0..4).contains(&port) {
            return Ok(());
        }
        let offset = if self.mode()? == 3 && self.ram.read::<i32>(self.io.force)? == 0 {
            6
        } else {
            2
        };
        let mut art =
            SpriteLayout::read(&self.host.files.hud.warnings, (offset + port as usize) * 32)?;
        if let Some(y) = row {
            art.y = y;
        }
        let q = &mut self.host.graphics.queue;
        q.select(art.texture)?;
        q.sprite(&Sprite::from_layout(&art));
        Ok(())
    }

    pub(super) fn warning(&mut self) -> Result<()> {
        if !self.host.input.console.warning {
            return Ok(());
        }
        let io = self.io;
        let flags = self.flags()?;
        let ports = self.ram.read::<[i32; 2]>(io.ports)?;
        let [first, second] = ports.map(|p| self.host.input.present(p));
        if ports[1] != -2 && (flags & SPLIT != 0 || self.ram.read::<i32>(io.both)? != 0) {
            if Dialog::draw(&mut self.host.graphics.queue, self.ram, io.dialog)? {
                if first && second || self.hidden(flags)? {
                    self.host.input.console.warning = false;
                } else {
                    if !first {
                        self.pad_message(ports[0], None)?;
                    }
                    if !second {
                        self.pad_message(ports[1], Some(if first { 192 } else { 232 }))?;
                    }
                }
            }
        } else if first || self.hidden(flags)? || ports[0] == -2 {
            self.host.input.console.warning = false;
        } else {
            if Dialog::draw(&mut self.host.graphics.queue, self.ram, io.dialog)? {
                self.pad_message(ports[0], None)?;
            }
            self.ram.write(io.left, &[0; 4])?;
            self.ram.write(io.right, &[0; 4])?;
        }
        Ok(())
    }
}
