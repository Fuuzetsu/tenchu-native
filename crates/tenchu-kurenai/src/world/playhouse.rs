//! Gallery playback runs the museum controller without the mission tasks.
use super::{Story, World};
use crate::{
    Assets,
    combat::weapon::Weapons,
    cutscene::Phase,
    input::{L2, Port},
    mission::{GameMode, Mission},
    random::Random,
    save::Save,
};
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{cutscene::Selection, player::Hero},
};

pub struct Playhouse {
    pub world: World,
    selection: Selection,
    release: Option<u8>,
}

pub(super) fn background_mask(episode: u8, story: Option<&Story>) -> u32 {
    if matches!(episode, 16 | 17)
        && let Some(s) = story
        && s.director.scene == 4
    {
        if s.director.playback.actors.0 < 3 {
            0x103
        } else {
            0xc483c
        }
    } else {
        0x7fff_ffff
    }
}

impl World {
    pub fn background_mask(&self, player: [f32; 3]) -> u32 {
        if self.mission.game.fade.models_hidden() {
            return 0;
        }
        if self.mission.mode == GameMode::Preview {
            return background_mask(self.stage.episode, self.story.as_ref());
        }
        let g = &self.mission.game;
        let cut = self
            .story
            .as_ref()
            .map_or(0, |s| s.director.playback.actors.0);
        self.streaming
            .layout
            .visibility(&self.stage, player, g.cutscene_status, g.judgment, cut)
            .background
    }
}

impl Playhouse {
    pub fn load(
        assets: &Assets<impl ReadAt>,
        save: &Save,
        unlock: u8,
        held: u16,
        random: Random,
    ) -> Result<Self> {
        let selection = assets.playhouse(unlock)?;
        let episode = selection.episode;
        let hero = Hero::for_episode(episode).ok_or("Invalid Kurenai gallery hero")?;
        let progress = &save.game.characters[hero as usize];
        let costume = if progress.selected_costume == 4
            || (held & L2 != 0 && progress.stock[34 + hero as usize] != -1)
        {
            2
        } else {
            save.game.costumes()[hero as usize]
        };
        let mut m = Mission::new(episode.into(), 1);
        m.mode = GameMode::Preview;
        m.random = random;
        save.apply(&mut m);
        let world = World::load(assets, hero, 0, m, costume, &save.loadout(hero).rack)?;
        let mut preview = Self {
            world,
            selection,
            release: None,
        };
        preview.begin(assets)?;
        Ok(preview)
    }

    fn install(
        assets: &Assets<impl ReadAt>,
        world: &mut World,
        selection: &Selection,
    ) -> Result<()> {
        let stream = &mut world.streaming;
        for b in assets.playhouse_blocks(&world.stage, selection)? {
            stream
                .resident
                .load(&stream.layout, b.bank, b.file, b.block, b.evictions);
        }
        Ok(())
    }

    fn begin(&mut self, assets: &Assets<impl ReadAt>) -> Result<()> {
        let w = &mut self.world;
        w.streaming.resident = Default::default();
        w.streaming.animations = Default::default();
        Self::install(assets, w, &self.selection)?;
        if self.release.is_some() {
            // SelCutSceneBackReadTask reuses the episode archive for a
            // chained cut, then recreates the stage tasks in steps 53–62.
            let env = &w.display.environment;
            w.objects.cloth = Default::default();
            w.mission.particles.stage =
                crate::particles::StageEffects::new(w.stage.episode, env, true);
            w.display.fog = crate::scenery::FogState::new(env);
            w.display.wind = crate::wind::Wind::new(w.stage.episode);
            w.display.sky = Default::default();
        }
        let d = &mut w
            .story
            .as_mut()
            .ok_or("Missing Kurenai museum program")?
            .director;
        if self.selection.scene >= d.program.scenes.len() {
            return Err("Invalid Kurenai museum scene".into());
        }
        d.scene = self.selection.scene;
        d.phase = Phase::ReadSound;
        // CutReadMuseum recreates the track-one actor for each chained scene.
        w.player.model.parts = w.data.rigs[&w.data.definition.model].parts;
        w.player.weapons = Weapons::new(w.data.definition.weapon)?;
        let m = &mut w.mission;
        m.in_cutscene = true;
        m.game.hidden = true;
        m.game.stage_events = 0;
        m.game.cutscene_status = 0x30;
        w.show_hud = false;
        w.objects.areas = [self.selection.areas; 2];
        w.objects.moon_areas = w.objects.areas;
        let ep = self.selection.episode;
        if matches!(ep, 16 | 17) {
            assets.change_sky(
                &mut w.display.environment,
                ep,
                usize::from(self.selection.scene < 4),
            )?;
        }
        w.display.lights.clear();
        m.particles
            .stage
            .select_groups(&w.display.environment, self.selection.areas);
        self.release = None;
        Ok(())
    }

    /// True when the menu can resume at the selected thumbnail.
    pub fn tick(
        &mut self,
        assets: &Assets<impl ReadAt>,
        port: &Port,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<bool> {
        let w = &mut self.world;
        w.sample_sound_view();
        w.mission.hit_events.clear();
        w.mission.game.requests.clear();
        if let Some(remaining) = &mut self.release {
            if *remaining > 0 {
                // modelListDisplay still runs on each hidden release field.
                w.display.highlight = w.mission.random.weapon_highlights(timer);
                *remaining -= 1;
                return Ok(false);
            }
            let flags = w.story.as_ref().unwrap().director.next_flags;
            if let Some(next) = self.selection.next
                && flags & 2 != 0
            {
                self.selection = assets.playhouse_scene(self.selection.episode, next)?;
                let costumes = w.mission.costumes;
                let mut story = Story::load(assets, &mut w.mission, costumes)?;
                // CutReadStageSeTask retains opcode 0x72's voice-bank bit.
                story.director.next_flags = flags & !2;
                w.story = Some(story);
                self.begin(assets)?;
                let w = &mut self.world;
                w.display.highlight = w.mission.random.weapon_highlights(timer);
                return Ok(false);
            }
            return Ok(true);
        }
        let views = w.request_views();
        let story = w.story.as_mut().unwrap();
        let m = &mut w.mission;
        m.particles.stage.initialize(
            &w.display.environment,
            &w.data.effects,
            &mut m.random,
            timer,
        );
        if matches!(story.director.phase, Phase::Initialize | Phase::Playing) {
            let play = &story.director.playback;
            w.display.fog.select(
                &w.display.environment,
                play.eye.into(),
                Some(play.screen.background),
            );
        }
        w.display.wind.tick(&mut m.random, timer);
        if let Some(sky) = &w.display.environment.sky {
            w.display.sky.tick(sky);
        }
        story.tick(
            m,
            (&w.player, None, &mut w.roster),
            &w.stage,
            port,
            w.data.definition.hero,
            false,
        )?;
        let d = &mut story.director;
        if story.cast.player.active {
            story.cast.tick_player(&mut w.player, &w.data, d, m)?;
        } else if d.phase == Phase::Initialize {
            story.cast.start_player(&mut w.player, &w.data)?;
        }
        story.cast.tick_members(&mut w.player, d, m)?;
        w.player
            .weapons
            .update(&w.player.model, &w.data.weapons, m.total_count);
        story.cast.tick_objects(&w.player, &w.data, m);
        story.lights(&mut w.display.lights, &mut m.particles.stage);
        let d = &mut story.director;
        w.objects.cut = d.playback.actors.0;
        d.playback
            .screen
            .tick_layers(d.playback.cut, m.game.cutscene_status);
        if d.phase == Phase::Resume {
            m.game.cutscene_status &= !0x19;
            m.game.hidden = true;
            self.release = Some(30);
        }
        match w.stage.episode {
            7 | 8 => w
                .streaming
                .tick_gallery(&w.data, &mut w.player, m, story.reading())?,
            16 | 17 => m.game.stage_events &= !8,
            _ => (),
        }
        let view = w.projection();
        w.mission.run_particles(
            &w.stage,
            &w.data,
            view,
            Some(crate::particles::Scene {
                display: &w.display,
                roster: &w.roster,
                player: &w.player,
                partner_view: None,
                partner: None,
                suspended_partner: None,
                cast: w.story.as_ref().map(|s| &s.cast),
            }),
            timer,
        );
        w.finish_display(views, timer);
        Ok(false)
    }
}
