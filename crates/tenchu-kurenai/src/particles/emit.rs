use super::{Animation, Effects, HitEvent, Mission, Phase, Step, Vec3};

fn item_effect(kind: u16) -> &'static [u16] {
    match kind {
        108 => &[82, 83],
        112 => &[95],
        130 => &[187, 188],
        133 => &[295, 296],
        119 => &[100, 101, 103],
        103 => &[12],
        158 => &[228],
        169 => &[242],
        _ => &[],
    }
}

fn simple_effect(kind: u16) -> &'static [u16] {
    match kind {
        // CreateBoneEffect(101) emits the same four layers once at bone 19.
        98 | 101 | 104..=107 | 160 => &[45, 46, 47, 48],
        44 => &[163, 164],
        45 => &[340],
        // ArrowExplosionCall and the fire-scroll landing are already
        // installed by the tasks creating their hit volumes.
        _ => &[],
    }
}

impl Mission {
    pub(crate) fn emit_particles(&mut self) {
        self.particles.wall_clock();
        for &event in &self.hit_events {
            match event {
                HitEvent::Effect {
                    actor,
                    kind,
                    position,
                    angles,
                } => self.particles.hit(kind, actor, position, angles),
                HitEvent::ItemEffect { item, kind } => {
                    if let Some(item) = self.items.item(item) {
                        for &layer in item_effect(kind) {
                            // Attachment 3 takes the position but leaves
                            // velocity and acceleration in world axes.
                            let task =
                                self.particles
                                    .create(layer, None, item.body.position, Vec3::ZERO);
                            task.item = Some(item.id);
                        }
                    }
                }
                HitEvent::DeathPool { actor, position } => {
                    self.particles.blood_pool(Some(actor), position)
                }
                HitEvent::GroundEffect { kind: 55, position } => {
                    self.particles.blood_pool(None, position)
                }
                HitEvent::GroundEffect { kind, position } => {
                    self.particles.simple(kind, position);
                }
                _ => (),
            }
        }
    }
}

impl Effects {
    pub(crate) fn simple(&mut self, kind: u16, position: Vec3) {
        for &layer in simple_effect(kind) {
            self.create(layer, None, position, Vec3::ZERO);
        }
    }
}

impl Animation {
    pub(super) fn item_finished(&mut self, ctx: &Step) -> bool {
        let Some(id) = self.item else { return false };
        let Some(item) = ctx.items.item(id) else {
            return true;
        };
        if item.body.flags & 0x200008 != 0 {
            return true;
        }
        if self.phase == Phase::Play {
            self.position = item.body.position;
        }
        false
    }
}
