//! Story CUTMAN task at priority 60.
pub mod cast;
mod story;
pub use story::Story;
mod gates;
mod lighting;
mod playback;
mod screen;
mod system;
pub use playback::Playback;
pub use screen::{Curtain, Layer, Light, Screen};
pub use system::Caption;

use crate::{
    Stage,
    audio::{BankRead, Event, Music},
    enemy::Roster,
    game::Request,
    mission::Mission,
    player::Player,
};
use tenchu_assets::{
    Result,
    kurenai::cutscene::{Program, Scene},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Phase {
    Setup,
    Waiting,
    Fade,
    ReadScene,
    ReadSound,
    Initialize,
    Playing,
    Finish,
    ReadStage,
    Resume,
    Final,
    Destroy,
    ReadVoice,
    ReadTitle,
    PrepareMusic,
    WaitMusic,
    WaitStage,
    ReadCutBank(BankRead),
    ReadStageBank(BankRead),
    ResumeReady,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Director {
    #[serde(skip)]
    pub program: Program,
    pub playback: Playback,
    pub scene: usize,
    pub phase: Phase,
    pub wait_flags: u16,
    pub next_flags: u16,
    pub flags: u32,
    pub sound_reuse: u8,
    pub music: Option<u16>,
}

pub(crate) fn stage_sounds(episode: i16) -> bool {
    matches!(episode, 0 | 3 | 4 | 11..=13 | 15 | 18..)
}

impl Director {
    /// Begin with the scene archive and character resources resident.
    pub fn new(program: Program, m: &mut Mission) -> Result<Self> {
        let scene = gates::initial(m.episode);
        if scene >= program.scenes.len() {
            return Err("Missing Kurenai opening scene".into());
        }
        m.game.cutscene_mode = 2;
        let phase = if stage_sounds(m.episode) {
            m.game.cutscene_status = 0;
            Phase::Waiting
        } else {
            m.game.cutscene_status = 0x30;
            m.game.hidden = true;
            Phase::Setup
        };
        Ok(Self {
            program,
            playback: Playback::default(),
            scene,
            phase,
            wait_flags: 0,
            next_flags: 0,
            flags: 0,
            sound_reuse: 0,
            music: None,
        })
    }

    pub fn current(&self) -> &Scene {
        &self.program.scenes[self.scene]
    }

    fn check_start(
        &mut self,
        m: &mut Mission,
        roster: &mut Roster,
        stage: &Stage,
        player: &Player,
        partner: Option<&Player>,
    ) -> Result<()> {
        if self.wait_flags & 1 == 0 {
            if self.next_flags & 2 != 0 {
                self.phase = Phase::Fade;
                return Ok(());
            }
            let Some(scene) = gates::select(m, roster, stage, player, partner) else {
                return Ok(());
            };
            if m.game.cutscene_mode == 1 {
                if scene >= self.program.scenes.len() {
                    return Err(format!("Invalid Kurenai story scene {scene}"));
                }
                self.scene = scene;
            }
        }
        let status = m.game.cutscene_shift(&player.actor);
        if status == 2 {
            return Ok(());
        }
        if (4..=8).contains(&status)
            || player.actor.warp_blocked()
            // Defer the same selected scene while the other hero finishes a
            // pair. Carry can enter before the offset link exists.
            || partner.is_some_and(|p| p.actor.action == 0x40 || !m.game.can_shift(&p.actor))
            || m.in_cutscene
            || m.game.continuing
        {
            self.wait_flags |= 1;
            m.game.cutscene_status |= 0x200;
            return Ok(());
        }
        self.wait_flags &= !1;
        m.game.cutscene_status &= !0x200;
        if self.current().definition.fade == 1 {
            m.game.fade.start(15, 0x40000000, 0);
        }
        m.map_control(true);
        m.game.timer_stopped = true;
        m.in_cutscene = true;
        self.phase = Phase::Fade;
        Ok(())
    }

    // CutReadSeTask falls through successful reads. Cases 0 and 1
    // explicitly return when reusing the preceding sound bank.
    fn read_sound(&mut self, m: &mut Mission) {
        if self.phase == Phase::ReadSound {
            m.game.hidden = true;
            m.game.cutscene_status = (m.game.cutscene_status & !4) | 1;
            self.flags = 2;
            // CutReadSeTask switches to camera 7 before waiting for
            // either sound bank. The previous scene may end on a
            // different background slot from the stage default.
            self.playback.screen.background = 0;
            for layer in &mut self.playback.screen.layers {
                layer.active = false;
            }
            m.game.sound(Event::Ambient(false));
            if self.next_flags & 4 != 0 || self.sound_reuse == 1 {
                self.phase = Phase::ReadTitle;
                return;
            }
            self.phase = Phase::ReadVoice;
        }
        if self.phase == Phase::ReadVoice {
            if m.game.stage_read_status & 2 != 0 {
                return;
            }
            self.phase = Phase::ReadTitle;
            if self.current().sound_reuse != 0 {
                return;
            }
            self.phase = Phase::ReadCutBank(BankRead::default());
        }
        if let Phase::ReadCutBank(read) = &mut self.phase {
            let number = self.program.scenes[self.scene].definition.cut_sound as u8;
            if !read.cutscene(|| {
                m.game.sound(Event::Cutscene {
                    block: m.episode as u8,
                    number,
                })
            }) {
                return;
            }
            self.phase = Phase::ReadTitle;
        }
        if self.phase == Phase::ReadTitle {
            m.game.sound(Event::BeginScene);
            self.next_flags &= !6;
            m.game.cutscene_status &= !0x30;
            self.phase = Phase::PrepareMusic;
        }
        if self.phase == Phase::PrepareMusic {
            if m.game.music_busy {
                return;
            }
            let music = self.current().definition.music;
            self.music = (music != u32::MAX && m.mode != crate::mission::GameMode::AllMissions)
                .then_some(music as u16);
            if let Some(track) = self.music {
                m.game.sound(Music::Once(track as u8));
            }
            self.phase = Phase::WaitMusic;
        } else if self.music.is_none() || !m.game.music_busy {
            // With no track, step 104 still returns before step 200.
            self.phase = Phase::Initialize;
        }
    }

    pub fn tick_start(
        &mut self,
        m: &mut Mission,
        roster: &mut Roster,
        stage: &Stage,
        player: &Player,
        partner: Option<&Player>,
        setup: bool,
    ) -> Result<()> {
        match self.phase {
            Phase::Setup if !setup => self.phase = Phase::Waiting,
            Phase::Waiting => self.check_start(m, roster, stage, player, partner)?,
            Phase::Fade if m.game.fade.finished() => {
                m.game.hidden = true;
                m.game.requests.push(Request::FadeMusic);
                m.game.cutscene_status &= !0x100;
                self.phase = if m.game.cutscene_mode == 1 {
                    Phase::ReadScene
                } else {
                    Phase::ReadSound
                };
            }
            Phase::ReadScene => {
                self.phase = if m.game.cutscene_mode == 2 {
                    Phase::Waiting
                } else {
                    Phase::ReadSound
                };
            }
            Phase::ReadSound
            | Phase::ReadVoice
            | Phase::ReadCutBank(_)
            | Phase::ReadTitle
            | Phase::PrepareMusic
            | Phase::WaitMusic => self.read_sound(m),
            _ => (),
        }
        Ok(())
    }
}
