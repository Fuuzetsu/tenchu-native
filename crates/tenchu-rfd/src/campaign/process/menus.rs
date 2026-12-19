//! Each menu owns the mission task until it writes its choice. Preserve
//! which transitions poll the next menu immediately on the same tick.
use super::*;

impl<S: ReadAt> Mission<'_, '_, S> {
    pub(super) fn music(&mut self, op: u32, args: [u32; 4]) -> Result<bool> {
        Ok(self.host.audio.request(
            &mut self.host.files,
            &mut self.host.pool,
            self.ram,
            op,
            args,
        )? != 0)
    }
    pub(super) fn fog(&mut self) -> Result<()> {
        bits(self.ram, self.w.effects, 0, 0x20)
    }
    pub(super) fn lobby(&mut self) -> Result<()> {
        self.title()?;
        self.ram.write(self.task, bytes_of(&self.w.session))?;
        self.flow.phase = 11;
        self.ram.write(self.w.lobby, bytes_of(&1u32))
    }
    pub(super) fn enter_stage(&mut self) -> Result<()> {
        self.change(self.w.load)?;
        self.mode(2)
    }
    fn open_menu(&mut self) {
        self.host.graphics.overlay.fade.start(20, FROM_BLACK);
        self.flow.choice = 0;
    }

    pub(super) fn items(&mut self, previous: u32) -> Result<u32> {
        let w = self.w;
        match previous {
            LOADOUT => {
                if matches!(w.stage, 16 | 17 | 26 | 28) {
                    self.enter_stage()?;
                    return Ok(0);
                }
                return Ok(ITEM_ROOM);
            }
            ITEM_ROOM => {
                self.fog()?;
                self.flow.phase = 1;
            }
            OPEN_ITEMS => {
                self.flow.phase = 4;
                return Ok(0);
            }
            CLOSE_ROOM => {
                bits(self.ram, w.signals, 0, 1)?;
                self.flow.phase = 10;
                return Ok(0);
            }
            _ => {}
        }
        match self.flow.phase {
            0 => {
                self.mode(8)?;
                let progress = self.ram.read::<Progress>(w.progress)?;
                self.ram.write(w.retry, bytes_of(&progress))?;
                return Ok(LOADOUT);
            }
            1..=3 => {
                if self.flow.phase == 1 && !self.music(op::LoadSong, [6, 1, 0, 0])? {
                    return Ok(0);
                }
                self.flow.phase = 3;
                self.open_menu();
                return Ok(OPEN_ITEMS);
            }
            4 if self.flow.choice == 1 => {
                let mode = u32::from(self.ram.read::<u16>(w.clock.mode)?);
                let pal = self.ram.read::<u32>(w.clock.flags)? & 0x8000000;
                if self.music(op::FadeMusic, [550, mode, pal, 0])? {
                    return Ok(CLOSE_ROOM);
                }
            }
            10 if self.host.audio.song() == Song::Idle => self.enter_stage()?,
            _ => {}
        }
        Ok(0)
    }

    pub(super) fn multiplayer(&mut self, previous: u32, result: u32) -> Result<u32> {
        let w = self.w;
        match previous {
            OPEN_MULTI => self.flow.phase = 1,
            FIRST_ITEMS => return Ok(SECOND_ITEMS),
            SECOND_ITEMS => return Ok(MENU_FOG),
            MENU_FOG => {
                self.fog()?;
                return Ok(FIRST_VOICE);
            }
            FIRST_VOICE => self.flow.phase = 51,
            SECOND_VOICE => {
                self.flow.phase = 52;
                return Ok(VOICE_READY);
            }
            VOICE_READY if result == 0 => {}
            VOICE_READY if self.flow.phase == 51 => return Ok(SECOND_VOICE),
            VOICE_READY if w.connected != 0 => return Ok(SYNC_PLAYERS),
            VOICE_READY | SYNC_PLAYERS => {
                if previous == SYNC_PLAYERS {
                    self.ram.write(w.ignore, bytes_of(&1u32))?;
                }
                self.next(w.load)?;
                self.mode(2)?;
            }
            _ => match self.flow.phase {
                0 => {
                    bits(self.ram, w.clock.flags, 0, LOADING)?;
                    self.mode(7)?;
                    if self.music(op::LoadSong, [10, 1, 0, 0])? {
                        self.flow.choice = u32::from(self.flow.next != 3);
                        return Ok(OPEN_MULTI);
                    }
                }
                1 if matches!(self.flow.choice, 1 | 2) => {
                    self.flow.phase = if self.flow.choice == 1 { 50 } else { 2 };
                    bits(self.ram, w.clock.flags, 0, LOADING)?;
                }
                2 if self.host.audio.song() == Song::Idle => {
                    if self.ram.read::<i32>(w.interrupted)? != 0 {
                        self.ram.write(w.interrupted, &[0; 4])?;
                        self.lobby()?;
                    } else {
                        self.title()?;
                    }
                }
                50 => return Ok(FIRST_ITEMS),
                51 | 52 => return Ok(VOICE_READY),
                _ => {}
            },
        }
        Ok(0)
    }

    fn enter_missions(&mut self) -> Result<()> {
        self.next(self.w.missions)?;
        if self.w.layout == 0 && self.ram.read::<u8>(self.w.progress + 1)? & 2 == 0 {
            self.ram.write(self.w.stage_id, bytes_of(&26i16))?;
        }
        Ok(())
    }
    pub(super) fn characters(&mut self, previous: u32, result: u32) -> Result<u32> {
        let w = self.w;
        match previous {
            CHAR_SCENE => self.flow.phase = 2,
            CHAR_BACKGROUND => {
                self.open_menu();
                return Ok(OPEN_CHARACTERS);
            }
            OPEN_CHARACTERS => {
                self.flow.phase = 4;
                return Ok(0);
            }
            CLOSE_CHARACTERS => {
                self.flow.phase = self.flow.choice;
                return Ok(0);
            }
            FIRST_VOICE => {
                self.flow.phase = 23;
                return Ok(VOICE_READY);
            }
            SECOND_VOICE => {
                self.flow.phase = 24;
                return Ok(0);
            }
            VOICE_READY => {
                if result != 0 {
                    if self.flow.phase == 24 {
                        self.enter_missions()?;
                    } else if self.split()? {
                        return Ok(SECOND_VOICE);
                    } else {
                        self.flow.phase = 30;
                    }
                }
                return Ok(0);
            }
            _ => {}
        }
        match self.flow.phase {
            0 | 1 => {
                if self.flow.phase == 0 {
                    self.mode(7)?;
                    if !self.music(op::LoadSong, [10, 1, 0, 0])? {
                        return Ok(0);
                    }
                    self.flow.phase = 1;
                }
                bits(self.ram, w.clock.flags, 0, LOADING)?;
                self.flow.ready = 0;
                return Ok(CHAR_SCENE);
            }
            2 if self.flow.ready != 0 => self.flow.phase = 3,
            3 => {
                bits(self.ram, w.clock.flags, LOAD_MASK, 0)?;
                return Ok(CHAR_BACKGROUND);
            }
            4 if matches!(self.flow.choice, 1 | 2) => {
                self.flow.choice += 20;
                self.flow.phase = 10;
                bits(self.ram, w.clock.flags, 0, LOADING)?;
            }
            10 => return Ok(CLOSE_CHARACTERS),
            21 if self.host.audio.song() == Song::Idle => self.title()?,
            22 => return Ok(FIRST_VOICE),
            23 | 24 => return Ok(VOICE_READY),
            30 => self.enter_missions()?,
            _ => {}
        }
        Ok(0)
    }

    pub(super) fn missions(&mut self, previous: u32) -> Result<u32> {
        let w = self.w;
        if previous == OPEN_MISSIONS {
            self.flow.phase = 1;
            return Ok(0);
        }
        match self.flow.phase {
            0 => {
                self.mode(9)?;
                if w.stage != 26 {
                    return Ok(OPEN_MISSIONS);
                }
                self.flow.phase = 50;
            }
            1 if self.flow.choice == 1 => {
                self.flow.phase = 2;
                bits(self.ram, w.clock.flags, 0, LOADING)?;
            }
            1 if self.flow.choice == 2 => self.next(w.single)?,
            2 | 3 => self.flow.phase += 1,
            4 => {
                self.flow.phase = 50;
                let n = crate::campaign::Hero::ALL
                    .get(w.layout as usize)
                    .and_then(|hero| hero.mission_slot(w.stage as u8))
                    .unwrap_or(0);
                self.ram.write(w.number, bytes_of(&(n as i16)))?;
            }
            50 => self.next(w.preview)?,
            _ => {}
        }
        Ok(0)
    }

    pub(super) fn preview(&mut self, previous: u32) -> Result<u32> {
        let w = self.w;
        match previous {
            MENU_FOG => {
                if matches!(w.stage,9..=16|18..=28) {
                    self.flow.phase = 3;
                } else {
                    self.mode(10)?;
                    bits(self.ram, w.effects, 7, 0x20)?;
                    self.flow.ready = 0;
                    return Ok(PREVIEW_SCENE);
                }
            }
            PREVIEW_SCENE => self.flow.phase = 1,
            OPEN_PREVIEW => {
                self.flow.phase = 2;
                if self.flow.choice != 0 {
                    self.flow.phase = 3;
                    return Ok(CLOSE_PREVIEW);
                }
            }
            CLOSE_PREVIEW => self.next(w.selection)?,
            _ => match self.flow.phase {
                0 => return Ok(MENU_FOG),
                1 if self.flow.ready != 0 => {
                    self.flow.choice = 0;
                    return Ok(OPEN_PREVIEW);
                }
                2 if self.flow.choice != 0 => {
                    self.flow.phase = 3;
                    return Ok(CLOSE_PREVIEW);
                }
                3 => return Ok(CLOSE_PREVIEW),
                _ => {}
            },
        }
        Ok(0)
    }
}
