use super::*;
use std::f32::consts::FRAC_PI_2;

impl<S: ReadAt> Startup<'_, '_, S> {
    pub(super) fn lamps(&mut self) -> Result<()> {
        let f = self.f;
        let n = match f.stage {
            3 => 9,
            6 => 10,
            29 => 7,
            _ => unreachable!(),
        };
        for i in 0..n {
            let data = &self.host.files.regions.scenery;
            let lamp = match f.stage {
                3 => data.lamps3[i],
                6 => data.lamps6[i],
                _ => data.lamps29[i],
            };
            let task = self.task(*b"ANDO", 460, f.hanging, f.draw_prop)?;
            self.put(task + 34, u16::from(f.stage != 6 && i + 1 == n))?;
            if f.stage != 6 {
                self.put(task + 44, lamp.mask)?;
            }
            self.load(task + 52, lamp.file)?;
            self.put(task + 52 + 112, lamp.at)?;
        }
        Ok(())
    }

    pub(super) fn background(&mut self, index: usize) -> Result<()> {
        let masks = self.host.files.regions.scenery.backgrounds[index];
        let count = self.ram.read::<u32>(self.host.sky_data.blocks)?;
        if count > masks.len() as u32 {
            return Err("Invalid RFD background block count".into());
        }
        let callback = crate::tasks::callback(op::Background);
        let task = self.host.tasks.schedule(
            self.ram,
            &mut self.host.pool,
            Spec {
                label: *b"BgCl",
                priority: 7000,
                group: 2,
                size: 40 + 16 * 0x604,
                callback,
                alternate: callback,
            },
        )?;
        self.put(task + 32, count)?;
        self.put(task + 36, count as u16)?;
        for (i, mask) in masks.into_iter().take(count as usize).enumerate() {
            self.put(task + 40 + i as u32 * 0x604, mask)?;
        }
        Ok(())
    }

    pub(super) fn figures(&mut self) -> Result<()> {
        let f = self.f;
        let scenery = &self.host.files.regions.scenery;
        match f.stage {
            3 | 5 => {
                let (id, clip, update, mut at) = if f.stage == 3 {
                    (24, 54, f.body3, scenery.body3)
                } else {
                    (72, 53, f.body5, scenery.body5)
                };
                let model = self.task(*b"NPC0", 480, update, update)? + 40;
                self.request(op::BeginAppearance, [model, id, f.figure, 0])?;
                self.request(op::InitMotion, [model, f.motion, 84, clip])?;
                if f.stage == 3 {
                    let heading = at[3];
                    at[3] = 1.;
                    self.put(model + 112, at)?;
                    self.put(model + 132, heading)?;
                } else {
                    self.put(model + 112, at)?;
                }
                self.put(model + 80, 1u32)?;
                self.request(op::PlayChannel, [model, 0, 2, 0])?;
                self.request(op::PlayChannel, [model, 1, 5, 0])?;
            }
            4 => {
                let bodies = scenery.bodies4;
                let mask = scenery.mask4;
                for (mut at, model_id, channel) in [(bodies[0], 3, 1), (bodies[1], 16, 0)] {
                    let model = self.task(*b"DBDY", 480, f.body4, f.body4)? + 40;
                    self.request(op::BeginAppearance, [model, model_id, f.figure, 0])?;
                    self.request(op::InitMotion, [model, f.motion, 84, 54])?;
                    let heading = at[3];
                    at[3] = 1.;
                    self.put(model + 112, at)?;
                    self.put(model + 132, heading)?;
                    self.put(model + 80, 1u32)?;
                    self.request(op::BlendChannel, [model, 0, channel, 0])?;
                }
                let task = self.task(*b"MASK", 460, f.mask4, f.mask4)?;
                self.put(task + 44, 0x1000u32)?;
                let model = task + 52;
                self.load(model, 326)?;
                self.put(model + 112, mask)?;
                self.put(model + 128, crate::math::wrap(4.712389))?;
                self.put(task + 36, 0f32)?;
            }
            7 => {
                let positions = scenery.kiku;
                if f.layout != 1 {
                    let model = self.task(*b"KIKU", 480, f.kiku, f.draw_kiku)? + 40;
                    self.request(op::BeginAppearance, [model, 66, f.figure, 0])?;
                    self.put(model + 112, positions[1])?;
                    self.put(model + 132, FRAC_PI_2)?;
                    self.request(op::InitMotion, [model, f.motion, 66, 2])?;
                }
                let group = self.task(*b"MOB1", 1264, f.platform, f.platform)?;
                for (i, (file, at)) in [(424, 0), (421, 4), (420, 6)].into_iter().enumerate() {
                    let model = group + 40 + 408 * i as u32;
                    self.load(model, file)?;
                    self.put(model + 112, positions[at])?;
                }
                self.put(group + 38, 3u16)?;
            }
            30 => {
                let positions = scenery.hanging;
                for (i, (at, option)) in positions.into_iter().enumerate() {
                    let task = self.task(*b"ANDO", 460, f.hanging, f.draw_prop)?;
                    self.put(task + 34, u16::from(i == 21))?;
                    self.put(task + 44, option)?;
                    let model = task + 52;
                    let mesh = match i {
                        7 => 1,
                        0..14 => 0,
                        _ => 2,
                    };
                    self.request(op::InitProp, [model, f.bells[mesh], 1, 0])?;
                    self.put(model + 112, at)?;
                }
            }
            _ => unreachable!(),
        }
        Ok(())
    }
}
