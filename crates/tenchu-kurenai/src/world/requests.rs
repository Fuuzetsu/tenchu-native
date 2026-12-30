//! Model submission follows the actor tasks. The saved camera matrices
//! precede those tasks. LOD and animation see the eye at model-list time.
use super::{
    World,
    display::Ambient,
    lights::{PARTNER_FIRST, PARTNER_LAST},
};
use crate::{motion::Model, projection::Projection, skin};
use tenchu_assets::kurenai::{scenery::Light, skin::Skin};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SkinActor {
    Player,
    Partner,
    Semimaru,
    Spy,
    Member(usize),
    Enemy(usize),
    Animal(usize),
}

pub(super) struct Views {
    pub(super) scene: bool,
    main: Projection,
    second: Option<Projection>,
}

impl World {
    pub fn light_slot(&self, slot: u8) -> Option<Light> {
        match slot {
            0 | 2 => Some(Light::FALLBACK),
            1 | 3 => Some(self.display.environment.material(slot == 3).light),
            8..=109 => self.display.lights.get(usize::from(slot - 8)).copied(),
            111..=127 if !self.mission.game.paused => self
                .mission
                .particles
                .lights
                .get(usize::from(slot - 111))
                .copied(),
            PARTNER_FIRST..=PARTNER_LAST => self
                .partner
                .as_ref()
                .filter(|p| p.separate_view(&self.mission))?
                .room_lights()
                .unwrap_or(&self.display.lights)
                .get(usize::from(slot - PARTNER_FIRST))
                .copied(),
            _ => None,
        }
    }

    pub(super) fn request_views(&self) -> Views {
        // A display-only shake cannot change visibility or advance a model.
        let (view, center, roll) = self.primary_camera();
        let focal = self
            .story
            .as_ref()
            .and_then(|s| s.projection())
            .map_or_else(|| self.camera.focal(), |p| p.focal_length);
        let depth = self.display.fog.current.depth;
        Views {
            scene: self.mission.game.cutscene_status & 1 != 0,
            main: Projection::camera_depth(view, focal, center, roll, depth),
            second: self
                .partner
                .as_deref()
                .filter(|p| p.separate_view(&self.mission))
                .map(|p| {
                    Projection::camera_depth(
                        p.camera.view(),
                        p.camera.focal(),
                        p.quake.center,
                        p.quake.roll,
                        p.fog.current.depth,
                    )
                }),
        }
    }

    /// modelListAdd inserts before strictly greater keys. Ties keep task
    /// order, even after an enemy slot has been vacated and reused.
    pub fn skin_order(&self) -> impl Iterator<Item = SkinActor> + use<> {
        let mut queue = self.skin_requests();
        queue.sort_by_key(|&(key, _)| key);
        queue.into_iter().map(|(_, actor)| actor)
    }

    /// Task order before inserting rigid models, including attached weapons.
    pub fn skin_requests(&self) -> Vec<((u8, u16), SkinActor)> {
        let mut queue = Vec::new();
        let scene = self.mission.game.cutscene_status & 1 != 0;
        self.visit_skins(|owner, resource, model| {
            let camouflaged = model.render_flags & 0x20000 != 0
                && !scene
                && matches!(
                    owner,
                    SkinActor::Player
                        | SkinActor::Partner
                        | SkinActor::Enemy(_)
                        | SkinActor::Semimaru
                );
            let group = if camouflaged {
                7
            } else if model.render_flags & 0x40000 != 0 {
                5
            } else {
                4
            };
            let Some(&priority) = self.display.skin_order.get(usize::from(resource)) else {
                return;
            };
            queue.push(((group, priority), owner));
        });
        queue
    }

    pub fn visit_skins(&self, mut add: impl FnMut(SkinActor, u16, &Model)) {
        let scene = self.mission.game.cutscene_status & 1 != 0;
        // enemy_main and semimaru_main return before the skin and shadow
        // requests when enemyIsActive unlinks the body. The last pose can
        // still serve an attached item or a grab after the ten-field hold.
        let active = |e: &crate::enemy::Enemy| {
            !e.state.sleep && e.state.retire_step.is_none() && e.unit.actor.flags & 0x4000 == 0
        };
        // Created from player_init at the same priority as its owner.
        if !scene
            && let Some(e) = self.roster.semimaru.as_deref()
            && active(e)
        {
            add(
                SkinActor::Semimaru,
                e.unit.actor.model_resource,
                &e.unit.model,
            );
        }
        add(
            SkinActor::Player,
            self.player.actor.model_resource,
            &self.player.model,
        );
        if !scene {
            if let Some(p) = self.partner.as_deref().filter(|p| p.visible) {
                add(
                    SkinActor::Partner,
                    p.player.actor.model_resource,
                    &p.player.model,
                );
            }
        } else if let Some(story) = &self.story {
            for (i, member) in story
                .cast
                .members
                .iter()
                .enumerate()
                .rev()
                .filter(|(_, a)| a.track.active)
            {
                add(SkinActor::Member(i), member.resource, &member.model);
            }
        }
        if let Some(spy) = self.objects.spy.as_deref().filter(|s| s.visible) {
            add(SkinActor::Spy, crate::objects::Spy::RESOURCE, &spy.model);
        }
        if !scene {
            for slot in self.roster.display_slots() {
                if let Some(e) = self.roster.get(slot)
                    && active(e)
                {
                    add(
                        SkinActor::Enemy(slot),
                        e.unit.actor.model_resource,
                        &e.unit.model,
                    );
                }
            }
        }
        for (i, (slot, model)) in self.animals.requests() {
            add(SkinActor::Animal(i), slot, model);
        }
    }

    /// The first three qualifying shadows use task insertion order.
    /// Animals call modelDataDispRequestSkin without shadowDispRequest.
    pub fn draw_shadows(
        &self,
        view: Projection,
        emit: impl FnMut(skin::shadow::Operation, [glam::Vec3; 3]),
    ) {
        self.draw_shadows_with(view, Some(0), |_| (None, None), emit);
    }

    pub fn draw_shadows_with<'a>(
        &self,
        view: Projection,
        viewer: Option<usize>,
        pose: impl Fn(SkinActor) -> (Option<&'a Model>, Option<&'a Skin>),
        mut emit: impl FnMut(skin::shadow::Operation, [glam::Vec3; 3]),
    ) {
        if self.mission.game.fade.models_hidden() {
            return;
        }
        let mut requests = skin::shadow::Requests::default();
        let scene = self.mission.game.cutscene_status & 1 != 0;
        self.visit_skins(|owner, resource, model| {
            if viewer.is_some_and(|i| !self.skin_in_room(owner, i)) {
                return;
            }
            let (posed, replacement) = pose(owner);
            let model = posed.unwrap_or(model);
            let archive = match owner {
                SkinActor::Animal(_) => return,
                SkinActor::Member(index) => {
                    let member = &self.story.as_ref().unwrap().cast.members[index];
                    if !member.track.visible {
                        return;
                    }
                    member.archive
                }
                SkinActor::Player => {
                    if scene && !self.story.as_ref().is_some_and(|s| s.cast.player.visible) {
                        return;
                    }
                    self.display.archive(resource)
                }
                SkinActor::Partner => self.partner.as_deref().unwrap().archive(),
                SkinActor::Enemy(_) | SkinActor::Semimaru => self.display.archive(resource),
                SkinActor::Spy => resource,
            };
            if let Some(skin) = replacement.or_else(|| self.display.skins.get(&archive))
                && skin::visible(skin, model, view.eye, scene)
            {
                requests.draw(skin, model, view, scene, &mut emit);
            }
        });
    }

    pub(super) fn advance_skins(&mut self, views: Views, timer: &mut impl FnMut() -> u16) {
        self.finish_loop_models(&views.main, views.second.as_ref());
        let requests = self.skin_order();
        let main = self.projection();
        let second = self
            .partner
            .as_deref()
            .and_then(|p| p.projection(&self.mission));
        let (mut partner, lamps, holds) = match self.partner.as_deref_mut() {
            Some(p) => (
                Some((p.archive(), &mut p.player)),
                p.lamps.as_deref().filter(|_| second.is_some()),
                second.map(|_| &p.holds),
            ),
            None => (None, None, None),
        };
        let m = &mut self.mission;
        let scene = m.game.cutscene_status & 1 != 0;
        let display = &self.display;
        let paused = m.game.paused;
        let hidden = m.game.fade.models_hidden();
        for owner in requests {
            let (archive, model, ambient) = match owner {
                SkinActor::Player => {
                    let ambient = if scene {
                        let Some(s) = self.story.as_ref().filter(|s| s.cast.player.visible) else {
                            continue;
                        };
                        Ambient::Scene(
                            s.director
                                .playback
                                .screen
                                .material(&s.cast.player, &display.environment)
                                .ambient,
                        )
                    } else {
                        Ambient::Actor(&self.player.actor)
                    };
                    (
                        display.archive(self.player.actor.model_resource),
                        &mut self.player.model,
                        ambient,
                    )
                }
                SkinActor::Partner => {
                    let (archive, p) = partner.as_mut().unwrap();
                    (*archive, &mut p.model, Ambient::Actor(&p.actor))
                }
                SkinActor::Enemy(_) | SkinActor::Semimaru => {
                    let e = if let SkinActor::Enemy(slot) = owner {
                        self.roster.get_mut(slot)
                    } else {
                        self.roster.semimaru.as_deref_mut()
                    }
                    .unwrap();
                    (
                        display.archive(e.unit.actor.model_resource),
                        &mut e.unit.model,
                        Ambient::Actor(&e.unit.actor),
                    )
                }
                SkinActor::Member(index) => {
                    let s = self.story.as_mut().unwrap();
                    let actor = &mut s.cast.members[index];
                    if !actor.track.visible {
                        continue;
                    }
                    let ambient = s
                        .director
                        .playback
                        .screen
                        .material(&actor.track, &display.environment)
                        .ambient;
                    (actor.archive, &mut actor.model, Ambient::Scene(ambient))
                }
                SkinActor::Spy => {
                    let spy = self.objects.spy.as_deref_mut().unwrap();
                    (
                        crate::objects::Spy::RESOURCE,
                        &mut spy.model,
                        Ambient::Unshaded,
                    )
                }
                SkinActor::Animal(index) => {
                    let (slot, model) = self.animals.model_mut(index).unwrap();
                    (slot, model, Ambient::Unshaded)
                }
            };
            let Some(skin) = display.skins.get(&archive) else {
                continue;
            };
            let member = matches!(ambient, Ambient::Scene(_));
            let requested = !model.skipped_request;
            let viewers = holds.map_or([true; 2], |h| h.cameras(owner));
            let selected = if paused || hidden {
                None
            } else {
                // One actor can be on screen for both heroes. Its display
                // distance gates the next field's foot effects. Submit once
                // using the closer visible camera for a shared fighter.
                let prefer_second = match owner {
                    SkinActor::Partner => true,
                    SkinActor::Enemy(_) | SkinActor::Semimaru => second.is_some_and(|other| {
                        skin::draw_distance(model, other.eye, other.focal_length)
                            < skin::draw_distance(model, main.eye, main.focal_length)
                    }),
                    _ => false,
                };
                views.request(skin, model, scene, member, prefer_second, viewers)
            };
            // weaponTask copies the prior pair before shadowListDiaplay
            // replaces it. Paused weapons only refresh their first slot.
            if paused || m.game.player_pauses != 0 {
                model.weapon_lights[0] = model.nearest_lights[0];
            } else {
                model.weapon_lights = model.nearest_lights;
            }
            let conditional =
                member || owner == SkinActor::Spy || paused && matches!(owner, SkinActor::Enemy(_));
            let accepted =
                selected.is_some() || paused && !hidden && model.render_flags & 0x100 != 0;
            if requested && (!conditional || accepted) && !matches!(owner, SkinActor::Animal(_)) {
                let effects = if paused {
                    &[][..]
                } else {
                    m.particles.lights.as_slice()
                };
                let point = model.position.into();
                // Use the camera that requested this shared actor. A paused
                // request has no visibility pass, so retain the prior bank.
                let remote = match owner {
                    SkinActor::Partner => true,
                    SkinActor::Player | SkinActor::Member(_) => false,
                    _ if !viewers[0] => true,
                    _ if !viewers[1] => false,
                    _ => selected.unwrap_or_else(|| {
                        model
                            .nearest_lights
                            .iter()
                            .any(|id| (PARTNER_FIRST..=PARTNER_LAST).contains(id))
                    }),
                };
                model.nearest_lights = if let Some(bank) = lamps.filter(|_| remote) {
                    bank.slots(point, effects)
                } else {
                    Light::model_slots(point, &display.lights, effects)
                };
            }
            if let Some(other) = selected {
                let projection = if other { second.unwrap_or(main) } else { main };
                display.advance(skin, model, projection, ambient, m, timer);
            }
        }
    }
}

impl Views {
    /// Both gameplay cameras are eligible. A shared model consumes animation
    /// RNG once even when it appears in both views. A free camera never enters
    /// this simulation path.
    fn request(
        &self,
        skin: &Skin,
        model: &mut Model,
        scene: bool,
        member: bool,
        prefer_second: bool,
        viewers: [bool; 2],
    ) -> Option<bool> {
        if model.skipped_request {
            return None;
        }
        let mut in_range = false;
        let mut nearest = f32::INFINITY;
        let mut selected = None;
        let mut flags = 0;
        for other in [prefer_second, !prefer_second] {
            if !viewers[usize::from(other)] {
                continue;
            }
            let view = if other {
                let Some(p) = &self.second else {
                    continue;
                };
                p
            } else {
                &self.main
            };
            let distance = view.eye.distance_squared(model.position);
            // Even a clipped request updates the pre-draw distance.
            nearest = nearest.min(distance);
            model.camera_distance_squared = nearest;
            if !skin::in_range(skin, distance, scene) {
                continue;
            }
            in_range = true;
            if model.render_flags & 0x3000 != 0 {
                model.skipped_request = model.render_flags & 0x1000 != 0;
                model.render_flags &= !0x1000;
                return None;
            }
            // Cutscene group 0x802 bypasses modelViewClipCheck.
            flags = if member {
                0x100
            } else {
                skin::clip_flags(view, model.world_bounds)
            };
            if flags != 0 {
                selected = Some(other);
                break;
            }
        }
        if in_range {
            if !member {
                model.render_flags &= !0x4100;
            }
            model.render_flags |= flags;
        }
        selected
    }
}
