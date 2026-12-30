//! Kumihimo paired action and the two priority-20000 cord tasks.
use super::{HitEvent, Mission, Player, Resources, Result};
use crate::{
    math::{normalized, sin_cos},
    player::jump::FallEnd,
};
use glam::Vec3;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Cord {
    action: i32,
    anchor: Option<Vec3>,
    finish: bool,
    pub start: Vec3,
    pub segment: Vec3,
    pub count: u8,
    pub hidden: u8,
}

impl Cord {
    fn new(action: i32) -> Self {
        Self {
            action,
            anchor: None,
            finish: false,
            start: Vec3::ZERO,
            segment: Vec3::NEG_Y * 20.0,
            count: 16,
            hidden: 0,
        }
    }

    pub fn points(&self) -> impl Iterator<Item = (Vec3, u8)> + '_ {
        let mut point = self.start;
        let fade = 128 / self.count;
        (0..self.count)
            .map(move |i| {
                let vertex = (point, 128 - i * fade);
                point += self.segment;
                vertex
            })
            .skip(usize::from(self.hidden))
    }
}

impl Player {
    fn finish_cord(&mut self) {
        if let Some(cord) = &mut self.cord {
            cord.finish = true;
        }
    }

    pub(crate) fn update_cord(&mut self, paused: bool) {
        let Some(cord) = &mut self.cord else {
            return;
        };
        let victim = cord.action == 0x47;
        // Kumihimo_Disp reads the bone even through the pause handler.
        // A newly created type 1 task establishes its anchor before an
        // older ZanEn at the same priority can suspend it.
        cord.start = self.model.bone_position(if victim { 10 } else { 7 });
        if paused && (victim || cord.anchor.is_some()) {
            return;
        }
        if self.actor.action != cord.action {
            self.cord = None;
            return;
        }
        if victim {
            if cord.finish {
                cord.hidden += 1;
                if cord.hidden >= 16 {
                    self.cord = None;
                }
            }
        } else if cord.finish {
            cord.count -= 1;
            if cord.count <= 1 {
                self.cord = None;
            }
        } else {
            let anchor = cord.anchor.get_or_insert_with(|| {
                let (s, c) = sin_cos(self.model.angles.y);
                self.model.bone_position(23) - Vec3::new(25.0 * s, 800.0, 25.0 * c)
            });
            cord.segment = normalized(*anchor - cord.start) * 20.0;
        }
    }

    pub(in crate::player) fn cord_attack(
        &mut self,
        data: &Resources,
        m: &mut Mission,
    ) -> Result<()> {
        let c = &mut self.actor;
        if c.step == 0 {
            c.think(11);
            c.action_flags = 0x2000;
            self.camera_action = 0;
            c.flags |= 0x30040;
            c.action_flags2 |= 8;
            self.change_motion(data, 227, 0)?;
            self.cord = Some(Cord::new(0x46));
            self.tech_camera_target(m, self.actor.damage.target, 44);
            self.actor.step = 1;
            return Ok(());
        }
        if c.step == 1 && self.model.index >= 278 {
            self.finish_cord();
            self.actor.step = 2;
        }
        if self.motion_end() {
            self.actor.flags &= !0x30040;
            self.neutral_motion(data, 4, 4)?;
        }
        Ok(())
    }

    fn cord_damage(&mut self, m: &mut Mission, timer: &mut impl FnMut() -> u16) {
        use crate::coop::PARTNER;

        let c = &mut self.actor;
        let mut source = c.damage.source.and_then(|id| {
            m.combat
                .object(Some(id))
                .copied()
                .or_else(|| m.items.damage_source(id))
        });
        // The projectile is gone before the paired motion starts. If the
        // other player has reused its slot by frame 280, use the category
        // and owner recorded on impact for this hit alone.
        if let Some(item) = &mut source
            && c.damage.category == 0x2748
            && matches!(
                (c.damage.owner, item.owner),
                (Some(0), Some(PARTNER)) | (Some(PARTNER), Some(0))
            )
        {
            item.category = c.damage.category;
            item.owner = c.damage.owner;
        }
        c.damage.owner = c.damage.source;
        m.lose_life(c, 20.0, source.as_ref(), 0, timer);
        m.hit_events.push(HitEvent::enemy_life(c));
        c.action_flags2 |= 0x40;
        c.step = 2;
    }

    pub(in crate::player) fn cord_victim(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let cut = m.game.cutscene_status;
        let step = self.actor.step;
        match step {
            0 => {
                self.actor.think(12);
                self.target_motion(data, 228, 0)?;
                self.actor.action_flags = 0x2004;
                self.camera_action = 0;
                self.actor.action_flags2 |= 0x800018;
                self.actor.flags |= 0x30040;
                self.model.hold(true);
                self.cord = Some(Cord::new(0x47));
                self.actor.step = 1;
            }
            1..=3 => {
                if self.actor.step == 1 {
                    if self.model.index >= 280 {
                        self.cord_damage(m, timer);
                    } else if !m
                        .combat
                        .object(self.actor.damage.owner)
                        .is_some_and(|a| a.action == 0x46)
                    {
                        self.finish_cord();
                        self.target_motion(data, 229, 0)?;
                        self.start_fixed_fall(2.0, 0.2);
                        self.actor.step = 10;
                    }
                }
                if self.actor.step <= 2 && self.model.index >= 348 {
                    self.finish_cord();
                    self.actor.step += 1;
                }
                if self.model.index > 350 {
                    self.start_fixed_fall(4.0, 0.2);
                    self.actor.step = 4;
                }
            }
            4 if matches!(self.fixed_fall(), FallEnd::Ground) => {
                self.end_fixed_fall();
                self.actor.action_flags2 &= !0x800010;
                self.actor.action_flags = 0x810400;
                self.model.hold(false);
                self.knockdown.set_launch(true);
                self.knockdown.step = 0;
                self.change_motion(data, self.knockdown.down, 0)?;
                self.knockdown.delay = 20;
                self.actor.step = 5;
            }
            5 if self.actor.life < 1.0 => {
                let c = &mut self.actor;
                c.think(6);
                c.action_flags2 |= 0x800020;
                c.action_flags = 0x8000;
                self.model.hold(true);
                c.flags |= 8;
                c.behavior_state = 0;
                c.change_action(33);
                c.damage.source = Some(c.id);
                c.damage.target = Some(c.id);
            }
            5 | 6 => {
                if self.actor.step == 5 {
                    self.actor.time = 0;
                    self.actor.step = 6;
                }
                self.stand_up(data, stage, m, cut, timer)?;
            }
            10 if matches!(self.fixed_fall(), FallEnd::Ground) => {
                self.end_fixed_fall();
                self.actor.flags &= !0x30040;
                self.neutral_motion(data, 8, 8)?;
            }
            _ => (),
        }
        Ok(())
    }
}
