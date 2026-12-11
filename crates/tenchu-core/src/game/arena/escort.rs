use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum EscortStatus {
    #[default]
    Waiting,
    Advancing,
    Contested,
    Reversing,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Escort {
    pub route: Vec<Position>,
    pub position: Position,
    pub distance: u32,
    pub length: u32,
    pub status: EscortStatus,
}
fn length(a: Position, b: Position) -> u32 {
    (a.iter()
        .zip(b.iter())
        .map(|(&a, &b)| (i64::from(a) - i64::from(b)).pow(2))
        .sum::<i64>() as u64)
        .isqrt() as u32
}
impl Escort {
    pub(super) fn new(route: Vec<Position>) -> Self {
        Self {
            position: route[0],
            distance: 0,
            length: route.windows(2).map(|p| length(p[0], p[1])).sum(),
            route,
            status: EscortStatus::Waiting,
        }
    }
    pub fn progress(&self) -> u32 {
        self.distance * 1000 / self.length.max(1)
    }
    pub(super) fn update(&mut self, teams: [bool; 2], attackers: usize) {
        self.status = match (teams[attackers], teams[1 - attackers]) {
            (true, true) => EscortStatus::Contested,
            (true, false) => EscortStatus::Advancing,
            (false, true) if self.distance > 0 => EscortStatus::Reversing,
            _ => EscortStatus::Waiting,
        };
        self.distance = match self.status {
            EscortStatus::Advancing => (self.distance + 60).min(self.length),
            EscortStatus::Reversing => self.distance.saturating_sub(20),
            _ => self.distance,
        };
        let mut remaining = self.distance;
        for pair in self.route.windows(2) {
            let segment = length(pair[0], pair[1]);
            if remaining <= segment {
                self.position = Position::from_fn(|i| {
                    pair[0][i]
                        + ((i64::from(pair[1][i] - pair[0][i]) * i64::from(remaining))
                            / i64::from(segment.max(1))) as i32
                });
                break;
            }
            remaining -= segment;
        }
    }
}

impl crate::game::Game {
    pub(super) fn create_escort(&mut self, position: Position) -> crate::Result<usize> {
        let kind = self
            .mission
            .characters
            .iter()
            .find(|c| c.kind & 0xf0 == 0x90 && self.mission.models.contains_key(&c.kind))
            .or_else(|| {
                self.mission.characters.iter().find(|c| {
                    (0x10..0x80).contains(&c.kind) && self.mission.models.contains_key(&c.kind)
                })
            })
            .map_or(self.player().kind, |c| c.kind);
        let mut ctx = crate::actor::Context {
            mission: &mut self.mission,
            math: &self.math,
            body: &self.body,
            cursor: &mut self.cursor,
            random: &mut self.random,
            effects: &mut self.effects,
            scene: &mut self.scene,
            collision: &mut self.collision,
            camera: &mut self.camera,
            drawing: &mut self.drawing,
        };
        let id = self.roster.spawn(kind, position, 0, &mut ctx)?;
        let actor = self.roster.get_mut(id);
        actor.invulnerable = true;
        actor.health = actor.max_health.max(1);
        actor.attribute &= !crate::ids::ATTR_SUSPEND;
        actor.inventory.fill(0);
        for &part in &actor.parts {
            ctx.collision.remove(ctx.scene, part);
        }
        for weapon in actor.weapons.iter().flatten() {
            ctx.collision.remove(ctx.scene, weapon.model);
        }
        actor.enter(&ctx, crate::ids::MOT_NORMAL, false);
        actor.play_pose(&mut ctx)?;
        actor.initialize_rendered(ctx.scene, ctx.math);
        Ok(id)
    }
    pub(super) fn pose_escort(&mut self, id: usize, escort: &Escort) -> crate::Result<()> {
        let mut ctx = crate::actor::Context {
            mission: &mut self.mission,
            math: &self.math,
            body: &self.body,
            cursor: &mut self.cursor,
            random: &mut self.random,
            effects: &mut self.effects,
            scene: &mut self.scene,
            collision: &mut self.collision,
            camera: &mut self.camera,
            drawing: &mut self.drawing,
        };
        let actor = self.roster.get_mut(id);
        let delta = Position::from_fn(|i| escort.position[i] - actor.position[i]);
        let moving = delta.x != 0 || delta.z != 0;
        let action = if moving {
            crate::ids::MOT_MOVE
        } else {
            crate::ids::MOT_NORMAL
        };
        if moving {
            actor.rotation[1] = ctx.math.atan2(-delta.x, -delta.z)?;
        }
        if actor.motion.action != action {
            actor.enter(&ctx, action, false);
        }
        actor.play_pose(&mut ctx)?;
        actor.position = escort.position;
        actor.velocity = [0; 3];
        actor.health = actor.max_health.max(1);
        actor.hit = None;
        ctx.scene.update(actor.root_model, actor.root(ctx.math));
        Ok(())
    }
}
