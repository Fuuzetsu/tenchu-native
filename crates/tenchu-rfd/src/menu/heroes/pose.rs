//! A requested pose stays latched while the transition blends into a loop.
use super::*;

const CONFIRM: usize = 4;
const HOLD: u32 = 1;
const FINISHED: u32 = 4;

pub(super) struct Figure {
    hero: usize,
    requested: Option<usize>,
    playing: usize,
    blending: bool,
}

impl Figure {
    pub(super) fn new(hero: usize) -> Self {
        Self {
            hero,
            requested: None,
            playing: 0,
            blending: false,
        }
    }

    fn track(&self, pose: usize, japanese: bool) -> u32 {
        if pose == CONFIRM {
            if japanese && self.hero == 2 {
                17
            } else {
                2 + self.hero as u32 * 5
            }
        } else {
            3 + self.hero as u32 * 5 + pose as u32
        }
    }
}

impl<S: ReadAt> Tick<'_, '_, S> {
    fn confirm(&mut self, id: u32, hero: usize) -> Result<()> {
        for (channel, key) in [(0, 4), (1, 6)] {
            self.host.request(
                self.ram,
                op::BlendChannel,
                [id, channel, key, 10f32.to_bits()],
            )?;
        }
        let sounds: &[(u16, u16, u32)] = match hero {
            0 => &[(41, 2, 40), (57, 3, 73)],
            1 => &[(41, 2, 12), (62, 3, 25), (41, 4, 15), (62, 5, 28)],
            _ => &[],
        };
        for &(id, channel, delay) in sounds {
            self.schedule(Kind::Sound {
                id,
                channel,
                start: self.input.time,
                delay,
            })?;
        }
        Ok(())
    }

    fn idle(&mut self, id: u32, figure: &mut Figure) -> Result<()> {
        let hero = figure.hero;
        let japanese = self.input.region == 0;
        let pose = self.menu.pose[hero];
        if figure.requested != Some(pose) {
            figure.requested = Some(pose);
            figure.playing = pose;
            self.play(id, op::ExternalMotion, figure.track(pose, japanese))?;
            if pose == CONFIRM {
                self.confirm(id, hero)?;
            }
        }
        self.light(id, hero + 2)?;
        let complete = if figure.blending {
            let transform = motion::step::placement(self.ram, id, true)?;
            self.edit(id, |m| m.transform = transform)?;
            if self.play(id, op::Pose, 0)? {
                figure.blending = false;
            }
            false
        } else {
            self.play(id, op::AdvanceModel, 0)?
        };
        let model: Model = self.ram.read(id)?;
        if pose == CONFIRM && model.motion_frame >= [35., 10., 20.][hero] {
            self.menu.armed[hero] = true;
        }
        if complete || model.motion_frame == model.last_frame || model.motion_flags & FINISHED != 0
        {
            match figure.playing {
                CONFIRM => self.menu.signals |= CONFIRMED,
                0 | 1 => {
                    self.play(
                        id,
                        op::ExternalMotion,
                        figure.track(figure.playing, japanese),
                    )?;
                }
                transition => {
                    let frames = [[8, 20], [5, 1], [1, 1]][hero][transition - 2];
                    figure.playing = usize::from(transition == 2);
                    self.edit(id, |m| m.motion_flags &= !16)?;
                    motion::blend_duration(self.ram, self.input.motion, frames)?;
                    self.play(
                        id,
                        op::BlendExternal,
                        figure.track(figure.playing, japanese),
                    )?;
                    self.edit(id, |m| {
                        m.motion_flags &= !0x300;
                        m.frame = 0;
                        m.motion_frame = -100.;
                    })?;
                    figure.blending = true;
                }
            }
        }
        Ok(())
    }

    pub(super) fn figure(
        &mut self,
        task: u32,
        phase: &mut u16,
        figure: &mut Figure,
        redraw: bool,
    ) -> Result<bool> {
        let hero = figure.hero;
        let id = task + self.input.offsets[1];
        let visible = self.menu.visible & (1 << (hero + 10)) != 0;
        if redraw {
            if matches!(*phase, 13 | 100) && visible {
                self.draw(id, 2, true)?;
            }
            return Ok(true);
        }
        if *phase >= 1000 {
            return self.release(id, phase);
        }
        if self.menu.closing {
            *phase = 1000;
            return Ok(true);
        }
        match *phase {
            0 => *phase = 1,
            1 => {
                if self.host.request(
                    self.ram,
                    op::BeginAppearance,
                    [id, [2, 6, 9][hero], self.input.sources, 0],
                )? != 0
                {
                    *phase = 2;
                }
            }
            2 => {
                for joint in [&[5][..], &[5, 7], &[]][hero] {
                    self.schedule(Kind::Weapon {
                        hero,
                        parent: id,
                        joint: *joint,
                    })?;
                }
                *phase = 3;
            }
            3 => {
                self.edit(id, |m| {
                    m.detail = [128; 2];
                    m.rotation = [0.; 4];
                    m.position = stage::ORIGIN;
                })?;
                self.play(id, op::ExternalMotion, 3)?;
                self.play(id, op::AdvanceModel, 0)?;
                self.edit(id, |m| {
                    m.motion_flags |= HOLD;
                    m.nearest = [0, 1, 2, 0];
                })?;
                *phase = 4;
            }
            4 => *phase = 10,
            10 => {
                self.ram.write(task + 4, bytes_of(&self.input.redraw))?;
                self.host
                    .request(self.ram, op::PlayChannel, [id, 0, 0, 1])?;
                self.edit(id, |m| match hero {
                    0 => m.position[0] = 200.,
                    1 => m.position[0] = -200.,
                    _ => m.position = [0., 0., -60., 1.],
                })?;
                *phase = 12;
            }
            12 => {
                if self.menu.signals & ENTRANCE != 0 {
                    *phase = if hero == 2 { 100 } else { 13 }
                }
            }
            13 => {
                let step = if hero == 0 { -10. } else { 10. };
                self.edit(id, |m| {
                    m.position[0] += step;
                    if m.position[0] == 0. {
                        *phase = 14;
                    }
                })?;
                let pose = self.menu.pose[hero];
                let track = figure.track(pose, self.input.region == 0);
                if figure.requested != Some(pose) {
                    figure.requested = Some(pose);
                    self.play(id, op::ExternalMotion, track)?;
                }
                self.play(id, op::AdvanceModel, 0)?;
                let m: Model = self.ram.read(id)?;
                if m.motion_frame == m.last_frame {
                    self.play(id, op::ExternalMotion, track)?;
                }
                self.light(id, hero + 2)?;
                if visible {
                    self.draw(id, 2, true)?;
                }
            }
            14 => {
                self.menu.signals |= ARRIVED;
                *phase = 100;
            }
            _ => {
                self.idle(id, figure)?;
                if visible {
                    self.edit(id, |m| m.origin = m.position)?;
                    self.draw(id, 2, true)?;
                }
            }
        }
        Ok(true)
    }
}
