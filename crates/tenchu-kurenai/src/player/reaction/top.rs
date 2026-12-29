use super::{ActorResponse, HitEvent, Mission, Player, Resources, Result};

impl Player {
    pub(in crate::player) fn hold_damage(
        &mut self,
        m: &mut Mission,
        damage: f32,
        timer: &mut impl FnMut() -> u16,
    ) {
        let c = &mut self.actor;
        let Some(source) = m.combat.object_mut(c.damage.source) else {
            return;
        };
        source.strike.flags = 1;
        source.strike.damage = damage;
        let source = *source;
        m.actor_response(source.id, ActorResponse::HoldDamage(damage));
        m.lose_life(c, c.armored_damage(&source), Some(&source), 0, timer);
        if c.control_type == 0 {
            m.hit_events.push(HitEvent::Rumble {
                port: 0,
                small: 1,
                large: 100,
                frames: 30,
            });
        } else {
            m.hit_events.push(HitEvent::LifeGauge {
                actor: c.id,
                reset: false,
            });
        }
    }

    pub(in crate::player) fn top_hold(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let player = self.actor.control_type == 0;
        match self.actor.step {
            0 => {
                self.actor.think(9);
                self.actor.action_flags = 0x400;
                self.actor.action_flags2 |= 8;
                self.model.hold(false);
                self.change_motion(data, 0xef, 0)?;
                if player {
                    self.tech_camera(m, 0x40);
                }
                self.actor.status_delay = 180;
                self.blend_frames = 0;
                self.actor.status_repeat = if m.difficulty == 2 {
                    m.random.integer(6, timer()) as i16
                } else {
                    1
                };
                self.actor.step = 1;
            }
            1 => {
                if player {
                    let pressed = self.input.buttons.pressed;
                    if pressed != 0 {
                        self.blend_frames += if pressed & 0xf000 != 0 { 1 } else { 2 };
                    }
                } else if self.actor.status_repeat == 0
                    && self.model.frame > self.model.index as f32 * 0.7
                {
                    self.blend_frames = 1000;
                }
                if self.blend_frames > 60 {
                    self.change_motion(data, 0xf0, 0)?;
                    self.actor.step = 2;
                    return Ok(());
                }
                self.actor.status_delay = self.actor.status_delay.wrapping_sub(1);
                if self.actor.status_delay < 0 {
                    if player {
                        m.hit_events.push(HitEvent::Xray(0));
                    }
                    self.actor.damage.source = self.actor.damage.owner;
                    self.hold_damage(m, 1000., timer);
                    self.change_motion(data, 0x15, 0)?;
                    self.actor.change_action(0x21);
                }
            }
            2 | 3 => {
                if self.actor.step == 2
                    && self.model.frame > f32::from(data.resolve(self.selected_motion)?.end) * 0.5
                {
                    self.actor.action_flags2 |= 0x200000000;
                    self.actor.step = 3;
                }
                if self.motion_end() {
                    self.neutral_motion(data, 4, 4)?;
                }
            }
            _ => (),
        }
        Ok(())
    }
}
