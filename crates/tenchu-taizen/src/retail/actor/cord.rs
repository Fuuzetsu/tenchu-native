use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawCordAlternate(&self, task: i32) {
        self.drawCord(task);
    }
    pub(crate) fn checkCord(&self, cord: i32, owner: i32) {
        if ((self.u32(data::stageExitFlags) & 1) != 0)
            || (self.i32(owner + field::Actor_action) != self.i32(cord + field::Cord_action))
        {
            self.put_i16(cord + field::Cord_state, 100);
        } else if self.i16(cord + field::Cord_retract) != 0 {
            self.put_i16(cord + field::Cord_state, 50);
        }
    }
    pub(crate) fn updateVerticalCord(&self, task: i32) {
        let mut step: i32 = 0;
        let cord: i32 = task;
        let owner: i32 = self.i32(cord + field::Cord_owner);
        self.checkCord(cord, owner);
        let mut choice1 = self.i16(cord + field::Cord_state) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i16(cord + field::Cord_joint, 10);
                    self.zeroVector(cord + field::Cord_step);
                    self.put_f32((cord + field::Cord_step) + field::Vec4_y, -1.0f32);
                    step = cord + field::Cord_step;
                    self.scaleVectorXYZ(step, 20.0f32);
                    self.put_i32(
                        (cord + field::Cord_task) + field::Task_alternate,
                        data::drawCordAlternate,
                    );
                    self.put_i16(
                        cord + field::Cord_state,
                        self.i16(cord + field::Cord_state).wrapping_add(1),
                    );
                    break 'cases1;
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    break 'cases1;
                }
                50 => {
                    if {
                        let place = cord + field::Cord_skip;
                        let prior_value = self.i32(place);
                        let changed = self.put_i32(place, prior_value.wrapping_add(1));
                        changed
                    } < 16
                    {
                        break 'cases1;
                    }
                    self.put_i16(cord + field::Cord_state, 100);
                    choice1 = 100;
                    continue 'cases1;
                }
                100 => {
                    self.endTask(task);
                    return;
                }
                _ => {}
            }
            break;
        }
        self.drawCord(cord);
    }
    pub(crate) fn updateAnchoredCord(&self, task: i32) {
        let locals = self.locals(16);
        let mut cord: i32 = 0;
        let mut owner: i32 = 0;
        let position = locals.at(0);
        let mut step: i32 = 0;
        cord = task;
        owner = self.i32(cord + field::Cord_owner);
        self.defaultVector(position);
        self.checkCord(cord, owner);
        let mut choice1 = self.i16(cord + field::Cord_state) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.jointPosition(cord + field::Cord_anchor, owner + field::Actor_model, 23);
                    {
                        let place = (cord + field::Cord_anchor) + field::Vec4_x;
                        self.put_f32(
                            place,
                            self.f32(place)
                                - (25.0f32
                                    * self.angleSin(self.f32(
                                        ((owner + field::Actor_model) + field::ActorModel_rotation)
                                            + field::Vec4_y,
                                    ))),
                        );
                    };
                    {
                        let place = (cord + field::Cord_anchor) + field::Vec4_z;
                        self.put_f32(
                            place,
                            self.f32(place)
                                - (25.0f32
                                    * self.angleCos(self.f32(
                                        ((owner + field::Actor_model) + field::ActorModel_rotation)
                                            + field::Vec4_y,
                                    ))),
                        );
                    };
                    {
                        let place = (cord + field::Cord_anchor) + field::Vec4_y;
                        self.put_f32(place, self.f32(place) - 800.0f32);
                    };
                    self.put_i16(cord + field::Cord_joint, 7);
                    self.put_i32(
                        (cord + field::Cord_task) + field::Task_alternate,
                        data::drawCordAlternate,
                    );
                    self.put_i16(
                        cord + field::Cord_state,
                        self.i16(cord + field::Cord_state).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.jointPosition(
                        position,
                        owner + field::Actor_model,
                        self.i16(cord + field::Cord_joint) as i32,
                    );
                    self.subtractVector(
                        cord + field::Cord_step,
                        cord + field::Cord_anchor,
                        position,
                    );
                    self.normalizeInPlace(cord + field::Cord_step);
                    step = cord + field::Cord_step;
                    self.scaleVectorXYZ(step, 20.0f32);
                    break 'cases1;
                }
                50 => {
                    if {
                        let place = cord + field::Cord_length;
                        let prior_value = self.i32(place);
                        let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                        changed
                    } > 1
                    {
                        break 'cases1;
                    }
                    self.put_i16(cord + field::Cord_state, 100);
                    choice1 = 100;
                    continue 'cases1;
                }
                100 => {
                    self.endTask(task);
                    return;
                }
                _ => {}
            }
            break;
        }
        self.drawCord(cord);
    }
    pub(crate) fn removeCord(&self, task: i32) -> i32 {
        self.endTask(task);
        1
    }
    pub(crate) fn createCord(&self, owner: i32, vertical: i32) -> i32 {
        let update: i32 = if vertical != 0 {
            data::updateVerticalCord
        } else {
            data::updateAnchoredCord
        };
        let cord: i32 = self.createTask(
            update,
            0x4e20,
            128,
            0,
            17,
            data::cordName,
            data::removeCord,
            data::removeCord,
            0,
        );
        if cord != 0 {
            self.put_i32(cord + field::Cord_owner, owner);
            self.put_i32(
                cord + field::Cord_action,
                self.i32(owner + field::Actor_action),
            );
            self.put_i16(cord + field::Cord_vertical, vertical as i16);
            self.put_i16(cord + field::Cord_retract, 0);
            self.put_i32(cord + field::Cord_skip, 0);
            self.put_i32(cord + field::Cord_length, 16);
            self.put_i16(cord + field::Cord_state, 0);
        }
        cord
    }
    pub(crate) fn drawCord(&self, cord: i32) {
        let locals = self.locals(80);
        let mut owner: i32 = 0;
        let point = locals.at(0);
        let axes = locals.at(16);
        let mut i: i32 = 0;
        let mut vertices: i32 = 0;
        let mut color: u32 = 0;
        let mut skip: i32 = 0;
        let mut drawn: i32 = 0;
        let mut count: i32 = 0;
        let mut alpha: i32 = 0;
        let mut fade: i32 = 0;
        let mut p: i32 = 0;
        owner = self.i32(cord + field::Cord_owner);
        self.memset(axes, 0, 64);
        self.put_f32(axes + 0, 1.0f32);
        self.put_f32(axes + 4, 0.0f32);
        self.put_f32(axes + 8, 0.0f32);
        self.put_f32(axes + 12, 0.0f32);
        self.put_f32(axes + 16, 0.0f32);
        self.put_f32(axes + 20, -1.0f32);
        self.put_f32(axes + 24, 0.0f32);
        self.put_f32(axes + 28, 0.0f32);
        self.put_f32(axes + 32, 0.0f32);
        self.put_f32(axes + 36, 0.0f32);
        self.put_f32(axes + 40, -1.0f32);
        self.put_f32(axes + 44, 0.0f32);
        self.put_f32(axes + 48, 0.0f32);
        self.put_f32(axes + 52, 0.0f32);
        self.put_f32(axes + 56, 0.0f32);
        self.put_f32(axes + 60, 1.0f32);
        self.defaultVector(point);
        count = 0;
        skip = self.i32(cord + field::Cord_skip);
        self.jointPosition(
            point,
            owner + field::Actor_model,
            self.i16(cord + field::Cord_joint) as i32,
        );
        alpha = 255;
        drawn = 0;
        fade = alpha / self.i32(cord + field::Cord_length);
        self.setDepthMode(1, 0);
        self.setBlendMode(1);
        vertices = self.colorVertices();
        i = 0;
        'cycle1: while i < self.i32(cord + field::Cord_length) {
            self.put_f32(point + field::Vec4_w, 1.0f32);
            if {
                let prior_value = skip;
                skip = prior_value.wrapping_sub(1);
                skip
            } < 0
            {
                if (i % 2) != 0 {
                    count = count.wrapping_add(1);
                    color = (alpha as u32).wrapping_shl(24) | 0x3e4f67;
                    self.putLineVertex(
                        {
                            let prior_value = vertices;
                            vertices = prior_value.wrapping_add(16);
                            prior_value
                        },
                        self.f32(point + field::Vec4_x),
                        self.f32(point + field::Vec4_y),
                        self.f32(point + field::Vec4_z),
                        color,
                    );
                } else {
                    count = count.wrapping_add(1);
                    color = (alpha as u32).wrapping_shl(24) | 0x3e4f67;
                    self.putLineVertex(
                        {
                            let prior_value = vertices;
                            vertices = prior_value.wrapping_add(16);
                            prior_value
                        },
                        self.f32(point + field::Vec4_x),
                        self.f32(point + field::Vec4_y),
                        self.f32(point + field::Vec4_z),
                        color,
                    );
                }
                drawn = drawn.wrapping_add(1);
            }
            p = point;
            self.accumulateVector(p, cord + field::Cord_step);
            alpha = alpha - fade;
            i = i.wrapping_add(1);
        }
        self.sceGuSetMatrix(2, axes);
        self.drawColorLineStrip(count);
    }
}
