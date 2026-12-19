//! Bind authored regions to S4 materials and shader palette rows. Simulate in
//! world millimetres and send the offset back through the animated joint.
use super::Game;
use crate::{
    renderer::darkness::UNITS,
    settings,
    visuals::{
        interpolation::Part,
        motion::{Input, Kind, Motion, Rule},
    },
};
use glam::Vec3;
use std::{
    collections::BTreeMap,
    sync::{Arc, LazyLock},
};
use tenchu_assets::Result;
use tenchu_rfd::{Command, Deformation, Deformations, JointWeights, TICKS_PER_SECOND};

static DEFAULTS: LazyLock<Rules> = LazyLock::new(|| Rules::new(BTreeMap::new()).unwrap());

struct Binding {
    slot: usize,
    row: usize,
    rules: Vec<Arc<Rule>>,
}

pub(super) struct Rules(BTreeMap<String, Vec<Binding>>);

impl Rules {
    pub fn new(extra: BTreeMap<String, Vec<Rule>>) -> Result<Self> {
        let mut parts: BTreeMap<String, Vec<Rule>> =
            serde_json::from_str(include_str!("../../../data/rfd-motion.json")).unwrap();
        parts.extend(extra);
        let mut by_texture = BTreeMap::<_, Vec<_>>::new();
        for (slot, (key, rules)) in parts.into_iter().enumerate() {
            let Some(path) = key.strip_prefix("rfd/") else {
                continue;
            };
            let (texture, row) = path
                .split_once('/')
                .ok_or_else(|| format!("Expected rfd/texture/row in {key}"))?;
            let row = row
                .parse::<usize>()
                .ok()
                .filter(|i| (18..=87).contains(i) && i.is_multiple_of(3))
                .ok_or_else(|| format!("Invalid RFD joint palette row in {key}"))?;
            if texture.is_empty() || texture.len() > 32 || rules.len() > 4 {
                return Err(format!("Invalid RFD motion group {key}"));
            }
            for r in &rules {
                r.validate()?;
            }
            by_texture
                .entry(texture.to_owned())
                .or_default()
                .push(Binding {
                    slot,
                    row,
                    rules: rules.into_iter().map(Arc::new).collect(),
                });
        }
        Ok(Self(by_texture))
    }
}

struct Bend {
    row: usize,
    rule: Arc<Rule>,
    delta: Vec3,
}

#[derive(Default)]
struct Surface(Vec<Bend>);

impl Deformation for Surface {
    fn vertex(&self, position: Vec3, normal: Vec3, joints: JointWeights) -> (Vec3, Vec3) {
        let mut p = position;
        let mut n = normal;
        for bend in &self.0 {
            let w = joints.weight(bend.row);
            if w == 0. {
                continue;
            }
            let (amount, gradient) = bend.rule.influence(position * UNITS);
            if amount == 0. {
                continue;
            }
            let delta = bend.delta * w;
            p += delta * (amount / UNITS);
            n -= gradient * (n.dot(delta) / (1. + gradient.dot(delta)).max(0.25));
        }
        if p != position {
            n = n.normalize_or_zero();
        }
        (p, n)
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Springs {
    stage: Option<i32>,
    custom: bool,
    simulation: Motion,
    #[serde(skip)]
    pub frame: Option<Arc<Deformations>>,
}

impl Springs {
    pub fn advance(&mut self, game: &Game, settings: &settings::Motion, custom: Option<&Rules>) {
        let state = game.state();
        if !settings.actors() || !matches!(state.mode, 3 | 5) {
            if self.stage.is_some() {
                *self = Self::default();
            }
            return;
        }
        if self.stage != Some(state.stage) || self.custom != custom.is_some() {
            *self = Self {
                stage: Some(state.stage),
                custom: custom.is_some(),
                ..Default::default()
            };
        }
        let tick = u64::from(state.unpaused);
        if self.simulation.current(tick, settings) {
            return;
        }
        let rules = custom.unwrap_or(&DEFAULTS);
        let mut inputs = BTreeMap::new();
        let mut surfaces = Vec::new();
        for cmd in &game.frame().commands {
            let Command::Draw(d) = cmd else {
                continue;
            };
            let Some(skin) = d.skin() else {
                continue;
            };
            let Some(groups) = rules.0.get(skin.texture()) else {
                continue;
            };
            for group in groups {
                let Some(matrix) = skin.transform(group.row) else {
                    continue;
                };
                if !matrix.is_finite() || matrix.determinant().abs() < 0.0001 {
                    continue;
                }
                let part = Part::Actor {
                    root: skin.model,
                    model: group.slot,
                    kind: 0,
                    inspection: false,
                };
                for (i, r) in group.rules.iter().enumerate() {
                    if !r.kind.enabled(settings)
                        || !r.materials.is_empty()
                            && !r.materials.iter().any(|s| s == skin.material())
                    {
                        continue;
                    }
                    let key = (part, i);
                    // The same material can occur in several draws and both viewports.
                    inputs.entry(key).or_insert_with(|| Input {
                        key,
                        geometry: skin.model,
                        anchor: matrix.transform_point3(Vec3::from_array(r.anchor) / UNITS) * UNITS,
                        limit: r.limit * f32::from(settings.strength) / 100.,
                        wind: !matches!(r.kind, Kind::Body),
                    });
                    surfaces.push((skin.key(), key, group.row, r, matrix));
                }
            }
        }
        let inputs: Vec<_> = inputs.into_values().collect();
        self.simulation
            .update_at_rate(tick, &inputs, settings, TICKS_PER_SECOND);
        let poses = self.simulation.sample(1.);
        let mut materials = BTreeMap::<_, Surface>::new();
        for (id, (part, i), row, r, matrix) in surfaces {
            let Some(pose) = poses.get(&part) else {
                continue;
            };
            let delta = matrix.inverse().transform_vector3(pose.offsets[i]);
            if delta == Vec3::ZERO || !delta.is_finite() {
                continue;
            }
            let surface = materials.entry(id).or_default();
            if !surface.0.iter().any(|b| Arc::ptr_eq(&b.rule, r)) {
                surface.0.push(Bend {
                    row,
                    rule: r.clone(),
                    delta,
                });
            }
        }
        self.frame = (!materials.is_empty()).then(|| {
            Arc::new(
                materials
                    .into_iter()
                    .map(|(key, s)| (key, Box::new(s) as Box<dyn Deformation>))
                    .collect(),
            )
        });
    }
}
