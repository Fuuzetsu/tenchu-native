use super::{Body, Track, props::point};
use crate::{
    cutscene::Director,
    mission::{GameMode, Mission},
};
use glam::Vec3;
use tenchu_assets::{
    Result,
    kurenai::{Start, cutscene::Payload},
};

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub enum Cue {
    Voice(u16),
    Effect { kind: u16, bone: u8, position: Vec3 },
    KillSpark,
    Shape { slot: u8, shape: u32, frames: u8 },
}

impl Track {
    fn shape(&mut self, body: &mut Body<'_>, slot: u8, shape: u32, frames: u8) {
        let work = &mut body.model.shapes[usize::from(slot)];
        if slot < 2 {
            work.animate(shape as i16, false);
        } else {
            work.set(shape as i16, f32::from(frames));
        }
        self.cues.push(Cue::Shape {
            slot,
            shape,
            frames,
        });
    }

    fn end(&mut self, body: &mut Body<'_>, d: &Director, m: &mut Mission, arg: u32, w: &[u32]) {
        self.shape(body, 1, 2, 0);
        self.shape(body, 2, 0, 1);
        self.shape(body, 3, 0, 1);
        self.lights = [0, 0, 1, 0, 0];
        body.model.nearest_lights = [0; 2];
        if matches!(m.episode, 13 | 14) && d.scene == 0 && body.resource == 14 {
            self.cues.push(Cue::KillSpark);
            m.particles.kill_spark = true;
        }
        if self.index == 1 {
            body.set_equipment(body.resource >= 5);
            // Later commands on the same frame can still clear parts.
            body.all_missions(m);
        }
        self.restoring = true;
        let arg = if m.mode == GameMode::Preview { 1 } else { arg };
        match arg {
            3 => self.warp = self.saved,
            0 | 2 => {
                let mut warp = point(w);
                warp.position =
                    (Vec3::from(warp.position) + Vec3::from(d.current().origin)).to_array();
                body.model.lod = 1;
                if self.index == 1 {
                    m.game.save(0, body.id, warp);
                }
                self.warp = Some(warp);
            }
            _ => {
                let Start { position, yaw } = point(w);
                body.model.translation = position.into();
                body.model.angles.y = yaw;
            }
        }
    }

    pub(super) fn commands(
        &mut self,
        body: &mut Body<'_>,
        d: &Director,
        m: &mut Mission,
    ) -> Result<()> {
        let (cut, frame) = d.playback.actors;
        if frame < 0 {
            return Ok(());
        }
        if self.cut != cut {
            self.cut = cut;
            self.cursor = 0;
        }
        let scene = &d.program.scenes[d.playback.scene];
        let track = &scene.cuts[cut].tracks[self.index];
        while let Some(cmd) = track
            .get(self.cursor)
            .filter(|c| i32::from(c.frame) == frame)
        {
            let arg = cmd.argument();
            let op = cmd.opcode();
            let slot = arg as u16;
            match &cmd.payload {
                Payload::Motion { position, clip } => {
                    let origin = Vec3::from(scene.origin);
                    body.model
                        .scene_motion(clip, Vec3::from(*position) + origin, op == 0x11);
                    self.motion = Some((d.playback.scene, cut, self.cursor));
                    self.visible = true;
                }
                Payload::Words(w) => match op {
                    0x30 | 0x34 | 0x79 => {
                        let base = if d.sound_reuse == 1 { 3001 } else { 4001 };
                        let sample = if op == 0x79 {
                            *w.first().ok_or("Missing Kurenai mouth voice")? as u16
                        } else {
                            slot
                        };
                        let id = sample.wrapping_add(base);
                        self.cues.push(Cue::Voice(id));
                        m.game
                            .sound(crate::audio::Event::SceneVoice(id, self.index as u8));
                    }
                    0x12 => self.visible = false,
                    0x21..=0x24 => {
                        self.shape(body, op - 0x21, arg, if op >= 0x23 { 10 } else { 0 })
                    }
                    0x17..=0x19 | 0x45..=0x47 | 0x75..=0x77 => {
                        self.props.command(&d.program.props, op, arg, w)?
                    }
                    0x15 | 0x16 | 0x78 => {
                        let position = if op == 0x15 {
                            Vec3::ZERO
                        } else {
                            Vec3::from([w[0], w[1], w[2]].map(f32::from_bits))
                        };
                        let bone = if op == 0x16 { 0 } else { (arg >> 16) as u8 };
                        m.particles
                            .scene_effect(m.episode, self.index, body.model, slot, bone, position);
                        self.cues.push(Cue::Effect {
                            kind: slot,
                            bone,
                            position,
                        });
                    }
                    0x54 => {
                        let values = [
                            w[0] as i16,
                            (w[0] >> 16) as i16,
                            w[1] as i16,
                            (w[1] >> 16) as i16,
                            slot as i16,
                        ];
                        for (target, value) in self.lights.iter_mut().zip(values) {
                            if value >= 0 {
                                *target = value;
                            }
                        }
                        for (slot, value) in body.model.nearest_lights.iter_mut().zip(values) {
                            if value >= 0 {
                                *slot = u8::try_from(value).unwrap_or(u8::MAX);
                            }
                        }
                    }
                    0x56 => self.lights[4] = arg as i16,
                    0x62 => body.model.palette = slot as i8,
                    0x68 => {
                        self.restore |= 2;
                        body.model.parts |= 1_u32.wrapping_shl(slot.into());
                    }
                    0x69 => {
                        self.restore &= !2;
                        body.model.parts &= !1_u32.wrapping_shl(slot.into());
                    }
                    0x50 => {
                        self.restore |= 1;
                        *body.weapon = (*body.weapon | 1) & !8;
                    }
                    0x51 => {
                        self.restore &= !1;
                        *body.weapon = (*body.weapon & !1) | 8;
                    }
                    0x40 => self.end(body, d, m, arg, w),
                    _ => return Err(format!("Unsupported Kurenai character command {op:#x}")),
                },
                Payload::Camera(_) => return Err("Camera on Kurenai actor track".into()),
            }
            self.cursor += 1;
        }
        Ok(())
    }
}
