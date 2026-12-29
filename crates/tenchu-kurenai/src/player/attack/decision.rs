mod boss;
use super::Player;
use crate::{combat::Combat, enemy::Enemy, mission::Mission};

impl Player {
    pub(in crate::player) fn branch_contact(&mut self, combat: &Combat) -> i16 {
        let a = &mut self.attack;
        if a.hit_step == 0 {
            a.hit_target = None;
            a.hit_step = 1;
        }
        if a.hit_step == 1 {
            if let Some(t) = combat
                .object(self.actor.strike.hit_object)
                .filter(|t| t.human())
            {
                a.hit_target = Some(t.id);
                a.hit_step = 2;
            }
        } else if a.hit_step == 2
            && let Some(t) = combat.object(a.hit_target)
        {
            return 1
                | (i16::from(t.action_flags & 0x400 != 0) << 1)
                | (i16::from(t.action_flags & 0x100000 != 0) << 2);
        }
        0
    }
}

impl Enemy {
    pub(crate) fn combo_think(&mut self, m: &mut Mission, timer: &mut impl FnMut() -> u16) {
        let c = &self.unit.actor;
        let mode = c.guard.mode;
        if matches!(mode, 1 | 4 | 5 | 46) {
            self.boss_combo_decision(m, timer);
            return;
        }
        let action = c.action;
        let open = c.flags & 0x20000 == 0;
        let variant = self.unit.attack.combo.variant;
        let s = &mut self.state;
        // The previous variant and hit bits occupy the patrol counter and investigation timer.
        match s.think_step {
            0 => s.think_step = 1,
            1 | 2 => {
                if s.think_step == 1 {
                    s.investigation_frames = 0;
                    self.unit.attack.hit_target = None;
                    self.unit.attack.hit_step = 0;
                }
                s.think_step = 3;
            }
            3 => {
                s.investigation_frames |= self.unit.branch_contact(&m.combat);
                if open {
                    s.movement_buttons = 0;
                    s.patrol.counter = variant as i16;
                    if let Some(buttons) =
                        followup(mode, action, variant, s.investigation_frames, m, timer)
                    {
                        s.movement_buttons = buttons;
                        s.think_step = if buttons == 0 { 4 } else { 5 };
                    }
                }
            }
            5 if s.patrol.counter != variant as i16 => s.think_step = 1,
            5 if open => s.buttons = s.movement_buttons,
            _ => (),
        }
    }
}

fn followup(
    mode: u16,
    action: i32,
    i: usize,
    hits: i16,
    m: &mut Mission,
    timer: &mut impl FnMut() -> u16,
) -> Option<u32> {
    let hit = hits & 2 != 0;
    let (chance, fork) = match mode {
        15 | 32 if i == 1 && hits & 6 != 0 => {
            let (back, attack) = if hits & 4 != 0 { (40, 70) } else { (60, 80) };
            let roll = m.random.integer(100, timer());
            return Some(if roll < back {
                0x4080
            } else if roll < attack {
                0x80
            } else {
                0
            });
        }
        15 | 32 => match i {
            0 => (80, false),
            1 => (30, true),
            _ => return None,
        },
        26 | 29 | 49 | 52 | 37 if action == 0x33 => match i {
            0 => (67, false),
            1 => (33, true),
            2 if mode == 37 => (67, false),
            3 if matches!(mode, 29 | 52) => (40, false),
            _ => return None,
        },
        _ => {
            let chances: &[i32] = match (mode, action) {
                (17 | 21 | 45 | 53 | 54, 0x33) => &[70, 10, 20, -1],
                (17 | 21 | 45 | 53 | 54 | 14 | 31, 0x35) | (20, _) => &[110, -1],
                (14 | 31, 0x33) => &[70, 40, -1],
                (16 | 33, _) => &[67, 33, 33, -1],
                (19 | 23 | 38, _) => &[50, -1],
                (30, _) => &[70, 30, -1],
                (37, 0x34) => &[67, -1],
                (2 | 3 | 6..=13 | 18 | 22 | 24 | 25 | 27 | 28 | 36 | 39 | 47 | 48 | 50 | 51, _) => {
                    &[67, 33, -1]
                }
                _ => return None,
            };
            (*chances.get(i)?, false)
        }
    };
    let threshold = if hit { chance.max(90) } else { chance };
    Some(if m.random.integer(100, timer()) >= threshold {
        0
    } else if fork && m.random.draw(timer()) & 1 == 0 {
        0x4080
    } else {
        0x80
    })
}
