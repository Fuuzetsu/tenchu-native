//! Publisher movies, ratings screen, attract loop and the title task's
//! hand-off to the character, equipment or multiplayer menus.
use super::*;
use crate::{campaign::Hero, graphics::queue::Blend};

impl<S: ReadAt> Mission<'_, '_, S> {
    fn start_movie(&mut self, id: u8) -> Result<()> {
        self.ram.write(self.w.movie, &[id])?;
        self.ram.write(self.w.playing, &[0; 2])?;
        self.ram.write(self.w.stop_movie, &[0])
    }

    pub(super) fn opening(&mut self, previous: u32) -> Result<u32> {
        let w = self.w;
        if self.flow.phase == 0 {
            if previous == 0 {
                self.mode(1)?;
                bits(self.ram, w.effects, 7, 0)?;
                return Ok(OPENING_VIEW);
            }
            self.flow.frames = 0;
            self.flow.phase = 2;
        }
        let phase = self.flow.phase;
        match phase {
            1 | 2 => {
                bits(self.ram, w.clock.flags, 0, LOADING)?;
                self.start_movie(1)?;
                self.flow.phase = 3;
            }
            3 | 5 | 7 if self.ram.read::<u8>(w.movie)? == 0 => {
                self.flow.phase = if self.flow.phase == 7 {
                    50
                } else {
                    self.flow.phase + 1
                };
            }
            4 | 6 if self.ram.read::<u8>(w.stop_movie)? != 0 => self.flow.phase = 50,
            4 | 6 => {
                self.start_movie(self.flow.phase as u8)?;
                self.flow.phase += 1;
            }
            50 if self.flow.frames < 240 => {
                let q = &mut self.host.graphics.queue;
                q.select(73)?;
                q.blend = Blend::Translucent;
                q.screen_sprite(
                    [0., 0., 640., 480.],
                    0.5555556,
                    0x80808080,
                    [0., 0., 1., 1.],
                );
                self.flow.frames += 1;
            }
            50 => {
                self.host.release_group(self.ram, "ESRB.con")?;
                self.flow.phase = 51;
            }
            51 => self.flow.phase = 100,
            100 => self.title()?,
            _ => {}
        }
        Ok(0)
    }

    fn set_number(&mut self) -> Result<()> {
        let hero = Hero::ALL
            .get(usize::from(self.ram.read::<u16>(self.w.layout_id)?))
            .ok_or("Invalid RFD title character")?;
        let number = hero.mission_slot(self.w.stage as u8).unwrap_or(0) as i16;
        self.ram.write(self.w.number, bytes_of(&number))
    }

    fn direct(&mut self) -> Result<()> {
        if matches!(self.w.stage, 0..=9 | 17 | 29 | 30) {
            self.set_number()?;
        }
        let progress = self.ram.read::<Progress>(self.w.progress)?;
        self.ram.write(self.w.retry, bytes_of(&progress))?;
        self.next(callback(op::LoadMission))?;
        self.mode(2)
    }

    pub(super) fn attract(&mut self, previous: u32, result: u32) -> Result<u32> {
        let w = self.w;
        let returning = self.ram.read::<i32>(w.returning)? != 0;
        match previous {
            TITLE_VIEW => {
                if self.flow.skip == 0 {
                    self.ram.write(w.ports, bytes_of(&[-2i32; 2]))?;
                    self.flow.frames = 0;
                    self.flow.phase = 1;
                } else {
                    self.flow.skip = 0;
                    self.flow.phase = 10;
                }
                return Ok(0);
            }
            OPEN_TITLE => self.flow.phase = 12,
            LOCAL_PAIR if self.flow.phase == 14 => {
                self.next(callback(op::MultiplayerRoute))?;
                return Ok(0);
            }
            LOADOUT => {
                let bag = self.ram.read::<[u8; 56]>(w.items)?;
                self.ram.write(w.backup, &bag)?;
                return Ok(FIRST_VOICE);
            }
            FIRST_VOICE => {
                if self.flow.phase == 100 {
                    bits(self.ram, w.clock.flags, 0, LOADING)?;
                }
                self.flow.phase += 1;
                return Ok(VOICE_READY);
            }
            VOICE_READY => {
                if result != 0 {
                    match self.flow.phase {
                        101 | 201 | 301 => {
                            self.set_number()?;
                            if self.flow.phase == 101 {
                                self.next(callback(op::PreviewRoute))?;
                                self.mode(10)?;
                            } else {
                                self.next(callback(op::ItemRoute))?;
                                self.mode(8)?;
                            }
                        }
                        501 if self.split()? => return Ok(LOCAL_PAIR),
                        501 => self.flow.phase = 503,
                        502 => self.direct()?,
                        _ => {}
                    }
                }
                return Ok(0);
            }
            LOCAL_PAIR => return Ok(SECOND_VOICE),
            SECOND_VOICE => return Ok(SECOND_LOADOUT),
            SECOND_LOADOUT => {
                self.flow.phase = 502;
                return Ok(0);
            }
            _ => {}
        }
        let phase = self.flow.phase;
        match phase {
            0 => {
                self.mode(1)?;
                bits(self.ram, w.effects, 7, 0)?;
                return Ok(TITLE_VIEW);
            }
            1 | 4 => {
                let before = self.flow.phase == 1;
                if before || self.ram.read::<u8>(w.movie)? == 0 {
                    if !before {
                        bits(self.ram, w.clock.flags, 0, LOADING)?;
                    }
                    if self.flow.frames > if before { 15 } else { 2 } {
                        self.flow.phase += 1;
                    }
                    self.flow.frames = self.flow.frames.wrapping_add(1);
                }
            }
            2 if self.host.audio.song() != Song::Idle => {}
            2 | 3 => {
                bits(self.ram, w.clock.flags, 0, LOADING)?;
                self.start_movie(2)?;
                self.flow.frames = 0;
                self.flow.cycle = self.flow.cycle.wrapping_add(1);
                self.flow.phase = 4;
            }
            5 => self.flow.phase = 6,
            6 => self.flow.phase = 10,
            10 if returning || self.music(op::LoadSong, [2, 0, 0, 0])? => self.flow.phase = 11,
            11 => {
                bits(self.ram, w.clock.flags, LOAD_MASK, 0)?;
                self.flow.choice = 0;
                return Ok(OPEN_TITLE);
            }
            12 if returning || self.music(op::PlaySong, [0; 4])? => self.flow.phase = 13,
            13 => match self.flow.choice as i32 {
                1 => self.flow.phase = 14,
                k @ 2..=5 => self.flow.phase = (k as u32 - 1) * 100,
                10 => self.flow.phase = 500,
                100..=103 => {
                    self.flow.choice = 1;
                    self.flow.phase = 1000;
                }
                -2 => self.flow.phase = 0,
                -1 => self.change(callback(op::IntroRoute))?,
                _ => {}
            },
            14 => {
                self.display()?;
                self.mode(7)?;
                if self.split()? {
                    return Ok(LOCAL_PAIR);
                }
                self.next(callback(op::CharacterRoute))?;
            }
            100 | 200 | 300 => {
                self.display()?;
                self.ram.write(w.layout_id, &[0; 2])?;
                self.ram.write(w.variant, &[0; 2])?;
                return Ok(FIRST_VOICE);
            }
            101 | 201 | 301 | 501 | 502 => return Ok(VOICE_READY),
            400 => {
                bits(self.ram, w.clock.flags, 0, LOADING)?;
                self.display()?;
                self.next(callback(op::AccountRoute))?;
            }
            500 => return Ok(LOADOUT),
            503 => self.direct()?,
            1000 if self.flow.choice == 0 => {}
            1000 | 1001 => self.flow.phase = 10,
            _ => {}
        }
        Ok(0)
    }
}
