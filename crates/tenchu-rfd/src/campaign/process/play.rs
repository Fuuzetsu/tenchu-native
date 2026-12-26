use super::*;
use crate::effects::night::{self, Flock};

// Player request bits and mission task signals are independent.
const FAILED: u16 = 1;
const FINISHED: u16 = 2;
const RESOLVE: u16 = 64;
const RESTART: u16 = 256;
const ITEMS: u16 = 512;

const END_STAGE: u32 = 1;
const RETURN: u32 = 2;
const COMPLETE: u32 = 4;
const DEFEAT: u32 = 8;
const RESTORING: u32 = 16;
const DECLINED: u32 = 32;
const RESTARTING: u32 = 64;
const CHANGING_ITEMS: u32 = 128;

impl<S: ReadAt> Mission<'_, '_, S> {
    fn populate(&mut self) -> u32 {
        if !matches!(self.w.stage, 16 | 26) && matches!(self.flow.next, 1 | 3) {
            self.flow.retries = self.flow.retries.wrapping_add(1);
        }
        POPULATE
    }

    fn activate(&mut self, previous: u32, result: u32) -> Result<u32> {
        let w = self.w;
        let command = match previous {
            0 => {
                self.mode(2)?;
                ACTIVATE
            }
            ACTIVATE if result == 0 => 0,
            ACTIVATE if self.split()? => ACTIVATE_PARTNER,
            ACTIVATE => INTRO_START,
            ACTIVATE_PARTNER => {
                let starts = self.ram.read::<u8>(w.starts)?;
                self.ram.write(w.starts, &[starts.wrapping_add(1)])?;
                self.host.audio.mission_listener(w.listener);
                INTRO_START
            }
            INTRO_START => match w.stage {
                17 => EQUIP,
                0 | 16 | 28 => {
                    if w.stage != 0 {
                        night::lights::start(self.host, self.ram)?;
                    }
                    self.populate()
                }
                4 | 6 => {
                    self.host
                        .waterfalls(self.ram, crate::cascade::SourceKind::Stage(w.stage))?;
                    self.populate()
                }
                5 | 8 | 11 => FIRE,
                7 => {
                    crate::effects::lava::start(self.host, self.ram)?;
                    crate::effects::story::circle(self.host, self.ram)?;
                    self.populate()
                }
                9 => {
                    crate::effects::sphere::cut::start(self.host, self.ram)?;
                    FIRE
                }
                12 | 26 => {
                    let kind = if w.stage == 12 {
                        Flock::Fireflies
                    } else {
                        Flock::Mosquitoes
                    };
                    night::flock(self.host, self.ram, kind, w.stage)?;
                    self.populate()
                }
                30 => BELLS,
                _ => self.populate(),
            },
            FIRE if matches!(w.stage, 5 | 11) => SEALS,
            POPULATE => {
                self.flow.phase = 2;
                return self.load_intro();
            }
            _ => self.populate(),
        };
        if command == INTRO_START {
            self.begin_intro()?;
        }
        Ok(command)
    }

    fn intro(&mut self, previous: u32) -> Result<u32> {
        match previous {
            0 => return Ok(if self.play_intro()? { SKY } else { 0 }),
            SKY if !matches!(self.w.stage, 29 | 30) => return Ok(LANDSCAPE),
            _ => {}
        }
        self.flow.frames = 490;
        self.flow.progress = 0.;
        bits(self.ram, self.w.clock.flags, LOAD_MASK, 0)?;
        self.ram.write(self.w.gray, &[0; 4])?;
        self.flow.phase = 4;
        Ok(0)
    }

    fn play(&mut self, previous: u32) -> Result<u32> {
        let w = self.w;
        let address = self.flow.player + 760;
        let mut requests = self.ram.read::<u16>(address)?;
        if requests & (FAILED | RESTART | ITEMS) == FAILED
            && self
                .host
                .extra
                .as_ref()
                .and_then(|a| a.gaisen.as_ref())
                .is_some_and(|d| {
                    d.source.events.outcome == tenchu_core::game::events::Outcome::Running
                })
        {
            // Authored T1 defeat scenes and their death wait own the handoff.
            // Keep the native request available to the observation bridge.
            return Ok(0);
        }
        if w.stage == u32::from(crate::extra::STAGE)
            && requests & (FAILED | RESTART | ITEMS | RESOLVE) == FAILED
        {
            requests |= RESOLVE;
            self.ram.write(address, bytes_of(&requests))?;
        }
        // The player, pits and enemy manager signal a campaign failure on a
        // single viewport. Multiplayer objectives own the verdict and retry.
        if requests & (FAILED | RESTART | ITEMS | RESOLVE) == FAILED
            && crate::campaign::multiplayer(w.stage)
            && !self.split()?
        {
            requests = (requests & !FAILED) | 4;
            self.ram.write(address, bytes_of(&requests))?;
        }
        if previous == CONTINUE_PROMPT {
            self.flow.phase = 6;
            return Ok(0);
        }
        if previous != STOP_TIMER {
            if self.ram.read::<i32>(w.exiting)? != 0 {
                self.flow.phase = 10000;
            }
            if requests & (FAILED | FINISHED) == 0 {
                return Ok(0);
            }
            self.mode(5)?;
            let difficulty = self
                .ram
                .read::<i8>(w.save + offset_of!(SaveData, difficulty) as u32)?;
            if difficulty <= 0 {
                if self.ram.read::<u32>(w.signals)? & DECLINED == 0 && requests == FAILED {
                    self.flow.choice = 0;
                    return Ok(CONTINUE_PROMPT);
                }
                bits(self.ram, w.signals, DECLINED, 0)?;
            }
            self.stop_clock()?;
            return Ok(STOP_TIMER);
        }
        self.flow.phase = 10;
        if requests & FAILED != 0 && requests & (RESTART | ITEMS) != 0 {
            let signal = if requests & RESTART != 0 {
                RESTARTING
            } else {
                CHANGING_ITEMS
            };
            bits(self.ram, w.signals, 0, signal)?;
            return Ok(0);
        }
        if w.stage == 28 {
            self.flow.skip = 1;
        }
        if requests & FAILED != 0 && requests & RESOLVE == 0 {
            bits(self.ram, w.signals, 0, DEFEAT)?;
            if w.stage != 16 {
                self.next(w.failure)?;
            }
        } else {
            let signals = if requests & RESOLVE != 0 {
                COMPLETE | DEFEAT
            } else {
                COMPLETE
            };
            bits(self.ram, w.signals, 0, signals)?;
            self.flow.result = u32::from(requests);
        }
        Ok(0)
    }

    fn continue_player(&mut self, previous: u32) -> Result<u32> {
        let w = self.w;
        if self.flow.phase == 6 {
            match self.flow.choice {
                1 => {
                    bits(self.ram, w.signals, 0, RESTORING)?;
                    bits(self.ram, self.flow.player + 372, 0, 0x400)?;
                    self.host.graphics.overlay.fade.start(30, TO_BLACK);
                    self.flow.phase = 7;
                }
                2 => {
                    bits(self.ram, w.signals, 0, DECLINED)?;
                    self.flow.phase = 5;
                }
                _ => {}
            }
        } else if matches!(previous, END_PLAYER_CAMERA | RESET_PLAYER_CAMERA) {
            if previous == END_PLAYER_CAMERA && self.restore()? {
                return Ok(RESET_PLAYER_CAMERA);
            }
            bits(self.ram, w.locks, 8, 0)?;
            let count = self.ram.read::<u16>(w.continues)?;
            self.ram
                .write(w.continues, bytes_of(&count.wrapping_add(1)))?;
            self.mode(3)?;
            self.host.graphics.overlay.fade.start(60, FROM_BLACK);
            bits(self.ram, w.signals, RESTORING, 0)?;
            self.flow.phase = 5;
        } else if self.host.graphics.overlay.fade.complete() {
            let address = self.flow.player + 760;
            let value = self.ram.read::<u16>(address)? & !FAILED;
            self.ram.write(address, bytes_of(&value))?;
            self.revive()?;
            return Ok(END_PLAYER_CAMERA);
        }
        Ok(0)
    }

    fn stop_music(&mut self, session: bool) -> Result<()> {
        let ready = if session { 10100 } else { 100 };
        if matches!(self.flow.phase, 10 | 10000) {
            match self.host.audio.song() {
                Song::Playing | Song::Stopped => self.flow.phase += 1,
                Song::Idle => self.flow.phase = ready,
                Song::Fading => self.flow.phase = ready - 50,
                Song::Loading | Song::Paused => {}
            }
            // Only the session exit path falls through to close on the first poll.
            if !session {
                return Ok(());
            }
        }
        if self.music(op::CloseSong, [0; 4])? {
            self.flow.phase = ready;
        }
        Ok(())
    }

    fn release(&mut self, previous: u32, result: u32) -> Result<u32> {
        let w = self.w;
        let session = self.flow.phase >= 10000;
        match previous {
            FOOTPRINTS => {
                if session {
                    self.stop_clock()?;
                }
                bits(self.ram, w.signals, 0, END_STAGE)?;
                return Ok(REMOVE_PLAYER);
            }
            REMOVE_PLAYER => {
                self.flow.player = 0;
                if self.split()? {
                    return Ok(REMOVE_PARTNER);
                }
                return Ok(STOP_STAGE);
            }
            REMOVE_PARTNER => {
                self.flow.second = 0;
                self.host.audio.mission_listener(0);
                return Ok(STOP_STAGE);
            }
            STOP_STAGE => {
                self.flow.phase += 1;
                return Ok(RELEASE_STAGE);
            }
            RELEASE_STAGE if result != 0 => return Ok(RESET_VIEW),
            RESET_VIEW | RELEASE_COMMON => self.flow.phase += 1,
            RELEASE_CONTACTS => {
                let requests = self.ram.read::<u32>(w.signals)?;
                if session || requests & (RESTARTING | CHANGING_ITEMS) != 0 {
                    self.flow.phase += 1;
                } else if self.ram.read::<u16>(w.clock.mode)? == 12 {
                    bits(self.ram, w.signals, 0, RETURN)?;
                    self.flow.phase += 1;
                } else {
                    return Ok(VOLUMES);
                }
            }
            RELEASE_SCENE => return Ok(RELEASE_COMMON),
            VOLUMES => {
                self.flow.phase = if self.flow.phase == 102 {
                    1000
                } else {
                    self.flow.phase + 1
                }
            }
            0 => match self.flow.phase {
                10 | 11 | 10000 | 10001 => self.stop_music(session)?,
                50 | 10050 if self.host.audio.song() == Song::Idle => {
                    self.flow.phase += 50;
                    if !session {
                        return Ok(FOOTPRINTS);
                    }
                }
                100 | 10100 => return Ok(FOOTPRINTS),
                101 | 10101 => return Ok(RELEASE_STAGE),
                102 | 10102 => return Ok(RELEASE_CONTACTS),
                103 | 10103 => return Ok(RELEASE_SCENE),
                104 | 10104 => return Ok(VOLUMES),
                105 => {
                    let signals = self.ram.read::<u32>(w.signals)?;
                    self.flow.phase = if signals & RESTARTING != 0 {
                        107
                    } else if signals & CHANGING_ITEMS != 0 {
                        108
                    } else {
                        106
                    };
                }
                10105 => self.flow.phase += 1,
                10106 => {
                    if self.ram.read::<i32>(w.interrupted)? != 0 {
                        self.ram.write(w.interrupted, &[0; 4])?;
                        self.lobby()?;
                    } else {
                        self.flow.retries = 0;
                        self.title()?;
                    }
                }
                _ => {}
            },
            _ => {}
        }
        Ok(0)
    }

    fn retry(&mut self, previous: u32) -> Result<u32> {
        let w = self.w;
        let phase = self.flow.phase;
        if previous != LOADOUT {
            self.flow.retries = 0;
            self.title()?;
            if !self.split()? {
                if phase == 107 {
                    if matches!(w.stage, 17 | 28) {
                        return Ok(LOADOUT);
                    }
                    let bag = self.ram.read::<[u8; 56]>(w.backup)?;
                    self.ram.write(w.items, &bag)?;
                } else {
                    let progress = self.ram.read::<Progress>(w.retry)?;
                    self.ram.write(w.progress, bytes_of(&progress))?;
                }
            }
        }
        match phase {
            106 => {
                self.flow.skip = 1;
                bits(self.ram, w.signals, RETURN, 0)?;
                w.clock.set(self.ram, 0)?;
            }
            108 if w.stage == 28 => {
                w.clock.set(self.ram, 0)?;
                self.ram.write(w.returning, bytes_of(&1u32))?;
                self.flow.skip = 1;
            }
            108 => {
                self.change(callback(op::ItemRoute))?;
                self.mode(8)?;
            }
            _ => self.enter_stage()?,
        }
        Ok(0)
    }

    pub(super) fn run(&mut self, previous: u32, result: u32) -> Result<u32> {
        if previous == LOADOUT {
            return self.retry(previous);
        }
        if matches!(previous, STOP_TIMER | CONTINUE_PROMPT) {
            return self.play(previous);
        }
        match self.flow.phase {
            0 => return self.activate(previous, result),
            1 | 2 => {
                self.flow.phase = 2;
                return self.load_intro();
            }
            3 => return self.intro(previous),
            4 => {
                if self.host.graphics.overlay.fade.complete() {
                    self.mode(3)?;
                    self.ram.write(self.w.clock.frames + 8, &[0; 4])?;
                    bits(self.ram, self.w.clock.timer, 1, 0)?;
                    self.start_clock()?;
                    self.flow.result = 0;
                    self.flow.phase = 5;
                    return self.play(0);
                }
            }
            5 => return self.play(previous),
            6 | 7 => return self.continue_player(previous),
            106..=108 => return self.retry(previous),
            1000 => {
                bits(self.ram, self.w.effects, 7, 0)?;
                self.next(if self.w.stage == 16 {
                    callback(op::ExitMission)
                } else {
                    callback(op::FinishMission)
                })?;
            }
            _ => return self.release(previous, result),
        }
        Ok(0)
    }
}
