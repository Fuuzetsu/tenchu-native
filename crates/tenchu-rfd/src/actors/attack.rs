//! The poison attack holds its firing pose for 120 completed animation
//! ticks. Until the animation ends it can track a target but cannot fire.
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Default, Pod, Zeroable)]
pub(super) struct Attack {
    phase: i16,
    elapsed: i16,
    frame: i32,
    flags: u32,
    state: u32,
    combat: u32,
    render: u32,
}

const BEGIN: u32 = 1;
const LOOP: u32 = 2;
const TURN: u32 = 4;
const FIRE: u32 = 8;
const RECOVER: u32 = 16;
const RELEASE: u32 = 32;
const ENDED: u32 = 8;

impl Attack {
    pub fn tick(&mut self) -> u32 {
        match self.phase {
            0 => {
                self.state |= 0x100;
                self.flags |= 0x20;
                self.combat |= 0x10000;
                self.render |= 0x60000;
                self.elapsed = 0;
                self.phase = 1;
                BEGIN
            }
            1 if self.flags & ENDED != 0 => {
                self.phase = 2;
                // Starting animation 118 clears AnimationEnded before the
                // fallthrough to the target turn.
                LOOP | TURN
            }
            2 => {
                if self.flags & ENDED == 0 {
                    return TURN;
                }
                let mut operations = TURN;
                if self.frame % 16 == 0 {
                    operations |= FIRE;
                }
                self.elapsed = self.elapsed.wrapping_add(1);
                if self.elapsed >= 120 {
                    operations |= RECOVER;
                    self.phase = 4;
                }
                operations
            }
            3 | 4 => {
                self.phase = 4;
                if self.flags & ENDED == 0 {
                    return 0;
                }
                self.state &= !0x100;
                self.flags &= !0x20;
                self.combat &= !0x10000;
                self.render &= !0x60000;
                RELEASE
            }
            _ => 0,
        }
    }
}

#[test]
fn held_pose_can_fire_on_its_last_tick() {
    let mut attack = Attack {
        flags: ENDED,
        ..Default::default()
    };
    assert_eq!(attack.tick(), BEGIN);
    assert_eq!(attack.tick(), LOOP | TURN);
    attack.flags &= !ENDED;
    for _ in 0..24 {
        assert_eq!(attack.tick(), TURN);
    }
    attack.flags |= ENDED;
    let mut shots = 0;
    for frame in 9..=128 {
        attack.frame = frame;
        let action = attack.tick();
        shots += u32::from(action & FIRE != 0);
        if frame == 128 {
            assert_eq!(action, TURN | FIRE | RECOVER);
        }
    }
    assert_eq!(shots, 8);
    attack.flags &= !ENDED;
    assert_eq!(attack.tick(), 0);
    attack.flags |= ENDED;
    assert_eq!(attack.tick(), RELEASE);
}
