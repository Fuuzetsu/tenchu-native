//! Resolve the same actor, pose and mounted parts for both the eye and the light.
use super::{Model, Player, SkinActor, Track, Weapons, World};
use crate::window::kurenai::interpolation::Poses;
use glam::{Mat4, Vec3};
use std::borrow::Cow;
use tenchu_kurenai::combat::weapon::Mount;

pub(super) struct Character<'a> {
    pub skin: Option<&'a tenchu_assets::kurenai::skin::Skin>,
    pub model: &'a Model,
    pub stage_position: Option<Vec3>,
    pub drawn: Option<bool>,
    pub owner: Option<usize>,
    pub track: Option<&'a Track>,
    weapons: Option<&'a Weapons>,
    interpolated: bool,
}

impl<'a> Character<'a> {
    pub fn request(world: &'a World, poses: &'a Poses, actor: SkinActor) -> Self {
        let pose = poses.model(actor);
        let player = |p: &'a Player, track: Option<&'a Track>, archive: u16| {
            let drawn = world.mission.weapon_override(p).filter(|_| track.is_none());
            Self {
                skin: poses
                    .replacement(actor)
                    .or_else(|| world.display.skins.get(&archive)),
                model: pose.unwrap_or(&p.model),
                stage_position: Some(p.actor.stage_position),
                drawn,
                owner: track.is_none().then_some(p.actor.id),
                track,
                weapons: (drawn != Some(false)).then_some(&p.weapons),
                interpolated: poses.interpolated(actor),
            }
        };
        let unit =
            |p: &'a Player, track| player(p, track, world.display.archive(p.actor.model_resource));
        match actor {
            SkinActor::Player => unit(
                &world.player,
                world
                    .story
                    .as_ref()
                    .map(|s| &s.cast.player)
                    .filter(|t| t.active),
            ),
            SkinActor::Partner => {
                let p = world.partner.as_deref().unwrap();
                player(&p.player, None, p.archive())
            }
            SkinActor::Enemy(slot) => unit(&world.roster.get(slot).unwrap().unit, None),
            SkinActor::Semimaru => unit(&world.roster.semimaru.as_deref().unwrap().unit, None),
            SkinActor::Member(index) => {
                let member = &world.story.as_ref().unwrap().cast.members[index];
                Self {
                    skin: world.display.skins.get(&member.archive),
                    model: &member.model,
                    stage_position: None,
                    drawn: None,
                    owner: None,
                    track: Some(&member.track),
                    weapons: member.weapons.as_ref(),
                    interpolated: false,
                }
            }
            SkinActor::Spy | SkinActor::Animal(_) => {
                let (id, model) = if let SkinActor::Animal(index) = actor {
                    world.animals.model(index).unwrap()
                } else {
                    (
                        tenchu_kurenai::objects::Spy::RESOURCE,
                        &world.objects.spy.as_deref().unwrap().model,
                    )
                };
                Self {
                    skin: world.display.skins.get(&id),
                    model: pose.unwrap_or(model),
                    stage_position: None,
                    drawn: None,
                    owner: None,
                    track: None,
                    weapons: None,
                    interpolated: pose.is_some(),
                }
            }
        }
    }

    pub fn knuckles(&self, cutscene_status: u32) -> Option<[Mat4; 2]> {
        if self.model.skipped_request {
            return None;
        }
        self.weapons?.knuckles(self.model, cutscene_status)
    }

    pub fn mounts(&self) -> impl Iterator<Item = (&'a Mount, Mat4)> + '_ {
        self.weapons
            .into_iter()
            .flat_map(|w| w.secondary.iter().chain(std::iter::once(&w.primary)))
            .filter(|mount| mount.visible || self.drawn == Some(true))
            .map(|mount| {
                let matrix = if self.interpolated {
                    mount.matrix_for(self.model)
                } else {
                    mount.matrix
                };
                (mount, matrix)
            })
    }
}

// Part 7 is the stowed weapon mesh. Do not change the sequence's
// own draw flags, which a later item or cutscene can restore.
pub(super) fn with_sheath(model: &Model, drawn: Option<bool>) -> Cow<'_, Model> {
    let mut pose = Cow::Borrowed(model);
    if drawn == Some(model.parts & 0x80 != 0) {
        pose.to_mut().parts ^= 0x80;
    }
    pose
}
