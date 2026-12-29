//! Game tasks from player activation onwards, with stage and character data resident.
mod display;
use crate::{
    Assets, Stage,
    camera::Camera,
    cutscene::Story,
    enemy::Roster,
    input::Port,
    items::Rack,
    mission::{GameMode, Mission},
    player::{Control, Player, Resources},
    projection::Projection,
    streaming::Streaming,
};
pub use display::Display;
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{items::ItemMap, player::Hero},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Player,
    Enemies,
    Objects,
    Running,
}

pub struct World {
    pub stage: Stage,
    pub display: Display,
    pub streaming: Streaming,
    pub story: Option<Story>,
    pub camera: Camera,
    pub data: Resources,
    pub mission: Mission,
    pub player: Player,
    pub roster: Roster,
    pub show_hud: bool,
    phase: Phase,
    placements: Option<(ItemMap, Rack)>,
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
        let stage = assets.stage(episode)?;
        let mut data = Resources::load(assets, hero)?;
        let layout = assets.enemy_layout(episode, pattern)?;
        data.load_enemies(assets, &layout)?;
        let mut player = Player::new(&data, stage.start)?;
        player.model.palette = data.definition.palette;
        let mut mission = mission;
        mission.game.stage_read_status = 1;
        mission.equip_loadout(&data.items, &mut player.actor, costume);
        let placements = Some((assets.item_map(episode, pattern)?, rack.clone()));
        let costumes = mission.costumes;
        let story =
            if episode < 18 && matches!(mission.mode, GameMode::Story | GameMode::AllMissions) {
                Some(Story::load(assets, &mut mission, costumes)?)
            } else {
                None
            };
        Ok(Self {
            story,
            display: Display::new(
                assets.environment(&stage)?,
                crate::hud::Hud::load(assets, player.actor.maximum_life)?,
            ),
            streaming: Streaming::new(assets, &stage)?,
            stage,
            camera: Camera::new(&player, &data.camera),
            data,
            mission,
            player,
            roster: Roster::pending(layout)?,
            show_hud: true,
            phase: Phase::Player,
            placements,
        })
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
        mut control: Control,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let Self {
            camera,
            story,
            stage,
            display,
            streaming,
            data,
            mission: m,
            player,
            roster,
            phase,
            placements,
            show_hud,
        } = self;
        if *phase == Phase::Running && !m.game.paused {
            let scene = story.as_ref().filter(|_| m.game.cutscene_status & 1 != 0);
            let bg = scene.map(|s| s.director.playback.screen.background);
            let eye = scene
                .and_then(Story::projection)
                .map_or_else(|| camera.view().eye, |p| p.eye);
            display.fog.select(&display.environment, eye.into(), bg);
        }
        m.hit_events.clear();
        m.game.requests.clear();
        let paused = m.game.paused;
        if !paused {
            if *phase == Phase::Running && !m.game.timer_stopped {
                m.stage_ticks = m.stage_ticks.wrapping_add(1);
            }
            // EnemyHitTask is created by gameDirectGame after its own priority has passed.
            m.quake.eye = Some(camera.view().eye);
            if *phase != Phase::Player {
                m.combat.contacts(m.game.flags);
            }
            match phase {
                Phase::Player => {
                    if stage.episode < 21 && crate::cutscene::stage_sounds(m.episode) {
                        m.game.fade.start(60, 0x20000001, 0);
                    } else {
                        m.game.fade.remaining = -1;
                    }
                    m.register_player(&mut player.actor);
                    player.store_pose(data, m);
                    if stage.episode >= 21 {
                        m.game.flags |= 1;
                    }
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
                    let (map, rack) = placements.take().unwrap();
                    m.items.start_placements(map, &rack)?;
                }
                Phase::Running => (),
            }
            if *phase != Phase::Player && !m.game.event_active {
                roster.tick_stealth_event(data, player, m, false)?;
                display
                    .hud
                    .tick_items(m, player, &data.items, *show_hud, port.repeat)?;
                m.lock_gauge.tick(roster);
                display.hud.tick(m, *show_hud, timer);
                if let Some(sky) = &display.environment.sky {
                    display.sky.tick(sky);
                }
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
                        display.hud.reset_enemies();
                    }
                }
                roster.init_semimaru(data, m, &mut |_| true)?;
                roster.tick_semimaru(data, stage, player, m, timer)?;
                let first = m.hit_events.len();
                control.view = camera.view();
                control.port = 0;
                control.judgment = m.game.judgment;
                control.stage_read_status |= m.game.stage_read_status;
                control.stage_load_paused |= streaming.load_pause;
                control.gimmick_flags |= streaming.gimmicks;
                if let Some(story) = story
                    && story.cast.player.active
                {
                    story.cast.tick_player(player, data, &story.director, m)?;
                } else {
                    player.tick_actor(data, stage, port, control, m, timer)?;
                    if m.game.cutscene_status & 1 != 0
                        && let Some(story) = story
                    {
                        story.cast.start_player(player, data)?;
                    }
                }
                roster.apply_responses(data, m, first)?;
                if let Some(story) = story {
                    story.cast.tick_members(player, &story.director, m)?;
                }
            }
        }
        if *phase != Phase::Player && stage.episode < 21 {
            m.tick_episode(player, roster, data, stage, *show_hud, camera.scripted())?;
            m.tick_story_control(stage, data, player, port)?;
            if m.game
                .requests
                .contains(&crate::game::Request::ClearBattleEffects)
            {
                display.hud.reset_enemies();
            }
            m.story_requests(data, player, roster)?;
        }
        if matches!(phase, Phase::Objects | Phase::Running) {
            streaming.tick(
                stage,
                data,
                player,
                m,
                story.as_ref().is_some_and(Story::reading),
            )?;
            m.game.record_position(stage, player);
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
                display
                    .flicker
                    .tick(&mut display.lights, |n| m.random.integer(n, timer()));
            }
        }
        if !paused {
            if *phase != Phase::Player {
                if !m.game.event_active {
                    roster.tick_master(data, m, &player.actor)?;
                }
                roster.tick_all(data, stage, player, m, timer)?;
            }
            if !m.game.event_active {
                player.check_bow(data)?;
                m.tick_swarms(timer);
                for actor in roster.actors_mut().chain(std::iter::once(&mut *player)) {
                    actor.weapons.update(&actor.model, &data.weapons);
                }
                if let Some(story) = story {
                    story.cast.tick_objects(player, data, m);
                    let play = &mut story.director.playback;
                    play.screen.tick_curtains(play.cut, m.game.cutscene_status);
                }
                if matches!(phase, Phase::Objects | Phase::Running) {
                    m.run_items(stage, data, player, Some(roster), timer)?;
                }
            }
            if *phase == Phase::Player {
                m.quake.tick(&mut m.random, timer);
            } else {
                camera.tick((player, roster), &data.camera, stage, port, m, timer)?;
            }
            if !m.game.event_active {
                for actor in roster.actors_mut().chain(std::iter::once(&mut *player)) {
                    actor.update_cord();
                }
                m.tick_area_hits(&player.actor, false);
                let projection = story
                    .as_ref()
                    .and_then(Story::projection)
                    .unwrap_or_else(|| camera.projection(&m.quake));
                m.tick_particles(stage, data, projection, timer);
                if *phase == Phase::Running {
                    m.tick_stealth_indicator(player, data, stage, *show_hud);
                }
            }
            *phase = match phase {
                Phase::Player => Phase::Enemies,
                Phase::Enemies => Phase::Objects,
                Phase::Objects | Phase::Running => Phase::Running,
            };
        }
        display.hud.queue(m, roster);
        m.tick_clash_flash(paused, false);
        if !paused {
            display.fog.advance();
        }
        m.game.fade.tick(paused);
        m.total_count = m.total_count.wrapping_add(1);
        Ok(())
    }
}
