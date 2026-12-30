//! Stage prop tasks at priority 7000. Visibility controls both drawing and
//! simulation for most of these objects, including collision changes.
mod background;
mod breakable;
mod checkpoint;
mod door;
mod moving;
mod spy;
use background::Torches;
pub use spy::Spy;

use crate::{
    Assets, Stage,
    enemy::Roster,
    math::wrap,
    mission::{GameMode, HitEvent, Mission},
    motion::orientation,
    player::Player,
    streaming::{Streaming, direction as facing},
};
use breakable::{Breakable, Marker};
use door::Door;
use glam::{Mat4, Vec3};
use moving::{Trap, Wall};
use std::f32::consts::PI;
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{
        collision::Group,
        skin::placements::{self, Kind},
    },
};

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Instance {
    pub model: u32,
    pub matrix: Mat4,
    pub alpha: f32,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Objects {
    /// Current cut number for the Beniya visibility override.
    pub cut: usize,
    pub models: Vec<Instance>,
    pub spy: Option<Box<Spy>>,
    torches: Option<Torches>,
    pub cloth: crate::skin::StageCloth,
    pub(crate) areas: [u32; 2],
    pub(crate) moon_areas: [u32; 2],
    drifting: Vec<usize>,
    doors: Vec<Door>,
    walls: Vec<Wall>,
    traps: Vec<Trap>,
    props: Vec<Prop>,
    markers: Vec<Marker>,
    breakables: Vec<Breakable>,
    initialized: bool,
}

struct Frame<'a> {
    models: &'a mut Vec<Instance>,
    player: &'a mut Player,
    partner: Option<(&'a mut Player, u8)>,
    partner_event: i8,
    status: u32,
    paused: bool,
    mask: u32,
}

impl Mission {
    fn stage_sound(&mut self, sound: i32, point: Vec3) {
        if sound != -1 {
            self.hit_events
                .push(HitEvent::PositionSound(sound as u16, point));
        }
    }
}

impl Instance {
    fn solid(model: u32, position: Vec3, angles: Vec3) -> Self {
        Self {
            model,
            matrix: orientation(angles, position),
            alpha: 1.,
        }
    }
}

impl Frame<'_> {
    fn draw(&mut self, model: u32, position: Vec3, angles: Vec3) {
        self.models.push(Instance::solid(model, position, angles));
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Prop {
    #[serde(skip)]
    data: placements::Prop,
    group: Option<usize>,
    angles: Vec3,
    phase: f32,
    descending: bool,
}

impl Prop {
    fn tick(&mut self, f: &mut Frame, stage: &mut Stage, step: i16) {
        let scene = f.status & 1 != 0;
        if let Kind::Hit { active_step, .. } = self.data.kind {
            if let Some(group) = self.group {
                disabled(&mut stage.groups[group], active_step != step);
            }
            if active_step != step || scene {
                return;
            }
        }
        let Some(p) = self.data.placement else {
            return;
        };
        if matches!(self.data.kind, Kind::Wheel) && !f.paused {
            // The wheel uses each player’s stage coordinates during
            // play and the drawing mask while paused. Advance once even if both are nearby.
            let nearby = |player: &Player| {
                stage.events.first().is_some_and(|grid| {
                    matches!(grid.lookup(player.actor.stage_position.into()), 1 | 2)
                })
            };
            if !nearby(f.player) && !f.partner.as_ref().is_some_and(|(p, _)| nearby(p)) {
                return;
            }
        } else if p.visibility & f.mask == 0 {
            return;
        }
        let mut position: Vec3 = p.position.into();
        match self.data.kind {
            Kind::Fixed {
                hide_in_cutscene,
                active_step,
            } => {
                if (active_step != -1 && step != active_step) || (hide_in_cutscene && scene) {
                    return;
                }
            }
            Kind::Lantern if !f.paused => {
                if scene {
                    return;
                }
                self.phase = wrap(PI / 360. + self.phase);
                self.angles.y = (PI / 180.) * (45. * self.phase.abs().sin());
            }
            Kind::Ship => {
                if !f.paused {
                    if scene {
                        return;
                    }
                    if self.descending {
                        self.phase -= 0.25;
                        if self.phase <= 0. {
                            self.descending = false;
                        }
                    } else {
                        self.phase += 0.25;
                        if self.phase > 3. {
                            self.descending = true;
                        }
                    }
                }
                position.y += self.phase;
            }
            Kind::Tatami => {
                let hide = scene || matches!(stage.episode, 7 | 8) && step == 6;
                if !f.paused
                    && let Some(group) = self.group
                {
                    disabled(&mut stage.groups[group], hide);
                }
                if hide {
                    return;
                }
            }
            Kind::Wheel if !f.paused => self.angles.x = wrap(self.angles.x - 0.04),
            _ => (),
        }
        f.draw(p.model, position, self.angles);
    }
}

fn disabled(group: &mut Group, disabled: bool) {
    if disabled {
        group.flags |= 0x10;
    } else {
        group.flags &= !0x10;
    }
}

impl Objects {
    /// The full-stage camera can see doors outside both players' rooms.
    /// Read their last panel positions without running the door callbacks.
    pub fn display_models(&self, distant_doors: bool) -> impl Iterator<Item = Instance> {
        let active = self.areas[0] | self.areas[1];
        let extra = self
            .doors
            .iter()
            .filter(move |d| distant_doors && self.initialized && d.data.visibility & active == 0)
            .flat_map(Door::panels);
        self.models.iter().copied().chain(extra)
    }

    pub fn new(
        assets: &Assets<impl ReadAt>,
        stage: &mut Stage,
        stream: &mut Streaming,
        m: &mut Mission,
    ) -> Result<Self> {
        let p = assets.placements(stage.episode)?;
        let mut result = Self::default();
        let preview = m.mode == GameMode::Preview;
        if let Some(positions) = p.spy {
            result.spy = Some(Box::new(Spy::load(assets, positions)?));
        }
        if p.torch_capacity > 0 {
            result.torches = Some(Torches::new(stage.episode, p.torch_capacity, p.torch_hits));
        }
        for (i, g) in stage.groups.iter().enumerate() {
            if g.flags & 0x40 != 0 && !preview {
                let index = usize::from(g.index);
                match g.object {
                    0 => result.doors.push(Door::new(
                        *p.doors.get(index).ok_or("Missing Kurenai door")?,
                        i,
                    )),
                    2 => result.traps.push(Trap::new(
                        *p.traps.get(index).ok_or("Missing Kurenai pitfall")?,
                        i,
                    )),
                    _ => (),
                }
            }
            if g.flags & 0x80 != 0 {
                let data = p
                    .breakables
                    .get(usize::from(g.object))
                    .ok_or("Missing Kurenai break object")?;
                result.breakables.push(Breakable::new(data.clone(), g, i));
            }
        }
        result.walls = p.walls.into_iter().map(Wall::new).collect();
        for data in p.props {
            let moving = |id| {
                stage
                    .groups
                    .iter()
                    .position(|g| g.flags & 0x40 != 0 && g.object == id)
            };
            let group = match data.kind {
                Kind::Hit { .. }
                | Kind::Disable(_)
                | Kind::Tatami
                | Kind::Fixed {
                    hide_in_cutscene: true,
                    ..
                } if preview => continue,
                Kind::Tatami if m.mode == GameMode::BossPractice => continue,
                Kind::Disable(group) => {
                    if let Some(i) = moving(group) {
                        disabled(&mut stage.groups[i], true);
                    }
                    continue;
                }
                Kind::Hit { group, .. } => moving(group),
                Kind::Tatami => moving(5),
                _ => None,
            };
            if matches!(data.kind, Kind::Hit { .. }) && group.is_none() {
                continue;
            }
            let yaw = data.placement.map_or(0., |row| row.heading);
            result.props.push(Prop {
                data,
                group,
                angles: Vec3::Y * yaw,
                phase: 0.,
                descending: false,
            });
        }
        result.markers = p
            .markers
            .into_iter()
            .enumerate()
            .map(|(i, row)| Marker::new(row, i, m))
            .collect();
        stream.markers_left = result.markers.len() as u8;
        Ok(result)
    }

    /// Creation consumes both swing phases, even though only one is animated.
    pub fn initialize(&mut self, m: &mut Mission, timer: &mut impl FnMut() -> u16) {
        if self.initialized {
            return;
        }
        for prop in &mut self.props {
            if prop.data.kind == Kind::Lantern {
                prop.phase = PI * (2. * m.random.fraction(timer()));
                m.random.fraction(timer());
            }
        }
        self.initialized = true;
    }

    pub fn tick(
        &mut self,
        stage: &mut Stage,
        stream: &mut Streaming,
        player: &mut Player,
        roster: &Roster,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        self.tick_players(stage, stream, (player, None), roster, m, timer);
    }

    pub(crate) fn tick_players(
        &mut self,
        stage: &mut Stage,
        stream: &mut Streaming,
        (player, partner): (&mut Player, Option<&mut Player>),
        roster: &Roster,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        self.initialize(m, timer);
        self.models.clear();
        let status = m.game.cutscene_status;
        let step = m.game.judgment;
        let position = player.actor.position.into();
        // BgMoon (priority 49) precedes MapManDispTask (priority 200).
        self.moon_areas = self.areas;
        let mask = stream
            .layout
            .visibility(stage, position, status, step, self.cut)
            .areas;
        self.areas = [mask; 2];
        let door_block = stage.events.get(3).map_or(0, |grid| grid.lookup(position));
        let mut partner_event = 0;
        let partner = partner.map(|p| {
            let position = p.actor.position.into();
            if !self.walls.is_empty() {
                partner_event = stage
                    .events
                    .get(1)
                    .map_or(0, |grid| grid.lookup(position) as i8);
            }
            self.areas[1] = stream
                .layout
                .visibility(stage, position, status, step, self.cut)
                .areas;
            (
                p,
                stage.events.get(3).map_or(0, |grid| grid.lookup(position)),
            )
        });
        let mut f = Frame {
            models: &mut self.models,
            player,
            partner,
            partner_event,
            status,
            mask: self.areas[0] | self.areas[1],
            paused: m.game.paused || m.game.player_pauses != 0,
        };
        if let Some(spy) = &mut self.spy {
            spy.tick(&mut f, stage, m, timer);
        }
        for marker in self.markers.iter_mut().rev() {
            marker.tick(&mut f, m, stream);
        }
        let first_event = m.hit_events.len();
        for object in self.breakables.iter_mut().rev() {
            object.tick(&mut f, &mut stage.groups, m, timer);
        }
        m.enemy_signals(first_event);
        for prop in self.props.iter_mut().rev() {
            prop.tick(&mut f, stage, step);
        }
        for wall in self.walls.iter_mut().rev() {
            wall.tick(&mut f, stream, m);
        }
        for trap in &mut self.traps {
            trap.tick(&mut f, &mut stage.groups, roster, m);
        }
        for door in &mut self.doors {
            door.tick(&mut f, &mut stage.groups, door_block, stream.door_locks, m);
        }
    }
}
