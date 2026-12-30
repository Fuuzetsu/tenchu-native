use super::{Frame, Instance, Player, Roster, Streaming};
use crate::{
    math::wrap,
    mission::{HitEvent, Mission},
    motion::{orientation, transform},
};
use glam::Vec3;
use std::f32::consts::PI;
use tenchu_assets::kurenai::{collision::Group, skin::placements};

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Wall {
    #[serde(skip)]
    pub(super) data: placements::Wall,
    step: u8,
    delay: u8,
    frame: u8,
    yaw: f32,
    previous: f32,
}

fn rotate(player: &mut Player, pivot: Vec3, angle: f32) {
    let model = &mut player.model;
    let actor = &mut player.actor;
    let relative = model.translation - pivot;
    let matrix = orientation(Vec3::Y * angle, Vec3::ZERO);
    let mut position = transform(matrix, relative.extend(0.)).truncate() + pivot;
    position.y = actor.stage_position.y;
    model.set_position(position);
    actor.position = position;
    actor.stage_position = position;
    actor.previous_stage_position = position;
    actor.rotation.y = wrap(model.angles.y + angle);
    model.set_direction(actor.rotation);
}

fn camera(m: &mut Mission, scene: i8, owner: usize) {
    m.hit_events.push(HitEvent::EventCamera {
        owner: Some(owner),
        scene: scene as u8,
        event_group: false,
        auto_finish: false,
    });
}

impl super::Objects {
    /// A relocated rider gets a new camera and can leave the wall outside
    /// both visibility sets. Retire its task before waiting for another
    /// visible tick. A scene or map load still owns the game controls.
    pub(crate) fn interrupt_wall(&mut self, stream: &mut Streaming, partner: bool) -> bool {
        if stream.partner_wall != partner || stream.gimmicks & 0x40000000 == 0 {
            return false;
        }
        let Some(wall) = self.walls.iter_mut().find(|wall| wall.step != 0) else {
            return false;
        };
        stream.gimmicks &= !0x100;
        wall.reset(stream);
        // A move between fields can be followed by a redraw or a
        // checkpoint before the next priority 7000 display request.
        let pivot = Vec3::from(wall.data.pivot);
        if let Some(request) = self
            .models
            .iter_mut()
            .find(|m| m.model == wall.data.model && m.matrix.w_axis.truncate() == pivot)
        {
            *request = wall.instance();
        }
        true
    }
}

impl Wall {
    pub(super) fn new(data: placements::Wall) -> Self {
        Self {
            data,
            step: 0,
            delay: 0,
            frame: 0,
            yaw: 0.,
            previous: 0.,
        }
    }

    fn advance(&mut self, f: &mut Frame, stream: &mut Streaming, m: &mut Mission) {
        let w = &self.data;
        let pivot = w.pivot.into();
        if self.step == 0 {
            if stream.gimmicks & 0x40000000 != 0 {
                return;
            }
            let attached = |player: &Player, event: i8| {
                let actor = &player.actor;
                let p = actor.position;
                w.event == i16::from(event)
                    && actor.action_flags & 8 != 0
                    && p.y >= w.min_y
                    && (w.min_x..=w.max_x).contains(&p.x)
                    && (w.min_z..=w.max_z).contains(&p.z)
            };
            let lead = attached(f.player, stream.event);
            if lead
                || f.partner
                    .as_ref()
                    .is_some_and(|(p, _)| attached(p, f.partner_event))
            {
                stream.partner_wall = !lead;
                // Every wall publishes zero, even in the stage with three walls.
                stream.gimmicks = stream.gimmicks & 0x7fffff00 | 0x40000000;
                m.map_control(true);
                self.delay = 30;
                self.step = 1;
            }
            return;
        }
        let rider = if stream.partner_wall {
            let Some((p, _)) = f.partner.as_mut() else {
                return;
            };
            &mut **p
        } else {
            &mut *f.player
        };
        let owner = rider.actor.id;
        if self.step == 1 {
            rotate(rider, pivot, 0.);
            if stream.gimmicks & 0x100 != 0 {
                return;
            }
            camera(m, w.entry_camera, owner);
            self.step = 2;
        }
        if self.step == 2 {
            if self.delay > 0 {
                self.delay -= 1;
                return;
            }
            self.frame = 0;
            self.previous = 0.;
            m.stage_sound(w.start_sound, pivot);
            self.step = 3;
        }
        if self.step == 3 {
            self.yaw =
                wrap(PI * (180. * crate::math::trig::sin(PI / 90. * f32::from(self.frame))) / 180.);
            rotate(rider, pivot, self.yaw - self.previous);
            self.previous = self.yaw;
            if self.frame >= 22 {
                if self.frame == 22 {
                    camera(m, w.exit_camera, owner);
                }
                self.yaw += wrap(PI);
            }
            self.frame += 1;
            if self.frame >= 45 {
                m.stage_sound(w.end_sound, pivot);
                self.step = 4;
                self.delay = 30;
            }
        } else if self.step == 4 {
            if self.delay > 0 {
                self.delay -= 1;
                return;
            }
            m.hit_events.push(HitEvent::KillEventCamera(owner));
            self.reset(stream);
            // The other hero can start a stage fade during this delay.
            if f.partner.is_none() || !stream.shared_map_control(m) {
                m.map_control(false);
            }
        }
    }

    fn reset(&mut self, stream: &mut Streaming) {
        stream.partner_wall = false;
        self.yaw = 0.;
        stream.gimmicks = stream.gimmicks & !0x40000000 | 0x80000000;
        self.step = 0;
    }

    pub(super) fn tick(&mut self, f: &mut Frame, stream: &mut Streaming, m: &mut Mission) {
        if self.data.visibility & f.mask == 0 {
            return;
        }
        if !f.paused {
            if f.status & 1 != 0 {
                return;
            }
            self.advance(f, stream, m);
        }
        f.models.push(self.instance());
    }

    pub(super) fn instance(&self) -> Instance {
        Instance::solid(self.data.model, self.data.pivot.into(), Vec3::Y * self.yaw)
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Trap {
    #[serde(skip)]
    pub(super) data: placements::Trap,
    pub(super) group: usize,
    step: u8,
    frame: u8,
    enemy: usize,
    angles: Vec3,
    position: Vec3,
}

impl Trap {
    pub(super) fn new(data: placements::Trap, group: usize) -> Self {
        Self {
            data,
            group,
            step: 0,
            frame: 60,
            enemy: 0,
            angles: Vec3::ZERO,
            position: data.position.into(),
        }
    }

    fn contains(&self, point: Vec3) -> bool {
        let p = &self.data;
        point.y == p.floor_y
            && (p.min_x..=p.max_x).contains(&point.x)
            && (p.min_z..=p.max_z).contains(&point.z)
    }

    fn advance(&mut self, f: &mut Frame, groups: &mut [Group], roster: &Roster, m: &mut Mission) {
        if self.step == 0 {
            let port = if self.contains(f.player.actor.position) {
                Some(0)
            } else if f
                .partner
                .as_ref()
                .is_some_and(|(p, _)| self.contains(p.actor.position))
            {
                Some(1)
            } else {
                None
            };
            if let Some(port) = port {
                m.hit_events.push(HitEvent::Rumble {
                    pulse: crate::input::Pulse::Trap,
                    port,
                    small: 1,
                    large: 100,
                    frames: 15,
                });
                self.step = 1;
            } else {
                if let Some(enemy) = roster.get(self.enemy)
                    && enemy.unit.actor.flags & 0x4000 == 0
                    && self.contains(enemy.unit.actor.position)
                {
                    self.step = 1;
                }
                self.enemy = (self.enemy + 1) & 127;
            }
            return;
        }
        if self.step == 1 {
            self.frame -= 1;
            if self.frame != 0 {
                return;
            }
            self.step = 2;
            groups[self.group].flags |= 0x10;
            m.stage_sound(self.data.sound, self.data.position.into());
        }
        self.position.y = 50.
            + self.data.position[1]
            + 1000. * crate::math::trig::sin(PI / 200. * f32::from(self.frame));
        self.angles.x = wrap(PI / 180. + self.angles.x);
        self.angles.y = wrap(PI / 360. + self.angles.y);
        self.frame += 1;
        if self.frame >= 100 {
            self.step = 3;
        }
    }

    pub(super) fn tick(
        &mut self,
        f: &mut Frame,
        groups: &mut [Group],
        roster: &Roster,
        m: &mut Mission,
    ) {
        if self.step == 3 || self.data.visibility & f.mask == 0 {
            return;
        }
        if !f.paused {
            self.advance(f, groups, roster, m);
        }
        f.models.extend(self.instance());
    }

    pub(super) fn instance(&self) -> Option<Instance> {
        (self.step != 3).then(|| Instance::solid(self.data.model, self.position, self.angles))
    }
}
