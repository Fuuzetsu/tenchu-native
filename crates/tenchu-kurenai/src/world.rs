//! Game tasks from player activation onwards, with stage and character data resident.
pub mod challenge;
mod checkpoint;
mod display;
mod edit;
mod playhouse;
use crate::{
    Assets, Stage,
    camera::Camera,
    cutscene::Story,
    enemy::Roster,
    input::Port,
    items::Rack,
    mission::{GameMode, Mission},
    player::{Control, Player, Resources, Warp},
    projection::Projection,
    streaming::Streaming,
    tutorial::{self, Tutorial},
};
pub use checkpoint::WorldSnapshot;
use display::Ambient;
pub use display::Display;
pub use edit::ActorEdit;
pub use playhouse::Playhouse;
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{items::ItemMap, player::Hero},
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
        let episode = u8::try_from(mission.episode).map_err(|_| "Invalid Kurenai world episode")?;
        let mut stage = assets.stage(episode)?;
        let mut data = Resources::load(assets, hero)?;
        let layout = assets.enemy_layout(episode, pattern)?;
        data.load_enemies(assets, &layout)?;
        let mut player = Player::new(&data, stage.start)?;
        player.model.palette = data.definition.palette;
        let mut mission = mission;
        mission.game.stage_read_status = 1;
        mission.equip_loadout(&data.items, &mut player.actor, costume);
        let item_map = std::sync::Arc::new(assets.item_map(episode, pattern)?);
        let costumes = mission.costumes;
        let story = if episode < 18
            && matches!(
                mission.mode,
                GameMode::Story | GameMode::AllMissions | GameMode::Preview
            ) {
            Some(Story::load(assets, &mut mission, costumes)?)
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
                costume,
                player.actor.maximum_life,
            )?,
            animals,
            story,
            streaming,
            stage,
            camera: Camera::new(&player, &data.camera),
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

    /// APP_GAMEPLAY remains set while the in-game pause menu is open.
    pub fn gameplay(&self) -> bool {
        let m = &self.mission;
        self.phase == Phase::Running
            && matches!(
                m.mode,
                GameMode::Story | GameMode::AllMissions | GameMode::Direct
            )
            && m.game.screen == crate::game::Screen::Playing
            && !m.game.continuing
            && !m.in_cutscene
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
        )
    }

    pub(crate) fn tick_shared(
        &mut self,
        [port, second_port]: [&Port; 2],
        [mut control, second_control]: [Control; 2],
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let Self {
            camera,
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
        if *phase == Phase::Running && !m.game.paused {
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
                    self.finish_display(timer);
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
                    if player.actor.model_resource < 5 {
                        if matches!(stage.episode, 1 | 2) {
                            player.model.parts &= !1;
                        } else {
                            player.model.parts |= 1;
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
                tutorial.sensor(m);
            }
            display.hud.tick(m, *show_hud, timer);
            if let Some(p) = partner.as_deref_mut() {
                p.tick_hud(m, roster, *show_hud, second_port, timer)?;
            }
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
                }
                if stage.episode >= 21 {
                    m.game.flags |= 1;
                }
            } else if !m.game.event_active {
                if let Some(story) = story {
                    let read = story.director.phase == crate::cutscene::Phase::ReadSound;
                    story.tick(
                        m,
                        (player, roster),
                        stage,
                        port,
                        data.definition.hero,
                        *phase == Phase::Enemies,
                    )?;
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
                if let Some(story) = story
                    && story.cast.player.active
                {
                    story.cast.tick_player(player, data, &story.director, m)?;
                } else if m.game.player_pauses == 0 {
                    player.tick_actor(data, stage, port, control, m, timer)?;
                    if m.game.cutscene_status & 1 != 0
                        && let Some(story) = story
                    {
                        story.cast.start_player(player, data)?;
                    }
                }
                roster.apply_responses(data, m, first)?;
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
                        || story.as_ref().is_some_and(|s| s.cast.player.active);
                    p.sync(m, stage, player, scene, None)?;
                    if p.visible {
                        let begin = m.hit_events.len();
                        p.tick_actor(
                            stage,
                            streaming,
                            roster,
                            m,
                            (second_port, second_control),
                            timer,
                        )?;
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
        let before_story = player.actor.position;
        let continues = m.score.continues;
        if *phase != Phase::Player && stage.episode < 21 {
            let partner_dead = partner
                .as_deref()
                .is_some_and(|p| p.visible && p.player.actor.alive_check() > 1);
            if !partner_dead {
                m.tick_episode(player, roster, data, stage, *show_hud, camera.scripted())?;
            }
            m.tick_team_control(stage, data, player, port, partner_dead)?;
            m.story_requests(data, player, partner.as_deref(), roster)?;
        } else if *phase == Phase::Running
            && let Some(round) = round
        {
            round.tick_game(m, player, roster, data, stage, timer)?;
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
            streaming.tick_players(
                stage,
                data,
                (
                    player,
                    partner.as_deref().filter(|p| p.visible).map(|p| &p.player),
                ),
                m,
                story.as_ref().is_some_and(Story::reading),
            )?;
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
                        map: display.maps[0].as_deref_mut(),
                    },
                    timer,
                )?;
                *show_hud = tutorial.show_hud();
            }
            m.game.record_position(stage, player);
            // The lead can already be standing on the continue point.
            let resumed = continues != m.score.continues;
            if let Some(p) = partner.as_deref_mut()
                && !paused
                && (resumed || before_story != player.actor.position)
            {
                let warp = if resumed {
                    p.selected(m, |p, m| m.prepare_continue(&mut p.player))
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
            }
            display.wind.region(player.actor.position);
            display.wind.partner_region(
                partner
                    .as_deref()
                    .filter(|p| p.separate_view(m))
                    .map(|p| p.player.actor.position),
            );
            objects.cut = story.as_ref().map_or(0, |s| s.director.playback.actors.0);
            if !paused && m.game.cutscene_status & 1 == 0 {
                let position = player.actor.position.into();
                let visibility = streaming.layout.visibility(
                    stage,
                    position,
                    m.game.cutscene_status,
                    m.game.judgment,
                    0,
                );
                display.lights = display.environment.lights(position, visibility.areas);
                m.particles
                    .stage
                    .select(&display.environment, visibility.areas, &display.lights);
                display
                    .flicker
                    .tick(&mut display.lights, |n| m.random.integer(n, timer()));
            }
            let other = partner
                .as_deref_mut()
                .filter(|p| p.visible)
                .map(|p| &mut p.player);
            objects.tick_players(stage, streaming, (player, other), roster, m, timer);
            objects.background(stage, roster, player.actor.position, &display.lights, m);
        }
        if !m.game.event_active && (paused || m.game.player_pauses != 0) {
            let view = story
                .as_ref()
                .and_then(Story::projection)
                .unwrap_or_else(|| camera.projection(&m.quake));
            let other = partner.as_deref().and_then(|p| p.projection(m));
            m.particles.pause_sprites(view, other, &mut m.random, timer);
        }
        if !paused {
            if m.game.player_pauses == 0
                && !m.game.event_active
                && *phase == Phase::Running
                && let Some(round) = round
            {
                round.tick_product(m, port, camera.scripted());
            }
            if *phase != Phase::Player && m.game.player_pauses == 0 {
                if !m.game.event_active {
                    roster.tick_master(data, m, &player.actor)?;
                    if let Some(p) = partner.as_deref_mut() {
                        p.enemy_distance = 2000.;
                    }
                }
                roster.tick_all(data, stage, player, partner.as_deref_mut(), m, timer)?;
            }
            if matches!(phase, Phase::Objects | Phase::Running) {
                animals.tick(stage, &player.actor, m, timer);
            }
            if !m.game.event_active && m.game.player_pauses == 0 {
                player.check_bow(data)?;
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
                    m.run_items(
                        stage,
                        data,
                        player,
                        Some(roster),
                        partner.as_deref_mut(),
                        timer,
                    )?;
                }
            }
            if *phase == Phase::Player {
                m.quake.tick(&mut m.random, timer);
            } else {
                camera.tick((player, roster), &data.camera, stage, port, m, timer)?;
                if let Some(p) = partner.as_deref_mut().filter(|p| p.visible) {
                    p.selected(m, |p, m| {
                        p.camera.tick(
                            (&p.player, roster),
                            &p.data.camera,
                            stage,
                            second_port,
                            m,
                            timer,
                        )
                    })?;
                }
            }
            if !m.game.event_active && m.game.player_pauses == 0 {
                for actor in roster.actors_mut().chain(std::iter::once(&mut *player)) {
                    actor.update_cord();
                }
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
                m.tick_assassinations();
                if let Some(p) = partner.as_deref_mut() {
                    p.selected(m, |_, m| m.tick_assassinations());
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
                let scene = crate::particles::Scene {
                    display,
                    player,
                    partner_view: partner.as_deref().and_then(|p| p.projection(m)),
                    partner: partner
                        .as_deref()
                        .filter(|p| p.separate_view(m))
                        .map(|p| &p.player),
                    cast: story.as_ref().map(|s| &s.cast),
                };
                m.run_particles(stage, data, projection, Some(scene), timer);
                if let Some(p) = partner.as_deref_mut().filter(|p| p.visible) {
                    p.player.update_cord();
                }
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
            animals.tick(stage, &player.actor, m, timer);
        }
        if let Some(tutorial) = tutorial {
            tutorial.late(m, player, timer);
        }
        display.hud.queue(m, roster);
        if let Some(p) = partner {
            p.hud.queue(m, roster);
        }
        self.tick_maps();
        self.finish_display(timer);
        Ok(())
    }

    fn finish_display(&mut self, timer: &mut impl FnMut() -> u16) {
        let Self {
            camera,
            story,
            stage,
            display,
            objects,
            animals,
            streaming,
            mission: m,
            player,
            partner,
            roster,
            phase,
            ..
        } = self;
        let mut partner = partner.as_deref_mut();
        let paused = m.game.paused;
        m.tick_clash_flash(paused || m.game.player_pauses != 0, m.game.shutdown());
        if let Some(story) = story {
            let screen = &mut story.director.playback.screen;
            if std::mem::take(&mut screen.stage_fog) {
                display.fog = crate::scenery::FogState::new(&display.environment);
                if let Some(p) = partner.as_deref_mut() {
                    p.fog = display.fog;
                }
            }
            if let Some(alpha) = screen.blur.take() {
                display.fog.current.blur[3] = alpha;
                display.fog.current.effects = screen.effects;
            }
        }
        if !paused {
            display.fog.advance();
        }
        if let Some(p) = partner.as_deref_mut() {
            if !p.separate_view(m) {
                // The authored scene has just one camera. Carry its current
                // blend through the partner's rejoin beside the story hero.
                p.fog = display.fog;
            } else if !paused {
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
        if !paused
            && !models_hidden
            && (m.mode != GameMode::Preview || m.game.cutscene_status & 1 != 0)
        {
            let projection = story
                .as_ref()
                .and_then(Story::projection)
                .unwrap_or_else(|| camera.projection(&m.quake));
            let scene = m.game.cutscene_status & 1 != 0;
            if let Some(spy) = objects.spy.as_deref_mut().filter(|s| s.visible) {
                display.advance(
                    crate::objects::Spy::RESOURCE,
                    &mut spy.model,
                    projection,
                    Ambient::Local,
                    m,
                    timer,
                );
            }
            for (slot, model) in animals.models_mut() {
                display.advance(slot, model, projection, Ambient::Local, m, timer);
            }
            if !scene || story.as_ref().is_some_and(|s| s.cast.player.visible) {
                let ambient = if let Some(s) = story.as_ref().filter(|_| scene) {
                    Ambient::Scene(
                        s.director
                            .playback
                            .screen
                            .material(&s.cast.player, &display.environment)
                            .ambient,
                    )
                } else {
                    Ambient::Actor(&player.actor)
                };
                display.advance(
                    display.archive(player.actor.model_resource),
                    &mut player.model,
                    projection,
                    ambient,
                    m,
                    timer,
                );
            }
            if scene {
                if let Some(story) = story {
                    for actor in story
                        .cast
                        .members
                        .iter_mut()
                        .rev()
                        .filter(|a| a.track.active && a.track.visible)
                    {
                        display.advance(
                            actor.archive,
                            &mut actor.model,
                            projection,
                            Ambient::Scene(
                                story
                                    .director
                                    .playback
                                    .screen
                                    .material(&actor.track, &display.environment)
                                    .ambient,
                            ),
                            m,
                            timer,
                        );
                    }
                }
            } else {
                if let Some(p) = partner.filter(|p| p.visible) {
                    display.advance(
                        p.archive(),
                        &mut p.player.model,
                        p.camera.projection(&p.quake),
                        Ambient::Actor(&p.player.actor),
                        m,
                        timer,
                    );
                }
                for slot in (0..roster.slot_count()).rev() {
                    if let Some(e) = roster.get_mut(slot).filter(|e| !e.state.sleep) {
                        display.advance(
                            e.unit.actor.model_resource,
                            &mut e.unit.model,
                            projection,
                            Ambient::Actor(&e.unit.actor),
                            m,
                            timer,
                        );
                    }
                }
                if let Some(e) = &mut roster.semimaru
                    && !e.state.sleep
                {
                    display.advance(
                        e.unit.actor.model_resource,
                        &mut e.unit.model,
                        projection,
                        Ambient::Actor(&e.unit.actor),
                        m,
                        timer,
                    );
                }
            }
        }
        if *phase == Phase::Running || m.mode == GameMode::Preview {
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
