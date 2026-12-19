use super::*;

impl<S: ReadAt> Mission<'_, '_, S> {
    pub(super) fn load(&mut self, previous: u32, result: u32) -> Result<u32> {
        let w = self.w;
        match previous {
            STAGE_AUDIO => {
                self.flow.phase = 1;
                return Ok(AUDIO_READY);
            }
            AUDIO_READY => {
                if result != 0 {
                    self.flow.phase = 10;
                }
            }
            COMMON_SCENE => {
                self.flow.progress = 0.;
                bits(self.ram, w.effects, 7, 0)?;
                self.ram.write(w.blend, &[0; 4])?;
                self.flow.phase = 11;
            }
            LOADING_SCREEN => {
                self.host.graphics.overlay.fade.start(60, FROM_BLACK);
                self.flow.phase = 12;
                if self.flow.ready != 0 {
                    return Ok(STAGE_SCENE);
                }
            }
            STAGE_SCENE => self.flow.phase = 13,
            LOAD_STAGE => {
                if result != 0 {
                    self.flow.progress = 1.;
                    self.flow.phase = 15;
                }
            }
            COLLISION => {
                if result != 0 {
                    return Ok(PROPS);
                }
            }
            PROPS => self.flow.phase = 16,
            FIRST_PLAYER => {
                self.flow.player = result;
                self.ram.write(w.players, bytes_of(&result))?;
                if self.split()? {
                    return Ok(SECOND_PLAYER);
                }
                self.flow.phase = 17;
            }
            SECOND_PLAYER => {
                self.flow.second = result;
                self.ram.write(w.players + 4, bytes_of(&result))?;
                self.flow.phase = 17;
            }
            LIGHTING => {
                self.ram.write(w.stage_step, &[0; 4])?;
                self.flow.phase = 18;
            }
            BEGIN_STAGE if result != 0 => {
                if w.online != 0 {
                    return Ok(SEND_READY);
                }
                self.next(w.run)?;
            }
            SEND_READY => self.flow.phase = 19,
            CHECK_READY => {
                if result & 2 != 0 || self.ram.read::<u32>(w.interrupted)? != 0 {
                    return Ok(CLEAR_READY);
                }
            }
            CLEAR_READY => self.next(w.run)?,
            0 => {
                self.ram.write(w.value, &[0; 4])?;
                match self.flow.phase {
                    0 => {
                        self.ram.write(w.common, &[0; 2])?;
                        bits(self.ram, w.clock.flags, 0, LOADING)?;
                        if self.host.files.resources.preload(w.stage, w.layout)? {
                            return Ok(STAGE_AUDIO);
                        }
                        self.flow.phase = 10;
                    }
                    1 => return Ok(AUDIO_READY),
                    10 => {
                        self.flow.ready = 0;
                        self.host.graphics.overlay.fade.start(5, TO_BLACK);
                        return Ok(COMMON_SCENE);
                    }
                    11 if self.ram.read::<u16>(w.common)? != 0 => {
                        bits(self.ram, w.clock.flags, LOAD_MASK, 0)?;
                        self.flow.loading = 0;
                        return Ok(LOADING_SCREEN);
                    }
                    12 if self.flow.ready != 0 => return Ok(STAGE_SCENE),
                    13 if self.flow.ready != 0 => self.flow.phase += 1,
                    14 => return Ok(LOAD_STAGE),
                    15 => return Ok(COLLISION),
                    16 => {
                        self.flow.loading = 1;
                        self.ram.write(w.locks, &[0; 4])?;
                        return Ok(FIRST_PLAYER);
                    }
                    17 if self.flow.loading == -1 => return Ok(LIGHTING),
                    18 => return Ok(BEGIN_STAGE),
                    19 => return Ok(CHECK_READY),
                    20 if self.host.audio.song() == Song::Idle => self.title()?,
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(0)
    }
}
