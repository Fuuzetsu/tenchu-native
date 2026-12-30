//! Weapon transforms update at task priority 9300, after the player at 100.
//! Hit registration therefore uses the preceding pair of transforms.
mod trail;
use super::{Hit, Strike};
use crate::{
    character::Character,
    motion::{Model, orientation, product, transform},
};
use glam::{Mat4, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};
use tenchu_assets::{
    Result,
    kurenai::{player::Weapon, sequence::Event},
};

#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Segment {
    pub start: Vec3,
    pub end: Vec3,
}

impl Segment {
    fn sample(&self, weight: f32) -> Vec3 {
        if weight >= 1.0 {
            self.end
        } else if weight <= 0.0 {
            self.start
        } else {
            self.start * (1.0 - weight) + self.end * weight
        }
    }
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Mount {
    pub kind: u16,
    pub hand: u8,
    pub bone: usize,
    pub matrix: Mat4,
    local: Mat4,
    pub current: Segment,
    pub previous: Segment,
    pub radius: f32,
    pub visible: bool,
    trail: Option<trail::Trail>,
}

impl Mount {
    fn new(kind: u16, bone: usize) -> Self {
        let (hand, x, y) = match kind {
            28 => (3, -2.8797932, 1.3962634),
            20 => (1, FRAC_PI_2, PI),
            22 | 36 if bone != 5 => (2, 0.0, PI),
            2 | 4 | 23 if bone != 5 => (2, PI, PI),
            11 | 13 => (2, PI, PI),
            35 => (2, 0.0, 0.0),
            0 | 16 => (0, 0.0, 0.0),
            _ => (1, 0.0, 0.0),
        };
        Self {
            kind,
            hand,
            bone,
            matrix: Mat4::IDENTITY,
            local: orientation(Vec3::new(x, y, 0.0), Vec3::ZERO),
            current: Segment::default(),
            previous: Segment::default(),
            radius: 0.0,
            visible: false,
            trail: None,
        }
    }

    pub fn matrix_for(&self, model: &Model) -> Mat4 {
        let parent = model.mount_matrix(self.bone);
        if self.modelled() {
            product(parent, self.local)
        } else {
            parent
        }
    }

    fn modelled(&self) -> bool {
        !matches!(self.kind, 0 | 16 | 37)
    }

    fn place(&mut self, model: &Model, definition: &Weapon) {
        self.radius = definition.radius;
        self.matrix = self.matrix_for(model);
        let point = |v: [f32; 3]| transform(self.matrix, Vec3::from(v).extend(1.0)).truncate();
        self.current = Segment {
            start: point(definition.start),
            end: point(definition.end),
        };
    }

    fn update(&mut self, model: &Model, definition: &Weapon, flags: u16, total_count: u32) {
        self.previous = self.current;
        self.place(model, definition);
        let modelled = self.modelled();
        self.visible = modelled
            && (flags & 1 != 0 || flags & 8 == 0 && definition.flags & 0x80000000 != 0)
            && !(flags & 0x10 != 0 && self.hand == 2);
        if modelled {
            let on = self.tracing(flags);
            self.trail
                .get_or_insert_with(|| trail::Trail::new(definition))
                .tick(self.current, on, total_count);
        }
    }
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
enum Knuckles {
    Off,
    Mounted,
    Visible,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Weapons {
    knuckles: Knuckles,
    pub primary: Mount,
    pub secondary: Option<Mount>,
    pub flags: u16,
    pub restore: u16,
    action: Option<i32>,
}

impl Weapons {
    pub fn new(kind: u16) -> Result<Self> {
        if kind >= 38 {
            return Err(format!("Invalid Kurenai weapon {kind}"));
        }
        let second = match kind {
            20 => Some((28, 9)),
            22 | 36 => Some((22, 7)),
            2 | 4 | 23 => Some((kind, 7)),
            10 | 12 | 15 => Some((kind + 1, 7)),
            14 => Some((35, 7)),
            8 => Some((37, 5)),
            _ => None,
        };
        Ok(Self {
            knuckles: Knuckles::Off,
            primary: Mount::new(kind, if kind == 20 { 4 } else { 5 }),
            secondary: second.map(|(k, b)| Mount::new(k, b)),
            flags: 0,
            restore: 0,
            action: None,
        })
    }

    pub fn equip(&mut self, kind: u16) -> Result<()> {
        let new = Self::new(kind)?;
        self.primary = new.primary;
        self.secondary = new.secondary;
        Ok(())
    }

    pub fn attach(&mut self, actor: &Character) {
        self.action = (actor.action_flags2 & 0x1000000 == 0).then_some(actor.action);
    }

    pub fn event(&mut self, event: Event, actor: &Character, model: &mut Model) {
        match event {
            Event::Weapon(true) => {
                self.flags |= 1;
                self.restore &= !2;
                if !matches!(actor.definition, 16 | 17 | 20 | 21 | 23 | 26)
                    && (actor.definition > 1 || actor.status & 0x80 == 0)
                {
                    model.parts &= !0x80;
                }
                self.attach(actor);
            }
            Event::Weapon(false) | Event::HideWeaponOnce => {
                self.flags &= !1;
                model.parts |= 0x80;
                if event == Event::HideWeaponOnce {
                    self.restore |= 2;
                    self.attach(actor);
                }
            }
            Event::AfterImage { enabled, slot } => {
                let mask = if slot == 0 { 2 } else { 4 };
                if enabled {
                    self.flags |= mask;
                    self.attach(actor);
                } else {
                    self.flags &= !mask;
                }
            }
            _ => (),
        }
    }

    pub fn finish_action(&mut self, actor: &mut Character, model: &mut Model) {
        if self.action.is_some_and(|action| action != actor.action) {
            actor.strike.slots = [None; 2];
            self.flags &= !6;
            if self.restore & 1 != 0 {
                self.event(Event::Weapon(false), actor, model);
            }
            if self.restore & 2 != 0 {
                self.event(Event::Weapon(true), actor, model);
            }
        }
        self.hit_shapes(&mut actor.strike, model);
    }

    /// The first callback attaches both models. Only subsequent callbacks
    /// request them for display, independently of weapon draw or sheathe.
    pub(crate) fn update_owner(
        &mut self,
        actor: &Character,
        model: &Model,
        definitions: &[Weapon; 38],
        total_count: u32,
    ) {
        self.update(model, definitions, total_count);
        self.knuckles = if actor.action_flags2 & 0x1000000 != 0 {
            Knuckles::Off
        } else {
            match self.knuckles {
                Knuckles::Off if actor.status & 0x100 == 0 => Knuckles::Off,
                Knuckles::Off => Knuckles::Mounted,
                _ => Knuckles::Visible,
            }
        };
    }

    pub fn knuckles(&self, model: &Model, cutscene_status: u32) -> Option<[Mat4; 2]> {
        (matches!(self.knuckles, Knuckles::Visible) && cutscene_status & 1 == 0).then(|| {
            [
                model.mount_matrix(5),
                product(model.mount_matrix(7), orientation(Vec3::Y * PI, Vec3::ZERO)),
            ]
        })
    }

    // An editor move happens between weapon tasks. Never sweep a
    // weapon or its trail from the old position across the level.
    pub(crate) fn reposition(&mut self, model: &Model, definitions: &[Weapon; 38]) {
        for mount in std::iter::once(&mut self.primary).chain(&mut self.secondary) {
            mount.place(model, &definitions[mount.kind as usize]);
            mount.previous = mount.current;
            mount.trail = None;
        }
    }

    pub fn update(&mut self, model: &Model, definitions: &[Weapon; 38], total_count: u32) {
        self.primary.update(
            model,
            &definitions[self.primary.kind as usize],
            self.flags,
            total_count,
        );
        if let Some(mount) = &mut self.secondary {
            mount.update(
                model,
                &definitions[mount.kind as usize],
                self.flags,
                total_count,
            );
        }
    }

    fn hit_shapes(&self, strike: &mut Strike, model: &Model) {
        // The unprototyped MimeTrans call passes its constant in a3. The
        // callee reads f12, left by ScaleMatrix and then by each radius call.
        let mut weight = model.scale;
        for (slot, hit) in strike.slots.iter().zip(&mut strike.hits) {
            let Some(attack) = slot else {
                *hit = Hit::None;
                continue;
            };
            let shape = attack.shape as i8;
            let bone = |i: usize| model.bone_position(attack.bones[i] as usize);
            *hit = match shape {
                1 | 2 => {
                    let weapon = if shape == 1 {
                        &self.primary
                    } else if let Some(other) = &self.secondary {
                        other
                    } else {
                        continue;
                    };
                    let start = weapon.current.sample(weight);
                    let end = weapon.previous.sample(weight);
                    weight = weapon.radius;
                    Hit::Vector {
                        start,
                        end,
                        radius: weapon.radius,
                    }
                }
                3 | 4 | 6 | 7 => {
                    let center = if shape <= 4 {
                        bone(0)
                    } else {
                        let [x, y, z] = attack.offset.map(f32::from);
                        transform(model.bone(0), Vec3::new(-x, y, -z).extend(1.0)).truncate()
                    };
                    let radius = f32::from(attack.radius);
                    weight = radius;
                    if matches!(shape, 3 | 6) {
                        Hit::Sphere { center, radius }
                    } else {
                        Hit::Cylinder {
                            center,
                            offset: Vec3::ZERO,
                            radius,
                            height: f32::from(attack.height),
                        }
                    }
                }
                5 => {
                    let a = bone(0);
                    let b = bone(1);
                    let center = (b + a) * 0.5;
                    Hit::Box {
                        center,
                        extent: a.max(b) - center,
                    }
                }
                _ => Hit::None,
            };
        }
    }
}

/// weaponTexMake copies TEX0 page 20 to a 256-square accumulation
/// texture. The incoming four shades are still rolled even though GS
/// ALPHA 0x49 adds the destination times source alpha to itself.
pub fn weapon_texture(x: i16, shades: [u8; 4]) -> [tenchu_assets::kurenai::ui::Quad; 2] {
    use tenchu_assets::kurenai::ui::{Blend, Quad, SOLID};
    let x = f32::from(x);
    let copy = Quad::rect(
        20,
        [0., 0., 256., 256.],
        [0., 0., 255., 255.],
        [128; 4],
        Blend::Opaque,
    );
    let mut band = Quad::rect(
        SOLID,
        [x, 0., x + 12., 255.],
        [0.; 4],
        [128; 4],
        Blend::Custom(0x49),
    );
    band.color = shades.map(|v| [v, v, v, 128]);
    [copy, band]
}
