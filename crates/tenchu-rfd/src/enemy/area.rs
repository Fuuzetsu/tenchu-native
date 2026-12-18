use bytemuck::{Pod, Zeroable};

pub(super) fn layer(
    stage: u32,
    [x, y, z]: [f32; 3],
    previous: i32,
    room: impl Fn(usize) -> i8,
) -> i32 {
    match stage {
        2 => {
            let start = if previous != 0 {
                previous
            } else if y > -800. && (4260.0..=6200.).contains(&x) && (-3245.0..=-1460.).contains(&z)
            {
                2
            } else {
                1
            };
            if start == 1 {
                match room(0) {
                    80 if x > 3810. => 2,
                    87 => 2,
                    _ => start,
                }
            } else {
                match room(2) {
                    85 if x <= 3810. => 1,
                    86 => 1,
                    _ => start,
                }
            }
        }
        9 => match room(0) {
            20 => 1,
            21 => 2,
            _ if previous != 0 => previous,
            _ if z >= -4200. || y < -3150. => 2,
            _ => 1,
        },
        _ => previous,
    }
}

pub(super) fn in_range(
    distance: [f32; 2],
    limit: f32,
    mode: bool,
    alert: bool,
    include_alert: bool,
    keep_active: bool,
) -> bool {
    mode || (include_alert && (alert || keep_active))
        || distance[0] <= limit
        || distance[1] <= limit
}

#[derive(Clone, Copy, Default, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Activity {
    pub flags: u32,
    pub combat: u32,
    pub category: i16,
    pub grace: i16,
    pub alert: u16,
    pub visible: u16,
}

#[derive(Debug, PartialEq, Eq)]
#[repr(u32)]
pub(super) enum Registration {
    None,
    Enter,
    Leave,
    EnterFallen,
    LeaveFallen,
}

const DETACHED: u32 = 0x4000;
const RESTORE: u32 = 0x2000;
const OUTSIDE: u32 = 0x4000;
const INACTIVE: u32 = 0x10000000;

impl Activity {
    pub fn advance(&mut self, active: bool) -> (Registration, bool) {
        self.visible = if self.combat & INACTIVE != 0 {
            self.grace = 0;
            0
        } else if active {
            self.grace = 10;
            1
        } else if self.grace > 0 {
            self.grace -= 1;
            1
        } else {
            0
        };

        let fallen = self.alert == 16 && self.category < 9000;
        let outside = self.combat & OUTSIDE != 0;
        if self.visible != 0 && outside {
            let update = if self.combat & RESTORE != 0 {
                self.flags &= !DETACHED;
                Registration::Enter
            } else if fallen {
                Registration::EnterFallen
            } else {
                Registration::None
            };
            self.combat &= !(OUTSIDE | RESTORE);
            (update, false)
        } else if self.visible == 0 && !outside {
            self.combat |= OUTSIDE;
            let update = if self.flags & DETACHED == 0 {
                self.flags |= DETACHED;
                self.combat |= RESTORE;
                Registration::Leave
            } else if fallen {
                Registration::LeaveFallen
            } else {
                Registration::None
            };
            (update, true)
        } else {
            (Registration::None, false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leaving_an_area_runs_the_exit_callback_once_after_ten_ticks() {
        let mut actor = Activity::default();
        actor.advance(true);
        for _ in 0..10 {
            assert_eq!(actor.advance(false), (Registration::None, false));
            assert_eq!(actor.visible, 1);
        }
        assert_eq!(actor.advance(false), (Registration::Leave, true));
        assert_eq!(actor.advance(false), (Registration::None, false));
        assert_eq!(actor.advance(true), (Registration::Enter, false));
        assert_eq!((actor.flags, actor.combat), (0, 0));
        actor.combat = INACTIVE;
        assert_eq!(actor.advance(true), (Registration::Leave, true));
    }
}
