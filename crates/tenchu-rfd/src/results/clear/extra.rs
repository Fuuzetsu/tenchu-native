//! Extra missions retire layout-specific groups before locating the boss.
//! Several switches fall through without advancing the stored phase.
use super::*;
use crate::actors::defeat_pending;

fn remove(ram: &mut Memory<'_>, stage: u32, slots: std::ops::Range<u32>) -> Result<()> {
    for i in slots {
        let actor = ram.read::<u32>(stage + 4 * i)?;
        if actor != 0 {
            ram.write(actor + 1347, &[1])?;
        }
    }
    ram.write(stage + 512, &[0; 12])
}

impl Event {
    pub(super) fn extra<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        scene: Mission,
        stage: u32,
        layout: u32,
    ) -> Result<()> {
        match (stage, layout) {
            (30, 0) => return self.survivors(host, ram, scene),
            (30, 2) => return self.trio(ram, scene),
            _ => {}
        }
        let (slots, model) = match (stage, layout) {
            (29, 0) => (2..16, 102),
            (29, 1) => (4..17, 102),
            (29, 2) => (3..17, 103),
            _ => (5..22, 20),
        };
        let shift = i16::from(layout == 2);
        if layout == 2 && self.status.phase == 0 {
            if scene.index != 1 {
                if defeat_pending(ram, scene.actors, true)? {
                    scene.action(ram, 1)?;
                    if scene.difficulty <= 0 {
                        scene.action(ram, 0x400)?;
                    }
                    self.status.phase = 99;
                }
                return Ok(());
            }
            self.status.phase = 1;
        }
        match self.status.phase.wrapping_sub(shift) {
            0 | 1 => {
                if self.status.phase == shift {
                    if ram.read::<u32>(scene.mission)? & 2 == 0 {
                        return Ok(());
                    }
                    remove(ram, scene.actors, slots)?;
                }
                self.actor = find(ram, scene.actors, model)?;
                if self.actor != 0 {
                    self.status.phase += 1;
                }
            }
            2 if ram.read::<u32>(self.actor + 796)? & 1 != 0 => {
                if layout == 2 {
                    flags(ram, self.actor + 372, 0x80000000, 0)?;
                }
                self.status.phase += 1;
            }
            3 => {
                if layout == 1 {
                    if ram.read::<f32>(self.actor + 72)? >= ram.read::<f32>(self.actor + 80)? / 3.0
                    {
                        return Ok(());
                    }
                } else if !defeated(ram, self.actor)? {
                    return Ok(());
                }
                scene.signal(ram, 1)?;
                self.enter(ram, scene)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn survivors<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        scene: Mission,
    ) -> Result<()> {
        let mut participants = 0i32;
        let mut remaining = 0;
        for slot in 0..ram.read::<i16>(scene.actors + 704)? {
            let actor = ram.read::<u32>(scene.actors + 4 * slot as u32)?;
            if actor == 0 {
                continue;
            }
            let kind = ram.read::<u32>(actor + 816)?;
            if kind != 0 && ram.read::<u8>(kind + 1)? != 71 {
                participants += 1;
                remaining += i32::from(ram.read::<f32>(actor + 72)? > 0.0);
            }
        }
        let fade = &mut host.graphics.overlay.fade;
        match self.status.phase {
            0 if remaining <= 2 => self.status.phase = 1,
            1 if !host.actors.events_blocked() => {
                let mut down = 0;
                for i in 0..(participants - 2).max(1) {
                    let actor = ram.read::<u32>(scene.actors + 8 + 4 * i as u32)?;
                    if actor != 0 && defeated(ram, actor)? {
                        down += 1;
                    }
                }
                if down >= participants - 2 {
                    fade.start(if scene.pal() { 25 } else { 30 }, 0);
                    flags(ram, scene.locks, 0, 9)?;
                    self.status.phase = 2;
                }
            }
            2 if fade.complete() => {
                scene.record(ram)?;
                scene.action(ram, 2)?;
                self.status.phase = 3;
            }
            _ => {}
        }
        Ok(())
    }

    fn trio(&mut self, ram: &mut Memory<'_>, scene: Mission) -> Result<()> {
        if self.status.phase == 0 {
            if ram.read::<u32>(scene.mission)? & 2 == 0 {
                return Ok(());
            }
            remove(ram, scene.actors, 4..21)?;
        }
        match self.status.phase {
            0..=2 => {
                if self.status.phase != 2 {
                    [self.second, self.third, self.fourth] = [0; 3];
                    self.status.phase += 1;
                }
                for i in 0..ram.read::<i16>(scene.actors + 704)? {
                    let actor = ram.read::<u32>(scene.actors + 4 * i as u32)?;
                    if actor != 0 {
                        match ram.read::<u16>(actor + 1220)? {
                            1 => self.second = actor,
                            2 => self.third = actor,
                            3 => self.fourth = actor,
                            _ => {}
                        }
                    }
                }
                let targets = [self.second, self.third, self.fourth];
                if !targets.contains(&0) {
                    for actor in targets {
                        ram.write(actor + 1224, bytes_of(&8u16))?;
                    }
                    self.status.phase += 1;
                }
            }
            3 if ram.read::<f32>(self.second + 72)? < 1.
                && ram.read::<f32>(self.third + 72)? < 1.
                && ram.read::<f32>(self.fourth + 72)? < 1. =>
            {
                scene.record(ram)?;
                scene.signal(ram, 1)?;
                if scene.enter(ram, self.second)? {
                    self.status.phase = 4;
                }
            }
            _ => {}
        }
        Ok(())
    }
}
