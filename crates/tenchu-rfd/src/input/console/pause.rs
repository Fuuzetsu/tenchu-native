use super::*;
use crate::graphics::{dialog, packet::Sprite, queue::Blend};

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub(super) enum Menu {
    #[default]
    Closed,
    Choosing,
    Opening,
    Confirming,
    Cancelled,
    Accepted,
}
use Menu::*;
pub(crate) fn objective(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    input: u32,
) -> Result<u32> {
    let [
        flags,
        mode,
        codes,
        stage,
        hero,
        event,
        language,
        message,
        scratch,
    ] = ram.read::<[u32; 9]>(input)?;
    if flags & (SUPPRESS | SPLIT) != 0
        || mode != 3
        || codes & 0x40 != 0
        || stage == 28
        || crate::campaign::multiplayer(stage)
    {
        return Ok(0);
    }
    let [lo, hi] = ram.read::<[u8; 2]>(message)?;
    if lo == 0xff || hi == 0xfe {
        return Ok(0);
    }
    let address = if stage == 4 && hero == 1 && event as i32 >= 2 {
        let lines = &host.files.hud.maps.cavern;
        ram.write(scratch, lines.get(language as usize).unwrap_or(&lines[1]))?;
        scratch
    } else {
        message
    };
    let wide = language == 0;
    host.request(ram, op::TextColor, [0x80808080, 0, 0, 0])?;
    host.request(
        ram,
        if wide {
            op::WideLines
        } else {
            op::MessageLines
        },
        [address, 0, u32::from(wide), 0],
    )?;
    host.request(ram, op::TextColor, [0x80808080, 0, 0, 0])
}

impl<S: ReadAt> Tick<'_, '_, S> {
    pub(super) fn label(&mut self, flags: u32) -> Result<()> {
        let connected = flags & 1 != 0
            && (flags & SPLIT == 0 || self.host.input.pair(self.ram.read(self.io.ports)?));
        let amount = 0.3f32 * if connected { 1. } else { 1.8 };
        self.host
            .request(self.ram, op::SetDimmer, [amount.to_bits(), 0, 0, 0])?;
        let q = &mut self.host.graphics.queue;
        q.blend = Blend::Translucent;
        let blink = &mut self.host.input.console.blink;
        if *blink & 16 != 0 {
            q.select(14)?;
            q.sprite(&Sprite {
                corners: [[0x7800, 0x7b10, 0x4ffffff, 0], [0x8800, 0x7d10, 0, 0]],
                uv: [[8, 8], [0xff8, 0x3f8]],
                rgba: 0x80808080,
                flags: 0x40,
                ..Default::default()
            });
        }
        *blink = blink.wrapping_add(1);
        Ok(())
    }
}

const RETRY: u32 = 0;
const ITEMS: u32 = 1;
const RESUME: u32 = 2;
pub(crate) const RETURN_TO_TITLE: u32 = 3;

fn rows(stage: u32, native: bool) -> &'static [u32] {
    match stage {
        26 if native => &[RESUME, RETURN_TO_TITLE],
        0..=9 | 17 | 29 | 30 if native => &[RETRY, ITEMS, RESUME, RETURN_TO_TITLE],
        26 => &[],
        _ if crate::campaign::multiplayer(stage) && native => &[RETRY, RESUME, RETURN_TO_TITLE],
        _ if crate::campaign::multiplayer(stage) => &[],
        _ => &[RETRY, ITEMS, RESUME],
    }
}

fn select(stage: u32, rows: &[u32], choice: u32, buttons: u32) -> Option<u32> {
    let current = rows.iter().position(|&row| row == choice)?;
    let step = if buttons & u32::from(Pad::UP) != 0 {
        rows.len() - 1
    } else if buttons & u32::from(Pad::DOWN) != 0 {
        1
    } else {
        return None;
    };
    let mut next = (current + step) % rows.len();
    if stage == 17 && rows[next] == ITEMS {
        next = (next + step) % rows.len();
    }
    Some(rows[next])
}

const RESET: u32 = (Pad::START | Pad::BLACK | Pad::LEFT_TRIGGER | Pad::RIGHT_TRIGGER) as u32;

impl<S: ReadAt> Tick<'_, '_, S> {
    fn draw_menu(&mut self, rows: &[u32], selected: u32) -> Result<()> {
        let stage = self.io.stage;
        let hud = &self.host.files.hud;
        let q = &mut self.host.graphics.queue;
        q.blend = Blend::Translucent;
        for (index, &choice) in rows.iter().enumerate() {
            let layout = match choice {
                ITEMS if stage == 28 => 3,
                RETURN_TO_TITLE => ITEMS as usize,
                _ => choice as usize,
            };
            let mut row = hud.pause[layout];
            // Match objectives and the two health bars occupy the bottom
            // half. Keep those choices between PAUSED and the mission timer.
            let y = match rows.len() {
                4 => 314 + index as i32 * 24,
                2 => 350 + index as i32 * 32,
                3 if crate::campaign::multiplayer(stage) => 132 + index as i32 * 32,
                _ => row.y,
            };
            let offset = y - row.y;
            row.y = y;
            row.rgba = if choice == selected {
                0x80808080
            } else if stage == 17 && choice == ITEMS {
                0x20202020
            } else {
                0x40808080
            };
            q.select(row.texture)?;
            if choice == RETURN_TO_TITLE {
                dialog::title_label(q, row, false);
            } else {
                q.sprite(&Sprite::from_layout(&row));
            }
            if choice == selected {
                let [x, y] = hud.pause_positions[layout];
                let mut arrow = hud.pause[4];
                arrow.x = i32::from(x)
                    + if choice == RETURN_TO_TITLE {
                        dialog::TITLE_INSET
                    } else {
                        0
                    };
                arrow.y = i32::from(y) + offset;
                q.select(arrow.texture)?;
                q.sprite(&Sprite::from_layout(&arrow));
            }
        }
        Ok(())
    }

    pub(super) fn start(&mut self, i: u32) -> Result<()> {
        let address = self.io.pressed + i * 4;
        let keys = self.ram.read::<u32>(address)?;
        self.ram.write(address, bytes_of(&(keys | START)))
    }

    pub(super) fn menu(&mut self, previous: u32) -> Result<Option<u32>> {
        let io = self.io;
        if matches!(self.host.input.console.pause, Closed)
            || self.ram.read::<u32>(io.codes)? & (cheats::FIRST_MENU | cheats::SECOND_MENU) != 0
        {
            return Ok(None);
        }
        let multiplayer = crate::campaign::multiplayer(io.stage);
        let owner = self.host.input.console.owner;
        let offset = owner as u32 * 4;
        let rows = rows(io.stage, self.host.tools.arena.is_none());
        let mut selected = self.ram.read::<u32>(io.selection)?;
        if previous != OPEN_PROMPT && previous != CLOSE_PROMPT {
            let keys = self.ram.read::<u32>(io.pressed + offset)?;
            let ready = self.ram.read::<u32>(io.window)? != 0;
            match self.host.input.console.pause {
                Choosing => {
                    if let Some(next) =
                        select(io.stage, rows, selected, self.ram.read(io.menu + offset)?)
                    {
                        selected = next;
                        self.ram.write(io.selection, bytes_of(&selected))?;
                        self.sound(38, 1)?;
                    }
                    if keys & io.confirm != 0 {
                        self.sound(39, 2)?;
                        if selected != RESUME {
                            self.ram.write(io.window, &[0; 4])?;
                            self.host.input.console.pause = Opening;
                            return Ok(Some(OPEN_PROMPT));
                        }
                        self.start(owner as u32)?;
                        let recent = self.ram.read::<u32>(io.history + offset)? & !io.confirm;
                        self.ram.write(io.history + offset, bytes_of(&recent))?;
                        self.host.input.players[owner].stick_history.fill(0);
                    }
                }
                Opening if ready => self.host.input.console.pause = Confirming,
                Confirming if keys & (io.confirm | io.cancel) != 0 => {
                    self.host.input.console.pause = if keys & io.confirm != 0 {
                        self.sound(39, 2)?;
                        Accepted
                    } else {
                        Cancelled
                    };
                    self.ram.write(io.window, &[0; 4])?;
                    return Ok(Some(CLOSE_PROMPT));
                }
                Cancelled if ready => self.host.input.console.pause = Choosing,
                Accepted if ready && selected == RETURN_TO_TITLE && !multiplayer => {
                    // Unpause music and gameplay before switching to the disc's
                    // soft reset mode. The mission task restores pre-loadout progress.
                    self.start(owner as u32)?;
                    self.toggle(self.flags()?)?;
                    io.clock.change(self.ram, 12)?;
                    return Ok(None);
                }
                Accepted if ready => {
                    let requests = self.ram.read::<u32>(io.players)? + 760;
                    let old = self.ram.read::<u16>(requests)?;
                    // Both pads address the leader's mission task. The native match
                    // route restores both inventories and the original roster.
                    let request = match (multiplayer, selected) {
                        (true, RETRY) => crate::results::REMATCH,
                        (true, RETURN_TO_TITLE) => crate::results::LEAVE_MATCH,
                        (_, RETRY) => 0x101,
                        _ => 0x201,
                    };
                    self.ram.write(requests, bytes_of(&(old | request)))?;
                    self.start(owner as u32)?;
                }
                _ => {}
            }
        }
        self.draw_menu(rows, selected)?;
        Ok(None)
    }

    fn set_menu(&mut self, menu: Menu) -> Result<()> {
        self.host.input.console.pause = menu;
        self.ram.write(self.io.selection, bytes_of(&RESUME))?;
        self.ram.write(self.io.window, &[0; 4])
    }

    fn toggle(&mut self, flags: u32) -> Result<()> {
        let io = self.io;
        let pressed = self.ram.read::<[u32; 2]>(io.pressed)?;
        let split = flags & SPLIT != 0;
        let closing = flags & PAUSED != 0;
        if closing {
            if pressed[self.host.input.console.owner] & START == 0
                || self.host.graphics.prompt.is_some()
            {
                return Ok(());
            }
            self.set_menu(Closed)?;
        } else {
            let absent = flags & 1 == 0;
            let lost = split && !self.host.input.pair(self.ram.read(io.ports)?);
            let keys = pressed[0] | if split { pressed[1] } else { 0 };
            if keys & START == 0 && !absent && !lost {
                return Ok(());
            }
            self.host.input.console.owner = usize::from(pressed[0] & START == 0 && !absent);
            if (!split || crate::campaign::multiplayer(io.stage))
                && !rows(io.stage, self.host.tools.arena.is_none()).is_empty()
            {
                self.set_menu(Choosing)?;
            }
        }
        self.ram
            .write(io.clock.flags, bytes_of(&(flags ^ PAUSED)))?;
        if self.ram.read::<u32>(io.locks)? & 16 == 0 {
            self.host.request(
                self.ram,
                if closing {
                    op::ResumeSong
                } else {
                    op::PauseSong
                },
                [0; 4],
            )?;
        }
        self.sound(if closing { 5 } else { 4 }, 0)?;
        if closing {
            self.host.request(self.ram, op::SetDimmer, [0; 4])?;
        }
        Ok(())
    }

    pub(super) fn pause(&mut self) -> Result<()> {
        let mode = self.mode()?;
        let flags = self.flags()?;
        let blocked = self.blocked()?;
        let held = self.ram.read::<[u32; 2]>(self.io.held)?;
        let reset = held[0] == RESET || flags & SPLIT != 0 && held[1] == RESET;
        if reset && mode == 3 && flags & PAUSED == 0 && !blocked {
            let now = self.ram.read::<i32>(self.io.clock.frames)?;
            let first = *self.host.input.console.reset.get_or_insert(now);
            if first.wrapping_sub(now).wrapping_abs() > 30 {
                self.io.clock.change(self.ram, 12)?;
            }
        } else {
            self.host.input.console.reset = None;
            if !blocked
                && !matches!(mode,0..=2|5..=12|14|15)
                && !self.host.tasks.gameplay_suspended()
            {
                self.toggle(flags)?;
            }
        }
        self.host.input.console.paused = self.flags()? & PAUSED != 0;
        Ok(())
    }
}

#[test]
fn navigation_keeps_stage_and_player_restrictions() {
    let next =
        |stage, solo, choice, buttons| select(stage, rows(stage, solo), choice, u32::from(buttons));
    assert_eq!(next(3, true, RESUME, Pad::DOWN), Some(RETURN_TO_TITLE));
    assert_eq!(next(3, true, RETURN_TO_TITLE, Pad::DOWN), Some(RETRY));
    assert_eq!(next(3, false, RESUME, Pad::DOWN), Some(RETRY));
    assert_eq!(next(23, true, RESUME, Pad::DOWN), Some(RETURN_TO_TITLE));
    assert_eq!(next(13, true, RESUME, Pad::UP), Some(RETRY));
    assert_eq!(next(13, false, RESUME, Pad::UP), None);
    assert_eq!(next(26, true, RESUME, Pad::UP), Some(RETURN_TO_TITLE));
    assert_eq!(next(17, true, RESUME, Pad::UP), Some(RETRY));
    assert_eq!(next(17, true, RETRY, Pad::DOWN), Some(RESUME));
    assert_eq!(next(28, true, RETRY, Pad::DOWN), Some(ITEMS));
    assert_eq!(next(28, true, RETRY, Pad::DOWN | Pad::UP), Some(RESUME));
}
