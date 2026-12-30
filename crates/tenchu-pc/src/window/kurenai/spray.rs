//! Attach optional wound effects to the same animated poses as the JP spray.
#[path = "model_blood.rs"]
mod model_blood;
#[path = "weapon_blood.rs"]
mod weapon_blood;
use super::{Mesh, Projection, World, weather::UNITS};
use crate::{
    render_mesh::Vertex,
    settings::{Blood as Settings, BloodStyle, blood_palette},
    visuals::{
        blood::{Blood, DropKind, PartPose},
        interpolation::Part,
    },
    window::kurenai::tracks::contacts,
};
use bytemuck::Zeroable;
use glam::{Mat3, Vec3};
pub(super) use model_blood::{Marks, Paint};
use std::collections::BTreeMap;
use tenchu_kurenai::{
    collision::{Query, Search},
    ground::{Diagonal, Ground, Trace},
    particles::render::blood_contacts,
};
pub(super) use weapon_blood::{Blades, Sample};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Spray {
    field: u32,
    active: Option<Box<Blood>>,
    #[serde(default)]
    pub(in crate::window::kurenai) blades: Blades,
    #[serde(default)]
    pub(in crate::window::kurenai) bodies: Marks,
}

fn weapons(s: &Settings) -> bool {
    s.weapons && s.amount > 0
}

fn drips(s: &Settings) -> bool {
    s.drips != BloodStyle::Off && s.amount != 0 && s.seconds > 0
}

fn impacts(world: &World, start: Vec3, end: Vec3) -> bool {
    let (a, b) = (start / UNITS, end / UNITS);
    let ground = Ground::new(&world.stage);
    if !matches!(ground.trace(a, b, Diagonal::Adaptive), Trace::Miss) {
        return true;
    }
    Query {
        mask: 0x60000,
        exclude: 0x200000,
        player: false,
    }
    .search(&world.stage.groups, a, b - a, Search::Line)
    .line
    .is_some()
}

impl Spray {
    pub fn empty(&self) -> bool {
        self.active.is_none()
    }

    pub fn clear(&mut self) {
        self.active = None;
        self.blades.clear();
        self.bodies.clear();
    }

    pub fn advance(
        &mut self,
        w: &World,
        s: &Settings,
        wardrobe: &super::super::wardrobe::Wardrobe,
    ) {
        let field = w.mission.particles.stage.weather_fields();
        if !weapons(s) {
            self.blades.clear();
        }
        if !s.model_stains || s.amount == 0 {
            self.bodies.clear();
        }
        if (!s.wounds() && !s.gush(false) && !weapons(s)) || !w.mission.particles.keep_stains() {
            self.clear();
            return;
        }
        if self.field == field || w.mission.game.paused {
            return;
        }
        self.field = field;
        if !w.playing() || w.mission.game.hidden {
            self.clear();
            return;
        }
        let mut hits = blood_contacts(w).peekable();
        if self.active.is_none() && hits.peek().is_none() {
            return;
        }
        let blood = self.active.get_or_insert_with(Default::default);
        blood.configure(s);
        let mut actors = BTreeMap::new();
        // The damage registry can release a pose before the death burst.
        // The actor still carries the model used by the original task.
        contacts(w, |actor, _| {
            actors.insert(actor.actor.id, actor);
        });
        for (root, point, yaw) in hits {
            let Some(actor) = actors.get(&root) else {
                continue;
            };
            let kind = actor.actor.definition as i16;
            let body = |model| Part::Actor {
                root,
                model,
                kind,
                inspection: false,
            };
            if let Some(yaw) = yaw {
                if s.model_stains && s.amount != 0 {
                    self.bodies.hit(w, s, wardrobe, actor, point, yaw);
                }
                if weapons(s) {
                    self.blades.hit(w, &actors, actor, u64::from(field / 2));
                }
                if !drips(s) {
                    continue;
                }
                let distance = |i: usize| actor.model.bone_position(i).distance_squared(point);
                let Some(i) = (0..tenchu_assets::kurenai::motion::BONES)
                    .min_by(|&a, &b| distance(a).total_cmp(&distance(b)))
                else {
                    continue;
                };
                let anchor = actor.model.bone(i);
                let rotation = Mat3::from_mat4(anchor);
                if rotation.determinant().abs() < 0.0001 {
                    continue;
                }
                let local = rotation.inverse() * (point - anchor.w_axis.truncate()) * UNITS;
                let (sin, cos) = yaw.sin_cos();
                blood.start_wound(
                    body(i),
                    local,
                    rotation.transpose() * Vec3::new(sin, 0., cos),
                );
            } else if s.gush(false) {
                blood.start_gush(root, body(8), Vec3::ZERO);
            }
        }
        // The shared visual effects run at 30 Hz. Retain contacts from
        // both intervening JP fields, even when only one view is rendered.
        self.bodies.retain(w, &actors, s, wardrobe);
        self.blades.advance(w, &actors, blood, field);
        if field.is_multiple_of(2) {
            let transforms = blood
                .wound_parts()
                .chain(blood.gush_parts())
                .filter_map(|part| {
                    let Part::Actor {
                        root, model, kind, ..
                    } = part
                    else {
                        return None;
                    };
                    let actor = actors.get(&root)?;
                    if actor.actor.definition as i16 != kind {
                        return None;
                    }
                    let bone = actor.model.bone(model);
                    Some((
                        part,
                        PartPose {
                            rotation: Mat3::from_mat4(bone),
                            translation: bone.w_axis.truncate() * UNITS,
                        },
                    ))
                })
                .collect();
            blood.step_spray(u64::from(field / 2), &transforms, |a, b| impacts(w, a, b));
        }
        if blood.wound_parts().next().is_none()
            && blood.gush_parts().next().is_none()
            && self.blades.empty()
            && self.bodies.empty()
            && !blood.has_drops()
        {
            self.clear();
        }
    }

    pub(in crate::window::kurenai::graphics) fn draw(
        &self,
        mesh: &mut Mesh,
        view: Projection,
        s: &Settings,
    ) {
        let Some(blood) = self.active.as_ref() else {
            return;
        };
        let facing = Mat3::from_mat4(view.view.transpose());
        let [r, g, b, mode] = blood_palette::uniform(s, [64. / 255., 0., 0.]);
        let mut vertices = Vec::new();
        for (position, velocity, kind) in blood.droplets() {
            let style = match kind {
                DropKind::Gush if s.gush(false) => s.gush_style,
                DropKind::Wound if drips(s) => s.drips,
                DropKind::Weapon if weapons(s) => BloodStyle::Modern,
                _ => continue,
            };
            let gush = kind == DropKind::Gush;
            let modern = style == BloodStyle::Modern;
            let points = Blood::drop_points(
                facing,
                position,
                velocity,
                modern,
                if gush { 2.5 } else { 1. },
            );
            let color = if !modern {
                [127. / 255., 16. / 255., 23. / 255.]
            } else if mode == 0. {
                [0.38, 0.008, 0.016]
            } else {
                [r, g, b]
            };
            let edge = match style {
                BloodStyle::OriginalHd => 0.74,
                BloodStyle::Modern => 1.,
                _ => 0.,
            };
            vertices.extend([0, 1, 2, 1, 3, 2].map(|i| Vertex {
                position: points[i].to_array(),
                color,
                uv: [
                    if i & 1 == 0 { -edge } else { edge },
                    if i < 2 { -edge } else { edge },
                ],
                opacity: 0.9,
                ..Vertex::zeroed()
            }));
        }
        if !vertices.is_empty() {
            mesh.weather(&vertices);
        }
    }
}
