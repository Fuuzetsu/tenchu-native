use super::{Movement, Pair, Script, Stage, lens};
use crate::{camera::follow::line, math::normalized, motion::Model};
use tenchu_assets::kurenai::camera::{Cut, Offset, Pattern, Techniques};

fn world(offset: Offset, model: &Model, anchor: u8) -> Pair {
    let local = Pair::from(offset);
    if anchor & 1 == 0 {
        local.world(model.translation, model.angles.y)
    } else {
        local.world(model.position, model.rotation.y)
    }
}

fn blocked(stage: &Stage, pose: Pair, model: &Model) -> bool {
    let distance = pose.eye.distance(model.position);
    let probe = if distance > pose.eye.distance(pose.target) {
        pose.eye + normalized(pose.target - pose.eye) * distance
    } else {
        pose.target
    };
    line(stage, probe, pose.eye).is_some()
}

impl Script {
    pub(super) fn select(
        &mut self,
        data: &Techniques,
        stage: &Stage,
        models: [&Model; 2],
        cut: &Cut,
        mut ticket: i32,
    ) {
        let patterns = &data.patterns[cut.patterns.clone()];
        let first = patterns
            .iter()
            .position(|p| {
                ticket -= p.weight;
                ticket < 0
            })
            .unwrap();
        let mut chosen = &data.patterns[0];
        for p in patterns[first..].iter().chain(&patterns[..first]) {
            let model = models[usize::from(p.anchor >= 2)];
            if blocked(stage, world(p.shot.start, model, p.anchor), model) {
                continue;
            }
            if matches!(p.shot.movement, 1..=4)
                && blocked(stage, world(p.shot.end, model, p.anchor), model)
            {
                continue;
            }
            chosen = p;
            break;
        }
        let model = models[usize::from(chosen.anchor >= 2)];
        let start = world(chosen.shot.start, model, chosen.anchor);
        let end = world(chosen.shot.end, model, chosen.anchor);
        self.start(chosen.shot, start, end, cut.frames);
        self.anchor = chosen.anchor;
        self.origin = model.translation;
        self.collision_offset = 0.;
    }

    pub(super) fn follow(
        &mut self,
        stage: &Stage,
        model: &Model,
        source: &Model,
        fallback: &Pattern,
    ) {
        self.visible = self.position.translate(model.translation - self.origin);
        let Pair { eye, target } = self.visible;
        self.collision_offset *= 0.8;
        let direction = target - eye;
        let mut distance = direction.length();
        if distance > 10. {
            distance -= 10.;
        }
        if self.collision_offset < distance {
            self.visible.eye += normalized(direction) * self.collision_offset;
        }
        let Some((hit, _)) = line(stage, target, eye) else {
            return;
        };
        if matches!(self.movement, Movement::Hold) {
            self.visible.eye = hit;
        } else if eye.distance(hit) < target.distance(hit) {
            let distance = eye.distance(hit);
            if self.collision_offset < distance {
                self.collision_offset = distance;
                self.visible.eye = hit;
            }
        } else {
            // The fallback lens is immediate. Its position takes effect next tick.
            self.position = world(fallback.shot.start, source, fallback.anchor);
            self.movement = Movement::Hold;
            self.anchor = fallback.anchor;
            self.origin = source.translation;
            self.focal = lens(fallback.shot.field_of_view);
            self.collision_offset = 0.;
        }
    }
}
