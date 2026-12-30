use super::{Director, Phase, cast::Cast};
use crate::{
    Assets, Stage,
    enemy::Roster,
    input::Port,
    mission::Mission,
    player::{Player, View},
    projection::Projection,
};
use glam::Vec2;
use tenchu_assets::{ReadAt, Result, kurenai::player::Hero};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Story {
    pub director: Director,
    pub cast: Cast,
    // Camera 7 and the level camera each retain their most recent
    // margins. None selects the stage preset on the next camera change.
    #[serde(skip)]
    pub(crate) inactive_margins: Option<[f32; 2]>,
}

impl Story {
    pub fn load(assets: &Assets<impl ReadAt>, m: &mut Mission, costumes: [u8; 2]) -> Result<Self> {
        let program = assets.cutscenes(m.episode as u8)?;
        let cast = Cast::load(assets, &program, costumes)?;
        Ok(Self {
            director: Director::new(program, m)?,
            cast,
            inactive_margins: None,
        })
    }

    // On G or I the victory flag is still queued. Elsewhere CutMaster may
    // already have selected that scene and be waiting for a teammate.
    // A shared Continue restarts the fight at its previous judgment.
    pub(crate) fn resume_team_battle(&mut self, m: &mut Mission) {
        let g = &mut m.game;
        if g.cutscene_status & 4 == 0 {
            return;
        }
        let (flag, scene) = match (m.episode, g.battle_step) {
            (7 | 8, 6) => (2, 4),
            (16 | 17, 2) => (2, 2),
            (16 | 17, 6) => (4, 3),
            _ => return,
        };
        g.stage_events &= !flag;
        if self.director.scene == scene && self.director.wait_flags & 1 != 0 {
            self.director.wait_flags &= !1;
            g.cutscene_status &= !0x200;
        }
    }

    pub fn reading(&self) -> bool {
        // The phase names the next callback. The read bit changes only
        // when that callback executes. CutReadBinTask finishes in one
        // invocation with resident archives.
        let d = &self.director;
        match d.phase {
            Phase::ReadScene => d.next_flags & 2 != 0,
            Phase::ReadStage => d.playback.stage_silenced,
            Phase::ReadVoice
            | Phase::ReadCutBank(_)
            | Phase::ReadTitle
            | Phase::WaitStage
            | Phase::Resume
            | Phase::ResumeReady
            | Phase::ReadStageBank(_) => true,
            _ => false,
        }
    }

    pub(crate) fn view(&self) -> Option<View> {
        if !matches!(self.director.phase, Phase::Playing | Phase::Finish) {
            return None;
        }
        let p = &self.director.playback;
        Some(View {
            eye: p.eye,
            target: p.target,
            ..View::default()
        })
    }

    pub fn projection(&self) -> Option<Projection> {
        Some(Projection::camera(
            self.view()?,
            640.,
            Vec2::splat(2048.),
            self.director.playback.roll,
        ))
    }

    pub(crate) fn tick(
        &mut self,
        m: &mut Mission,
        (player, partner, roster): (&Player, Option<&Player>, &mut Roster),
        stage: &Stage,
        port: &Port,
        hero: Hero,
        setup: bool,
    ) -> Result<()> {
        let d = &mut self.director;
        match d.phase {
            Phase::Setup
            | Phase::Waiting
            | Phase::Fade
            | Phase::ReadScene
            | Phase::ReadSound
            | Phase::ReadVoice
            | Phase::ReadCutBank(_)
            | Phase::ReadTitle
            | Phase::PrepareMusic
            | Phase::WaitMusic => d.tick_start(m, roster, stage, player, partner, setup),
            _ => d.tick_playback(m, hero, port),
        }
    }
}
