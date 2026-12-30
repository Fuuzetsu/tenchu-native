//! Create_EneOptionTask applies signed byte masks immediately. Its task
//! reverses both operations later without restoring the old parts word.
use super::Player;

#[derive(serde::Serialize, serde::Deserialize)]
pub(in super::super) struct PartChange {
    action: i16,
    show: i8,
    hide: i8,
}

impl PartChange {
    pub(super) fn new(action: i32, show: i8, hide: i8) -> Self {
        Self {
            action: action as i16,
            show,
            hide,
        }
    }

    pub(super) fn start(&self, parts: &mut u32) {
        *parts |= self.show as u32;
        *parts &= !(self.hide as u32);
    }

    fn active(&self, parts: &mut u32, action: i32) -> bool {
        if action == i32::from(self.action) {
            return true;
        }
        *parts &= !(self.show as u32);
        *parts |= self.hide as u32;
        false
    }
}

impl Player {
    pub(crate) fn finish_part_changes(&mut self) {
        self.temporary_parts
            .retain(|p| p.active(&mut self.model.parts, self.actor.action));
    }
}

#[test]
fn signed_masks_reverse_in_task_order() {
    let mut parts = 1;
    let a = PartChange::new(21, -128, 1);
    a.start(&mut parts);
    assert_eq!(parts, 0xffff_ff80);
    let b = PartChange::new(22, 1, -128);
    b.start(&mut parts);
    assert_eq!(parts, 1);
    let mut tasks = vec![b, a];
    tasks.retain(|task| task.active(&mut parts, 22));
    assert_eq!(tasks.len(), 1);
    assert_eq!(parts, 1);
    parts |= 2;
    tasks.retain(|task| task.active(&mut parts, 23));
    assert!(tasks.is_empty());
    assert_eq!(parts, 0xffff_ff82);
}
