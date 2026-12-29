use super::{Combat, Hit, HitEvent, Item, Manager, Opponent, Random, Update, Vec3};
use std::f32::consts::PI;

mod flight;

#[derive(Default, Debug, serde::Serialize, serde::Deserialize)]
pub struct Bee {
    pub id: usize,
    index: usize,
    pub position: Vec3,
    pub visible: bool,
    pub yaw: f32,
    center: Vec3,
    sleeping: bool,
    pattern: i32,
    flight_step: u8,
    frames: f32,
    phase: f32,
    vertical_phase: f32,
    vertical_step: f32,
    width: f32,
    height: f32,
    turn: f32,
    speed: f32,
    climb: f32,
    side: f32,
}

#[derive(Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Phase {
    #[default]
    Load,
    Setup,
    Ready,
    Wake,
    Active,
    Fade,
    Remove,
    Free,
    Done,
}

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Swarm {
    pub bees: [Bee; 4],
    pub(super) distance: super::distance::Distance,
    pub origin: Vec3,
    pub owner: Option<usize>,
    pub target: Option<usize>,
    pub attacking: usize,
    pub frames: i16,
    pub alpha: f32,
    phase: Phase,
}

impl Swarm {
    fn find_target(&mut self, combat: &Combat) -> Vec3 {
        let target = combat.near_target(self.origin, 40000.);
        self.target = target.map(|o| o.id);
        if self.phase != Phase::Active {
            return self.origin;
        }
        let Some(o) = target else {
            return self.origin;
        };
        let Some(pose) = combat.poses.get(&o.id) else {
            return self.origin;
        };
        let height = (0.67 * pose.body_bottom).abs();
        if o.action_flags & 0x80000000 != 0 || pose.height.abs() < height {
            pose.translation
        } else {
            o.stage_position - Vec3::Y * height
        }
    }

    fn remove(&self, combat: &mut Combat) {
        combat
            .targets
            .retain(|o| !self.bees.iter().any(|b| b.id == o.id));
    }

    fn tick(
        &mut self,
        loading: bool,
        eye: Vec3,
        combat: &mut Combat,
        events: &mut Vec<HitEvent>,
        random: &mut Random,
        timer: &mut impl FnMut() -> u16,
    ) {
        match self.phase {
            Phase::Load => {
                if !loading {
                    self.phase = Phase::Setup;
                }
                return;
            }
            Phase::Setup => {
                for bee in &mut self.bees {
                    bee.center = self.origin;
                    bee.position = self.origin;
                    bee.yaw = PI * (2. * random.fraction(timer()));
                }
                self.phase = Phase::Ready;
                return;
            }
            Phase::Ready => {
                self.phase = Phase::Wake;
                return;
            }
            Phase::Wake => {
                self.origin.y -= 80.;
                self.phase = Phase::Active;
                self.attacking = 1;
                self.find_target(combat);
                events.push(HitEvent::LoopSound {
                    item: self.bees[0].id,
                    position: self.bees[0].position,
                    channel: 4,
                });
                return;
            }
            Phase::Active => {
                self.frames -= 1;
                if self.frames <= 0 {
                    self.remove(combat);
                    self.phase = Phase::Fade;
                } else {
                    self.attacking = (self.attacking + 1) % 4;
                }
            }
            Phase::Fade => (),
            Phase::Remove => {
                self.remove(combat);
                self.phase = Phase::Free;
                return;
            }
            Phase::Free => {
                self.phase = Phase::Done;
                return;
            }
            Phase::Done => return,
        }
        let target = self.find_target(combat);
        let active = self.phase == Phase::Active;
        if !active {
            self.alpha -= 1.4;
            if self.alpha < 10. {
                self.phase = Phase::Remove;
            }
        }
        for bee in &mut self.bees {
            if active && !bee.visible {
                bee.visible = true;
                let mut o = Opponent {
                    id: bee.id,
                    category: 0x271e,
                    radius: 10.,
                    owner: self.owner,
                    ..Default::default()
                };
                o.strike.id = combat.next_id();
                o.strike.flags = 0x22413;
                o.strike.damage = 10.;
                combat.targets.push(o);
            }
            if !active && !bee.sleeping && (bee.position - self.origin).length_squared() <= 1600. {
                bee.sleeping = true;
                bee.visible = false;
                bee.flight_step = 0;
                continue;
            }
            bee.fly(target, random, timer);
            if active && let Some(o) = combat.object_mut(Some(bee.id)) {
                o.position = bee.position;
                o.yaw = bee.yaw;
                o.strike.hits[0] = if self.attacking == bee.index {
                    Hit::Sphere {
                        center: bee.position,
                        radius: 10.,
                    }
                } else {
                    Hit::None
                };
            }
        }
        let first = &self.bees[0];
        if first.visible {
            self.distance
                .request(events.len(), eye.distance_squared(first.position));
        }
        if active {
            events.push(HitEvent::LoopSound {
                item: self.bees[0].id,
                position: self.bees[0].position,
                channel: 4,
            });
        }
    }
}

impl Manager {
    pub(super) fn tick_swarms(
        &mut self,
        combat: &mut Combat,
        events: &mut Vec<HitEvent>,
        random: &mut Random,
        timer: &mut impl FnMut() -> u16,
    ) {
        self.swarms.retain_mut(|swarm| {
            if swarm.phase == Phase::Done {
                return false;
            }
            swarm.distance.begin();
            swarm.tick(self.model_loading, self.eye, combat, events, random, timer);
            true
        });
    }
}

impl Item {
    pub fn hive_open(&self) -> bool {
        self.code == 0x271c && (5..=7).contains(&self.step) && self.state == super::State::Stay
    }

    pub(super) fn settle_hive(&mut self, ctx: &mut Update) {
        self.draw = super::Draw::None;
        self.step = if *ctx.hive_active { 20 } else { 2 };
        *ctx.hive_active = true;
    }

    pub(super) fn hive(&mut self, ctx: &mut Update) {
        match self.step {
            2 => {
                self.body.flags |= 0x8000;
                self.step = 3;
                return;
            }
            3 | 4 => {
                self.step = 4;
                if ctx.model_loading {
                    return;
                }
                self.frames = 10;
                self.body.flags &= !0x8000;
                self.step = 5;
            }
            6 => {
                self.frames -= 1;
                if self.frames < 0 {
                    self.step = 7;
                }
            }
            7 => {
                self.alpha -= 1.4;
                if self.alpha < 10. {
                    self.body.flags |= 8;
                    return;
                }
                self.frames += 1;
                if self.frames % 4 == 0 {
                    return;
                }
            }
            20 => {
                self.drop_set(ctx);
                self.enter(ctx.combat);
                self.step = 21;
            }
            _ => (),
        }
        if self.step == 5 {
            self.frames -= 1;
            if self.frames < 0 {
                self.frames = 1200;
                let mut base = 0x2000000;
                while ctx.swarms.iter().any(|s| s.bees[0].id == base) {
                    base += 4;
                }
                ctx.swarms.insert(
                    0,
                    Swarm {
                        origin: self.body.position,
                        owner: self.owner,
                        frames: self.frames,
                        alpha: 128.,
                        bees: std::array::from_fn(|index| Bee {
                            id: base + index,
                            index,
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                );
                self.step = 6;
            }
        } else if self.step == 21 && self.hit_phase(ctx) {
            self.pickup_body(ctx.combat, true);
        }
        self.visible = true;
    }
}
