//! Stage 3/4 sliding doors. The busy flag survives the final panel move.
use super::{Frame, Instance, Mission, facing};
use glam::Vec3;
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::kurenai::{collision::Group, skin::placements::Door as Placement};

const CLOSED: u16 = 1;
const CLOSE: u16 = 2;
const OPEN: u16 = 4;
const END_PEEK: u16 = 8;
const PEEK: u16 = 0x10;
const FROM_PEEK: u16 = 0x20;
const DELAY: u16 = 0x400;
const START: u16 = 0x800;
const SIDE_A: u16 = 0x2000;
const SIDE_B: u16 = 0x4000;
const SIDE: u16 = 0x7000;
const BUSY: u16 = 0x8000;
const BEGIN: u16 = BUSY | START;

enum Request {
    Close,
    Hold,
    Begin(u16),
    Lock,
}

impl Request {
    fn priority(&self) -> u8 {
        match self {
            Self::Close => 0,
            Self::Hold => 1,
            Self::Begin(flags) if flags & OPEN == 0 => 2,
            Self::Begin(_) => 3,
            Self::Lock => 4,
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Door {
    #[serde(skip)]
    pub(super) data: Placement,
    pub(super) group: usize,
    flags: u16,
    step: u16,
    positions: [Vec3; 2],
    start: Vec3,
    distance: f32,
    frames: i32,
    frame: i32,
    rate: f32,
    direction: Vec3,
    panel: usize,
    axis: usize,
    decreasing: bool,
}

impl Door {
    pub(super) fn new(data: Placement, group: usize) -> Self {
        Self {
            data,
            group,
            flags: CLOSED,
            step: 0,
            positions: data.panels.map(|p| Vec3::from(p.closed)),
            start: Vec3::ZERO,
            distance: 0.,
            frames: 0,
            frame: 0,
            rate: 0.,
            direction: Vec3::ZERO,
            panel: 0,
            axis: 0,
            decreasing: false,
        }
    }

    fn close(&mut self) {
        if self.flags & CLOSED != 0 {
            return;
        }
        if self.flags & OPEN != 0 {
            self.flags = BEGIN | CLOSE;
        } else if self.flags & PEEK != 0 {
            self.flags = (self.flags & SIDE) | BEGIN | END_PEEK;
        }
    }

    // Evaluate the original trigger independently on each pad. A player
    // who wants to keep peeking must not suppress an open from the other.
    fn request(&self, player: &super::Player, block: u8, locked: bool) -> Request {
        let p = &self.data;
        let region = u32::from(block & 31);
        let busy = self.flags & BUSY != 0;
        let direction = if region == p.front_block {
            p.front_facing
        } else if region == p.back_block {
            p.back_facing
        } else {
            return if busy { Request::Hold } else { Request::Close };
        };
        if locked {
            // A story lock overrides an open motion even while it is busy.
            return Request::Lock;
        }
        let actor = &player.actor;
        let near =
            actor.position.cmpge(p.min.into()).all() && actor.position.cmple(p.max.into()).all();
        if self.flags & DELAY != 0 && near {
            return Request::Begin(CLOSE);
        }
        if busy {
            return Request::Hold;
        }

        let facing = direction == facing(player);
        let attached = player.wall_state() == 3;
        let crouching = actor.action_flags & 2 != 0;
        if self.flags & PEEK != 0 {
            let pressed = player.input.buttons.pressed & crate::input::CIRCLE != 0;
            if (near && crouching && !facing) || (!near && !attached) {
                return Request::Close;
            }
            if (near && !crouching) || pressed {
                return Request::Begin((self.flags & SIDE) | OPEN | FROM_PEEK);
            }
            return Request::Hold;
        }

        let side = if block & 0x20 != 0 { SIDE_A } else { SIDE_B };
        if near {
            if self.flags & CLOSED != 0 {
                if crouching {
                    if facing {
                        return Request::Begin(side | PEEK);
                    }
                } else if actor.action_flags & 8 != 0 || facing {
                    return Request::Begin(OPEN);
                }
            } else if self.flags & OPEN == 0 {
                return Request::Begin(OPEN);
            }
            Request::Hold
        } else if attached && self.flags & CLOSED != 0 && block & 0x60 != 0 {
            Request::Begin(side | PEEK)
        } else if attached && self.flags & OPEN != 0 {
            Request::Hold
        } else {
            Request::Close
        }
    }

    fn trigger(&mut self, f: &Frame, block: u8, locks: u32) {
        let locked = f.status & 4 != 0 || locks & self.data.lock_mask != 0;
        let mut request = self.request(f.player, block, locked);
        if let Some((p, block)) = &f.partner {
            let other = self.request(p, *block, locked);
            if other.priority() > request.priority() {
                request = other;
            }
        }
        match request {
            Request::Close | Request::Lock => self.close(),
            Request::Hold => (),
            Request::Begin(flags) => self.flags = BEGIN | flags,
        }
    }

    fn motion(&mut self, distance: f32, speed: f32) {
        self.distance = distance;
        self.frames = (distance / speed) as i32;
        self.frame = 0;
        self.rate = FRAC_PI_2 / self.frames as f32;
        let (sin, cos) = crate::math::trig::sin_cos(self.data.heading);
        self.direction = Vec3::new(-sin, 0., -cos);
        self.step = 11;
    }

    fn move_panel(&mut self, index: usize, start: Vec3) {
        let distance = self.distance * crate::math::trig::sin(self.rate * self.frame as f32);
        self.positions[index].x = start.x + self.direction.x * distance;
        self.positions[index].z = start.z + self.direction.z * distance;
        self.frame += 1;
        if self.frame >= self.frames {
            self.step += 1;
        }
    }

    fn slide(&mut self, m: &mut Mission, group: &mut Group, opening: bool) {
        if self.flags & START != 0 {
            self.flags &= !START;
            if opening {
                self.step = 10;
            } else {
                self.flags |= DELAY;
                self.step = 0;
                self.frame = 30;
            }
        }
        let p = self.data;
        if !opening && self.step <= 1 {
            if self.frame != 0 {
                self.frame -= 1;
                return;
            }
            for face in &mut group.faces {
                if self.step == 0 {
                    face.flags |= 0x1000000;
                } else {
                    face.flags &= !0x1000000;
                }
            }
            if self.step == 0 {
                self.step = 1;
                self.frame = 30;
            } else {
                group.flags &= !0x10;
                self.flags &= !DELAY;
                self.step = 10;
            }
            return;
        }
        if self.step == 10 {
            if opening {
                let distance = if self.flags & FROM_PEEK != 0 {
                    p.distance - p.peek_gap
                } else {
                    self.start = p.panels[0].closed.into();
                    p.distance
                };
                self.motion(distance, 14.);
                group.flags |= 0x10;
                self.axis = if p.heading.abs() == FRAC_PI_2 { 0 } else { 2 };
                self.decreasing = self.axis == 0 || p.heading == 0.;
            } else {
                self.motion(p.distance, 14.);
                self.direction = -self.direction;
            }
            m.stage_sound(p.start_sound, self.start);
        }
        if self.step != 11 {
            if opening {
                self.flags &= !BUSY;
            } else {
                self.flags = CLOSED;
            }
            return;
        }
        self.move_panel(
            0,
            if opening {
                self.start
            } else {
                p.panels[0].open.into()
            },
        );
        let value = self.positions[0][self.axis];
        let limit = if opening {
            self.positions[1][self.axis]
        } else {
            p.panels[1].closed[self.axis]
        };
        let slide_both = if self.decreasing {
            value < limit
        } else {
            value > limit
        };
        if slide_both {
            self.positions[1][self.axis] = value;
        } else if !opening {
            self.positions[1] = p.panels[1].closed.into();
        }
        if self.step == 12 {
            self.positions = p.panels.map(|p| {
                if opening {
                    p.open.into()
                } else {
                    p.closed.into()
                }
            });
            m.stage_sound(p.end_sound, self.start);
        }
    }

    fn peek(&mut self) {
        if self.flags & START != 0 {
            self.flags &= !START;
            self.panel =
                usize::from((self.flags & SIDE_A == 0) ^ (self.data.heading == -FRAC_PI_2));
            self.motion(self.data.peek_gap, 8.);
            if self.flags & SIDE_B != 0 {
                self.direction = -self.direction;
            }
            if self.flags & PEEK != 0 {
                self.start = self.data.panels[self.panel].closed.into();
            } else {
                self.direction = -self.direction;
            }
        }
        if self.step == 11 {
            self.move_panel(self.panel, self.start);
        } else if self.step == 12 {
            self.start = self.positions[self.panel];
            if self.flags & END_PEEK == 0 {
                self.flags &= !BUSY;
            } else if self.flags & OPEN == 0 {
                self.flags = CLOSED;
            } else {
                self.flags = (self.flags & !(SIDE_A | SIDE_B | END_PEEK)) | START;
            }
            self.step += 1;
        }
    }

    pub(super) fn tick(
        &mut self,
        f: &mut Frame,
        groups: &mut [Group],
        block: u8,
        locks: u32,
        m: &mut Mission,
    ) {
        if self.data.visibility & f.mask == 0 {
            return;
        }
        if !f.paused {
            self.trigger(f, block, locks);
            if self.flags & (PEEK | END_PEEK) != 0 {
                self.peek();
            } else if self.flags & OPEN != 0 {
                self.slide(m, &mut groups[self.group], true);
            } else if self.flags & CLOSE != 0 && self.flags & SIDE == 0 {
                self.slide(m, &mut groups[self.group], false);
            }
            if f.status & 1 != 0 {
                return;
            }
        }
        f.models.extend(self.panels());
    }

    pub(super) fn panels(&self) -> impl Iterator<Item = Instance> {
        self.data
            .panels
            .iter()
            .zip(self.positions)
            .filter(|(p, _)| p.model != 0)
            .map(|(p, position)| Instance::solid(p.model, position, Vec3::ZERO))
    }
}
