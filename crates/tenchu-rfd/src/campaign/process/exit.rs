use super::*;

impl<S: ReadAt> Mission<'_, '_, S> {
    pub(super) fn end(&mut self, service: u32, previous: u32) -> Result<u32> {
        let w = self.w;
        match service {
            op::FinishMission => {
                if w.stage == u32::from(crate::extra::STAGE) {
                    self.next(callback(op::ExitMission))?;
                    return Ok(0);
                }
                let callback = match (w.stage, w.layout) {
                    (0, 2) | (9, 1) => callback(op::ShowCredits),
                    (17, _) => callback(op::PlayEnding),
                    (0..=16 | 18 | 20..=26 | 28..=30, _) => {
                        if self.split()? || crate::campaign::multiplayer(w.stage) {
                            callback(op::CoopRoute)
                        } else {
                            callback(op::ResultsRoute)
                        }
                    }
                    _ => return Ok(0),
                };
                if previous == 0 {
                    return Ok(RELEASE_COMMON);
                }
                self.next(callback)?;
            }
            op::PlayEnding => match self.flow.phase {
                0 if previous == CLEAR_EFFECTS => {
                    self.flow.frames = 0;
                    self.flow.phase = 1;
                }
                0 if self.host.audio.song() == Song::Idle => return Ok(CLEAR_EFFECTS),
                1 => {
                    if self.flow.frames > 2 {
                        self.flow.phase += 1;
                    }
                    self.flow.frames = self.flow.frames.wrapping_add(1);
                }
                2 => {
                    bits(self.ram, w.clock.flags, 0, LOADING)?;
                    self.ram.write(w.movie, &[3])?;
                    self.ram.write(w.playing, &[0; 2])?;
                    self.ram.write(w.stop_movie, &[0])?;
                    self.flow.phase += 1;
                }
                3 if self.ram.read::<i8>(w.movie)? == 0 => self.flow.phase += 1,
                4 => self.next(callback(op::ResultsRoute))?,
                _ => {}
            },
            op::ShowCredits => {
                if previous == CREDITS {
                    self.flow.phase = 2;
                }
                match self.flow.phase {
                    0 if previous == CREDITS_VIEW => {
                        self.flow.choice = 0;
                        self.flow.phase = 1;
                    }
                    0 => {
                        self.mode(10)?;
                        bits(self.ram, w.effects, 7, 0)?;
                        return Ok(CREDITS_VIEW);
                    }
                    1 => return Ok(CREDITS),
                    2 if self.flow.choice == 0 => {}
                    2 | 3 => {
                        self.ram.write(w.credits, &[1])?;
                        self.flow.phase = 4;
                    }
                    4 if self.ram.read::<i8>(w.credits)? != 0 => {
                        self.mode(11)?;
                        self.next(callback(op::ResultsRoute))?;
                    }
                    _ => {}
                }
            }
            op::ExitMission => match previous {
                VOLUMES => self.flow.phase = 1,
                RELEASE_SCENE => return Ok(RELEASE_COMMON),
                RELEASE_COMMON => self.title()?,
                _ if self.flow.phase == 0 => return Ok(VOLUMES),
                _ if self.flow.phase == 1 && self.host.audio.song() == Song::Idle => {
                    return Ok(RELEASE_SCENE);
                }
                _ => {}
            },
            _ => unreachable!(),
        }
        Ok(0)
    }
}
