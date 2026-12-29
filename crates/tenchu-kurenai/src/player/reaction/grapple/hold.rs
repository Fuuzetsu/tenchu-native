use super::{HitEvent, Mission, Player, Resources, Result};
use tenchu_assets::kurenai::sequence::Event;

impl Player {
    pub(super) fn held_by_boss(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        source: usize,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.actor.step == 0 {
            self.actor.hold_partner = Some(source);
            self.throw_facing(m, source, 0x2004, true)?;
            self.target_motion(data, 167, 0)?;
            self.attacker_camera(m, source, 51);
            self.actor.step = 1;
            return Ok(());
        }
        let id = self
            .actor
            .hold_partner
            .ok_or("Missing Kurenai hold owner")?;
        let partner = *m
            .combat
            .partner(id)
            .ok_or("Missing Kurenai hold owner state")?;
        let step = self.actor.step;
        match step {
            1 => {
                if !self.escape_grab(data, m, timer)?
                    && !self.grab_released(data, m, id, 0x42)?
                    && self.motion_end()
                {
                    self.actor.action_flags = 0x200000000;
                    self.actor.damage.invulnerable = 0;
                    self.target_motion(data, 171, 0)?;
                    self.model.hold(false);
                    self.actor.step = 3;
                    self.camera_action = 0x8000;
                    m.hit_events.push(HitEvent::KillTechCamera(0x20000000));
                }
            }
            2 | 3 => {
                if self.actor.step == 2 && self.motion_end() {
                    self.actor.action_flags = 0x200000000;
                    self.target_motion(data, 171, 0)?;
                    if partner.motion == 168 {
                        m.hit_events.push(HitEvent::EnemyMotion(id, 170));
                    }
                    self.model.hold(false);
                    self.actor.step = 3;
                }
                if partner.motion == 172 || partner.action != 0x42 {
                    self.actor.action_flags &= !0x200000000;
                    self.target_motion(data, 173, 0)?;
                    self.model.hold(true);
                    self.actor.step = 4;
                } else {
                    let pose = m
                        .combat
                        .poses
                        .get(&id)
                        .ok_or("Missing Kurenai hold owner pose")?;
                    self.actor.rotation = pose.rotation;
                    self.model.set_direction(self.actor.rotation);
                    self.actor.position = pose.translation;
                    self.model.set_position(self.actor.position);
                }
            }
            4 if self.motion_end() => self.neutral_motion(data, 4, 4)?,
            100 => {
                self.actor.action_flags = 0x200000400;
                self.target_motion(data, 169, 0)?;
                self.damage_params(data, m, (-1, 21, 1, 0), timer)?;
                if m.combat.players[0].is_some_and(|p| p.id == self.actor.id) {
                    self.events.push(Event::Vibration {
                        player_only: false,
                        small: 0,
                        large: 100,
                        frames: 18,
                    });
                }
                self.model.set_slow_frames(4);
                self.impact_from(m, self.actor.damage.source, false);
                if matches!(partner.motion, 168 | 170) {
                    m.hit_events.push(HitEvent::EnemyMotion(id, 168));
                }
                self.model.hold(true);
                self.actor.step = 2;
            }
            _ => (),
        }
        Ok(())
    }
}
