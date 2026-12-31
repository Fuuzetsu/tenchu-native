//! Game tasks from player activation onwards, with stage and character data resident.
pub mod challenge;
mod checkpoint;
mod display;
mod edit;
pub(crate) use edit::placement_floor;
mod lights;
pub(crate) use lights::RoomLights;
mod playhouse;
mod requests;
use crate::{
    Assets, Stage,
    camera::Camera,
    cutscene::Story,
    enemy::Roster,
    game::Screen,
    input::{L2, Port},
    items::{ItemPass, Rack},
    mission::{GameMode, Mission},
    player::{Control, Player, Resources, Warp},
    projection::Projection,
    results::RoundStatus,
    streaming::Streaming,
    tutorial::{self, Tutorial},
};
pub use checkpoint::WorldSnapshot;
pub use display::Display;
pub use edit::ActorEdit;
pub use playhouse::Playhouse;
pub use requests::SkinActor;
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{items::ItemMap, player::Hero, stage_number},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Phase {
    Player,
    Enemies,
    Objects,
    Running,
}

pub struct World {
    pub stage: Stage,
    pub display: Display,
    pub objects: crate::objects::Objects,
    pub animals: crate::animal::Animals,
    pub streaming: Streaming,
    pub story: Option<Story>,
    pub camera: Camera,
    pub(crate) sound_view: Option<(glam::Vec3, glam::Mat4)>,
    pub data: Resources,
    pub mission: Mission,
    pub player: Player,
    pub partner: Option<Box<crate::coop::Partner>>,
    pub roster: Roster,
    pub show_hud: bool,
    pub score_display: Option<(i16, i32)>,
    pub tutorial: Option<Box<Tutorial>>,
    pub round: Option<Box<crate::results::Round>>,
    phase: Phase,
    pattern: u8,
    item_map: std::sync::Arc<ItemMap>,
    pub(crate) rack: Option<Rack>,
}

impl World {
    pub fn load(
        assets: &Assets<impl ReadAt>,
        hero: Hero,
        pattern: u8,
        mission: Mission,
        costume: u8,
        rack: &Rack,
    ) -> Result<Self> {
        Self::load_with_cast(assets, hero, pattern, mission, costume, rack, [false; 2])
    }

    pub(crate) fn load_with_cast(
        assets: &Assets<impl ReadAt>,
        hero: Hero,
        pattern: u8,
        mission: Mission,
        costume: u8,
        rack: &Rack,
        cast_overrides: [bool; 2],
    ) -> Result<Self> {
        let episode = u8::try_from(mission.episode).map_err(|_| "Invalid Kurenai world episode")?;
        let mut stage = assets.stage(episode)?;
        let mut data = Resources::with_costume(assets, hero, costume)?;
        let layout = assets.enemy_layout(episode, pattern)?;
        data.load_enemies(assets, &layout)?;
        let mut player = Player::new(&data, stage.start)?;
        player.model.palette = data.definition.palette;
        let mut mission = mission;
        mission.game.stage_read_status = 1;
        mission.equip_loadout(&data.items, &mut player.actor, costume);
        let item_map = std::sync::Arc::new(assets.item_map(episode, pattern)?);
        let story = if episode < 18
            && matches!(
                mission.mode,
                GameMode::Story | GameMode::AllMissions | GameMode::Preview
            ) {
            // Episodes preload the models in slots 16 and 19. The episode
            // loader ignores the saved outfits in All Missions.
            let costumes = std::array::from_fn(|id| {
                if mission.mode == GameMode::AllMissions && !cast_overrides[id] {
                    0
                } else {
                    mission.costumes[id]
                }
            });
            let story = Story::load(assets, &mut mission, costumes)?;
            data.bind_cast(assets, &story.cast)?;
            Some(story)
        } else {
            None
        };
        let mut streaming = Streaming::new(assets, &stage)?;
        let objects =
            crate::objects::Objects::new(assets, &mut stage, &mut streaming, &mut mission)?;
        let tutorial = if episode == 32 && mission.mode == GameMode::Tutorial {
            Some(Box::new(Tutorial::new(assets.tutorial()?)))
        } else {
            None
        };
        let animals = crate::animal::Animals::load(assets, episode, pattern)?;
        let mut world = Self {
            objects,
            display: Display::load(
                assets,
                &stage,
                &data,
                story.as_ref(),
                &animals,
                player.actor.maximum_life,
            )?,
            animals,
            story,
            streaming,
            stage,
            camera: Camera::new(&player, &data.camera),
            sound_view: None,
            data,
            mission,
            player,
            partner: None,
            roster: Roster::pending(layout)?,
            show_hud: tutorial.is_none(),
            score_display: None,
            tutorial,
            round: None,
            phase: Phase::Player,
            pattern,
            item_map,
            rack: Some(rack.clone()),
        };
        world.camera.indoor = matches!(
            world.stage.indoor,
            tenchu_assets::kurenai::camera::Indoor::Always
        );
        world.mission.particles.stage = crate::particles::StageEffects::new(
            episode,
            &world.display.environment,
            world.mission.mode == GameMode::Preview,
        );
        if matches!(
            world.mission.mode,
            GameMode::Survival | GameMode::BossPractice
        ) {
            let round = crate::results::Round::new(&mut world, assets.round_tables()?)?;
            world.round = Some(Box::new(round));
        }
        Ok(world)
    }

    /// Running play screen in any mode, including the in-game pause.
    pub fn playing(&self) -> bool {
        let m = &self.mission;
        self.phase == Phase::Running
            && m.game.screen == Screen::Playing
            && !m.game.continuing
            && !m.in_cutscene
    }

    /// APP_GAMEPLAY remains set while the in-game pause menu is open.
    pub fn gameplay(&self) -> bool {
        self.playing()
            && matches!(
                self.mission.mode,
                GameMode::Story | GameMode::AllMissions | GameMode::Direct
            )
    }

    /// PadRead samples both counters before the tasks for this tick. A live
    /// score recalculation updates the penalty of an ongoing detection.
    pub fn read_score_display(&mut self, enabled: bool) {
        self.score_display = (enabled && self.gameplay()).then(|| {
            let m = &mut self.mission;
            let ticks = m.stage_ticks as i32;
            (m.score.running_total(ticks), ticks)
        });
    }

    pub fn projection(&self) -> Projection {
        self.story
            .as_ref()
            .and_then(Story::projection)
            .unwrap_or_else(|| self.camera.projection(&self.mission.quake))
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// The player reads the preceding tick’s view. Effects use the new projection.
    pub fn tick(
        &mut self,
        port: &Port,
        control: Control,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        self.tick_shared(
            [port, &Port::default()],
            [control, Control::default()],
            timer,
            None,
        )
    }

    fn sample_sound_view(&mut self) {
        // main2 builds glbWV before the task list moves the listener.
        let p = self.projection();
        self.sound_view = Some((p.eye, p.view));
    }

    pub(crate) fn tick_shared(
        &mut self,
        [port, second_port]: [&Port; 2],
        [mut control, mut second_control]: [Control; 2],
        timer: &mut impl FnMut() -> u16,
        mut sound: Option<&mut dyn crate::audio::SoundTasks>,
    ) -> Result<()> {
        control.pad.mapping.practice(self.mission.practice.actions);
        second_control
            .pad
            .mapping
            .practice(self.mission.practice.actions);
        let views = self.request_views();
        self.sample_sound_view();
        let Self {
            camera,
            sound_view: _,
            story,
            stage,
            display,
            objects,
            animals,
            streaming,
            data,
            mission: m,
            player,
            partner,
            roster,
            phase,
            pattern: _,
            item_map,
            rack,
            show_hud,
            score_display: _,
            round,
            tutorial,
        } = self;
        let mut partner = partner.as_deref_mut();
        // gameDirectGame step 100 creates effects on the first clock
        // tick. Only step 101 polls the camera, until exit is requested.
        if *phase == Phase::Running
            && m.stage_ticks != 0
            && !m.game.paused
            && !matches!(m.game.screen, Screen::Leaving(_))
        {
            let scene = story.as_ref().filter(|_| m.game.cutscene_status & 1 != 0);
            let bg = scene.map(|s| s.director.playback.screen.background);
            let eye = scene
                .and_then(Story::projection)
                .map_or_else(|| camera.view().eye, |p| p.eye);
            display.fog.select(&display.environment, eye.into(), bg);
            if let Some(p) = partner.as_deref_mut().filter(|p| p.separate_view(m)) {
                p.fog
                    .select(&display.environment, p.camera.view().eye.into(), None);
            }
        }
        m.hit_events.clear();
        m.game.requests.clear();
        let paused = m.game.paused;
        if !paused {
            m.particles
                .stage
                .initialize(&display.environment, &data.effects, &mut m.random, timer);
            if *phase == Phase::Running {
                if !m.game.timer_stopped {
                    m.stage_ticks = m.stage_ticks.wrapping_add(1);
                }
                m.tick_exit(player, partner.as_deref_mut(), camera, rack.as_mut())?;
                if m.game.players_removed() {
                    if let Some(sound) = sound {
                        sound.finish(self, timer)?;
                    }
                    self.finish_display(views, timer);
                    return Ok(());
                }
            }
            // EnemyHitTask is created by gameDirectGame after its own priority has passed.
            m.quake.eye = Some(camera.view().eye);
            if let Some(p) = partner.as_deref_mut() {
                p.quake.eye = Some(p.camera.view().eye);
            }
            if *phase != Phase::Player {
                if m.game.player_pauses == 0 {
                    display.wind.tick(&mut m.random, timer);
                }
                m.check_contacts();
            }
            match phase {
                Phase::Player => {
                    if stage.episode < 21 && crate::cutscene::stage_sounds(m.episode) {
                        m.game.fade.start(60, 0x20000001, 0);
                    } else {
                        m.game.fade.remaining = -1;
                    }
                    objects.initialize(m, timer);
                    m.master.status = 2;
                }
                Phase::Enemies => {
                    let mask = u32::from(!matches!(stage.episode, 1 | 2));
                    for p in std::iter::once(&mut *player)
                        .chain(partner.as_deref_mut().map(|p| &mut p.player))
                    {
                        if p.actor.model_resource < 5 {
                            p.model.parts = (p.model.parts & !1) | mask;
                        }
                    }
                    roster.start(m, timer);
                }
                Phase::Objects => {
                    m.stage_ticks = 0;
                    m.game.timer_stopped = false;
                    m.items
                        .start_placements(item_map.clone(), rack.as_ref().unwrap())?;
                    if stage.spear.is_some() {
                        m.items.start_spear()?;
                    }
                }
                Phase::Running => (),
            }
            if *phase != Phase::Player && !m.game.event_active {
                if m.game.player_pauses == 0 {
                    roster.tick_stealth_event(data, player, m, false)?;
                    if let Some(p) = partner.as_deref_mut() {
                        p.selected(m, |p, m| {
                            roster.tick_stealth_event(&p.data, &p.player, m, false)
                        })?;
                    }
                }
                m.stealth.tick_early(&mut m.game, port, control.pad.mapping);
                if let Some(p) = partner.as_deref_mut() {
                    p.stealth
                        .tick_early(&mut m.game, second_port, second_control.pad.mapping);
                }
            }
        }
        if m.game.event_active {
            display.hud.suspend();
            if let Some(p) = partner.as_deref_mut() {
                p.hud.suspend();
            }
        } else if !paused || *phase != Phase::Player {
            display
                .hud
                .tick_items(m, player, &data.items, *show_hud, port.repeat)?;
            display.hud.tick_lock(m, roster, camera);
            if let Some(tutorial) = tutorial {
                tutorial.sensor(m, partner.as_deref_mut());
            }
            display.hud.tick(m, *show_hud, timer);
            if let Some(p) = partner.as_deref_mut() {
                p.tick_hud(m, roster, *show_hud, second_port, timer)?;
            }
        }
        if (paused || m.game.player_pauses != 0)
            && !m.game.event_active
            && m.enemy_control & 4 != 0
            && let Some(dog) = roster.semimaru.as_deref_mut()
        {
            // Semimaru's task follows Ayame even when she is player two.
            let owner = partner
                .as_deref()
                .filter(|p| p.data.definition.hero == Hero::Ayame)
                .map_or(&player.actor, |p| &p.player.actor);
            dog.pause(data, stage, m, owner, None);
        }
        if !paused {
            if !m.game.event_active
                && m.game.player_pauses == 0
                && *phase != Phase::Player
                && let Some(sky) = &display.environment.sky
            {
                display.sky.tick(sky);
            }
            if *phase == Phase::Player {
                // player_init step 6 follows the new priority 10–13 tasks.
                // The first visible HP tick saw zero, then the bar fills.
                m.register_player(&mut player.actor);
                player.store_pose(data, m);
                if let Some(p) = partner.as_deref_mut() {
                    p.register(m);
                    if tutorial.is_some() {
                        p.sync(m, stage, player, true, None)?;
                    }
                }
                if stage.episode >= 21 {
                    m.game.flags |= 1;
                }
            } else if !m.game.event_active {
                if let Some(story) = story {
                    let read = story.director.phase == crate::cutscene::Phase::ReadSound;
                    story.tick(
                        m,
                        (
                            player,
                            partner.as_deref().filter(|p| p.visible).map(|p| &p.player),
                            roster,
                        ),
                        stage,
                        port,
                        data.definition.hero,
                        *phase == Phase::Enemies,
                    )?;
                    // The cast restores the player's warp after CutReadStageSeTask.
                    if let Some(sound) = &mut sound {
                        sound.issue(m, &player.actor, timer)?;
                    }
                    if read && m.game.cutscene_status & 1 != 0 {
                        display.lights.clear();
                        m.particles.stage.clear_lights();
                        display.hud.reset_enemies(m);
                        if let Some(p) = partner.as_deref_mut() {
                            p.hud.reset_enemies(m);
                        }
                    }
                }
                if m.game.player_pauses == 0 {
                    if let Some(p) = partner
                        .as_deref_mut()
                        .filter(|p| p.data.definition.hero == Hero::Ayame)
                    {
                        p.selected(m, |p, m| {
                            roster.init_semimaru(&p.data, m, &mut |_| true)?;
                            roster.tick_semimaru(&p.data, stage, &mut p.player, m, timer)
                        })?;
                    } else {
                        roster.init_semimaru(data, m, &mut |_| true)?;
                        roster.tick_semimaru(data, stage, player, m, timer)?;
                    }
                }
                let first = m.hit_events.len();
                control.view = camera.view();
                control.port = 0;
                control.judgment = m.game.judgment;
                control.stage_read_status |= m.game.stage_read_status;
                control.stage_load_paused |= streaming.load_pause;
                control.gimmick_flags |= streaming.wall_flags(false);
                control.game_flags |= streaming.player_flags(m, player);
                if let Some(story) = story
                    && story.cast.player.active
                {
                    story.cast.tick_player(player, data, &story.director, m)?;
                } else if m.game.player_pauses == 0 {
                    player.tick_actor(data, stage, (port, control), m, timer)?;
                    if m.game.cutscene_status & 1 != 0
                        && let Some(story) = story
                    {
                        story.cast.start_player(player, data)?;
                        player.actor.update_contact(&mut m.combat, true);
                    }
                }
                if story.as_ref().is_some_and(|s| s.cast.player.active) {
                    player.store_pose(data, m);
                }
                roster.apply_responses(data, m, first)?;
                // Hit-stop also writes to the owner of a projectile. Apply it
                // before the owner's next motion tick, even across a pause.
                if let Some(p) = partner.as_deref_mut() {
                    p.respond_to_hits(m, first);
                }
                if m.hit_events[first..]
                    .iter()
                    .any(|e| matches!(e, crate::mission::HitEvent::SimpleEffect(53)))
                {
                    display.hud.scrolls.refresh();
                }
                if m.game.player_pauses == 0
                    && let Some(p) = partner.as_deref_mut()
                {
                    let scene = m.game.cutscene_status & 1 != 0
                        || tutorial.as_ref().is_some_and(|t| !t.in_area())
                        || story.as_ref().is_some_and(|s| s.cast.player.active);
                    p.sync(m, stage, player, scene, None)?;
                    if scene {
                        objects.interrupt_wall(streaming, true);
                    }
                    if p.visible {
                        p.quake.observe(&m.hit_events[first..], m.random);
                        let begin = m.hit_events.len();
                        p.tick_actor(
                            stage,
                            streaming,
                            roster,
                            m,
                            (second_port, second_control),
                            timer,
                        )?;
                        m.respond_to(player, begin);
                        m.quake.observe(&m.hit_events[begin..], m.random);
                        if m.hit_events[begin..]
                            .iter()
                            .any(|e| matches!(e, crate::mission::HitEvent::SimpleEffect(53)))
                        {
                            p.hud.scrolls.refresh();
                        }
                    }
                }
                if let Some(story) = story {
                    story.cast.tick_members(player, &story.director, m)?;
                }
                // Priority 150 inserts a new Negate before the older game controller.
                m.stealth.tick_negate(&mut m.game, player, roster);
                if let Some(p) = partner.as_deref_mut() {
                    p.stealth.tick_negate(&mut m.game, &p.player, roster);
                }
            }
        }
        let mut episode_warp = false;
        let continues = m.score.continues;
        if *phase != Phase::Player && stage.episode < 21 {
            let second_actor = partner
                .as_deref()
                .filter(|p| p.visible)
                .map(|p| &p.player.actor);
            let partner_dead = second_actor.is_some_and(|actor| actor.alive_check() > 1);
            if !partner_dead {
                episode_warp = m.tick_episode(
                    (player, second_actor),
                    roster,
                    data,
                    stage,
                    *show_hud,
                    camera.scripted(),
                )?;
            }
            // GameCtrlTask creates the pursuit camera on a paused field.
            // Its task has no pause handler, so only install the requests.
            if paused && m.game.event_active && !m.hit_events.is_empty() {
                camera.script_requests(player, &data.camera, m)?;
                if let Some(p) = partner.as_deref_mut().filter(|p| p.visible) {
                    p.camera.script_requests(&p.player, &p.data.camera, m)?;
                }
            }
            if !control.observe_death || !m.game.death_waiting() {
                m.tick_team_control(stage, data, player, port, partner_dead)?;
            }
            m.story_requests(data, player, partner.as_deref(), roster)?;
        } else if *phase == Phase::Running
            && let Some(round) = round
        {
            round.tick_game(
                m,
                (player, partner.as_deref_mut()),
                roster,
                data,
                stage,
                timer,
            )?;
        }
        if m.game
            .requests
            .contains(&crate::game::Request::ClearBattleEffects)
        {
            for map in display.maps.iter_mut().flatten() {
                map.close();
            }
            display.hud.reset_enemies(m);
            if let Some(p) = partner.as_deref_mut() {
                p.hud.reset_enemies(m);
            }
        }
        if matches!(phase, Phase::Objects | Phase::Running) {
            let route_warp = streaming.tick_players(
                stage,
                data,
                (player, partner.as_deref()),
                m,
                story.as_ref().is_some_and(Story::reading),
            )?;
            if let Some(sound) = &mut sound {
                sound.issue(m, &player.actor, timer)?;
            }
            if let Some(tutorial) = tutorial {
                tutorial.tick(
                    tutorial::Tick {
                        projection: camera.projection(&m.quake),
                        m,
                        player,
                        roster,
                        data,
                        streaming,
                        port,
                        hud: &mut display.hud,
                        maps: &mut display.maps,
                        partner: partner.as_deref_mut(),
                    },
                    timer,
                )?;
                *show_hud = tutorial.show_hud();
                if let Some(p) = partner.as_deref_mut()
                    && p.visible != tutorial.in_area()
                {
                    p.sync(m, stage, player, !tutorial.in_area(), None)?;
                }
                if let Some(sound) = &mut sound {
                    sound.issue(m, &player.actor, timer)?;
                }
            }
            m.game.record_position(stage, player);
            // GameCtrlTask calls episode control even on a paused field.
            let resumed = continues != m.score.continues;
            if let Some(p) = partner.as_deref_mut()
                && (resumed
                    || episode_warp
                    || (route_warp && round.is_none() && tutorial.is_none()))
            {
                if m.episode == 2 && m.game.episode_step <= 3 {
                    roster.finish_remote_defeats();
                }
                let warp = if resumed {
                    if let Some(story) = story {
                        story.resume_team_battle(m);
                    }
                    p.selected(m, |p, m| m.prepare_continue(&mut p.player))
                } else if route_warp && !episode_warp {
                    Warp::Rejoin
                } else {
                    Warp::Neutral
                };
                p.sync(
                    m,
                    stage,
                    player,
                    m.game.cutscene_status & 1 != 0,
                    Some(warp),
                )?;
                objects.interrupt_wall(streaming, true);
            }
            // MapManDispTask samples the actor, before the moving objects
            // and the player camera, including during a paused field.
            camera.indoor = stage.indoor.contains(player.actor.position.into());
            if let Some(p) = partner.as_deref_mut().filter(|p| p.visible) {
                p.camera.indoor = stage.indoor.contains(p.player.actor.position.into());
            }
            display.wind.region(player.actor.position);
            display.wind.partner_region(
                partner
                    .as_deref()
                    .filter(|p| p.separate_view(m))
                    .map(|p| p.player.actor.position),
            );
            objects.cut = story.as_ref().map_or(0, |s| s.director.playback.actors.0);
            let mut other = partner.as_deref_mut().filter(|p| p.visible);
            let mut shared = None;
            if m.game.cutscene_status & 1 == 0 {
                let visible = |position| {
                    streaming
                        .layout
                        .visibility(stage, position, m.game.cutscene_status, m.game.judgment, 0)
                        .areas
                };
                let position = player.actor.position.into();
                let mut areas = visible(position);
                let second = other
                    .as_ref()
                    .map_or(0, |p| visible(p.player.actor.position.into()));
                if !paused {
                    display.lights = display.environment.lights(position, areas);
                    if let Some(p) = other.as_ref().filter(|_| second & !areas != 0) {
                        // Fill remaining torch, candle and lantern slots from
                        // partner-only areas. Keep the original light list
                        // and flicker draws for the story player's view.
                        let mut lights = display.lights.clone();
                        lights.extend(
                            display
                                .environment
                                .lights(p.player.actor.position.into(), second & !areas),
                        );
                        shared = Some(lights);
                    }
                    m.particles
                        .stage
                        .select_stage_lights(shared.as_deref().unwrap_or(&display.lights));
                    display.tick_lights(
                        areas,
                        other.as_deref_mut().map(|p| (p, second)),
                        &mut m.random,
                        timer,
                    );
                }
                // SetLightStage05 checks g_pad[0] after SetStgSearchLight.
                // Only the SSP group mask responds to raw L2, even on pause.
                areas |= second;
                if stage_number(stage.episode) == Some(5) && port.digital.held & L2 != 0 {
                    areas = 0;
                }
                m.particles.stage.select_groups(&display.environment, areas);
            }
            let mut other = other.map(|p| &mut p.player);
            objects.tick_players(
                stage,
                streaming,
                (player, other.as_deref_mut()),
                roster,
                m,
                timer,
            );
            objects.background_players(
                stage,
                roster,
                (player.actor.position, other.map(|p| p.actor.position)),
                shared.as_deref().unwrap_or(&display.lights),
                m,
            );
        }
        if !paused
            && m.game.player_pauses == 0
            && !m.game.event_active
            && *phase == Phase::Running
            && let Some(round) = round
        {
            round.tick_product(m, port, camera.scripted());
        }
        if *phase != Phase::Player {
            if !paused && m.game.player_pauses == 0 && !m.game.event_active {
                let other = partner
                    .as_deref()
                    .filter(|p| p.separate_view(m))
                    .map(|p| &p.player.actor);
                roster.tick_master(data, m, &player.actor, other)?;
                if let Some(p) = partner.as_deref_mut() {
                    p.enemy_distance = 2000.;
                }
            }
            if let Some(p) = partner.as_deref_mut() {
                p.guard_rooms(stage, roster, player, m);
            }
            roster.tick_all(
                data,
                stage,
                (player, partner.as_deref_mut()),
                m,
                paused,
                timer,
            )?;
        }
        if !paused && matches!(phase, Phase::Objects | Phase::Running) {
            animals.tick(stage, &player.actor, partner.as_deref(), m, timer);
        }
        // A 9100 enemy sequence can pause group 17 on this field.
        // Sample again for items (10000) and effects (15011 and 23000).
        if !m.game.event_active && (paused || m.game.player_pauses != 0) {
            if matches!(phase, Phase::Objects | Phase::Running) {
                m.run_items(
                    stage,
                    data,
                    (player, partner.as_deref_mut()),
                    Some(roster),
                    ItemPass::Paused,
                    timer,
                )?;
            }
            let view = story
                .as_ref()
                .and_then(Story::projection)
                .unwrap_or_else(|| camera.projection(&m.quake));
            let other = partner.as_deref().and_then(|p| p.projection(m));
            m.particles.pause_sprites(view, other, &mut m.random, timer);
        }
        if !paused {
            if !m.game.event_active && m.game.player_pauses == 0 {
                player.check_bow(data)?;
                for actor in roster.actors_mut() {
                    actor.check_bow(data)?;
                }
                if let Some(p) = partner.as_deref_mut().filter(|p| p.visible) {
                    p.player.check_bow(&p.data)?;
                    p.player.weapons.update_owner(
                        &p.player.actor,
                        &p.player.model,
                        &p.data.weapons,
                        m.total_count,
                    );
                }
                m.tick_swarms(timer);
                for actor in roster.actors_mut().chain(std::iter::once(&mut *player)) {
                    actor.weapons.update_owner(
                        &actor.actor,
                        &actor.model,
                        &data.weapons,
                        m.total_count,
                    );
                }
                if let Some(story) = story {
                    story.cast.tick_objects(player, data, m);
                    story.lights(&mut display.lights, &mut m.particles.stage);
                    let play = &mut story.director.playback;
                    play.screen.tick_layers(play.cut, m.game.cutscene_status);
                }
                if matches!(phase, Phase::Objects | Phase::Running) {
                    // The 9150 bee request precedes Loop_SE_Run (9990).
                    // Ordinary item movement and requests follow it at 10000.
                    if let Some(sound) = &mut sound {
                        sound.issue(m, &player.actor, timer)?;
                        sound.item_loops(m);
                    }
                    let first = m.hit_events.len();
                    m.run_items(
                        stage,
                        data,
                        (player, partner.as_deref_mut()),
                        Some(roster),
                        ItemPass::Running(story.as_ref().and_then(Story::view)),
                        timer,
                    )?;
                    if let Some(p) = partner.as_deref_mut().filter(|p| p.separate_view(m)) {
                        p.quake.observe(&m.hit_events[first..], m.random);
                    }
                }
            }
            if *phase == Phase::Player {
                m.quake.tick(&mut m.random, timer);
            } else {
                let mut shared_cut = None;
                camera.tick_with_input(
                    (player, roster),
                    (&data.camera, stage),
                    (port, streaming.player_flags(m, player) & 1 == 0),
                    m,
                    &mut shared_cut,
                    timer,
                )?;
                if let Some(p) = partner.as_deref_mut().filter(|p| p.visible) {
                    p.selected(m, |p, m| {
                        p.camera.tick_with_input(
                            (&p.player, roster),
                            (&p.data.camera, stage),
                            (second_port, streaming.player_flags(m, &p.player) & 1 == 0),
                            m,
                            &mut shared_cut,
                            timer,
                        )
                    })?;
                }
            }
            if !m.game.event_active && m.game.player_pauses == 0 {
                if *phase == Phase::Running {
                    m.tick_stealth_hud(player, data, stage, *show_hud, timer);
                    if let Some(p) = partner.as_deref_mut().filter(|p| p.visible) {
                        p.selected(m, |p, m| {
                            m.tick_stealth_hud(&p.player, &p.data, stage, *show_hud, timer)
                        });
                    }
                }
                m.tick_team_areas(
                    &player.actor,
                    partner.as_deref().map(|p| &p.player.actor),
                    false,
                );
                // Priority 20000, group 17. Undo temporary masks after the
                // actor's action changes, including changes by another task.
                for actor in roster.actors_mut().chain(std::iter::once(&mut *player)) {
                    actor.finish_part_changes();
                }
                if let Some(p) = partner.as_deref_mut() {
                    p.player.finish_part_changes();
                }
            }
            if !m.game.event_active {
                // Actor and item requests claim voices before the priority
                // 20000 assassination and 23002 cut-in cues.
                if let Some(sound) = &mut sound {
                    sound.issue(m, &player.actor, timer)?;
                }
                m.tick_assassinations();
                if let Some(p) = partner.as_deref_mut() {
                    p.selected(m, |_, m| m.tick_assassinations());
                }
                // Equal priorities run newest first. A lethal cord strike
                // creates ZanEn after both Kumihimo display tasks.
                let second = partner
                    .as_deref_mut()
                    .filter(|p| p.visible)
                    .map(|p| &mut p.player);
                for actor in roster.actors_mut().chain([&mut *player]).chain(second) {
                    actor.update_cord(m.game.player_pauses != 0);
                }
                if m.game.player_pauses == 0 || !m.hit_events.is_empty() {
                    m.emit_particles();
                }
            }
            if !m.game.event_active && m.game.player_pauses == 0 {
                let projection = story
                    .as_ref()
                    .and_then(Story::projection)
                    .unwrap_or_else(|| camera.projection(&m.quake));
                display
                    .hud
                    .scrolls
                    .tick(m, &data.effects, player.actor.kaiden_points, timer);
                if let Some(p) = partner.as_deref_mut() {
                    p.hud
                        .scrolls
                        .tick(m, &p.data.effects, p.player.actor.kaiden_points, timer);
                }
                let (visible, suspended_partner) = match partner.as_deref() {
                    Some(p) if p.separate_view(m) => (Some(&p.player), None),
                    Some(p) => (None, Some(p.player.actor.id)),
                    None => (None, None),
                };
                let scene = crate::particles::Scene {
                    display,
                    roster,
                    player,
                    partner_view: partner.as_deref().and_then(|p| p.projection(m)),
                    partner: visible,
                    suspended_partner,
                    cast: story.as_ref().map(|s| &s.cast),
                };
                m.run_particles(stage, data, projection, Some(scene), timer);
            }
            if !m.game.event_active {
                m.stealth.tick_behind(data, &mut m.random, timer);
                if let Some(p) = partner.as_deref_mut() {
                    p.stealth.tick_behind(&p.data, &mut m.random, timer);
                }
                m.stealth.tick_cuts(&mut m.game, port, control.pad.mapping);
                if let Some(p) = partner.as_deref_mut() {
                    p.stealth
                        .tick_cuts(&mut m.game, second_port, second_control.pad.mapping);
                }
                if let Some(sound) = &mut sound {
                    sound.issue(m, &player.actor, timer)?;
                }
                m.stealth.tick_front(data, &mut m.random, timer);
                if let Some(p) = partner.as_deref_mut() {
                    p.stealth.tick_front(&p.data, &mut m.random, timer);
                }
            }
            *phase = match phase {
                Phase::Player => Phase::Enemies,
                Phase::Enemies => Phase::Objects,
                Phase::Objects | Phase::Running => Phase::Running,
            };
        } else if *phase == Phase::Running {
            animals.tick(stage, &player.actor, partner.as_deref(), m, timer);
        }
        if let Some(tutorial) = tutorial {
            tutorial.late(m, player, partner.as_deref(), timer);
        }
        display.hud.queue(m, roster);
        if let Some(p) = partner {
            p.hud.queue(m, roster);
        }
        self.tick_maps();
        if let Some(sound) = sound {
            sound.finish(self, timer)?;
        }
        self.finish_display(views, timer);
        Ok(())
    }

    // blurParaChg tests the application state after the tasks run. A
    // pending blend keeps its target throughout Continue and arena
    // introductions. The shared exit callback switches to APP_CUTSCENE.
    fn fog_advances(&self) -> bool {
        let game = &self.mission.game;
        if game.paused || game.continuing {
            return false;
        }
        if matches!(game.screen, Screen::Leaving(_)) {
            if game.step == 107 {
                return false;
            }
            if game.step >= 200 {
                return true;
            }
        }
        self.round
            .as_ref()
            .is_none_or(|r| matches!(r.status, RoundStatus::Fighting | RoundStatus::PracticeRetry))
    }

    fn finish_display(&mut self, views: requests::Views, timer: &mut impl FnMut() -> u16) {
        let blend = self.fog_advances();
        let Self {
            story,
            display,
            objects,
            mission: m,
            partner,
            ..
        } = self;
        let mut partner = partner.as_deref_mut();
        let paused = m.game.paused;
        m.tick_clash_flash(paused || m.game.player_pauses != 0, m.game.shutdown());
        if let Some(story) = story {
            let switched = views.scene != (m.game.cutscene_status & 1 != 0);
            if display.scene_fog(story, switched)
                && let Some(p) = partner.as_deref_mut()
            {
                p.fog = display.fog;
            }
        }
        if blend {
            display.fog.advance();
        }
        if let Some(p) = partner {
            if !p.separate_view(m) {
                // The authored scene has just one camera. Carry its current
                // blend through the partner's rejoin beside the story hero.
                p.fog = display.fog;
            } else if blend {
                p.fog.advance();
            }
        }
        m.game.fade.tick(paused);
        let models_hidden = m.game.fade.models_hidden();
        display.wind.events(&m.hit_events);
        display.highlight = if paused {
            [96; 4]
        } else {
            m.random.weapon_highlights(timer)
        };
        // Group zero is visited after the blade highlights and before
        // character skin requests. The task also queues cloth on pause.
        let areas = if models_hidden || m.game.shutdown() || m.game.event_active {
            0
        } else {
            objects.areas[0] | objects.areas[1]
        };
        objects
            .cloth
            .tick(&display.environment.cloth, areas, &display.wind, m, timer);
        if m.mode != GameMode::Preview || m.game.cutscene_status & 1 != 0 {
            self.advance_skins(views, timer);
        }
        let rooms = if !models_hidden && self.phase == Phase::Running {
            self.split_rooms()
        } else {
            None
        };
        let Self {
            mission: m,
            stage,
            story,
            streaming,
            objects,
            player,
            phase,
            ..
        } = self;
        if let Some(rooms) = rooms {
            streaming.animations.tick_rooms(
                &streaming.layout,
                &streaming.resident,
                &rooms,
                paused,
                |n| m.random.integer(n, timer()),
            );
        } else if *phase == Phase::Running || m.mode == GameMode::Preview {
            let mask = if models_hidden {
                0
            } else if m.mode == GameMode::Preview {
                playhouse::background_mask(stage.episode, story.as_ref())
            } else {
                streaming
                    .layout
                    .visibility(
                        stage,
                        player.actor.position.into(),
                        m.game.cutscene_status,
                        m.game.judgment,
                        objects.cut,
                    )
                    .background
            };
            streaming
                .animations
                .tick(&streaming.layout, &streaming.resident, mask, paused, |n| {
                    m.random.integer(n, timer())
                });
        }
        m.total_count = m.total_count.wrapping_add(1);
    }
}
