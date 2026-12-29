//! Stage 3/4 sliding doors. The busy flag survives the final panel move.
use super::{Frame, Mission, facing};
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

    fn trigger(&mut self, f: &Frame, block: u8, locks: u32) {
        let p = self.data;
        let in_reach = |pos: Vec3| pos.cmpge(p.min.into()).all() && pos.cmple(p.max.into()).all();
        // Prefer a hero in the trigger volume, then one peeking from
        // cover. Ties keep the first pad in control of the panel.
        let priority = |actor: &super::Player, block: u8| {
            let side = u32::from(block & 31);
            let valid = side == p.front_block || side == p.back_block;
            let direction = if side == p.front_block {
                p.front_facing
            } else {
                p.back_facing
            };
            let near = in_reach(actor.actor.position);
            let can_open =
                direction == facing(actor.actor.rotation.y) || actor.actor.action_flags & 10 == 8;
            (valid, near, near && can_open, actor.wall_state() == 3)
        };
        let (actor, block) = f
            .partner
            .as_ref()
            .map(|(other, side)| (&**other, *side))
            .filter(|&(other, side)| priority(other, side) > priority(f.player, block))
            .unwrap_or((f.player, block));
        let region = u32::from(block & 31);
        if region != p.front_block && region != p.back_block {
            if self.flags & BUSY == 0 {
                self.close();
            }
            return;
        }
        // A story lock overrides an open motion even while it is busy.
        if f.status & 4 != 0 || locks & p.lock_mask != 0 {
            self.close();
            return;
        }
        let player = &actor.actor;
        let near = in_reach(player.position);
        if self.flags & DELAY != 0 && near {
            self.flags = BEGIN | CLOSE;
        }
        if self.flags & BUSY != 0 {
            return;
        }
        let direction = if region == p.front_block {
            p.front_facing
        } else {
            p.back_facing
        };
        let facing = direction == facing(player.rotation.y);
        let pressed = actor.input.buttons.pressed & 0x20 != 0;
        let attached = actor.wall_state() == 3;
        let crouching = player.action_flags & 2 != 0;
        if self.flags & PEEK != 0 {
            let next = if near {
                if !crouching {
                    OPEN | FROM_PEEK
                } else if !facing {
                    END_PEEK
                } else if pressed {
                    OPEN | FROM_PEEK
                } else {
                    return;
                }
            } else if !attached {
                END_PEEK
            } else if pressed {
                OPEN | FROM_PEEK
            } else {
                return;
            };
            self.flags = (self.flags & SIDE) | BEGIN | next;
            return;
        }
        let side = if block & 0x20 != 0 { SIDE_A } else { SIDE_B };
        if near {
            if self.flags & CLOSED != 0 {
                if crouching {
                    if facing {
                        self.flags = BEGIN | side | PEEK;
                    }
                } else if player.action_flags & 8 != 0 || facing {
                    self.flags = BEGIN | OPEN;
                }
            } else if self.flags & OPEN == 0 {
                self.flags = BEGIN | OPEN;
            }
        } else if attached && self.flags & CLOSED != 0 && block & 0x60 != 0 {
            self.flags = BEGIN | side | PEEK;
        } else if !attached || self.flags & OPEN == 0 {
            self.close();
        }
    }

    fn motion(&mut self, distance: f32, speed: f32) {
        self.distance = distance;
        self.frames = (distance / speed) as i32;
        self.frame = 0;
        self.rate = FRAC_PI_2 / self.frames as f32;
        let (sin, cos) = self.data.heading.sin_cos();
        self.direction = Vec3::new(-sin, 0., -cos);
        self.step = 11;
    }

    fn move_panel(&mut self, index: usize, start: Vec3) {
        let distance = self.distance * (self.rate * self.frame as f32).sin();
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
        for (panel, position) in self.data.panels.iter().zip(self.positions) {
            if panel.model != 0 {
                f.draw(panel.model, position, Vec3::ZERO);
            }
        }
    }
}
