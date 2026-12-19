//! A single damage cylinder cycles through a reserved list. Room changes
//! overwrite the points, but leave the length and cursor alone.
#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Flame {
    count: i16,
    index: i16,
    started: bool,
    pub torches: bool,
}

#[derive(Debug, PartialEq)]
pub(super) enum Step {
    Wait,
    Disable,
    Move(usize),
}

impl Flame {
    pub fn new(count: i16, torches: bool) -> Self {
        Self {
            count,
            torches,
            ..Default::default()
        }
    }

    pub fn step(&mut self) -> Step {
        if !self.started && self.count < 0 {
            return Step::Wait;
        }
        if self.count <= 0 {
            self.started = false;
            return Step::Disable;
        }
        self.started = true;
        self.index += 1;
        if self.index >= self.count {
            self.index = 0;
        }
        Step::Move(self.index as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_visit_advances_and_an_empty_list_disables_the_shape() {
        let mut flame = Flame::new(-1, false);
        assert_eq!(flame.step(), Step::Wait);
        flame.count = 3;
        assert_eq!(flame.step(), Step::Move(1));
        assert_eq!(flame.step(), Step::Move(2));
        assert_eq!(flame.step(), Step::Move(0));
        flame.count = 0;
        assert_eq!(flame.step(), Step::Disable);
        flame.count = 1;
        assert_eq!(flame.step(), Step::Move(0));
    }
}
