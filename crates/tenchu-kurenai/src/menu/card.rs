//! Priority-31000 memory-card dialogs. The active campaign supplies the
//! directory check and file operations. Scene 10 runs on its own at boot
//! and over the lower-priority options task for manual save and load.
use super::{Art, Event, Menu, Quad, State, Tick};
use crate::input::{CIRCLE, CROSS};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardRequest {
    Check,
    Directory,
    Poll,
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
        match &self.state {
            State::Card(card, ..) => card.request,
            State::Options(options, _) => options.card.as_ref()?.request,
            _ => None,
        }
    }

    /// For a successful load the host first replaces the active Save.
    pub fn card_reply(&mut self, result: CardReply) {
        let card = match &mut self.state {
            State::Card(card, ..) => Some(card),
            State::Options(options, _) => options.card.as_mut(),
            _ => None,
        };
        if let Some(card) = card
            && card.request.take().is_some()
        {
            card.reply = Some(result);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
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
    Retry(bool),
    RetryInput(bool),
    Result,
    ResultWait,
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Operation {
    Startup,
    Load,
    Save,
}

// Equal-priority requests start on the next field, before their
// submitting menu. MemCardCheck alternates slot requests and sync polls.
// The native file and resident disc icon add no hardware wait states.
const CHECK: u8 = 90 * 2;
const QUICK: u8 = 30 * 2;
const DIRECTORY: u8 = 4; // chdir and getdir, each with a separate completion
const TRANSFER: u8 = 14; // ENTER_DIRECTORY..CHECK_SAVE or CREATE_DIRECTORY..FINISH_SAVE

pub(super) struct Card {
    operation: Operation,
    overwrite: bool,
    step: Step,
    message: Option<u8>,
    secondary: Option<u8>,
    prompt: u8,
    delay: u8,
    remaining: u8,
    choice: Option<bool>,
    request: Option<CardRequest>,
    reply: Option<CardReply>,
}

impl Card {
    pub(super) fn new(operation: Operation) -> Self {
        Self {
            operation,
            overwrite: false,
            step: Step::Ready,
            // Nine MEMCARDJ sheets plus stage 100 and the final two
            // scene callbacks. Boot includes the initial submit. Options
            // and ProcessGame already submit on the creating field.
            remaining: super::scene_read_fields(9) + u8::from(operation == Operation::Startup),
            choice: None,
            message: None,
            secondary: None,
            prompt: 0,
            delay: 0,
            request: None,
            reply: None,
        }
    }

    // The host services requests after Menu::tick. Queue on the final
    // request field so an interrupted transfer cannot write a new slot.
    fn receive(&mut self, request: CardRequest) -> Option<CardReply> {
        self.remaining = self.remaining.saturating_sub(1);
        if self.remaining == 1 {
            self.request = Some(request);
        }
        if self.remaining == 0 {
            self.reply.take()
        } else {
            None
        }
    }

    fn choose(&mut self, tick: &mut Tick, poll: bool) -> Option<bool> {
        if self.delay > 0 {
            self.delay -= 1;
            return None;
        }
        self.prompt = 2;
        if self.choice.is_some() {
            return self.choice;
        }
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

    fn retry(&mut self, message: u8, unavailable: bool) {
        self.message = Some(message);
        self.delay = 45;
        self.step = Step::Retry(unavailable);
    }

    pub(super) fn tick(&mut self, tick: &mut Tick) -> bool {
        use CardReply::*;
        use Step::*;
        let startup = self.operation == Operation::Startup;
        let saving = self.operation == Operation::Save;
        self.prompt = self.prompt.saturating_sub(1);
        self.secondary = None;
        if self.step == ConfirmLoad {
            self.message = Some(37);
            self.delay = 45;
            self.step = LoadInput;
        }
        if let Retry(unavailable) = self.step {
            // The retry and error branches poll for input even on
            // the field that starts the quick check.
            self.choice = None;
            self.remaining = QUICK + 1;
            self.step = RetryInput(unavailable);
        }
        if self.step == Result {
            self.delay = 180;
            self.step = ResultWait;
        }
        match self.step {
            Ready => {
                self.remaining -= 1;
                if self.remaining != 0 {
                    return false;
                }
                self.step = if self.operation == Operation::Load {
                    ConfirmLoad
                } else {
                    Check
                }
            }
            LoadInput => match self.choose(tick, false) {
                Some(true) => self.step = Check,
                Some(false) => self.result(9),
                None => (),
            },
            Check => {
                self.message = Some(11);
                self.overwrite = false;
                self.remaining = CHECK;
                self.step = WaitCheck;
            }
            WaitCheck => match self.receive(CardRequest::Check) {
                Some(Unavailable) => {
                    self.retry(if startup { 22 } else { 12 }, true);
                }
                Some(_) => self.step = Directory,
                None => (),
            },
            Directory => {
                self.remaining = DIRECTORY;
                self.step = WaitDirectory;
            }
            WaitDirectory => match self.receive(CardRequest::Directory) {
                Some(status @ (Present | Empty)) if saving => {
                    self.overwrite = status == Present;
                    self.delay = 45;
                    self.step = ConfirmSave;
                }
                Some(Present) => self.step = Begin,
                Some(Empty) if startup => self.step = Done,
                // Checksum errors are reported after the transfer. Never
                // offer to overwrite an undecodable native slot.
                Some(Damaged) if !saving => self.step = Begin,
                Some(Empty) => self.retry(18, false),
                Some(Damaged) => self.retry(24, false),
                Some(_) => self.retry(if startup { 22 } else { 12 }, true),
                None => (),
            },
            ConfirmSave => {
                self.message = Some(if self.overwrite { 19 } else { 15 });
                self.remaining = QUICK;
                self.choice = None;
                self.step = SaveInput;
            }
            SaveInput => {
                self.choice = self.choose(tick, true);
                match self.receive(CardRequest::Poll) {
                    Some(Unavailable) => self.retry(12, true),
                    Some(_) => match self.choice.take() {
                        Some(true) => self.step = Begin,
                        Some(false) => self.retry(8, false),
                        None => self.step = ConfirmSave,
                    },
                    None => (),
                }
            }
            Begin => {
                self.message = Some(match (saving, self.overwrite) {
                    (true, true) => 30,
                    (true, false) => 17,
                    (false, _) => 16,
                });
                self.remaining = TRANSFER;
                self.step = Wait;
            }
            Wait => match self.receive(if saving {
                CardRequest::Save {
                    overwrite: self.overwrite,
                }
            } else {
                CardRequest::Load
            }) {
                Some(Complete) if saving => self.result(if self.overwrite { 25 } else { 5 }),
                Some(Complete) => self.result(6),
                Some(Damaged) => self.retry(24, false),
                Some(error) if saving => {
                    self.retry(if self.overwrite { 1 } else { 31 }, error == Unavailable)
                }
                Some(Unavailable) => self.retry(if startup { 22 } else { 12 }, true),
                Some(_) if startup => self.retry(4, false),
                Some(_) => self.retry(32, false),
                None => (),
            },
            RetryInput(unavailable) => {
                self.secondary = match (self.operation, self.message) {
                    (Operation::Startup, Some(4 | 24)) => Some(40),
                    (Operation::Save, Some(12 | 24)) => Some(8),
                    (Operation::Load, Some(12 | 24)) => Some(7),
                    _ => None,
                };
                let poll = self.message != Some(8) || !self.overwrite;
                self.choice = self.choose(tick, poll);
                let mut changed = false;
                if poll {
                    let Some(reply) = self.receive(CardRequest::Poll) else {
                        return false;
                    };
                    changed = (reply == Unavailable) != unavailable;
                }
                match self.choice.take() {
                    Some(true) if startup => self.step = Done,
                    Some(true) => self.result(if saving { 10 } else { 9 }),
                    Some(false) => self.step = Check,
                    None if changed => self.step = Check,
                    None if poll => self.step = Retry(unavailable),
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
            Done => {
                if startup && self.message != Some(6) {
                    *tick.save = Default::default();
                }
                return true;
            }
            ConfirmLoad | Retry(_) | Result => unreachable!(),
        }
        false
    }

    pub(super) fn draw(&self, out: &mut Vec<Quad>, art: &Art) {
        let prompt = (self.prompt > 0).then_some(27);
        for index in [self.message, self.secondary, prompt].into_iter().flatten() {
            let sprite = art.options.card[usize::from(index)];
            out.push(
                sprite
                    .uploaded(art.extra(sprite.page), sprite.x, sprite.y)
                    .glyph(),
            );
        }
    }
}

impl Card {
    pub(super) fn guide(&self) -> Option<super::Guide> {
        use super::Guide;
        let message = match self.message? {
            11 => "Checking for save data",
            37 => "Load saved progress?",
            15 => "Create a new save?",
            19 => "Overwrite the existing save?",
            16 => "Loading",
            17 => "Saving",
            30 => "Overwriting save",
            25 | 5 => "Progress saved",
            6 => "Progress loaded",
            9 => "Load cancelled",
            10 => "Save cancelled",
            12 | 22 => "Save storage unavailable",
            8 => "Cancel saving?",
            18 => "No save found",
            24 => "Save data is damaged",
            4 | 32 => "Load failed",
            1 | 31 => "Save failed",
            _ => return None,
        };
        let controls: &[&str] = match self.step {
            Step::ResultWait | Step::Result => &["Any face button  Continue"],
            _ if self.choice.is_some() || self.prompt == 0 => &[],
            Step::RetryInput(_) | Step::Retry(_) if self.operation == Operation::Startup => {
                &["Circle  Continue without loading", "Cross  Retry"]
            }
            Step::RetryInput(_) | Step::Retry(_) => &["Circle  Cancel", "Cross  Retry"],
            Step::LoadInput | Step::SaveInput | Step::ConfirmSave => {
                return Some(Guide::prompt(message));
            }
            _ => &[],
        };
        Some(Guide::new(message, controls))
    }
}
