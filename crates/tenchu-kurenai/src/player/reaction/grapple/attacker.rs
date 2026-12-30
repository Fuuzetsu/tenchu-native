use super::{ActorResponse, FallEnd, Mission, Player, Resources, Result, SQUARE, wrap};

impl Player {
    fn request_paired_combo(&mut self, requested: bool) {
        self.actor.paired_combo = requested;
        self.set_facing_aligned(requested);
    }

    pub(in crate::player) fn hero_grab(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        let id = self
            .actor
            .damage
            .target
            .ok_or("Missing Kurenai grab victim")?;
        let other = m
            .combat
            .partner(id)
            .ok_or("Missing Kurenai grab victim state")?;
        let ayame = matches!(self.actor.definition, 1 | 11 | 13 | 14);
        if self.actor.step == 0 {
            self.actor.think(11);
            if ayame {
                self.actor.action_flags = 0x2004;
                self.actor.action_flags2 |= 0x18;
                self.actor.disguise_time = 0;
            } else {
                self.actor.action_flags2 &= !0x200800100;
            }
            if other.step == 0 {
                if !ayame {
                    self.grab_released(data, m, id, 0x43)?;
                }
                return Ok(());
            }
            self.actor.step = 1;
        }
        if self.actor.step == 1 {
            let pose = m.combat.poses.get(&id).ok_or("Missing Kurenai grab pose")?;
            if ayame {
                self.actor.position = pose.translation;
                self.model.set_position(self.actor.position);
            } else {
                self.camera_action = 0;
                self.actor.action_flags2 |= 8;
                self.model.hold(true);
            }
            self.actor.rotation.y = wrap(pose.rotation.y);
            self.model.set_direction(self.actor.rotation);
            if !ayame {
                self.actor.position = pose.translation;
                self.model.set_position(self.actor.position);
            }
            self.change_motion(data, 186, 0)?;
            if ayame {
                self.actor.action_flags2 &= !0x800000;
            }
            self.actor.begin_pair(m, id);
            if ayame {
                self.model.hold(true);
            } else {
                self.request_paired_combo(false);
            }
            self.actor.step = 2;
            if !ayame {
                self.grab_released(data, m, id, 0x43)?;
            }
            return Ok(());
        }
        if matches!(self.actor.step, 2 | 3) && other.action == 0x48 {
            self.actor.change_action(0x49);
            return Ok(());
        }
        if ayame {
            self.ayame_grab(data, m, id)
        } else {
            self.rin_grab(data, m, id)
        }
    }

    fn rin_grab(&mut self, data: &Resources, m: &mut Mission, id: usize) -> Result<()> {
        match self.actor.step {
            2 => {
                self.tech_camera_target(m, Some(id), 28);
                self.actor.step = 3;
            }
            3 | 4 if self.model.index >= 90 => {
                let first = self.actor.step == 3;
                // Retail also checks whether a wrapped direction exceeds 2500.
                let high = m
                    .combat
                    .poses
                    .get(&id)
                    .is_some_and(|p| (self.model.translation.y - p.translation.y).abs() > 60.);
                if self.actor.paired_combo && (!first || self.actor.abilities & 4 != 0) && !high {
                    self.set_yaw(self.model.rotation.y);
                    self.change_motion(data, if first { 188 } else { 190 }, 0)?;
                    self.model.set_position(self.actor.position);
                    self.tech_camera_target(m, Some(id), if first { 29 } else { 30 });
                    m.actor_response(id, ActorResponse::PairedMotion(if first { 1 } else { 2 }));
                    if first {
                        self.request_paired_combo(false);
                    }
                    self.actor.step = if first { 4 } else { 10 };
                } else {
                    self.actor.step = 10;
                }
            }
            3 if self.model.index > 60 && self.matched_commands & 0x3000000 != 0 => {
                self.request_paired_combo(true)
            }
            4 if self.model.index > 84 => {
                if self.matched_commands & 0x3000000 != 0 {
                    self.actor.step = 10;
                } else if self.matched_commands & 0x4000000 != 0 {
                    self.request_paired_combo(true);
                }
            }
            10 | 11 => {
                if self.actor.step == 10
                    && self.actor.abilities & 8 != 0
                    && self.input.buttons.pressed & SQUARE != 0
                {
                    if self.motion_event < 0 {
                        self.actor.action_flags2 |= 0x200000000;
                    }
                    self.actor.step = 11;
                }
                if self.motion_end() {
                    self.actor.flags &= !0x30040;
                    return self.neutral_motion(data, 4, 4);
                }
            }
            _ => (),
        }
        self.grab_released(data, m, id, 0x43)?;
        Ok(())
    }

    fn ayame_grab(&mut self, data: &Resources, m: &mut Mission, id: usize) -> Result<()> {
        if self.actor.step == 2 {
            self.tech_camera_target(m, Some(id), 32);
            self.actor.step = 3;
        }
        if matches!(self.actor.step, 3 | 4) {
            if self.actor.step == 3 {
                if self.model.index >= 56 {
                    self.actor.end_pair(m, false);
                    self.actor.step = 4;
                }
                // Step 4 runs on this tick even if this increment reaches 5.
                self.actor.step += 1;
            }
            if self.grab_released(data, m, id, 0x43)? || !self.motion_end() {
                return Ok(());
            }
            self.start_fixed_fall(0.77, 0.2);
            // BS09 uses Ayame's attack against the controlled hero.
            let player = if self.actor.control_type == 0 {
                self.actor.id
            } else {
                id
            };
            m.kill_tech_camera(player, true);
            self.actor.step = 5;
        }
        if self.actor.step == 5 {
            if m.combat
                .partner(id)
                .is_some_and(|t| (self.actor.stage_position.y - t.stage_position.y).abs() > 220.)
            {
                self.camera_action = 0;
            }
            if matches!(self.fixed_fall(), FallEnd::Ground) {
                self.end_fixed_fall();
                self.set_yaw(self.model.rotation.y);
                self.change_motion(data, 188, 0)?;
                self.actor.step = 6;
            }
        } else if self.actor.step == 6 && self.motion_end() {
            self.actor.flags &= !0x40;
            self.neutral_motion(data, 0, 0)?;
        }
        Ok(())
    }
}
