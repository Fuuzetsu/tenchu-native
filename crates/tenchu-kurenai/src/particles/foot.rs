//! Motion command 12 chooses the foot effect using the preceding display
//! distance and the current ground attribute, before final pose updates.
use super::{Effects, Mission, Step, Vec3};
use crate::{Stage, character::Character, math::normalized, motion::Model};

pub(super) fn water_surface(episode: u8, p: Vec3) -> f32 {
    let Vec3 { x, y, z } = p;
    match episode {
        3 | 4 if x > 10000. => -943.,
        3 | 4 if x < 6000. => -600.,
        3 | 4 => -840.,
        5 | 6 => -1003.,
        7 | 8 if x > 8000. && z > -8000. && z < -7000. => -955.,
        7 | 8 if z > -6000. => -1140.,
        7 | 8 => -980.,
        9 | 10 => -1030.,
        11 | 12 => -155.,
        13 | 14 | 28 | 37 if x > 1000. && x < 1550. && z > -4000. && z < -500. => -2080.,
        13 | 14 | 28 | 37 => y,
        15 => -1420.,
        16 | 17 | 30 | 31 | 39 if z > -2000. => -620.,
        16 | 17 | 30 | 31 | 39 if z < -6600. => -1310.,
        16 | 17 | 30 | 31 | 39 => -1010.,
        32 => -1280.,
        _ if x > 0. && x < 3000. && z > -9500. && z < -5000. => -1480.,
        _ if x > 4000. && x < 6500. && z > -5000. && z < -3000. => -1720.,
        _ if x > 6500. && x < 8000. && z > -8000. && z < -6000. => -1520.,
        _ if x > 8500. && x < 10500. => -965.,
        _ if x > 11000. && x < 14000. && z > -4000. && z < 0. => -1580.,
        _ => y,
    }
}

fn recipe(kind: i16, player: bool, attribute: u8, episode: u8, definition: u16) -> &'static [u16] {
    let action = match kind {
        0..=9 if player => kind,
        10..=19 if !player => kind - 10,
        20..=29 => kind - 20,
        30 if player => 30,
        31 if !player => 30,
        32 => 30,
        33 if player => return &[99],
        34 => 34,
        _ => return &[],
    };
    match (action, attribute) {
        (0 | 1, 2) if matches!(definition, 12 | 34) => &[137],
        (0, 2) => &[134],
        (1, 2) => &[135],
        (3, 2) => &[136],
        (4 | 5, 2) => &[137],
        (30, 2) => &[138, 151],
        (7 | 8, 2) => &[149],
        (7 | 8, 12) => &[150],
        (_, 12) if !matches!(episode, 13 | 14 | 28 | 37) => &[],
        (0, 12 | 13 | 15) => &[139],
        (1, 13 | 15) => &[140, 146],
        (1, 12) => &[140, 144],
        (3, 13 | 15) => &[141, 147, 153],
        (3, 12) => &[141, 145],
        (4 | 5, 13 | 15) => &[142, 147, 154],
        (4 | 5, 12) => &[142, 145],
        (30, 13 | 15) => &[143, 146, 152],
        (30, 12) => &[143, 144, 152],
        (9, 13 | 15) => &[146],
        (9, 12) => &[144],
        (6, 15) => &[148],
        (34, 15) => &[155],
        _ => &[],
    }
}

fn regional(episode: u8, viewer: Vec3, kind: u16) -> Option<u16> {
    let Vec3 { x, z, .. } = viewer;
    match episode {
        5 | 6 if 0. < x && x < 2600. && -7100. < z && z < -4800. => Some(225),
        0..=2 if !(3300. < x && x < 6000. && -13000. < z && z < -9500.) => Some(match kind {
            135 => 224,
            138 => 207,
            _ => 208,
        }),
        _ => None,
    }
}

impl Mission {
    pub(crate) fn foot_effect(
        &mut self,
        stage: &Stage,
        c: &Character,
        model: &Model,
        kind: i16,
        bone: i16,
    ) {
        if model.camera_distance_squared >= 1300. * 1300. {
            return;
        }
        let primary = c.control_type == 0;
        let viewer = if primary {
            c.stage_position
        } else {
            self.combat.players[0].map_or(Vec3::ZERO, |p| p.stage_position)
        };
        let attr = stage.attributes[usize::from(c.ground_type)];
        let mut position = model.bone_position(bone as usize);
        for &code in recipe(kind, primary, attr, stage.episode, c.definition) {
            if (135..=138).contains(&code)
                && let Some(layer) = regional(stage.episode, viewer, code)
            {
                self.particles.create(layer, None, position, Vec3::ZERO);
            }
            if (139..=148).contains(&code) {
                position.y = water_surface(stage.episode, position);
            }
            self.particles.foot(code, position, c.id);
        }
    }
}

impl Effects {
    fn foot(&mut self, code: u16, position: Vec3, actor: usize) {
        let layers: &[u16] = match code {
            99 => &[163, 164],
            134 | 149 => &[274],
            135 => &[275],
            136 => &[277],
            137 => &[278],
            138 => &[276],
            139 | 150 => &[279],
            140 => &[38],
            141 => &[40, 280],
            142 => &[201, 280],
            143 => &[39, 280],
            144 => &[288],
            145 => &[289],
            146 => &[41],
            147 => &[26],
            148 => &[291],
            151 | 152 => {
                let (layer, bones): (u16, &[i32]) = if code == 151 {
                    (106, &[2, 3])
                } else {
                    (107, &[2, 3, 15, 19])
                };
                for &bone in bones {
                    self.create(layer, Some(actor), position, Vec3::ZERO)
                        .bone_index = bone;
                }
                return;
            }
            153 => &[175],
            154 => &[178],
            155 => &[165],
            _ => return,
        };
        let owner = matches!(code, 99 | 148 | 155).then_some(actor);
        for &layer in layers {
            self.create(layer, owner, position, Vec3::ZERO);
        }
    }
}

impl super::Particle {
    pub(super) fn wander(&mut self, ctx: &mut Step) {
        self.goal.w -= 1.;
        if self.goal.w < 0. {
            self.goal.x += ctx.fraction() * 2. - 1.;
            self.goal.y += ctx.fraction() - 0.5;
            self.goal.z += ctx.fraction() * 2. - 1.;
            self.goal = normalized(self.goal.truncate()).extend((ctx.integer(1) + 2) as f32);
        }
        self.axis = normalized(self.axis + (self.goal.truncate() - self.axis) * 0.3);
        self.angle = 0.;
    }
}
