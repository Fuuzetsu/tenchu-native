//! Only the display samples between completed ticks. Keep presentation
//! copies outside checkpoints, room checksums and animation task updates.
use super::campaign::Campaign;
use super::wardrobe::{PLAYERS, Wardrobe};
use crate::{settings::Settings, visuals::interpolation::blend_affine};
use glam::{Mat4, Vec3};
use std::{collections::HashMap, sync::Arc};
use tenchu_assets::kurenai::skin::Skin;
use tenchu_kurenai::{
    items::ItemModel,
    motion::Model,
    player::View,
    world::{SkinActor, World},
};

type Camera = (View, f32);
type Item = (usize, u16, u16);

#[derive(Default)]
pub(super) struct History {
    generation: u64,
    tick: u32,
    alpha: f32,
    models: HashMap<SkinActor, (u16, Box<Model>)>,
    views: [Option<Camera>; 2],
    items: HashMap<Item, Mat4>,
}

#[derive(Default)]
pub(super) struct Poses {
    pub(super) springs: super::pack_motion::Frame,
    dressed: [Option<(Arc<Skin>, Box<Model>)>; 2],
    models: HashMap<SkinActor, Box<Model>>,
    items: HashMap<Item, Mat4>,
}

impl Poses {
    fn outfit(&self, actor: SkinActor) -> Option<&(Arc<Skin>, Box<Model>)> {
        self.dressed[match actor {
            SkinActor::Player => 0,
            SkinActor::Partner => 1,
            _ => return None,
        }]
        .as_ref()
    }

    pub(super) fn replacement(&self, actor: SkinActor) -> Option<&Skin> {
        self.outfit(actor).map(|(skin, _)| skin.as_ref())
    }

    pub(super) fn dress(&mut self, wardrobe: &Wardrobe, alpha: f32) {
        self.dressed = std::array::from_fn(|i| {
            let look = wardrobe.heroes[i].as_ref()?;
            let pose = if let Some(smoothed) = self.models.get(&PLAYERS[i]) {
                let mut pose = smoothed.clone();
                pose.parts = look.model.parts;
                pose.attachments = look.model.attachments.clone();
                pose.attachments
                    .interpolate_pose(&look.previous, alpha, blend_affine);
                pose
            } else {
                look.model.clone()
            };
            Some((look.skin.clone(), pose))
        });
    }

    pub(super) fn interpolated(&self, actor: SkinActor) -> bool {
        self.models.contains_key(&actor)
    }

    pub(super) fn model(&self, actor: SkinActor) -> Option<&Model> {
        self.outfit(actor)
            .map(|(_, model)| model.as_ref())
            .or_else(|| self.models.get(&actor).map(Box::as_ref))
    }

    pub(super) fn item(&self, item: ItemModel) -> Mat4 {
        self.items
            .get(&(item.id, item.slot, item.index))
            .copied()
            .unwrap_or(item.matrix)
    }
}

fn active<'a>(c: &'a Campaign, settings: &Settings) -> Option<&'a World> {
    c.world().filter(|w| {
        settings.graphics.interpolation
            && !settings.retro
            && w.playing()
            && !w.mission.game.paused
            && w.mission.game.cutscene_status & 1 == 0
    })
}

fn camera(w: &World, index: usize) -> Option<Camera> {
    let c = if index == 0 {
        &w.camera
    } else {
        &w.partner
            .as_ref()
            .filter(|p| p.separate_view(&w.mission))?
            .camera
    };
    (!c.scripted()).then(|| (c.view(), c.focal()))
}

fn items(w: &World, mut submit: impl FnMut(Item, Mat4)) {
    let mut visit = |index, player| {
        for item in w.item_models(w.projection_for(index).eye, player) {
            submit((item.id, item.slot, item.index), item.matrix);
        }
    };
    visit(0, w.player.actor.position);
    if let Some(p) = w.partner.as_ref().filter(|p| p.separate_view(&w.mission)) {
        visit(1, p.player.actor.position);
    }
}

fn continuous(old: Vec3, new: Vec3) -> bool {
    (new - old).abs().max_element() < 200.
}

fn visible(model: &Model) -> bool {
    !model.skipped_request && model.render_flags & 0x3000 == 0
}

impl History {
    pub(super) fn capture(&mut self, campaign: &Campaign, settings: &Settings) {
        let Some(w) = active(campaign, settings) else {
            *self = Self::default();
            return;
        };
        self.tick = w.mission.total_count;
        self.generation = campaign.generation;
        self.alpha = 0.;
        self.models.clear();
        w.visit_skins(|actor, resource, model| {
            if visible(model) {
                self.models
                    .insert(actor, (resource, Box::new(model.clone())));
            }
        });
        self.views = std::array::from_fn(|i| camera(w, i));
        self.items.clear();
        items(w, |key, matrix| {
            self.items.insert(key, matrix);
        });
    }

    pub(super) fn advance(&mut self, alpha: f32) {
        // The host clock can wrap before the next confirmed network tick.
        self.alpha = self.alpha.max(alpha);
    }

    fn sample<'a>(&self, c: &'a Campaign, settings: &Settings) -> Option<&'a World> {
        active(c, settings).filter(|w| {
            self.alpha < 1.
                && c.generation == self.generation
                && self.tick.wrapping_add(1) == w.mission.total_count
        })
    }

    pub(super) fn cameras(
        &self,
        c: &Campaign,
        settings: &Settings,
        views: &mut [Option<Camera>; 2],
    ) {
        let Some(w) = self.sample(c, settings) else {
            return;
        };
        for (i, output) in views.iter_mut().enumerate() {
            if output.is_none()
                && let Some((prev, lens)) = self.views[i]
                && let Some((mut next, focal)) = camera(w, i)
                && prev.direct == next.direct
                && continuous(prev.eye, next.eye)
                && continuous(prev.target, next.target)
                && (prev.target - prev.eye).dot(next.target - next.eye) > 0.
            {
                next.eye = prev.eye.lerp(next.eye, self.alpha);
                next.target = prev.target.lerp(next.target, self.alpha);
                let d = next.target - next.eye;
                next.yaw = d.x.atan2(d.z);
                *output = Some((next, lens + (focal - lens) * self.alpha));
            }
        }
    }

    pub(super) fn poses(&self, c: &Campaign, settings: &Settings, out: &mut Poses) -> f32 {
        out.models.clear();
        out.items.clear();
        let Some(w) = self.sample(c, settings) else {
            return 1.;
        };
        w.visit_skins(|actor, resource, current| {
            if let Some((id, previous)) = self.models.get(&actor)
                && *id == resource
                && visible(current)
                && continuous(previous.position, current.position)
            {
                let mut model = Box::new(current.clone());
                model.interpolate_pose(previous, self.alpha, blend_affine);
                out.models.insert(actor, model);
            }
        });
        if !self.items.is_empty() {
            items(w, |key, matrix| {
                if let Some(&prev) = self.items.get(&key)
                    && continuous(prev.w_axis.truncate(), matrix.w_axis.truncate())
                {
                    out.items
                        .insert(key, blend_affine(prev, matrix, self.alpha));
                }
            });
        }
        self.alpha
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_interpolation() -> tenchu_assets::Result<()> {
    use super::campaign::Disc;
    use crate::{kurenai::save::Storage, rewind::Recorder};
    use tenchu_kurenai::{
        input::{Pad, Port},
        player::Control,
    };

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
    let mut c = Campaign::open(disc, Storage::volatile(), Some((0, 0)), true)?;
    let mut s = Settings::default();
    s.graphics.interpolation = true;
    let w = c.world_mut().unwrap();
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    let mut history = History::default();
    let mut poses = Poses::default();
    let mut port = Port::default();
    for _ in 0..32 {
        port.update(Pad {
            left: [127, 0],
            ..Pad::default()
        });
        history.capture(&c, &s);
        c.world_mut()
            .unwrap()
            .tick_coop([&port; 2], [Control::default(); 2], &mut || 7)?;
    }
    let w = c.world().unwrap();
    let state = || -> tenchu_assets::Result<Vec<u8>> {
        let mut capture = Recorder::default();
        w.capture(&mut capture)?;
        capture.finish()?.bytes()
    };
    let before = state()?;
    history.advance(0.5);
    history.advance(0.1);
    history.poses(&c, &s, &mut poses);
    let mut views = [None; 2];
    history.cameras(&c, &s, &mut views);
    for (i, (id, player)) in [
        (SkinActor::Player, &w.player),
        (SkinActor::Partner, &w.partner.as_ref().unwrap().player),
    ]
    .into_iter()
    .enumerate()
    {
        let pose = poses.model(id).unwrap();
        let old = &history.models[&id].1;
        let new = &player.model;
        let hand = player.weapons.primary.bone;
        let a = old.bone_position(hand);
        let b = new.bone_position(hand);
        assert_ne!(a, b);
        let mid = a.lerp(b, 0.5);
        assert!(mid.abs_diff_eq(pose.bone_position(hand), 0.002));
        assert!(mid.abs_diff_eq(
            player.weapons.primary.matrix_for(pose).w_axis.truncate(),
            0.002
        ));
        let (prev, _) = history.views[i].unwrap();
        let (current, _) = camera(w, i).unwrap();
        assert_eq!(views[i].unwrap().0.eye, prev.eye.lerp(current.eye, 0.5));
    }
    assert!(before == state()?);
    s.retro = true;
    history.poses(&c, &s, &mut poses);
    assert!(poses.models.is_empty());
    s.retro = false;
    let w = c.world_mut().unwrap();
    w.player.model.position.x += 1000.;
    history.poses(&c, &s, &mut poses);
    assert!(poses.model(SkinActor::Player).is_none());
    assert!(poses.model(SkinActor::Partner).is_some());
    c.world_mut().unwrap().mission.game.paused = true;
    history.poses(&c, &s, &mut poses);
    assert!(poses.models.is_empty());
    c.world_mut().unwrap().mission.game.paused = false;
    c.generation += 1;
    history.poses(&c, &s, &mut poses);
    assert!(poses.models.is_empty());
    Ok(())
}
