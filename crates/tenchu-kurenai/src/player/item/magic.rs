use super::{HitEvent, Mission, Player, Resources};
use crate::player::Effect;
use glam::Vec3;
use tenchu_assets::{Result, kurenai::episode_index};

impl Player {
    pub(super) fn magic(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let code = self.item.code;
        let step = self.actor.step;
        match step {
            0 => {
                if code == 0x2730 {
                    self.actor.action_flags = 0x80000;
                } else if code == 0x2731 {
                    self.actor.action_flags = 0x100;
                }
                let motion = if code == 0x2738 { 0xeb } else { 0x7a };
                self.change_motion(data, motion, self.item.blend)?;
                self.item.held = Some(m.items.held(&self.actor, &data.items, code, 7)?);
                self.model.flags |= 1;
                self.actor.step = 1;
            }
            1 | 2 if code == 0x2738 => {
                if self.actor.step == 1 && self.motion_event & 1 != 0 {
                    self.kill_held(m);
                    m.hit_events.push(HitEvent::Effect {
                        actor: self.actor.id,
                        kind: 0x7e,
                        position: self.actor.position,
                        angles: self.actor.rotation,
                    });
                    m.particles.fire_scroll(
                        &mut m.combat,
                        self.actor.id,
                        self.actor.position,
                        self.actor.rotation,
                    );
                    m.quake.start(
                        self.actor.position,
                        [6., 0.35, 1.],
                        50,
                        &mut m.random,
                        timer,
                    );
                    m.hit_events.push(HitEvent::Quake {
                        position: self.actor.position,
                        quake: [6., 0.35, 1.],
                        horizontal_chance: 50,
                    });
                    m.hit_events.push(self.actor.sound_event(0x3d));
                    self.actor.step = 2;
                }
                if self.motion_end() {
                    self.neutral_motion(data, 4, 4)?;
                }
            }
            1 if self.motion_end() => {
                m.start_clash_flash(&self.actor, 4, 10);
                let fade = Effect::Fade {
                    kind: 4,
                    frames: 10,
                };
                let id = if code == 0x2730 { 0x6e } else { 0x6f };
                m.particles
                    .hit(id, self.actor.id, self.actor.position, Vec3::NEG_Y);
                let smoke = Effect::Hit {
                    id,
                    position: Some(self.actor.position),
                    direction: Some(Vec3::NEG_Y),
                };
                if code == 0x2730 {
                    self.effects.extend([smoke, fade]);
                    self.model.render_flags |= 0x1000;
                } else {
                    self.effects.extend([fade, smoke]);
                    self.model.render_flags |= 0x20000;
                    self.actor.status_time = 900;
                    self.actor.status |= 8;
                    self.item.frames = 30;
                }
                m.hit_events.push(self.actor.sound_event(0x3e));
                self.kill_held(m);
                self.actor.step = 2;
            }
            2 if code == 0x2730 => {
                let row = episode_index(m.episode as u8)?;
                let index = (m.random.draw(timer()) & 3) as usize;
                let model = data.disguises[row][index];
                self.model.switch_skin(&data.rigs[&model]);
                self.actor.model_resource = model;
                m.hit_events.push(HitEvent::Skin(self.actor.id, model));
                self.actor.disguise_time = 1200;
                self.actor.status |= 0x20;
                self.item.frames = 30;
                self.actor.step = 3;
            }
            2 | 3 => {
                self.item.frames -= 1;
                if self.item.frames < 0 {
                    self.neutral_motion(data, 4, 4)?;
                }
            }
            _ => (),
        }
        Ok(())
    }
}
