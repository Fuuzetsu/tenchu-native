//! The original save tasks fall through to the first countdown tick on
//! the frame of the transfer. All timers count logic ticks.
use super::{SaveData, Slot};
use crate::Pad;

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) enum Kind {
    Automatic,
    Load,
    Save,
    Warning,
    Space,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) enum Message {
    Hidden = -1,
    Unreadable = 0,
    Loaded = 1,
    ConfirmLoad = 2,
    Missing = 3,
    ConfirmSave = 4,
    Saved = 6,
    ConfirmExit = 9,
    Overwrite = 10,
    Writing = 11,
    Buttons = 13,
    Reading = 14,
    NewSave = 18,
}
use Message::*;

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Transfer {
    pub kind: Kind,
    pub phase: i32,
    pub message: Message,
    pub finished: bool,
    pub loaded: bool,
    confirm_exit: bool,
    timer: u8,
}

impl Transfer {
    pub fn begin(kind: Kind, confirm_exit: bool, slot: &mut Slot) -> Self {
        let (phase, message) = match kind {
            Kind::Automatic => {
                slot.auto_load = 0;
                (0, Hidden)
            }
            Kind::Load => (0, ConfirmLoad),
            Kind::Save => (0, ConfirmSave),
            Kind::Warning => {
                if slot.auto_load == 0 {
                    slot.auto_load = -1;
                }
                (
                    slot.auto_load,
                    match slot.auto_load {
                        10 => Unreadable,
                        20 => Missing,
                        _ => Hidden,
                    },
                )
            }
            // The portable slot is always large enough for one full save.
            Kind::Space => (0, Hidden),
        };
        Self {
            kind,
            phase,
            message,
            finished: false,
            loaded: false,
            confirm_exit,
            timer: 0,
        }
    }

    pub fn tick(&mut self, slot: &mut Slot, current: &mut SaveData, buttons: u16) {
        self.loaded = false;
        let accept = buttons & Pad::A != 0;
        let cancel = buttons & Pad::B != 0;
        let acknowledge = buttons & (Pad::A | Pad::START) != 0;
        if self.timer != 0 {
            self.countdown(slot);
            return;
        }
        match self.kind {
            Kind::Automatic => {
                if slot.bytes.is_none() {
                    slot.auto_load = 20;
                    self.finished = true;
                } else if !slot.load(current) {
                    slot.auto_load = 10;
                    self.finished = true;
                } else {
                    self.loaded = true;
                    self.wait(2, Loaded);
                }
            }
            Kind::Load => match self.phase {
                0 if accept => self.phase = 10,
                0 if cancel => self.phase = 40,
                10 if slot.bytes.is_none() => self.show(30, Missing),
                10 if !slot.load(current) => self.show(20, Unreadable),
                10 => {
                    self.loaded = true;
                    self.wait(12, Reading);
                }
                20 | 30 if acknowledge => self.finished = true,
                40 => self.finished = true,
                _ => {}
            },
            Kind::Save => match self.phase {
                0 if accept => self.show(10, Hidden),
                0 if cancel => self.cancel(),
                10 if slot.bytes.is_none() => self.show(30, Hidden),
                10 | 11 => {
                    self.show(11, Overwrite);
                    if accept {
                        self.show(12, Writing);
                    } else if cancel {
                        self.cancel();
                    }
                }
                12 | 30 => {
                    slot.write(current);
                    self.wait(13, Writing);
                }
                50 if accept => self.finished = true,
                50 if cancel => self.show(0, ConfirmSave),
                _ => {}
            },
            Kind::Warning => match self.phase {
                ..0 => self.finished = true,
                10 if acknowledge => {
                    // At the unreadable-file warning the game deletes the
                    // damaged file before offering to create its replacement.
                    slot.bytes = None;
                    slot.changed = true;
                    self.show(11, NewSave);
                }
                11 if acknowledge => self.show(12, Hidden),
                11 if cancel => self.dismiss(slot),
                12 => {
                    slot.write(&SaveData::default());
                    self.wait(13, Writing);
                }
                20 if acknowledge => self.dismiss(slot),
                _ => {}
            },
            Kind::Space => self.finished = true,
        }
    }

    fn show(&mut self, phase: i32, message: Message) {
        self.phase = phase;
        self.message = message;
    }

    fn cancel(&mut self) {
        if self.confirm_exit {
            self.show(50, ConfirmExit);
        } else {
            self.message = Hidden;
            self.finished = true;
        }
    }

    fn dismiss(&mut self, slot: &mut Slot) {
        slot.auto_load = -1;
        self.finished = true;
    }

    fn wait(&mut self, phase: i32, message: Message) {
        self.show(phase, message);
        self.timer = 59;
    }

    fn countdown(&mut self, slot: &mut Slot) {
        self.timer -= 1;
        if self.timer > 0 {
            return;
        }
        match self.message {
            Reading | Writing => {
                self.show(
                    self.phase + 1,
                    if self.message == Reading {
                        Loaded
                    } else {
                        Saved
                    },
                );
                self.timer = 60;
            }
            _ if self.kind == Kind::Warning => self.dismiss(slot),
            _ => self.finished = true,
        }
    }

    pub fn buttons(&self) -> Message {
        match self.message {
            ConfirmLoad | ConfirmSave | ConfirmExit | Overwrite | NewSave => Buttons,
            _ => Hidden,
        }
    }

    pub fn height(&self) -> i32 {
        match self.kind {
            Kind::Space => -1,
            Kind::Warning if self.phase < 0 => -1,
            Kind::Warning if matches!(self.message, Saved | Writing | NewSave) => 160,
            Kind::Warning => 112,
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_overwrite_then_replace_and_load_with_local_voice() {
        let old = SaveData {
            voice: 1,
            ..Default::default()
        }
        .encode();
        let mut slot = Slot::new(Some(old.clone()));
        let mut current = SaveData {
            difficulty: 2,
            voice: 2,
            ..Default::default()
        };
        current.progress.inventory[2].funds = 87;
        let mut save = Transfer::begin(Kind::Save, true, &mut slot);
        for (key, message) in [
            (Pad::A, Hidden),
            (0, Overwrite),
            (Pad::B, ConfirmExit),
            (Pad::B, ConfirmSave),
            (Pad::A, Hidden),
            (0, Overwrite),
            (Pad::A, Writing),
        ] {
            save.tick(&mut slot, &mut current, key);
            assert_eq!(save.message, message);
            assert!(!slot.changed);
            assert_eq!(slot.bytes.as_ref(), Some(&old));
        }
        for tick in 1..=120 {
            save.tick(&mut slot, &mut current, 0);
            assert!(slot.changed);
            assert_eq!(save.message, if tick < 60 { Writing } else { Saved });
            assert_eq!(save.finished, tick == 120);
        }
        let mut loaded = SaveData::default();
        let mut task = Transfer::begin(Kind::Load, false, &mut slot);
        task.tick(&mut slot, &mut loaded, Pad::A);
        task.tick(&mut slot, &mut loaded, 0);
        assert!(task.loaded);
        assert_eq!(loaded.voice, 0);
        assert_eq!(loaded.difficulty, 2);
        assert_eq!(loaded.progress.inventory[2].funds, 87);
        assert_eq!(
            SaveData::decode(slot.bytes.as_ref().unwrap()),
            Some(current)
        );
    }

    #[test]
    fn damaged_save_recovery_needs_two_acknowledgements() {
        let mut bytes = SaveData::default().encode();
        bytes[0] ^= 1;
        let mut slot = Slot::new(Some(bytes));
        let mut current = SaveData::default();
        let mut load = Transfer::begin(Kind::Automatic, false, &mut slot);
        load.tick(&mut slot, &mut current, 0);
        assert!(load.finished && !load.loaded && !slot.changed);
        let mut task = Transfer::begin(Kind::Warning, false, &mut slot);
        for _ in 0..90 {
            task.tick(&mut slot, &mut current, Pad::B);
            assert_eq!(task.message, Unreadable);
            assert!(!slot.changed);
        }
        task.tick(&mut slot, &mut current, Pad::START);
        assert!(slot.changed && slot.bytes.is_none());
        assert_eq!(task.message, NewSave);
        task.tick(&mut slot, &mut current, Pad::A);
        assert!(slot.bytes.is_none());
        task.tick(&mut slot, &mut current, 0);
        assert_eq!(
            SaveData::decode(slot.bytes.as_ref().unwrap()),
            Some(SaveData::default())
        );
        assert_eq!(task.message, Writing);
        for _ in 0..119 {
            task.tick(&mut slot, &mut current, 0);
        }
        assert!(task.finished);
        assert_eq!(slot.auto_load, -1);
    }
}
