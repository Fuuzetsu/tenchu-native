use super::{Caption, Director, Mission, Phase, Result, Screen};
use crate::{
    audio::Event,
    game::Exit,
    input::{Port, START},
    mission::GameMode,
};
use glam::Vec3;
use tenchu_assets::kurenai::{cutscene::Scene, player::Hero};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Playback {
    pub scene: usize,
    pub cut: usize,
    pub frame: i32,
    /// Character tasks read the cut and frame from before the system update.
    pub actors: (usize, i32),
    pub eye: Vec3,
    pub target: Vec3,
    pub roll: f32,
    pub captions: [Option<Caption>; 2],
    pub(crate) show_captions: bool,
    pub narration: u16,
    pub screen: Screen,
    pub wait_mask: u32,
    pub(super) flags: u16,
    pub(super) cursor: usize,
    pub(super) samples: Option<(usize, usize)>,
    pub(super) sample: usize,
    pub(super) roll_frames: u32,
    pub(super) roll_step: f32,
    pub(super) stage_silenced: bool,
}

impl Playback {
    pub(super) fn last(scene: &Scene) -> usize {
        usize::from(scene.ends[0].max(scene.ends[1]))
    }

    fn advance(&mut self, scene: &Scene, m: &mut Mission, port: &Port) -> bool {
        self.frame += 1;
        if port.released & START != 0 {
            self.flags &= !8;
        }
        let last = Self::last(scene);
        let manual = self.cut < last && port.digital.held & START != 0 && self.flags & 8 == 0;
        let automatic = m.mode == GameMode::AllMissions
            && scene.definition.mission_skip == 2
            && self.flags & 0x10 == 0;
        if manual || automatic {
            self.flags |= 0x18;
            self.clear_text();
            m.game.cutscene_status &= !0x80;
            self.cut = if !scene.branching || usize::from(scene.skip_cut) < self.cut {
                m.game.hidden = true;
                last
            } else {
                usize::from(scene.skip_cut)
            };
            self.actors.1 = -1;
        } else if self.frame >= i32::from(scene.cuts[self.cut].duration) {
            if self.cut >= last {
                m.game.hidden = true;
                return true;
            }
            self.cut += 1;
        } else {
            return false;
        }
        self.frame = 0;
        self.cursor = 0;
        false
    }
}

impl Director {
    /// CutPlaySystemTask draws before advancing the cut, then once more
    /// in its exit callback. The actor cursor retains that earlier index.
    pub(crate) fn black_board(&self) -> bool {
        match self.phase {
            // A blocked 0x8b wait returns after submitting the board
            // but before latching the new cut for character tasks.
            Phase::Playing if self.wait_flags & 4 != 0 && !self.playback.show_captions => {
                self.playback.cut == Playback::last(self.current())
            }
            Phase::Playing | Phase::Finish => {
                self.playback.actors.1 >= 0
                    && self.playback.actors.0 == Playback::last(self.current())
            }
            Phase::ReadStage | Phase::Final => !self.playback.stage_silenced,
            _ => false,
        }
    }

    pub fn tick_playback(&mut self, m: &mut Mission, hero: Hero, port: &Port) -> Result<()> {
        let scene = &self.program.scenes[self.scene];
        self.playback.show_captions = false;
        match self.phase {
            Phase::Initialize => {
                self.playback = Playback {
                    scene: self.scene,
                    // The global cut index remains on the previous scene
                    // until CutPlaySystemTask begins processing frame zero.
                    actors: (self.playback.actors.0, -1),
                    eye: self.playback.eye,
                    target: self.playback.target,
                    ..Playback::default()
                };
                self.system(m, hero)?;
                if m.mode != GameMode::AllMissions {
                    m.game.hidden = false;
                }
                self.phase = Phase::Playing;
            }
            Phase::Playing => {
                self.flags &= !2;
                let p = &mut self.playback;
                if self.wait_flags & 4 != 0 {
                    if p.wait_mask & m.game.stage_events != 0 || m.game.stage_read_status != 1 {
                        return Ok(());
                    }
                    self.wait_flags &= !4;
                }
                p.actors = (p.cut, p.frame);
                if p.advance(scene, m, port) {
                    self.flags |= 4;
                    self.phase = Phase::Finish;
                }
                self.system(m, hero)?;
                self.playback.show_captions = true;
            }
            Phase::Finish => {
                self.playback.actors.0 = self.playback.cut;
                m.game.judgment = scene.definition.judgment;
                if m.mode == GameMode::Story {
                    let slot = m
                        .cutscene_unlock
                        .get_mut(usize::from(scene.definition.gallery_index))
                        .ok_or("Invalid Kurenai gallery index")?;
                    if *slot == -1 {
                        *slot = 0;
                    }
                }
                self.phase = if m.game.cutscene_status & 0x18 != 0 {
                    Phase::Final
                } else {
                    Phase::ReadStage
                };
            }
            Phase::ReadStage => {
                if !self.playback.stage_silenced {
                    self.playback.stage_silenced = true;
                    m.vibrate(crate::input::Pulse::Cutscene, 0, 0, 0);
                    m.game.sound(Event::StopSceneVoices);
                }
                self.playback.roll = 0.;
                m.game.hidden = true;
                if !m.game.music_busy {
                    self.phase = if m.game.stage_read_status == 1 {
                        Phase::Resume
                    } else {
                        Phase::WaitStage
                    };
                }
            }
            Phase::WaitStage if m.game.stage_read_status == 1 => {
                self.phase = Phase::Resume;
            }
            Phase::Resume if self.next_flags & 2 != 0 => {
                let next = scene.definition.next as usize;
                if next >= self.program.scenes.len() {
                    return Err(format!("Invalid Kurenai chained scene {next}"));
                }
                self.scene = next;
                self.phase = Phase::ReadScene;
                m.game.cutscene_mode = 2;
                if m.game.fade.remaining <= 0 {
                    m.game.fade.mode = 0x20000000;
                    m.game.fade.color = 0;
                    m.game.fade.alpha = 128.;
                }
            }
            Phase::Resume | Phase::ReadStageBank(_) | Phase::ResumeReady => {
                if self.phase == Phase::Resume && self.sound_reuse != 1 {
                    // File-level reuse returns from case 5 before case 100.
                    if scene.sound_reuse != 0 {
                        self.phase = Phase::ResumeReady;
                        return Ok(());
                    }
                    self.phase = Phase::ReadStageBank(Default::default());
                }
                if let Phase::ReadStageBank(read) = &mut self.phase
                    && !read.stage(|| {
                        m.game.sound(Event::Stage {
                            episode: m.episode as u8,
                            offset: scene.definition.stage_sound as u8,
                        })
                    })
                {
                    return Ok(());
                }
                m.game.sound(Event::Ambient(true));
                self.phase = Phase::Waiting;
                self.wait_flags = 0;
                m.in_cutscene = false;
                m.map_control(false);
                m.game.timer_stopped = false;
                m.game.cutscene_mode = 1;
                m.game.cutscene_status &= !0x19;
                m.game.fade.start(30, 0x20000000, 0);
                m.game.hidden = false;
            }
            Phase::Final => {
                if !self.playback.stage_silenced {
                    self.playback.stage_silenced = true;
                    m.game.sound(Event::StopSceneVoices);
                }
                if m.game.music_busy {
                    return Ok(());
                }
                m.game.skip_exit_fade = true;
                m.game.end = Some(if m.game.cutscene_status & 8 != 0 {
                    Exit::Results
                } else {
                    Exit::GameOver
                });
                self.flags = 1;
                self.phase = Phase::Destroy;
            }
            _ => (),
        }
        Ok(())
    }
}
