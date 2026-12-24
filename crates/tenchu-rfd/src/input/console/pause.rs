use super::*;
use crate::graphics::{packet::Sprite, queue::Blend};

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

fn select(stage: u32, choice: u32, buttons: u32) -> Option<u32> {
    let step = if buttons & u32::from(Pad::UP) != 0 {
        2
    } else if buttons & u32::from(Pad::DOWN) != 0 {
        1
    } else {
        return None;
    };
    let next = (choice + step) % 3;
    Some(if stage == 17 && next == 1 {
        (next + step) % 3
    } else {
        next
    })
}

const RESET: u32 = (Pad::START | Pad::BLACK | Pad::LEFT_TRIGGER | Pad::RIGHT_TRIGGER) as u32;

impl<S: ReadAt> Tick<'_, '_, S> {
    fn draw_menu(&mut self, selected: u32) -> Result<()> {
        let stage = self.io.stage;
        let hud = &self.host.files.hud;
        let q = &mut self.host.graphics.queue;
        q.blend = Blend::Translucent;
        for index in 0..3 {
            let layout = if stage == 28 && index == 1 { 3 } else { index };
            let mut row = Sprite::from_layout(&hud.pause[layout]);
            row.rgba = if index as u32 == selected {
                0x80808080
            } else if stage == 17 && index == 1 {
                0x20202020
            } else {
                0x40808080
            };
            q.select(row.texture as u32)?;
            q.sprite(&row);
        }
        let marker = if stage == 28 && selected == 1 {
            3
        } else {
            selected as usize
        };
        let [x, y] = hud.pause_positions[marker];
        let mut arrow = hud.pause[4];
        arrow.x = i32::from(x);
        arrow.y = i32::from(y);
        q.select(arrow.texture)?;
        q.sprite(&Sprite::from_layout(&arrow));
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
            || self.ram.read::<u32>(io.codes)? & cheats::FIRST_MENU != 0
        {
            return Ok(None);
        }
        let mut selected = self.ram.read::<u32>(io.selection)?;
        if previous != OPEN_PROMPT && previous != CLOSE_PROMPT {
            let keys = self.ram.read::<u32>(io.pressed)?;
            let ready = self.ram.read::<u32>(io.window)? != 0;
            match self.host.input.console.pause {
                Choosing => {
                    if let Some(next) = select(io.stage, selected, self.ram.read(io.menu)?) {
                        selected = next;
                        self.ram.write(io.selection, bytes_of(&selected))?;
                        self.sound(38, 1)?;
                    }
                    if keys & io.confirm != 0 {
                        self.sound(39, 2)?;
                        if selected < 2 {
                            self.ram.write(io.window, &[0; 4])?;
                            self.host.input.console.pause = Opening;
                            return Ok(Some(OPEN_PROMPT));
                        }
                        self.start(0)?;
                        let recent = self.ram.read::<u32>(io.history)? & !io.confirm;
                        self.ram.write(io.history, bytes_of(&recent))?;
                        self.host.input.players[0].stick_history.fill(0);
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
                Accepted if ready => {
                    let requests = self.ram.read::<u32>(io.players)? + 760;
                    let old = self.ram.read::<u16>(requests)?;
                    self.ram.write(
                        requests,
                        bytes_of(&(old | if selected == 0 { 0x101 } else { 0x201 })),
                    )?;
                    self.start(0)?;
                }
                _ => {}
            }
        }
        self.draw_menu(selected)?;
        Ok(None)
    }

    fn set_menu(&mut self, menu: Menu) -> Result<()> {
        self.host.input.console.pause = menu;
        self.ram.write(self.io.selection, bytes_of(&2u32))?;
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
            if !split && io.stage != 26 && !crate::campaign::multiplayer(io.stage) {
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
fn stage_seventeen_skips_the_disabled_row_both_ways() {
    assert_eq!(select(17, 2, Pad::UP.into()), Some(0));
    assert_eq!(select(17, 0, Pad::DOWN.into()), Some(2));
    assert_eq!(select(28, 0, Pad::DOWN.into()), Some(1));
    assert_eq!(select(28, 0, (Pad::DOWN | Pad::UP).into()), Some(2));
}
