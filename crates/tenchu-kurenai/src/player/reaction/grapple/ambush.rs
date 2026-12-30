use super::{FallEnd, Mission, Player, Resources, Result, Stage};

impl Player {
    pub(super) fn ambushed(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
        id: usize,
        definition: u16,
    ) -> Result<()> {
        let (stand, camera) = match definition {
            22 | 25 | 28 => (64, 60),
            23 | 26 | 30 | 56 => (64, 61),
            24 | 27 | 31 | 57 => (62, 62),
            15 | 29 | 55 => (62, 65),
            _ => return Err(format!("Unknown Kurenai ambush from {definition}")),
        };
        if self.actor.step == 0 {
            let source = self.prepare_receiver(m, id, 0x2000, true)?;
            let d = source - self.actor.stage_position;
            self.action_facing = super::wrap(crate::math::atan2(d.x, d.z));
            self.set_yaw(self.action_facing);
            self.target_motion(data, 155, 0)?;
            self.start_fixed_fall(0.77, 0.2);
            self.actor.step = 1;
            return Ok(());
        }
        if self.actor.step == 1 {
            self.attacker_camera(m, id, camera);
            self.actor.step = 2;
        }
        if self.actor.step == 2 {
            if !self.escape_grab(data, m, timer)?
                && !self.grab_released(data, m, id, 0x4d)?
                && matches!(self.fixed_fall(), FallEnd::Ground)
            {
                self.end_fixed_fall();
                self.start_fixed_fall(0.77, 0.2);
                self.target_motion(data, 156, 0)?;
                self.actor.step = 3;
            }
        } else if self.actor.step == 3 {
            if matches!(self.fixed_fall(), FallEnd::Ground) {
                self.end_fixed_fall();
                self.actor.action_flags |= 0x810000;
                self.thrown_down(stand, 30);
            }
        } else {
            self.stand_up(data, stage, m, m.game.cutscene_status, timer)?;
        }
        Ok(())
    }
}
