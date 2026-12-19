use super::*;
use crate::{Pad, actors::flags, graphics::text::Style};

fn accept<S: ReadAt>(host: &mut Host<S>, ram: &mut Memory<'_>, channel: u32) -> Result<()> {
    host.audio.request(
        &mut host.files,
        &mut host.pool,
        ram,
        op::StereoEffect,
        [39, channel, 0x3fff3fff, 0],
    )?;
    Ok(())
}

fn close<S>(host: &mut Host<S>, ram: &mut Memory<'_>, scene: Scene) -> Result<Action> {
    ram.write(scene.overlay, &[0])?;
    host.tasks.suspend_actors(0);
    host.graphics.overlay.fade.finish(0);
    Ok(Action::Remove)
}

impl Banner {
    pub(super) fn init<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        scene: Scene,
        task: u32,
    ) -> Result<Action> {
        if self.phase == 0 {
            host.graphics.overlay.fade.finish(1);
            self.shade();
            for (label, art) in self
                .labels
                .iter_mut()
                .zip(&host.files.hud.banners.versus[4..])
            {
                *label = Sprite::from_layout(art);
            }
            self.phase = 1;
        }
        if self.phase == 1 {
            self.phase = 0;
            ram.write(scene.overlay, &[1])?;
            host.tasks.suspend_actors(1);
            ram.write(task, bytes_of(&[scene.results, scene.alternate]))?;
        }
        Ok(Action::Skip)
    }

    pub(super) fn panel<S: ReadAt>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        scene: Scene,
        kind: Kind,
    ) -> Result<Action> {
        let mission = kind == Verdict;
        let choices = if mission { 2 } else { 0 };
        let mut action = Action::Show;
        match self.phase {
            0 if mission => {
                host.graphics.overlay.fade.finish(1);
                self.shade();
                self.labels[2] = Sprite::from_layout(&host.files.hud.banners.versus[7]);
                ram.write(scene.overlay, &[1])?;
                host.tasks.suspend_actors(1);
                self.frames = 24;
                self.phase = 1;
                action = Action::Results;
            }
            1 if mission => {
                if self.frames > 0 {
                    self.frames -= 1;
                } else {
                    self.phase = choices;
                }
            }
            1 => return close(host, ram, scene),
            phase if phase == choices => {
                if scene.keys & u32::from(Pad::A) != 0 {
                    ram.write(self.result, bytes_of(&1i32))?;
                }
                if scene.keys & u32::from(Pad::B) != 0 {
                    ram.write(self.result, bytes_of(&2i32))?;
                }
                if ram.read::<u32>(self.result)? != 0 {
                    flags(ram, scene.game, 0, 0x1000000)?;
                    accept(host, ram, 1)?;
                    if mission {
                        return close(host, ram, scene);
                    }
                    self.phase = 1;
                } else if scene.keys & u32::from(Pad::Y) != 0 {
                    ram.write(scene.ready, &[0; 4])?;
                    self.phase = 10;
                    action = Action::Open;
                }
            }
            10 if ram.read::<u32>(scene.ready)? != 0 => self.phase = 11,
            11 if scene.keys & (scene.confirm | scene.cancel) != 0 => {
                if scene.keys & scene.confirm != 0 {
                    accept(host, ram, 2)?;
                    ram.write(self.result, bytes_of(&3i32))?;
                    flags(ram, scene.game, 0, 0x1000000)?;
                }
                ram.write(scene.ready, &[0; 4])?;
                self.phase = 12;
                action = Action::Close;
            }
            12 if ram.read::<u32>(scene.ready)? != 0 => self.phase = choices,
            _ => {}
        }
        if mission {
            let offset = self.hold.wrapping_add(1) as usize;
            let art = host
                .files
                .hud
                .banners
                .mission
                .get(offset..)
                .filter(|a| a.len() >= 2)
                .ok_or("Invalid RFD mission verdict")?;
            self.pair(art, 0);
        }
        Ok(action)
    }

    pub(super) fn draw_score<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        scene: Scene,
    ) -> Result<()> {
        let [first, second, streak, winner]: [u8; 4] = ram.read(scene.record)?;
        host.graphics.text.page = 0;
        let mut number = |value: u8, x: i32, y: i32, visible: bool| -> Result<()> {
            let text = format!("{value:2}");
            ram.write(scene.debug, text.as_bytes())?;
            ram.write(scene.debug + text.len() as u32, &[0])?;
            if !visible {
                return Ok(());
            }
            host.graphics.text.colored(
                &mut host.graphics.queue,
                &host.files.hud.font,
                text.as_bytes(),
                Style {
                    x,
                    y,
                    size: 3,
                    color: 0x60606060,
                },
                false,
                scene.japanese != 0,
            )
        };
        number(first, 205, 59, true)?;
        number(second, 566, 59, true)?;
        number(second, 205, 79, true)?;
        number(first, 566, 79, true)?;
        let won = matches!(winner, 1 | 2);
        number(streak, if winner == 1 { 205 } else { 566 }, 99, won)?;
        if won {
            self.labels[winner as usize].rgba = 0x80808080;
        }
        Ok(())
    }
}
