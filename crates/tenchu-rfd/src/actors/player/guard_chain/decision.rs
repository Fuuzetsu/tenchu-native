//! Follow-up decisions watch a contact until it connects or until the
//! input window opens. Keep the contact roll and the direction roll separate.
use super::*;

fn chances(service: u32, step: u16, hit: bool) -> i32 {
    match (service, step, hit) {
        (op::ChooseBs01, 0..=2, true) => 97,
        (_, _, true) => 95,
        (op::ChooseBs01, 0, false) => 70,
        (op::ChooseBs01, _, false) => 50,
        (op::ChoosePl01, _, false) => 30,
        (_, 0, false) => 50,
        _ => 30,
    }
}

impl Player<'_, '_> {
    fn choose_followup(&mut self, service: u32) -> Result<()> {
        let phase = self.read::<u16>(DECISION)?;
        let stop = match service {
            op::ChooseThreeHits => 4,
            op::ChooseBs01 => 10,
            _ => 6,
        };
        if phase == 100 {
            return self.change(1228, 0x10000, 0);
        }
        if phase >= stop {
            if phase == stop && self.read::<i16>(PHASE)? > stop as i16 / 2 + 1 {
                self.write(DECISION, 100u16)?;
            }
            return Ok(());
        }
        if phase.is_multiple_of(2) {
            let hit = target::hit_player_body(self.ram, self.actor)?;
            self.write(HIT_PLAYER, i16::from(hit))?;
            if hit {
                self.write(DECISION, phase + 1)?;
            }
        }
        let step = phase / 2;
        if step != 0 && self.read::<i16>(PHASE)? < step as i16 + 1 {
            return Ok(());
        }
        let window = self.read::<u32>(NEXT_WINDOW)?;
        if self.read::<i32>(FRAME)? < i32::from(self.ram.read::<i16>(window)?) {
            return Ok(());
        }
        let chance = chances(service, step, self.read::<i16>(HIT_PLAYER)? != 0);
        if self.rng.below(100) > chance {
            return self.write(DECISION, 100u16);
        }
        let mut buttons = X;
        if step == 0 && matches!(service, op::ChoosePl20 | op::ChoosePl01) {
            let down = if service == op::ChoosePl20 { 70 } else { 50 };
            if self.rng.below(100) > down {
                buttons |= u32::from(Pad::DOWN);
            }
        }
        self.write(HELD, buttons)?;
        self.write(DECISION, 2 * step + 2)
    }

    fn midpoint(&mut self, second: i32) -> Result<()> {
        let enemy = self.read(ENEMY)?;
        target::approach(self.ram, self.actor, enemy, FRAC_PI_2, self.scene.pal != 0)?;
        let phase = self.read::<u16>(DECISION)?;
        let next = match phase {
            0 => {
                if self.rng.below(3) != 0 {
                    1u16
                } else {
                    2
                }
            }
            1 | 4 if self.read::<f32>(MODEL + 84)? >= self.read::<f32>(MODEL + 88)? * 0.5 => {
                self.write(HELD, X)?;
                phase + 1
            }
            2 if self.read::<i32>(ANIMATION)? == second => 3,
            3 => {
                if self.rng.below(2) == 1 {
                    5
                } else {
                    4
                }
            }
            _ => return Ok(()),
        };
        self.write(DECISION, next)
    }
    pub(in crate::actors::player) fn duel_decision(&mut self, service: u32) -> Result<u32> {
        match service {
            op::DuelFollowup => {
                if self.read::<u16>(1224)? == 8
                    && self.read::<i32>(FRAME)? > 26
                    && self.read::<i16>(766)? != 0
                {
                    self.write(HELD, X)?;
                    self.write(766, 0i16)?;
                }
            }
            op::Bs01Guard | op::Bs11Neutral => {
                if self.scene.enemies == 0 {
                    self.write(HELD, if service == op::Bs01Guard { B } else { 0 })?;
                }
            }
            op::Swing117 | op::Swing118 => {
                self.midpoint(if service == op::Swing117 { 117 } else { 118 })?
            }
            _ => self.choose_followup(service)?,
        }
        Ok(0)
    }
}

#[test]
fn bs01_retains_the_improved_hit_odds_only_for_the_first_three_choices() {
    assert_eq!(
        (0..5)
            .map(|step| chances(op::ChooseBs01, step, true))
            .collect::<Vec<_>>(),
        [97, 97, 97, 95, 95]
    );
    assert_eq!(chances(op::ChooseBs01, 0, false), 70);
    assert_eq!(chances(op::ChooseBs01, 1, false), 50);
}
