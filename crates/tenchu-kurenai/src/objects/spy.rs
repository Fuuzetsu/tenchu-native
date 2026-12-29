use super::{Assets, Frame, HitEvent, Mission, Stage};
use crate::{
    combat::{Hit, Opponent},
    motion::Model,
};
use glam::Vec3;
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{Start, motion::Clip},
};

const ID: usize = 0x2200001;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Spy {
    pub model: Model,
    pub visible: bool,
    #[serde(skip)]
    pub(super) placements: [Start; 4],
    choice: Option<usize>,
    object: Opponent,
    #[serde(skip)]
    pub(super) idle: Clip,
    #[serde(skip)]
    pub(super) reaction: Clip,
    repeats: u8,
    met: bool,
}

fn clip(assets: &Assets<impl ReadAt>, slot: u16, id: usize) -> Result<Clip> {
    assets
        .motions(slot)?
        .and_then(|bank| bank.clips.into_iter().nth(id - 2))
        .ok_or_else(|| format!("Missing Kurenai spy motion {slot}/{id}"))
}

impl Spy {
    pub const RESOURCE: u16 = 40;

    pub(super) fn load(assets: &Assets<impl ReadAt>, placements: [Start; 4]) -> Result<Self> {
        let definition = assets.character(38)?;
        let rig = assets
            .rigs(Self::RESOURCE)?
            .into_iter()
            .flatten()
            .next()
            .ok_or("Missing Kurenai spy model")?;
        let mut model = Model::new(&rig);
        let idle = clip(assets, Self::RESOURCE, 12)?;
        model.select(&idle, Vec3::ZERO, Vec3::ZERO, 0);
        model.parts |= 1;
        let object = Opponent {
            id: ID,
            category: definition.category,
            definition: definition.id,
            model_resource: Self::RESOURCE,
            priority: 2,
            radius: definition.radius,
            body: Hit::Cylinder {
                center: Vec3::ZERO,
                offset: Vec3::ZERO,
                radius: definition.radius,
                height: -definition.bottom,
            },
            ..Opponent::default()
        };
        Ok(Self {
            model,
            visible: false,
            placements,
            choice: None,
            object,
            idle,
            reaction: clip(assets, 68, 13)?,
            repeats: 0,
            met: false,
        })
    }

    fn create(&mut self, m: &mut Mission, timer: &mut impl FnMut() -> u16) -> usize {
        let i = m.random.integer(4, timer()) as usize;
        self.choice = Some(i);
        let p = self.placements[i];
        let position = p.position.into();
        self.model.translation = position;
        self.model.angles.y = p.yaw;
        self.object.position = position;
        self.object.stage_position = position;
        self.object.yaw = p.yaw;
        if let Hit::Cylinder { center, .. } = &mut self.object.body {
            *center = position;
        }
        m.combat.targets.push(self.object);
        i
    }

    fn react(&mut self, m: &mut Mission, timer: &mut impl FnMut() -> u16) {
        if self.repeats == 0 {
            let Some(o) = m.combat.object_mut(Some(ID)) else {
                return;
            };
            if o.last_hit.take().is_none() || o.hit_confirmed == 0 {
                return;
            }
            let sound = 34 + m.random.integer(3, timer());
            m.hit_events
                .push(HitEvent::Sound(ID, sound as u16, self.object.position));
        } else if self.model.flags & 4 == 0 {
            return;
        }
        if self.repeats < 2 {
            self.repeats += 1;
            self.model
                .select(&self.reaction, self.model.translation, self.model.angles, 0);
            self.model.hold(true);
        } else {
            self.model
                .select(&self.idle, self.model.translation, self.model.angles, 0);
            self.model.hold(false);
            self.repeats = 0;
        }
    }

    pub(super) fn tick(
        &mut self,
        f: &mut Frame,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        let i = self.choice.unwrap_or_else(|| self.create(m, timer));
        let in_view = |player: &crate::player::Player| {
            stage.object_visible(player.actor.position.into(), self.object.position.into())
        };
        self.visible = in_view(f.player) || f.partner.as_ref().is_some_and(|(p, _)| in_view(p));
        if self.met {
            self.visible &= !f.paused && f.status & 1 == 0 && m.game.judgment == 1;
            if f.paused || f.status & 1 != 0 {
                return;
            }
        } else {
            if !self.visible || f.paused {
                return;
            }
            // Both players can make contact. The lead still owns the
            // scene transition and must be free to join it.
            if let Some(player) = m
                .combat
                .players
                .iter()
                .take(1 + usize::from(f.partner.is_some()))
                .flatten()
                .find(|p| self.object.body.intersects(p.body))
            {
                if player.category < 4 && m.game.cutscene_shift(&f.player.actor) == 1 {
                    m.game.stage_events |= [0x20, 0x40, 0x10, 0x80][i];
                    m.combat.targets.retain(|o| o.id != ID);
                    self.met = true;
                }
            } else {
                self.react(m, timer);
            }
        }
        // The task calls motionExecute directly, bypassing gameplay root motion.
        self.model.tick_scene(if self.repeats == 0 {
            &self.idle
        } else {
            &self.reaction
        });
        if self.visible {
            self.model.finish_pose(true);
            let pose = m.combat.poses.entry(ID).or_default();
            if let Hit::Cylinder { height, .. } = self.object.body {
                pose.height = height;
                pose.body_bottom = -height;
            }
            pose.world_bounds = self.model.world_bounds;
            pose.rotation = self.model.angles;
            pose.object_yaw = self.object.yaw;
            pose.angles = self.model.angles;
            pose.translation = self.model.translation;
            pose.bones = std::array::from_fn(|i| self.model.bone(i));
        }
    }
}
