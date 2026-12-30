//! Optional local co-op. SLPS-25384 runs one player task. Reuse that task
//! for each hero, selecting the owner's local state before each callback.
//! The collision list, enemy roster, items, story, clock and RNG are shared.
mod rooms;
use crate::{
    Assets, Stage,
    camera::{Camera, Quake},
    character::Character,
    collision::{Query, Search},
    enemy::{Enemy, Roster},
    ground::Ground,
    hud::Hud,
    input::Port,
    items::{Item, Selection},
    math::sin_cos,
    mission::{Health, Mission},
    player::{Control, LockGauge, Player, Resources, Stealth, Warp, unlocked_abilities},
    projection::Projection,
    scenery::FogState,
    streaming::Streaming,
    world::{Phase, RoomLights, World},
};
use glam::Vec3;
pub(crate) use rooms::RoomHolds;
use std::{collections::btree_map::Entry, mem::swap};
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{Start, ui::Quad},
};

pub const PARTNER: usize = 1;

#[derive(serde::Serialize)]
pub struct Partner {
    pub player: Player,
    #[serde(skip)]
    pub data: Resources,
    pub camera: Camera,
    pub quake: Quake,
    pub fog: FogState,
    pub hud: Hud,
    pub player_life: Health,
    pub(crate) enemy_distance: f32,
    pub stealth: Stealth,
    pub lock_gauge: LockGauge,
    pub selection: Selection,
    pub visible: bool,
    pub(crate) eye: Vec3,
    pub(crate) camera_target: Vec3,
    pub(crate) camera_flags: u32,
    primary_pressed: u16,
    stealth_effects: u32,
    shuriken_facing_y: f32,
    #[serde(skip)]
    pub(crate) lamps: Option<Box<RoomLights>>,
    #[serde(skip)]
    pub(crate) holds: RoomHolds,
}

#[derive(serde::Deserialize)]
pub(crate) struct PartnerSnapshot {
    pub(crate) player: Player,
    camera: Camera,
    quake: Quake,
    fog: FogState,
    hud: crate::hud::HudSnapshot,
    player_life: Health,
    enemy_distance: f32,
    stealth: Stealth,
    lock_gauge: LockGauge,
    pub(crate) selection: Selection,
    visible: bool,
    eye: Vec3,
    camera_target: Vec3,
    camera_flags: u32,
    primary_pressed: u16,
    stealth_effects: u32,
    shuriken_facing_y: f32,
    #[serde(skip)]
    pub(crate) lamps: Option<Box<RoomLights>>,
    #[serde(skip)]
    pub(crate) holds: RoomHolds,
}

impl Partner {
    pub fn separate_view(&self, mission: &Mission) -> bool {
        self.visible && mission.game.cutscene_status & 1 == 0 && !mission.in_cutscene
    }

    pub(crate) fn restore(&mut self, state: PartnerSnapshot) {
        self.player = state.player;
        self.camera = state.camera;
        self.quake = state.quake;
        self.fog = state.fog;
        self.lamps = state.lamps;
        self.holds = state.holds;
        self.hud.restore(state.hud);
        self.player_life = state.player_life;
        self.enemy_distance = state.enemy_distance;
        self.stealth = state.stealth;
        self.lock_gauge = state.lock_gauge;
        self.selection = state.selection;
        self.visible = state.visible;
        self.eye = state.eye;
        self.camera_target = state.camera_target;
        self.camera_flags = state.camera_flags;
        self.primary_pressed = state.primary_pressed;
        self.stealth_effects = state.stealth_effects;
        self.shuriken_facing_y = state.shuriken_facing_y;
    }
}

// Try the two sides of the story start, then behind the lead. A narrow
// start with no unobstructed neighbour can share the authored point.
fn alongside(stage: &Stage, lead: &Player, radius: f32, route: bool) -> (Start, u8) {
    let p = lead.actor.stage_position;
    let yaw = lead.model.angles.y;
    let (s, c) = sin_cos(yaw);
    let right = Vec3::new(c, 0., -s);
    let path = Query {
        mask: 0x840080,
        exclude: 0,
        player: true,
    };
    let floor = Query {
        mask: 0x20000,
        exclude: 0,
        player: true,
    };
    let ground = Ground::new(stage);
    let support = |point: Vec3| {
        let hits = floor.search(
            &stage.groups,
            point - Vec3::Y * 60.,
            Vec3::Y * 120.,
            Search::Line,
        );
        if let Some(hit) = hits.line {
            (
                hit.position.y,
                ((hit.surface(&stage.groups).flags >> 8) & 7) as u8,
            )
        } else {
            let h = ground.player_altitude(point).height;
            (h.y, h.attribute.unwrap_or_default() as u8 & 7)
        }
    };
    // The STG07 return from gate 92 has a wall behind and on both
    // sides. Try ahead before putting the two bodies in the same place.
    let back = Vec3::new(s, 0., c);
    for direction in [right, -right, back]
        .into_iter()
        .chain(route.then_some(-back))
    {
        let offset = direction * (lead.actor.body_radius + radius + 10.);
        let hits = path.search(
            &stage.groups,
            p - Vec3::Y * 80.,
            offset,
            Search::Nearest { radius },
        );
        if hits.line.is_some() {
            continue;
        }
        // Nearest projects along each face normal for the full length
        // of the step. In episode 13 it finds a wall behind both heroes
        // even when the partner would spawn on the clear side.
        let near = hits.near;
        let mut point = p + offset;
        let (height, material) = support(point);
        point.y = height;
        if let Some(hit) = near {
            let mut center = point - Vec3::Y * 80.;
            if hit.distance < radius
                || hit.normal(&stage.groups).dot(offset) <= 0.
                || path.ball(&stage.groups, &mut center, 0., radius).is_some()
                || ground.ball_move(center, radius, None).is_some()
            {
                continue;
            }
        }
        if (point.y - p.y).abs() <= 45. && stage.object_visible(p.into(), point.into()) {
            return (
                Start {
                    position: point.into(),
                    yaw,
                },
                material,
            );
        }
    }
    (
        Start {
            position: p.into(),
            yaw,
        },
        support(p).1,
    )
}

impl World {
    /// Copy the chosen equipment using the other protagonist's item variants.
    /// Campaign co-op passes each hero's own selection to enable_coop_with_items.
    pub fn enable_coop(&mut self, assets: &Assets<impl ReadAt>, costume: u8) -> Result<()> {
        let hero = self.data.definition.hero.other();
        let mut chosen = tenchu_assets::kurenai::items::Loadout::default();
        let shared = self
            .mission
            .selection
            .chosen
            .into_iter()
            .take_while(|s| s.item != 0);
        for (dst, stack) in chosen.iter_mut().zip(shared.filter_map(|mut s| {
            s.item = match s.item {
                0x2732 | 0x2733 => 0x2732 + hero as i16,
                code => Item::hero_variant(code, hero)?,
            };
            Some(s)
        })) {
            *dst = stack;
        }
        self.enable_coop_with_items(assets, costume, chosen)
    }

    pub(crate) fn enable_coop_with_items(
        &mut self,
        assets: &Assets<impl ReadAt>,
        costume: u8,
        chosen: tenchu_assets::kurenai::items::Loadout,
    ) -> Result<()> {
        if self.partner.is_some() || self.phase() != Phase::Player {
            return Err("Kurenai co-op needs a fresh mission".into());
        }
        let mut data = self
            .data
            .load_partner(assets, &self.roster.layout, costume)?;
        if let Some(story) = &self.story {
            data.bind_cast(assets, &story.cast)?;
        }
        let hero = data.definition.hero;
        let mut player = Player::new(
            &data,
            alongside(&self.stage, &self.player, data.definition.radius, false).0,
        )?;
        player.actor.id = PARTNER;
        player.actor.abilities = unlocked_abilities(hero, 0);
        player.model.palette = data.definition.palette;
        let archive = data.player_archive;
        for resource in data.rigs.keys().copied().chain([archive]) {
            if let Entry::Vacant(entry) = self.display.skins.entry(resource)
                && let Some(skin) = assets.skin(resource)?
            {
                entry.insert(skin);
            }
        }
        let mut partner = Box::new(Partner {
            hud: Hud::load(assets, player.actor.maximum_life)?,
            camera: Camera::new(&player, &data.camera),
            player,
            data,
            visible: true,
            quake: Default::default(),
            fog: self.display.fog,
            lamps: None,
            holds: RoomHolds::default(),
            player_life: Default::default(),
            enemy_distance: 0.,
            stealth: Default::default(),
            lock_gauge: Default::default(),
            selection: Selection {
                chosen,
                ..Default::default()
            },
            primary_pressed: 0,
            camera_flags: 0,
            stealth_effects: 0,
            shuriken_facing_y: 0.,
            eye: Vec3::ZERO,
            camera_target: Vec3::ZERO,
        });
        partner.camera.indoor = self.camera.indoor;
        partner.selected(&mut self.mission, |p, m| {
            m.equip_loadout(&p.data.items, &mut p.player.actor, costume)
        });
        self.partner = Some(partner);
        Ok(())
    }

    pub(crate) fn split_camera(&self, index: usize) -> Option<(&Camera, &Quake)> {
        let p = self
            .partner
            .as_deref()
            .filter(|p| p.separate_view(&self.mission))?;
        Some(if index == 1 {
            (&p.camera, &p.quake)
        } else {
            (&self.camera, &self.mission.quake)
        })
    }

    pub fn projection_for(&self, index: usize) -> Projection {
        let Some((camera, quake)) = self.split_camera(index) else {
            return self.projection();
        };
        let (center, roll) = quake.display();
        Projection::camera(camera.view(), camera.focal(), center, roll)
    }

    pub fn tick_coop(
        &mut self,
        ports: [&Port; 2],
        controls: [Control; 2],
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.partner.is_none() {
            return Err("Kurenai co-op has no second player".into());
        }
        self.tick_shared(ports, controls, timer, None)
    }
}

impl Partner {
    pub(crate) fn projection(&self, m: &Mission) -> Option<Projection> {
        (self.visible && m.game.cutscene_status & 1 == 0)
            .then(|| self.camera.projection(&self.quake))
    }

    pub fn archive(&self) -> u16 {
        if self.player.actor.model_resource == self.data.definition.model {
            self.data.player_archive
        } else {
            self.player.actor.model_resource
        }
    }

    pub fn hud_quads(&self) -> Vec<Quad> {
        self.placed_hud(Default::default())
    }

    pub fn placed_hud(&self, layout: crate::hud::Layout) -> Vec<Quad> {
        if self.visible && !self.stealth.hide_hud() {
            self.hud
                .quads_with_lock(&self.lock_gauge, &self.player, layout)
        } else {
            Vec::new()
        }
    }

    // Port zero is the actor type that executes player code in Kurenai.
    // Keep the current controller in that slot even for pad two.
    fn switch(&mut self, m: &mut Mission) {
        m.combat.switch_players();
        swap(&mut self.selection, &mut m.selection);
        swap(&mut self.player_life, &mut m.player_life);
        swap(&mut self.enemy_distance, &mut m.master.distance);
        swap(&mut self.lock_gauge, &mut m.lock_gauge);
        swap(&mut self.stealth, &mut m.stealth);
        swap(&mut self.stealth_effects, &mut m.stealth_effects);
        swap(&mut self.quake, &mut m.quake);
        swap(&mut self.camera_flags, &mut m.camera_flags);
        swap(&mut self.primary_pressed, &mut m.primary_pressed);
        swap(&mut self.eye, &mut m.items.eye);
        swap(&mut self.camera_target, &mut m.items.camera_target);
        swap(&mut self.shuriken_facing_y, &mut m.shuriken_facing_y);
    }

    pub(crate) fn selected<T>(
        &mut self,
        m: &mut Mission,
        run: impl FnOnce(&mut Self, &mut Mission) -> T,
    ) -> T {
        self.switch(m);
        let first = m.hit_events.len();
        let result = run(self, m);
        for event in &mut m.hit_events[first..] {
            if let crate::mission::HitEvent::Rumble { port, .. } = event {
                // The same slot exchange as combat.players in switch().
                *port ^= 1;
            }
        }
        self.switch(m);
        result
    }

    pub(crate) fn register(&mut self, m: &mut Mission) {
        self.selected(m, |p, m| {
            m.register_player(&mut p.player.actor);
            p.player.store_pose(&p.data, m);
        });
    }

    pub(crate) fn tick_hud(
        &mut self,
        m: &mut Mission,
        roster: &mut Roster,
        show: bool,
        port: &Port,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        self.selected(m, |p, m| {
            p.hud
                .tick_items(m, &mut p.player, &p.data.items, show, port.repeat)?;
            p.hud.tick_lock(m, roster, &p.camera);
            p.hud.tick(m, show, timer);
            Ok(())
        })
    }

    pub(crate) fn respond_to_hits(&mut self, m: &mut Mission, first: usize) {
        if self.visible
            && m.hit_events[first..]
                .iter()
                .any(|event| matches!(event, crate::mission::HitEvent::Actor(PARTNER, _)))
        {
            self.selected(m, |p, m| m.respond_to(&mut p.player, first));
        }
    }

    pub(crate) fn tick_actor(
        &mut self,
        stage: &Stage,
        stream: &Streaming,
        roster: &mut Roster,
        m: &mut Mission,
        input: (&Port, Control),
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let (port, mut control) = input;
        control.view = self.camera.view();
        control.port = 0;
        control.judgment = m.game.judgment;
        control.stage_read_status |= m.game.stage_read_status;
        control.stage_load_paused |= stream.load_pause;
        control.gimmick_flags |= stream.wall_flags(true);
        control.game_flags |= stream.player_flags(m, &self.player);
        self.selected(m, |p, m| {
            let first = m.hit_events.len();
            let rooms = p.separate_view(m).then_some(&p.holds);
            p.player
                .tick_actor(&p.data, stage, (port, control), rooms, m, timer)?;
            if let Some(point) = stream.partner_passage(stage, m, &p.player) {
                p.player.warp(&p.data, m, point, Warp::Passage)?;
            }
            roster.apply_responses(&p.data, m, first)
        })
    }

    /// Authored scenes have a fixed cast. Suspend this actor and rejoin
    /// beside the story hero after the scene or a checkpoint warp.
    pub(crate) fn sync(
        &mut self,
        m: &mut Mission,
        stage: &Stage,
        lead: &Player,
        scene: bool,
        warp: Option<Warp>,
    ) -> Result<()> {
        if scene {
            if self.visible {
                if m.game.cutscene_status & 1 != 0 {
                    self.player.enter_cutscene(&self.data)?;
                }
                self.selected(m, |p, m| p.player.actor.leave_hit_list(&mut m.combat, true));
                self.visible = false;
                self.lamps = None;
            }
            return Ok(());
        }
        if self.visible && warp.is_none() {
            return Ok(());
        }
        self.lamps = None;
        let (point, material) = alongside(
            stage,
            lead,
            self.player.actor.body_radius,
            warp == Some(Warp::Rejoin),
        );
        // DirectAreaWarp preserves swimming. A team Continue can place
        // this actor on a different surface from the one it left.
        let kind = if warp == Some(Warp::Direct)
            && self.player.actor.action_flags & 0x20000000 != 0
            && !Character::deep_water_at(stage, point.position.into(), material)
        {
            Warp::Neutral
        } else {
            warp.unwrap_or(Warp::Neutral)
        };
        self.selected(m, |p, m| {
            p.player.warp(&p.data, m, point, kind)?;
            p.player.actor.enter_hit_list(&mut m.combat, true);
            p.player.actor.update_contact(&mut m.combat, true);
            p.player.store_pose(&p.data, m);
            // Rejoining discards the previous camera's technique driver.
            // It can no longer release its flags on the next action.
            m.camera_flags &= !0x14;
            p.camera = Camera::new(&p.player, &p.data.camera);
            p.visible = true;
            Ok(())
        })
    }
}

impl Enemy {
    // Compare the same sight test for both heroes without committing
    // either probe. The scheduled AI task updates its own perception.
    fn sees_candidate(&self, data: &Resources, stage: &Stage, m: &Mission, hero: &Player) -> bool {
        self.sight(data, m, hero, crate::enemy::SightStance::Player)
            .is_some_and(|s| s.sees(stage))
    }

    fn pick_player(&mut self, stage: &Stage, lead: &Player, p: &Partner, m: &Mission) -> bool {
        let actor = &self.unit.actor;
        if !p.visible || m.game.event_active || m.game.cutscene_status & 1 != 0 {
            return false;
        }
        let heroes = [lead.actor.id, p.player.actor.id];
        let paired = actor.paired_actor_id();
        for id in [paired, actor.offset_partner].into_iter().flatten() {
            if heroes.contains(&id) {
                return id == PARTNER;
            }
        }
        // The episode 3 pursuit watches the lead outside an active pair.
        // During a throw the victim must keep using its attacker's room.
        if actor.guard.mode == 45 {
            return false;
        }
        if let Some(hit) = m
            .combat
            .target(Some(actor.id))
            .filter(|t| t.hit_confirmed != 0)
            .and_then(|t| m.combat.object(t.last_hit))
        {
            let attacker = hit.owner.unwrap_or(hit.id);
            if heroes.contains(&attacker) {
                return attacker == PARTNER;
            }
        }
        // BS04 turns the captive towards BS05 and requests bowgun fire.
        // The message can outlive the hold, so check the sender's step.
        let supporting = if actor.definition == 7 && m.master.communication == 14 {
            m.combat
                .target(m.master.communication_sender)
                .filter(|c| (c.definition, c.action, c.step) == (6, 0x42, 3))
                .map(|c| c.id)
        } else {
            None
        };
        for hero in [lead, &p.player] {
            // The rear hold keeps its owner while a second boss hits the
            // victim. The game leaves that slot populated after release.
            let held = (hero.actor.action == 0x47
                || hero.actor.action == 0x43 && hero.actor.alternate_grab)
                && hero.actor.damage.target_motions == Some(6)
                && hero
                    .actor
                    .hold_partner
                    .is_some_and(|id| id == actor.id || supporting == Some(id));
            if held
                || hero.actor.offset_partner == Some(actor.id)
                || hero.actor.damage.target == Some(actor.id)
                    && hero.actor.action_flags & 0x40000000000 != 0
            {
                return hero.actor.id == PARTNER;
            }
        }
        let active = |hero: &Player| {
            hero.actor.alive_check() == 1
                && stage.object_visible(hero.actor.position.into(), actor.stage_position.into())
        };
        let target = actor.target.filter(|id| heroes.contains(id));
        let confirming = self.confirming_sighting(m)
            && target.is_some_and(|id| {
                let hero = if id == PARTNER { &p.player } else { lead };
                hero.actor.alive_check() == 1
            });
        let first = active(lead);
        let second = active(&p.player);
        if !confirming {
            if !second {
                return false;
            }
            if !first {
                return true;
            }
        }
        if let Some(id) = target
            && m.total_count.wrapping_add(self.state.placement as u32) & 15 != 0
        {
            return id == PARTNER;
        }
        let position = actor.stage_position;
        let a = first && self.sees_candidate(&p.data, stage, m, lead);
        let b = second && self.sees_candidate(&p.data, stage, m, &p.player);
        if a != b {
            return b;
        }
        if !a && confirming {
            return target == Some(PARTNER);
        }
        position.distance_squared(p.player.actor.stage_position)
            < position.distance_squared(lead.actor.stage_position)
    }

    pub(crate) fn follows_partner(
        &mut self,
        stage: &Stage,
        lead: &Player,
        p: &mut Partner,
        m: &mut Mission,
    ) -> bool {
        let other = self.pick_player(stage, lead, p, m);
        // Enemy::begin_tick samples the pursued hero. Sample the other
        // camera here, at the same point before the enemy moves.
        if self.state.retire_step.is_none() && m.game.cutscene_status & 1 == 0 {
            let (player, nearest) = if other {
                (&lead.actor, &mut m.master.distance)
            } else {
                (&p.player.actor, &mut p.enemy_distance)
            };
            self.sense_distance(
                (self.unit.actor.position - player.position).length(),
                nearest,
            );
        }
        let c = &mut self.unit.actor;
        if c.target == Some(PARTNER) || c.target == Some(lead.actor.id) {
            let next = if other { PARTNER } else { lead.actor.id };
            if c.target != Some(next)
                && c.flags & 0x80000000 != 0
                && c.behavior_state < 14
                && m.master.precaution != 17
            {
                // A room change can transfer control between sight checks.
                // Don't pass an unconfirmed sighting to a new target.
                // Alerted guards still need the bit for pursuit and support.
                c.flags &= !0x80000000;
                m.guard_view(c, None);
            }
            c.target = Some(next);
        }
        other
    }
}
