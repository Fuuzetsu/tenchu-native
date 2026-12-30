use super::{Director, Mission, Playback, Request, Result, Scene};
use crate::{
    audio::{Event, Music},
    math::wrap,
    mission::GameMode,
};
use glam::Vec3;
use std::f32::consts::PI;
use tenchu_assets::kurenai::{cutscene::Payload, player::Hero};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Caption {
    pub index: usize,
    pub x: i16,
    pub y: i16,
}

impl Playback {
    pub(super) fn clear_text(&mut self) {
        self.flags &= !0x22;
        self.captions = [None; 2];
    }

    fn camera(&mut self, scene: &Scene) {
        if self.roll_frames > 0 {
            self.roll = wrap(self.roll + self.roll_step);
            self.roll_frames -= 1;
        }
        if let Some((cut, index)) = self.samples
            && let Payload::Camera(frames) = &scene.cuts[cut].tracks[0][index].payload
            && let Some(frame) = frames.get(self.sample)
        {
            let origin = Vec3::from(scene.origin);
            self.eye = Vec3::from(frame.eye) + origin;
            self.target = Vec3::from(frame.target) + origin;
            self.sample += 1;
        }
    }
}

impl Director {
    pub(super) fn system(&mut self, m: &mut Mission, hero: Hero) -> Result<()> {
        let p = &mut self.playback;
        let scene = &self.program.scenes[self.scene];
        let last = p.cut == Playback::last(scene);
        let g = &mut m.game;
        let track = &scene.cuts[p.cut].tracks[0];
        while let Some(cmd) = track
            .get(p.cursor)
            .filter(|c| i32::from(c.frame) == p.frame)
        {
            let arg = cmd.argument();
            let op = cmd.opcode();
            let words: &[u32] = match &cmd.payload {
                Payload::Words(words) => words,
                Payload::Camera(_) => &[],
                Payload::Motion { .. } => return Err("Motion on Kurenai system track".into()),
            };
            match op {
                0 => {
                    p.samples = Some((p.cut, p.cursor));
                    p.sample = 0;
                }
                6 => p.clear_text(),
                0x74 => {
                    let index = arg as u16 as usize;
                    if index < scene.captions.len() {
                        p.captions[usize::from(p.captions[0].is_some())] = Some(Caption {
                            index,
                            x: (words[0] >> 16) as i16,
                            y: words[0] as i16,
                        });
                    }
                    p.flags |= 2;
                }
                1 | 2 | 0x1a | 0x1b | 0x88 if last => (),
                1 | 2 | 0x1a | 0x1b => {
                    let mode = if matches!(op, 1 | 0x1a) {
                        0x20000000
                    } else {
                        0x40000000
                    };
                    let white = op >= 0x1a;
                    g.fade.start(
                        arg as i32,
                        mode | u32::from(white),
                        if white { 0xffffff } else { 0 },
                    );
                }
                0x88 => {
                    let mut mode = if arg & 0x10000 != 0 {
                        0x20000000
                    } else {
                        0x40000000
                    };
                    if arg & 0x20000 != 0 {
                        mode |= 0x80000000;
                    }
                    g.fade.start((arg & 0xffff) as i32, mode, words[0]);
                }
                0x30 | 0x31 | 0x34 | 0x64 => {
                    let voice = if op == 0x64 { (arg >> 16) as u8 } else { 17 };
                    let base = if self.sound_reuse == 1 { 3001 } else { 4001 };
                    if op == 0x31 {
                        g.sound(Event::Reserve(voice));
                    }
                    g.sound(Event::SceneVoice((arg as u16).wrapping_add(base), voice));
                }
                0x32 => g.sound(Event::StopVoice(17)),
                0x37 => g.requests.push(Request::FadeMusic),
                0x38 => g.sound(Music::Once(arg as u8)),
                0x39 => g.requests.push(Request::StopMusic),
                0x36 if m.mode != GameMode::Preview || !(10..=25).contains(&(arg as u16)) => {
                    let mut music = arg as u8;
                    if m.mode == GameMode::AllMissions && matches!(music, 22 | 23) {
                        music = if hero == Hero::Rin { 22 } else { 23 };
                    }
                    g.requests.push(Request::LoopMusic(music));
                }
                0x41 => g.cutscene_status |= 4,
                0x42 if m.mode != GameMode::Preview => {
                    m.evaluation.stage_clear_ticks = m.stage_ticks;
                    g.cutscene_status = 9;
                    g.hidden = true;
                }
                0x36 | 0x42 => (),
                0x67 => {
                    g.cutscene_status &= !0x80;
                    g.sound(Event::StopVoice(17));
                }
                0x6f => {
                    g.cutscene_status |= 0x80;
                    p.narration = arg as u16;
                }
                0x70 => self.next_flags |= 2,
                0x72 => self.next_flags |= 6,
                0x7d => m.hit_events.push(crate::mission::HitEvent::Rumble {
                    pulse: crate::input::Pulse::Cutscene,
                    port: 0,
                    small: arg as i16,
                    large: (words[0] >> 16) as i16,
                    frames: i32::from(words[0] as u16),
                }),
                0x7e => {
                    p.roll_frames = arg;
                    p.roll_step = PI * f32::from_bits(words[0]) / 180.;
                    if arg > 1 {
                        p.roll_step = wrap(p.roll_step / arg as f32);
                    }
                }
                0x7f => {
                    p.roll_frames = 0;
                    p.roll = 0.;
                }
                0x8b => {
                    g.fade.remaining = 0;
                    g.fade.mode = 0x40000000;
                    g.fade.color = 0;
                    g.fade.alpha = 0.;
                    self.wait_flags |= 4;
                    p.wait_mask |= 1_u32.wrapping_shl(arg);
                    g.stage_events |= p.wait_mask;
                    g.sound(Event::StopSceneVoices);
                    g.requests.push(Request::StopMusic);
                }
                _ => p.screen.command(p.cut, op, arg, words)?,
            }
            p.cursor += 1;
        }
        p.camera(scene);
        Ok(())
    }
}
