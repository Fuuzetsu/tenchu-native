//! The damage cylinder is created after both emitters. Equal-priority tasks
//! run newest first, so it sees the previous position of the leading drop.
use super::Id;

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Contact {
    pub emitter: Id,
    phase: Phase,
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Phase {
    New,
    Registered,
    Retiring,
    Final,
}

#[derive(Debug, PartialEq)]
pub(super) enum Step {
    Register,
    Track,
    Remove,
    Wait,
    Destroy,
}

impl Contact {
    pub fn new(emitter: Id) -> Self {
        Self {
            emitter,
            phase: Phase::New,
        }
    }

    pub fn tick(&mut self, stop: bool, life: i16) -> Step {
        match self.phase {
            Phase::Retiring => {
                self.phase = Phase::Final;
                Step::Wait
            }
            Phase::Final => Step::Destroy,
            _ if stop || life <= 2 => {
                let registered = matches!(self.phase, Phase::Registered);
                self.phase = Phase::Retiring;
                if registered { Step::Remove } else { Step::Wait }
            }
            Phase::New => {
                self.phase = Phase::Registered;
                Step::Register
            }
            Phase::Registered => Step::Track,
        }
    }
}

#[test]
fn stops_colliding_two_ticks_before_task_destruction() {
    let mut body = Contact::new(1);
    assert_eq!(body.tick(false, 66), Step::Register);
    assert_eq!(body.tick(false, 3), Step::Track);
    assert_eq!(body.tick(false, 2), Step::Remove);
    assert_eq!(body.tick(false, 1), Step::Wait);
    assert_eq!(body.tick(false, 0), Step::Destroy);
    let mut cancelled = Contact::new(2);
    assert_eq!(cancelled.tick(true, 66), Step::Wait);
    assert_eq!(cancelled.tick(false, 65), Step::Wait);
    assert_eq!(cancelled.tick(false, 64), Step::Destroy);
}
