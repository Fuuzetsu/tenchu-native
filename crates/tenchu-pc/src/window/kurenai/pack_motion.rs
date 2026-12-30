//! Optional local mesh regions. Drive each spring once per actor on the
//! gameplay clock, even with different LODs in the two cameras.
use super::{artwork::Images, campaign::Campaign, graphics};
use crate::{
    settings::Settings,
    visuals::{
        appearance::skin::Influence,
        interpolation::Part,
        motion::{self, Input, Kind, Rule},
    },
};
use glam::{Mat4, Vec3};
use std::{collections::BTreeMap, sync::Arc};
use tenchu_assets::{
    Result,
    kurenai::motion::{BONES, SLOTS},
};
use tenchu_kurenai::skin;

const MM: f32 = 10.;

struct Binding {
    rule: Rule,
    slots: Vec<usize>,
}

#[derive(Default)]
pub(super) struct Rules(BTreeMap<u16, BTreeMap<usize, Vec<Binding>>>);

impl Rules {
    pub fn parse(manifest: BTreeMap<String, Vec<Rule>>) -> Result<Self> {
        let mut groups = Self::default();
        for (key, rules) in manifest {
            let Some(group) = key.strip_prefix("kurenai/") else {
                continue;
            };
            let (archive, bone) = group
                .split_once('/')
                .ok_or_else(|| format!("Expected kurenai/archive/bone in {key}"))?;
            let archive = archive
                .parse::<u16>()
                .ok()
                .filter(|&i| i < SLOTS)
                .ok_or_else(|| format!("Invalid Kurenai character archive in {key}"))?;
            let bone = bone
                .parse::<usize>()
                .ok()
                .filter(|&i| i < BONES + 2)
                .ok_or_else(|| format!("Invalid Kurenai bone in {key}"))?;
            if key != format!("kurenai/{archive}/{bone}") {
                return Err(format!("Use kurenai/{archive}/{bone} in place of {key}"));
            }
            for rule in rules {
                let slots = rule
                    .materials
                    .iter()
                    .map(|name| {
                        name.strip_prefix("slot-")
                            .and_then(|n| n.parse::<usize>().ok())
                            .ok_or_else(|| {
                                format!("Expected slot-N for material {name:?} in {key}")
                            })
                    })
                    .collect::<Result<Vec<_>>>()?;
                groups
                    .0
                    .entry(archive)
                    .or_default()
                    .entry(bone)
                    .or_default()
                    .push(Binding { rule, slots });
            }
        }
        Ok(groups)
    }

    pub fn count(&self) -> usize {
        self.0
            .values()
            .flat_map(|groups| groups.values())
            .map(Vec::len)
            .sum()
    }
}

fn part(owner: usize, archive: u16, joint: usize) -> Part {
    Part::Actor {
        root: owner,
        model: usize::from(archive),
        kind: joint as i16,
        inspection: false,
    }
}

#[derive(Default)]
pub(super) struct Springs {
    generation: u64,
    pack: Option<Arc<Images>>,
    simulation: motion::Motion,
}

impl Springs {
    fn matches(&self, pack: &Arc<Images>, campaign: &Campaign) -> bool {
        campaign.generation == self.generation
            && self.pack.as_ref().is_some_and(|p| Arc::ptr_eq(p, pack))
    }

    pub fn advance(
        &mut self,
        campaign: &Campaign,
        settings: &Settings,
        pack: Option<&Arc<Images>>,
    ) {
        let options = &settings.graphics.motion;
        let active = pack.filter(|p| {
            !p.rules.0.is_empty()
                && !settings.retro
                && settings.graphics.asset_pack
                && options.actors()
        });
        let Some((pack, world)) = active
            .zip(campaign.world())
            .filter(|(_, w)| w.mission.game.cutscene_status & 1 == 0 && w.playing())
        else {
            if self.pack.is_some() {
                *self = Self::default();
            }
            return;
        };
        if !self.matches(pack, campaign) {
            *self = Self {
                generation: campaign.generation,
                pack: Some(pack.clone()),
                ..Default::default()
            };
        }
        let tick = u64::from(world.mission.total_count);
        if world.mission.game.paused || self.simulation.current(tick, options) {
            return;
        }
        let mut inputs = Vec::new();
        graphics::visit_bodies(world, |owner, id, model| {
            let Some(groups) = pack.rules.0.get(&id) else {
                return;
            };
            let Some(skin) = world.display.skins.get(&id) else {
                return;
            };
            for (&joint, bindings) in groups {
                let Some(matrix) = skin::bind_matrix(skin, model, joint) else {
                    continue;
                };
                if !matrix.is_finite() || matrix.determinant().abs() < 0.0001 {
                    continue;
                }
                for (i, binding) in bindings.iter().enumerate() {
                    let r = &binding.rule;
                    if !r.kind.enabled(options) {
                        continue;
                    }
                    inputs.push(Input {
                        key: (part(owner, id, joint), i),
                        geometry: usize::from(id),
                        anchor: matrix.transform_point3(Vec3::from(r.anchor) / MM) * MM,
                        limit: r.limit * f32::from(options.strength) / 100.,
                        wind: !matches!(r.kind, Kind::Body),
                    });
                }
            }
        });
        self.simulation.update_at_rate(tick, &inputs, options, 60);
    }

    pub fn sample(
        &self,
        campaign: &Campaign,
        settings: &Settings,
        pack: Option<&Arc<Images>>,
        alpha: f32,
    ) -> Frame {
        if let Some(pack) = pack
            && !settings.retro
            && settings.graphics.asset_pack
            && self.matches(pack, campaign)
            && let Some(world) = campaign.world()
            && self.simulation.current(
                u64::from(world.mission.total_count),
                &settings.graphics.motion,
            )
        {
            return Frame {
                pack: Some(pack.clone()),
                poses: self.simulation.sample(alpha),
            };
        }
        Frame::default()
    }
}

#[derive(Default)]
pub(super) struct Frame {
    pack: Option<Arc<Images>>,
    poses: motion::Frame,
}

struct Bend<'a> {
    joint: u8,
    binding: &'a Binding,
    delta: Vec3,
}

#[derive(Default)]
pub(super) struct Surface<'a>(Vec<Bend<'a>>);

impl Frame {
    pub fn surface(&self, owner: Option<usize>, id: u16, bones: &[Mat4]) -> Surface<'_> {
        let mut surface = Surface::default();
        let Some((owner, groups)) = owner.zip(self.pack.as_ref().and_then(|p| p.rules.0.get(&id)))
        else {
            return surface;
        };
        for (&joint, bindings) in groups {
            let Some(pose) = self.poses.get(&part(owner, id, joint)) else {
                continue;
            };
            let matrix = bones[joint];
            if !matrix.is_finite() || matrix.determinant().abs() < 0.0001 {
                continue;
            }
            let inverse = matrix.inverse();
            for (binding, offset) in bindings.iter().zip(pose.offsets) {
                let delta = inverse.transform_vector3(offset);
                if delta != Vec3::ZERO && delta.is_finite() {
                    surface.0.push(Bend {
                        joint: joint as u8,
                        binding,
                        delta,
                    });
                }
            }
        }
        surface
    }
}

impl Surface<'_> {
    pub fn active(&self) -> bool {
        !self.0.is_empty()
    }

    pub fn adjust(
        &self,
        slot: usize,
        skin: Influence,
        pos: Vec3,
        mut normal: Vec3,
    ) -> (Vec3, Vec3) {
        let mut position = pos;
        for bend in &self.0 {
            let slots = &bend.binding.slots;
            if !slots.is_empty() && !slots.contains(&slot) {
                continue;
            }
            let weight: f32 = skin
                .joints
                .into_iter()
                .zip(skin.weights)
                .filter(|&(idx, _)| idx == bend.joint)
                .map(|(_, w)| w)
                .sum();
            if weight == 0. {
                continue;
            }
            let (amount, gradient) = bend.binding.rule.influence(pos * MM);
            if amount == 0. {
                continue;
            }
            let delta = bend.delta * weight;
            position += delta * (amount / MM);
            normal -= gradient * (normal.dot(delta) / (1. + gradient.dot(delta)).max(0.25));
        }
        if position != pos {
            normal = normal.normalize_or_zero();
        }
        (position, normal)
    }
}
