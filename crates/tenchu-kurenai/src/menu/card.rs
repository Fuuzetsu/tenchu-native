//! Priority-31000 memory-card dialogs. The active native campaign supplies
//! the directory check and the file operation. Scene 10 stays resident in
//! the options screen, while the lower-priority task waits for the dialog.
use super::{Art, Event, Menu, Quad, State, Tick};
use crate::input::{CIRCLE, CROSS};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardRequest {
    Check,
    Load,
    Save { overwrite: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardReply {
    Present,
    Empty,
    Damaged,
    Unavailable,
    Failed,
    Complete,
}

impl Menu {
    pub fn card_request(&self) -> Option<CardRequest> {
        if let State::Options(options, _) = &self.state {
            return options.card.as_ref()?.request;
        }
        None
    }

    /// For a successful load the host first replaces the active Save.
    pub fn card_reply(&mut self, result: CardReply) {
        if let State::Options(options, _) = &mut self.state
            && let Some(card) = &mut options.card
            && card.request.take().is_some()
        {
            card.reply = Some(result);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Scene,
    Ready,
    ConfirmLoad,
    LoadInput,
    Check,
    WaitCheck,
    Directory,
    WaitDirectory,
    ConfirmSave,
    SaveInput,
    Begin,
    Wait,
    Retry,
    RetryInput,
    Result,
    ResultWait,
    Done,
}

pub(super) struct Card {
    save: bool,
    overwrite: bool,
    step: Step,
    message: Option<u8>,
    secondary: Option<u8>,
    prompt: u8,
    delay: u8,
    request: Option<CardRequest>,
    reply: Option<CardReply>,
}

impl Card {
    pub(super) fn new(save: bool) -> Self {
        Self {
            save,
            overwrite: false,
            step: Step::Scene,
            message: None,
            secondary: None,
            prompt: 0,
            delay: 0,
            request: None,
            reply: None,
        }
    }

    fn choose(&mut self, tick: &mut Tick, poll: bool) -> Option<bool> {
        if self.delay > 0 {
            self.delay -= 1;
            return None;
        }
        self.prompt = 2;
        let pressed = tick.port.digital.pressed;
        let mut choice = None;
        if pressed & CIRCLE != 0 {
            tick.events.push(Event::Sound(22, 0));
            choice = Some(true);
        }
        // pollCardMenuChoice tests both buttons independently. The direct
        // confirmation paths instead give the acceptance button priority.
        if pressed & CROSS != 0 && (poll || choice.is_none()) {
            tick.events.push(Event::Sound(21, 0));
            choice = Some(false);
        }
        choice
    }

    fn result(&mut self, message: u8) {
        self.message = Some(message);
        self.step = Step::Result;
    }

    fn retry(&mut self, message: u8) {
        self.message = Some(message);
        self.step = Step::Retry;
    }

    pub(super) fn tick(&mut self, tick: &mut Tick) -> bool {
        use CardReply::*;
        use Step::*;
        self.prompt = self.prompt.saturating_sub(1);
        self.secondary = None;
        if self.step == ConfirmLoad {
            self.message = Some(37);
            self.delay = 45;
            self.step = LoadInput;
        }
        if self.step == Retry {
            self.delay = 45;
            self.step = RetryInput;
        }
        if self.step == Result {
            self.delay = 180;
            self.step = ResultWait;
        }
        match self.step {
            Scene => self.step = Ready,
            Ready => self.step = if self.save { Check } else { ConfirmLoad },
            LoadInput => match self.choose(tick, false) {
                Some(true) => self.step = Check,
                Some(false) => self.result(9),
                None => (),
            },
            Check => {
                self.message = Some(11);
                self.overwrite = false;
                self.request = Some(CardRequest::Check);
                self.step = WaitCheck;
            }
            WaitCheck => match self.reply {
                Some(Unavailable) => {
                    self.reply = None;
                    self.retry(12);
                }
                Some(_) => self.step = Directory,
                None => (),
            },
            Directory => self.step = WaitDirectory,
            WaitDirectory => match self.reply.take() {
                Some(status @ (Present | Empty)) if self.save => {
                    self.overwrite = status == Present;
                    self.step = ConfirmSave;
                }
                Some(Present) => self.step = Begin,
                Some(Empty) => self.retry(18),
                Some(Damaged) => self.retry(24),
                _ => self.retry(12),
            },
            ConfirmSave => {
                self.message = Some(if self.overwrite { 19 } else { 15 });
                self.delay = 45;
                self.step = SaveInput;
            }
            SaveInput => match self.choose(tick, true) {
                Some(true) => self.step = Begin,
                Some(false) => self.retry(8),
                None => (),
            },
            Begin => {
                self.request = Some(if self.save {
                    self.message = Some(if self.overwrite { 30 } else { 17 });
                    CardRequest::Save {
                        overwrite: self.overwrite,
                    }
                } else {
                    self.message = Some(16);
                    CardRequest::Load
                });
                self.step = Wait;
            }
            Wait => match self.reply.take() {
                Some(Complete) if self.save => self.result(if self.overwrite { 25 } else { 5 }),
                Some(Complete) => self.result(6),
                Some(Damaged) => self.retry(24),
                Some(Unavailable) => self.retry(12),
                Some(_) if self.save => self.retry(if self.overwrite { 1 } else { 31 }),
                Some(_) => self.retry(32),
                None => (),
            },
            RetryInput => {
                if matches!(self.message, Some(12 | 24)) {
                    self.secondary = Some(if self.save { 8 } else { 7 });
                }
                let poll = self.message != Some(8) || !self.overwrite;
                match self.choose(tick, poll) {
                    Some(true) => self.result(if self.save { 10 } else { 9 }),
                    Some(false) => self.step = Check,
                    None => (),
                }
            }
            ResultWait => {
                if tick.port.digital.pressed & 0xf0 != 0 || self.delay == 0 {
                    self.step = Done;
                } else {
                    self.delay -= 1;
                }
            }
            Done => return true,
            ConfirmLoad | Retry | Result => unreachable!(),
        }
        false
    }

    pub(super) fn draw(&self, out: &mut Vec<Quad>, art: &Art) {
        let prompt = (self.prompt > 0).then_some(27);
        for index in [self.message, self.secondary, prompt].into_iter().flatten() {
            let sprite = art.options.card[usize::from(index)];
            out.push(sprite.uploaded(art.extra(sprite.page), sprite.x, sprite.y));
        }
    }
}
