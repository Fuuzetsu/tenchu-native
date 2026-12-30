//! Save only mutable tasks. A matching World::load provides stage files,
//! motions, placement tables, costumes and the story's scene program.
use super::*;
use crate::{
    coop::{PartnerSnapshot, RoomHolds},
    results::RoundSnapshot,
    tutorial::TutorialSnapshot,
};
use display::DisplaySnapshot;
use std::mem::swap;
use tenchu_assets::{checkpoint::Capture, kurenai::collision::Group};

#[derive(serde::Serialize, serde::Deserialize, PartialEq, Eq)]
struct Identity {
    episode: u8,
    mode: GameMode,
    difficulty: i16,
    pattern: u8,
    hero: Hero,
    costumes: [u8; 2],
    archive: u16,
    partner: Option<u16>,
}

// The first two postcard variants keep the original Option<Rack> layout.
// Append variants so existing optional state retains its indices.
#[derive(serde::Serialize, serde::Deserialize)]
enum Equipment<R> {
    Empty,
    Stock(R),
    Manual(Option<R>, [crate::practice::Stance; 2]),
    Technique {
        rack: Option<R>,
        stances: [crate::practice::Stance; 2],
        remaining: [u8; 2],
    },
    Flashes {
        rack: Option<R>,
        stances: [crate::practice::Stance; 2],
        remaining: [u8; 2],
        viewers: Vec<Option<usize>>,
    },
    Supplies {
        rack: Option<R>,
        stances: [crate::practice::Stance; 2],
        remaining: [u8; 2],
        viewers: Vec<Option<usize>>,
        items: Vec<usize>,
        bags: Vec<(usize, crate::items::Transfers)>,
    },
}

// Preserve the None/Some tags of earlier snapshots. A camera whose
// margins have never diverged from the stage default needs no payload.
#[derive(serde::Serialize, serde::Deserialize)]
enum StoryState<S> {
    Empty,
    Stage(S),
    Camera(S, [f32; 2]),
}

fn read_story<'de, D: serde::Deserializer<'de>>(
    decoder: D,
) -> std::result::Result<Option<Story>, D::Error> {
    use serde::Deserialize;
    Ok(match StoryState::<Story>::deserialize(decoder)? {
        StoryState::Empty => None,
        StoryState::Stage(s) => Some(s),
        StoryState::Camera(mut s, margins) => {
            if !margins.into_iter().all(f32::is_finite) {
                return Err(serde::de::Error::custom("Invalid Kurenai camera margins"));
            }
            s.inactive_margins = Some(margins);
            Some(s)
        }
    })
}

// The first two tags keep Option<Partner> byte-for-byte. Separate adds
// the second lamp bank. Only divergent actor holds need the fourth tag.
#[derive(serde::Serialize, serde::Deserialize)]
enum PartnerState<P, L, H> {
    Solo,
    Shared(P),
    Separate(P, L),
    Rooms(P, Option<L>, H),
}

fn read_partner<'de, D: serde::Deserializer<'de>>(
    decoder: D,
) -> std::result::Result<Option<Box<PartnerSnapshot>>, D::Error> {
    use serde::Deserialize;
    let state =
        PartnerState::<Box<PartnerSnapshot>, Box<RoomLights>, RoomHolds>::deserialize(decoder)?;
    let (mut p, lights) = match state {
        PartnerState::Solo => return Ok(None),
        PartnerState::Shared(p) => return Ok(Some(p)),
        PartnerState::Separate(p, lights) => (p, Some(lights)),
        PartnerState::Rooms(mut p, lights, holds) => {
            p.holds = holds;
            (p, lights)
        }
    };
    if lights.as_ref().is_some_and(|l| !l.valid()) {
        return Err(serde::de::Error::custom(
            "Invalid Kurenai partner lamp search",
        ));
    }
    p.lamps = lights;
    Ok(Some(p))
}

#[derive(serde::Deserialize)]
pub struct WorldSnapshot {
    key: Identity,
    disabled: Vec<bool>,
    doors: Vec<bool>,
    display: DisplaySnapshot,
    objects: crate::objects::Objects,
    animals: crate::animal::Animals,
    streaming: Streaming,
    #[serde(deserialize_with = "read_story")]
    story: Option<Story>,
    camera: Camera,
    sound_view: Option<(glam::Vec3, glam::Mat4)>,
    mission: Box<Mission>,
    player: Box<Player>,
    #[serde(deserialize_with = "read_partner")]
    partner: Option<Box<PartnerSnapshot>>,
    roster: Roster,
    show_hud: bool,
    score_display: Option<(i16, i32)>,
    tutorial: Option<Box<TutorialSnapshot>>,
    round: Option<Box<RoundSnapshot>>,
    phase: Phase,
    equipment: Equipment<Rack>,
}

fn door(group: &Group) -> bool {
    group.flags & 0x40 != 0 && group.object == 0
}

impl WorldSnapshot {
    pub fn has_partner(&self) -> bool {
        self.partner.is_some()
    }

    fn restore_supplies(&mut self) -> Result<()> {
        let Equipment::Supplies { items, bags, .. } = &self.equipment else {
            return Ok(());
        };
        for &id in items {
            self.mission
                .items
                .item_mut(id)
                .ok_or("Missing Kurenai practice item")?
                .temporary = true;
        }
        for &(id, state) in bags {
            let actor = match id {
                0 => Some(&mut self.player.actor),
                crate::coop::PARTNER => self.partner.as_mut().map(|p| &mut p.player.actor),
                _ => self.roster.by_id_mut(id).map(|e| &mut e.unit.actor),
            }
            .ok_or("Missing Kurenai practice supply recipient")?;
            actor.inventory.restore_transfers(state)?;
        }
        Ok(())
    }

    /// Existing in-memory resources can be reused across time, even
    /// across task creation and partially installed background loads.
    pub fn compatible(&self, world: &World) -> bool {
        let groups = &world.stage.groups;
        let mut identity = world.identity();
        // Older co-op checkpoints keyed P2 to the disguise model. Check the
        // saved costume before accepting that temporary resource as the key.
        if let (Some(saved), Some(live)) = (&self.partner, &world.partner)
            && saved.player.actor.status & 0x20 != 0
            && self.key.partner == Some(saved.player.actor.model_resource)
            && live
                .data
                .rigs
                .contains_key(&saved.player.actor.model_resource)
            && saved.selection.current_costume == live.selection.current_costume
        {
            identity.partner = self.key.partner;
        }
        let has_rack = match &self.equipment {
            Equipment::Empty => false,
            Equipment::Stock(_) => true,
            Equipment::Manual(rack, _) => rack.is_some(),
            Equipment::Technique {
                rack, remaining, ..
            } => {
                if !self.has_partner() || !self.mission.game.fade.valid_technique(*remaining) {
                    return false;
                }
                rack.is_some()
            }
            Equipment::Flashes {
                rack,
                remaining,
                viewers,
                ..
            } => {
                if !self.has_partner()
                    || !self.mission.game.clash_flash.valid_viewers(viewers)
                    || *remaining != [0; 2] && !self.mission.game.fade.valid_technique(*remaining)
                {
                    return false;
                }
                rack.is_some()
            }
            Equipment::Supplies {
                rack,
                remaining,
                viewers,
                ..
            } => {
                if !viewers.is_empty()
                    && (!self.has_partner()
                        || !self.mission.game.clash_flash.valid_viewers(viewers))
                    || *remaining != [0; 2]
                        && (!self.has_partner()
                            || !self.mission.game.fade.valid_technique(*remaining))
                {
                    return false;
                }
                rack.is_some()
            }
        };
        self.key == identity
            && self.mission.episode == i16::from(self.key.episode)
            && self.mission.difficulty == self.key.difficulty
            && self.mission.mode == self.key.mode
            && self.mission.costumes == self.key.costumes
            // Older running checkpoints dropped the rack after placing items.
            && (self.phase == Phase::Running || has_rack)
            && self.disabled.len() == groups.len()
            && self.doors.len()
                == groups
                    .iter()
                    .filter(|g| door(g))
                    .map(|g| g.faces.len())
                    .sum::<usize>()
            && self.objects.compatible(&world.objects)
            && self.animals.compatible(&world.animals)
            && self
                .mission
                .particles
                .stage
                .compatible(&world.mission.particles.stage, &world.data.effects)
            && self.streaming.compatible(&world.streaming)
            && self.roster.compatible(&world.roster)
            && self.player.actor.wound.valid()
            && self.partner.as_ref().is_none_or(|p| {
                p.player.actor.wound.valid() && p.holds.valid(self.roster.slot_count())
            })
            && self.partner.is_some() == world.partner.is_some()
            && self.round.is_some() == world.round.is_some()
            && self.tutorial.is_some() == world.tutorial.is_some()
            && self.tutorial.as_ref().is_none_or(|s| s.lesson < 8)
            && match (&self.story, &world.story) {
                (None, None) => true,
                (Some(s), Some(w)) => {
                    s.director.scene < w.director.program.scenes.len()
                        && s.cast.members.iter().map(|a| (a.resource, a.archive)).eq(w
                            .cast
                            .members
                            .iter()
                            .map(|a| (a.resource, a.archive)))
                }
                _ => false,
            }
    }
}

impl World {
    fn identity(&self) -> Identity {
        Identity {
            episode: self.stage.episode,
            mode: self.mission.mode,
            difficulty: self.mission.difficulty,
            pattern: self.pattern,
            hero: self.data.definition.hero,
            costumes: self.mission.costumes,
            archive: self.display.player_archive,
            partner: self.partner.as_ref().map(|p| p.data.player_archive),
        }
    }

    pub fn capture(&self, out: &mut impl Capture<Error = String>) -> Result<()> {
        let groups = &self.stage.groups;
        let disabled: Vec<_> = groups.iter().map(|g| g.flags & 0x10 != 0).collect();
        let doors: Vec<_> = groups
            .iter()
            .filter(|g| door(g))
            .flat_map(|g| g.faces.iter().map(|f| f.flags & 0x1000000 != 0))
            .collect();
        out.value(&self.identity())?;
        out.value(&disabled)?;
        out.value(&doors)?;
        out.value(&self.display)?;
        out.value(&self.objects)?;
        out.value(&self.animals)?;
        out.value(&self.streaming)?;
        let story = match &self.story {
            None => StoryState::Empty,
            Some(s) => match s.inactive_margins {
                Some(margins) => StoryState::Camera(s, margins),
                None => StoryState::Stage(s),
            },
        };
        out.value(&story)?;
        out.value(&self.camera)?;
        out.value(&self.sound_view)?;
        out.value(&self.mission)?;
        out.value(&self.player)?;
        let holds = &self.mission.combat.rooms;
        let partner = match &self.partner {
            None => PartnerState::Solo,
            Some(p) if !holds.shared() => PartnerState::Rooms(p, p.lamps.as_ref(), holds),
            Some(p) => match &p.lamps {
                Some(lights) => PartnerState::Separate(p, lights),
                None => PartnerState::Shared(p),
            },
        };
        out.value(&partner)?;
        out.value(&self.roster)?;
        out.value(&self.show_hud)?;
        out.value(&self.score_display)?;
        out.value(&self.tutorial)?;
        out.value(&self.round)?;
        out.value(&self.phase)?;
        let remaining = self.mission.game.fade.technique;
        let viewers = self.mission.game.clash_flash.viewers();
        let items: Vec<_> = self
            .mission
            .items
            .items
            .iter()
            .filter_map(|item| item.temporary.then_some(item.id))
            .collect();
        let enemies = (0..self.roster.slot_count())
            .filter_map(|slot| self.roster.get(slot))
            .chain(self.roster.semimaru.as_deref());
        let bags: Vec<_> = std::iter::once(&self.player.actor)
            .chain(self.partner.as_ref().map(|p| &p.player.actor))
            .chain(enemies.map(|e| &e.unit.actor))
            .filter_map(|c| c.inventory.transfers().map(|t| (c.id, t)))
            .collect();
        let equipment = if !items.is_empty() || !bags.is_empty() {
            Equipment::Supplies {
                rack: self.rack.as_ref(),
                stances: self.mission.stances,
                remaining,
                viewers: viewers.unwrap_or_default(),
                items,
                bags,
            }
        } else if let Some(viewers) = viewers {
            Equipment::Flashes {
                rack: self.rack.as_ref(),
                stances: self.mission.stances,
                remaining,
                viewers,
            }
        } else if remaining != [0; 2] {
            Equipment::Technique {
                rack: self.rack.as_ref(),
                stances: self.mission.stances,
                remaining,
            }
        } else if self.mission.stances == [crate::practice::Stance::default(); 2] {
            self.rack
                .as_ref()
                .map_or(Equipment::Empty, Equipment::Stock)
        } else {
            Equipment::Manual(self.rack.as_ref(), self.mission.stances)
        };
        out.value(&equipment)
    }

    pub fn restore(&mut self, mut state: WorldSnapshot) -> Result<()> {
        if !state.compatible(self) {
            return Err("Incompatible Kurenai world checkpoint".into());
        }
        state.restore_supplies()?;
        state.mission.items.resume_placements(&self.item_map)?;
        let mut doors = state.doors.into_iter();
        for (g, disabled) in self.stage.groups.iter_mut().zip(state.disabled) {
            g.flags = (g.flags & !0x10) | (u8::from(disabled) << 4);
            if door(g) {
                for face in &mut g.faces {
                    face.flags =
                        (face.flags & !0x1000000) | (u32::from(doors.next().unwrap()) << 24);
                }
            }
        }
        swap(&mut state.roster.layout, &mut self.roster.layout);
        swap(
            &mut state.roster.challenge_life,
            &mut self.roster.challenge_life,
        );
        swap(&mut state.streaming.plan, &mut self.streaming.plan);
        swap(&mut state.streaming.layout, &mut self.streaming.layout);
        if let (Some(s), Some(w)) = (&mut state.story, &mut self.story) {
            swap(&mut s.director.program, &mut w.director.program);
        }
        if let (Some(active), Some(mut snapshot)) = (&mut self.partner, state.partner) {
            state.mission.combat.rooms = std::mem::take(&mut snapshot.holds);
            active.restore(*snapshot);
        }
        if let (Some(active), Some(snapshot)) = (&mut self.tutorial, state.tutorial) {
            active.restore(*snapshot);
        }
        if let (Some(active), Some(snapshot)) = (&mut self.round, state.round) {
            active.restore(*snapshot);
        }
        state.objects.reuse(&mut self.objects);
        self.objects = state.objects;
        self.animals.restore(state.animals);
        self.display.restore(state.display);
        if let Some(lamps) = self.partner.as_mut().and_then(|p| p.lamps.as_mut()) {
            lamps.restore(&self.display);
        }
        self.story = state.story;
        self.streaming = state.streaming;
        self.camera = state.camera;
        self.sound_view = state.sound_view;
        self.player = *state.player;
        self.mission = *state.mission;
        self.roster = state.roster;
        self.show_hud = state.show_hud;
        self.score_display = state.score_display;
        self.phase = state.phase;
        self.rack = match state.equipment {
            Equipment::Empty => None,
            Equipment::Stock(rack) => Some(rack),
            Equipment::Manual(rack, stances) => {
                self.mission.stances = stances;
                rack
            }
            Equipment::Technique {
                rack,
                stances,
                remaining,
            } => {
                self.mission.stances = stances;
                self.mission.game.fade.technique = remaining;
                rack
            }
            Equipment::Flashes {
                rack,
                stances,
                remaining,
                viewers,
            }
            | Equipment::Supplies {
                rack,
                stances,
                remaining,
                viewers,
                ..
            } => {
                self.mission.stances = stances;
                self.mission.game.fade.technique = remaining;
                self.mission.game.clash_flash.restore_viewers(viewers);
                rack
            }
        };
        // Older checkpoints dropped the pose as soon as a fall unlinked
        // the hit entry. Its partner can run first on the resumed field.
        let mut repair = |unit: &Player, data: &Resources| {
            let c = &unit.actor;
            if c.pitfall && !self.mission.combat.poses.contains_key(&c.id) {
                unit.store_pose(data, &mut self.mission);
            }
        };
        repair(&self.player, &self.data);
        if let Some(p) = &self.partner {
            repair(&p.player, &p.data);
        }
        for unit in self.roster.actors_mut() {
            repair(unit, &self.data);
        }
        Ok(())
    }
}
