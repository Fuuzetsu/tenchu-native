//! CreateHitEffect 156 uses one shared centre and direction. Every
//! visible layer advances them while animating particle zero.
use super::{Animation, Effects, Particle, Step};
use crate::{
    math::{normalized, sin_cos},
    mission::{HitEvent, Mission},
    motion::Model,
};
use glam::Vec3;

#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Cyclone {
    center: Vec3,
    direction: Vec3,
}

impl Mission {
    pub(crate) fn conceal_effect(
        &mut self,
        c: &crate::character::Character,
        model: &Model,
        position: Vec3,
    ) {
        self.particles.conceal(c.id, model, position);
        self.hit_events.push(c.sound_event(62));
        self.hit_events.push(HitEvent::ObjectLoop {
            actor: c.id,
            sound: 18,
            position: c.position,
        });
    }
}

impl Effects {
    fn conceal(&mut self, actor: usize, model: &Model, center: Vec3) {
        for (kind, bone) in [(293, 22), (293, 25), (292, 2), (292, 3)] {
            self.at_bone(kind, actor, model, bone);
        }
        self.cyclone = Cyclone {
            center,
            direction: model.matrix.z_axis.truncate() * Vec3::new(-1., 1., -1.),
        };
        for i in 0..3 {
            for kind in [254, 255] {
                self.create(kind, Some(actor), center, Vec3::NEG_Y).argument = i;
            }
        }
    }
}

impl Animation {
    pub(super) fn delete(&mut self, ctx: &mut Step) {
        self.delete_hit(ctx.combat);
        if self.kind == 254
            && self.argument == 0
            && let Some(actor) = self.owner.take()
        {
            ctx.events
                .push(HitEvent::StopObjectLoop { actor, sound: 18 });
        }
    }
}

impl Cyclone {
    pub(super) fn update(&mut self, p: &mut Particle, index: usize) {
        let (s, c) = sin_cos(0.2);
        let d = p.position - self.center;
        let radial = normalized(Vec3::new(c * d.x + s * d.z, 0., -s * d.x + c * d.z)) * p.size.z;
        p.position = radial.with_y(d.y) + self.center;
        if index == 0 {
            self.direction += normalized(self.direction) * 0.002;
            self.direction *= 0.98;
            self.center += self.direction;
        }
    }
}
