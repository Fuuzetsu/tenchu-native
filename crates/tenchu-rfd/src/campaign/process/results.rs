use super::*;
use crate::campaign::Hero;

fn next_layout(ranks: &mut [i8; 3], previous: i16) -> i16 {
    for i in (0..=previous.min(2)).rev() {
        if ranks[i as usize] >= 0 {
            return i;
        }
    }
    ranks[0] = 0;
    0
}

impl<S: ReadAt> Mission<'_, '_, S> {
    fn stage(&mut self) -> Result<usize> {
        let w = self.w;
        let number = usize::from(self.ram.read::<u16>(w.number)?);
        let stage = Hero::ALL
            .get(w.layout as usize)
            .and_then(|hero| hero.stages().nth(number))
            .ok_or("Invalid RFD campaign index")?;
        self.ram.write(w.stage_id, bytes_of(&i16::from(stage)))?;
        Ok(number)
    }

    fn save(&mut self) -> Result<bool> {
        self.flow.retries = 0;
        let w = self.w;
        if w.stage == 28
            || matches!(self.ram.read::<u16>(w.clock.mode)?, 12 | 13)
            || self
                .ram
                .read::<i8>(w.save + offset_of!(SaveData, settings) as u32 + 1)?
                == 0
        {
            return Ok(false);
        }
        self.mode(14)?;
        Ok(true)
    }

    fn saved(&mut self) -> Result<bool> {
        if self.ram.read::<u32>(self.w.saving)? != 0 {
            return Ok(false);
        }
        self.w.clock.swap(self.ram)?;
        Ok(true)
    }

    pub(super) fn post_mission(&mut self, service: u32) -> Result<u32> {
        Ok(u32::from(if service == op::PostMissionSave {
            self.save()?
        } else {
            self.saved()?
        }))
    }

    fn stop_result_music(&mut self) -> Result<()> {
        match self.host.audio.song() {
            Song::Idle | Song::Fading => self.flow.phase = 502,
            Song::Playing | Song::Stopped if self.music(op::CloseSong, [0; 4])? => {
                self.flow.phase = 502
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn results(&mut self, previous: u32, result: u32) -> Result<u32> {
        let w = self.w;
        match previous {
            MENU_FOG if self.flow.phase == 0 => {
                self.fog()?;
                if w.stage == 26 {
                    return Ok(RELEASE_SCENE);
                }
                self.mode(11)?;
                self.flow.phase = 100;
                bits(self.ram, w.clock.flags, 0, LOADING)?;
                return Ok(0);
            }
            RELEASE_SCENE if self.flow.phase == 0 => {
                self.stage()?;
                return Ok(FIRST_VOICE);
            }
            FIRST_VOICE => self.flow.phase = 1,
            VOICE_READY if result == 0 => return Ok(0),
            VOICE_READY => {
                self.change(w.missions)?;
                self.mode(9)?;
                return Ok(0);
            }
            OPEN_RESULTS => {
                self.host.graphics.overlay.fade.start(20, FROM_BLACK);
                self.flow.phase = 500;
                return Ok(0);
            }
            RELEASE_SCENE => {
                if self.save()? {
                    return Ok(START_SAVE);
                }
                self.flow.phase = self.flow.resume;
                return Ok(0);
            }
            START_SAVE => {
                bits(self.ram, w.effects, 7, 0x20)?;
                self.host.graphics.overlay.fade.finish(FROM_BLACK);
                return Ok(MENU_FOG);
            }
            MENU_FOG => {
                self.fog()?;
                self.flow.phase = 503;
            }
            VOLUMES => {
                self.flow.phase += 1;
                return Ok(0);
            }
            _ => {}
        }
        let phase = self.flow.phase;
        match phase {
            0 => {
                bits(self.ram, w.effects, 7, 0)?;
                return Ok(MENU_FOG);
            }
            1 => return Ok(VOICE_READY),
            100 => match self.host.audio.song() {
                Song::Idle => self.flow.phase = 105,
                Song::Fading => self.flow.phase = 104,
                Song::Playing | Song::Stopped => self.flow.phase = 103,
                _ => {}
            },
            103 if self.music(op::CloseSong, [0; 4])? => self.flow.phase = 104,
            104 if self.host.audio.song() == Song::Idle => self.flow.phase = 105,
            105 if self.music(op::LoadSong, [4, 0, 0, 0])? => {
                self.flow.choice = 0;
                return Ok(OPEN_RESULTS);
            }
            500 if self.flow.choice != 0 => {
                self.flow.resume = match (w.stage, self.flow.choice) {
                    (28, _) | (_, 3) => 600,
                    (_, 1) => 800,
                    (_, 2) => 700,
                    _ => self.flow.resume,
                };
                self.flow.phase = 501;
                self.stop_result_music()?;
            }
            501 => self.stop_result_music()?,
            502 if self.host.audio.song() == Song::Idle => return Ok(RELEASE_SCENE),
            503 if self.saved()? => {
                bits(self.ram, w.clock.flags, 0, LOADING)?;
                self.flow.phase = self.flow.resume;
            }
            600 | 700 | 801 if self.host.audio.song() == Song::Idle => {
                self.flow.phase += 1;
                return Ok(VOLUMES);
            }
            601 | 701 | 802 => return Ok(VOLUMES),
            602 => {
                self.title()?;
                if w.stage == 28 {
                    self.ram.write(w.returning, bytes_of(&1u32))?;
                }
            }
            702 => {
                self.change(w.selection)?;
                self.mode(8)?;
            }
            800 => {
                let limit = if w.stage == 17 {
                    0
                } else if w.layout == 2 {
                    8
                } else {
                    12
                };
                let number = self.ram.read::<i16>(w.number)?.wrapping_add(1);
                self.ram.write(w.number, bytes_of(&number))?;
                self.flow.phase = if number >= limit { 801 } else { 900 };
            }
            803 => self.title()?,
            900 => {
                let number = self.stage()?;
                let mut progress = self.ram.read::<Progress>(w.progress)?;
                let ranks = &mut progress.missions[w.layout as usize][number].rank;
                let layout = next_layout(ranks, self.ram.read(w.variant)?);
                self.ram.write(w.variant, bytes_of(&layout))?;
                self.ram.write(w.progress, bytes_of(&progress))?;
                self.change(w.preview)?;
                self.mode(10)?;
            }
            _ => {}
        }
        Ok(0)
    }

    pub(super) fn coop(&mut self, previous: u32) -> Result<u32> {
        let w = self.w;
        let phase = self.flow.phase;
        match previous {
            RELEASE_SCENE => {
                bits(self.ram, w.effects, 7, 0x20)?;
                self.host.graphics.overlay.fade.start(20, FROM_BLACK);
                return Ok(MENU_FOG);
            }
            MENU_FOG => {
                self.fog()?;
                self.flow.phase = 1;
            }
            UPDATE_LOBBY => self.flow.phase = 300,
            FIRST_ITEMS if self.flow.phase == 200 => return Ok(SECOND_ITEMS),
            FIRST_ITEMS => {
                self.mode(7)?;
                self.reset();
                return Ok(LOCAL_PAIR);
            }
            LOCAL_PAIR => return Ok(SECOND_ITEMS),
            SECOND_ITEMS if self.flow.phase == 200 => self.enter_stage()?,
            SECOND_ITEMS => self.ram.write(self.task, bytes_of(&w.multiplayer))?,
            _ => match phase {
                0 => {
                    self.mode(11)?;
                    return Ok(RELEASE_SCENE);
                }
                1 => match self.host.audio.song() {
                    Song::Idle | Song::Fading => self.flow.phase = 10,
                    Song::Playing | Song::Stopped => self.flow.phase = 5,
                    _ => {}
                },
                5 if self.music(op::CloseSong, [0; 4])? => self.flow.phase = 10,
                10 if self.host.audio.song() == Song::Idle => {
                    if w.connected != 0 {
                        if self.flow.result & 16 != 0 {
                            return Ok(UPDATE_LOBBY);
                        }
                        if self.flow.result & 32 != 0 {
                            let interrupted = self.ram.read::<i32>(w.interrupted)? != 0;
                            self.ram.write(w.interrupted, &[0; 4])?;
                            self.lobby()?;
                            if !interrupted {
                                self.ram.write(w.resume_lobby, bytes_of(&1u32))?;
                                bits(self.ram, w.clock.flags, 0, LOADING)?;
                            }
                        }
                    } else {
                        self.flow.phase = if self.flow.result & 8 != 0 {
                            200
                        } else if self.flow.result & 16 != 0 {
                            300
                        } else {
                            100
                        };
                    }
                }
                100 => self.title()?,
                200 => return Ok(FIRST_ITEMS),
                300 => {
                    self.display()?;
                    self.ram.write(w.signals, &[0; 4])?;
                    return Ok(FIRST_ITEMS);
                }
                _ => {}
            },
        }
        Ok(0)
    }
}

#[test]
fn layout_search_never_promotes_to_a_higher_unlocked_layout() {
    let mut ranks = [-1, -1, 5];
    assert_eq!(next_layout(&mut ranks, 1), 0);
    assert_eq!(ranks, [0, -1, 5]);
    ranks[1] = 3;
    ranks[2] = -1;
    assert_eq!(next_layout(&mut ranks, 2), 1);
}
