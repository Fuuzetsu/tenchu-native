//! Story layouts with multiple targets or chained event requests.
//! Some phases intentionally continue through the next check in one tick.
use super::*;
use crate::model::motion;

fn attached(ram: &Memory<'_>, actor: u32) -> Result<bool> {
    Ok(ram.read::<u32>(actor + 796)? & 0x4000 == 0)
}

impl Mission {
    fn count(self, ram: &Memory<'_>) -> Result<i16> {
        ram.read(self.actors + 704)
    }
    fn slot(self, ram: &Memory<'_>, index: i16) -> Result<u32> {
        ram.read(self.actors + 4 * index as u32)
    }
    fn exposed(self, ram: &Memory<'_>) -> Result<bool> {
        Ok(ram.read::<u32>(self.mission)? & 2 != 0)
    }
    fn forget(self, ram: &mut Memory<'_>, bits: u16) -> Result<()> {
        let left = ram.read::<u16>(self.events)? & !bits;
        ram.write(self.events, bytes_of(&left))
    }

    fn check_group(self, ram: &mut Memory<'_>) -> Result<()> {
        let mut count = 0;
        for i in 0..self.count(ram)? {
            let actor = self.slot(ram, i)?;
            if actor != 0
                && ram.read::<u16>(actor + 1302)? != 0
                && ram.read::<u32>(actor + 796)? & 1 != 0
                && ram.read::<u16>(actor + 1222)? == 58
                && ram.read::<f32>(actor + 72)? < 1.0
            {
                count += 1;
            }
        }
        if count >= 2 {
            flags(ram, self.actors + 0x290, 0, 1)?;
        }
        Ok(())
    }
}

impl Event {
    fn detach(&mut self, ram: &mut Memory<'_>, scene: Mission) -> Result<Cue> {
        scene.signal(ram, 1)?;
        if scene.enter(ram, self.actor)? {
            self.status.phase += 1;
            if attached(ram, self.actor)? {
                return Ok(Cue::Detach);
            }
        }
        Ok(Cue::None)
    }

    pub(super) fn opening(
        &mut self,
        ram: &mut Memory<'_>,
        scene: Mission,
        layout: u32,
    ) -> Result<Cue> {
        if self.status.phase == 0 {
            if !scene.exposed(ram)? {
                return Ok(Cue::None);
            }
            let mut found = 0;
            for i in 0..scene.count(ram)?.max(1) {
                let actor = scene.slot(ram, i)?;
                if actor == 0 {
                    continue;
                }
                let id = if layout == 1 {
                    ram.read::<u16>(actor + 376)?
                } else {
                    u16::from(ram.read::<u8>(ram.read(actor + 816)?)?)
                };
                match (layout, id) {
                    (1, 11) | (2, 30) => self.actor = actor,
                    (1, 3) | (2, 41) => self.second = actor,
                    _ => continue,
                }
                ram.write(actor + 1224, bytes_of(&8u16))?;
                found += 1;
            }
            if found < 2 {
                return Ok(Cue::None);
            }
            if layout == 1 {
                retire(
                    ram,
                    scene.actors,
                    9..if scene.placement == 0 { 38 } else { 31 },
                )?;
            }
            self.status.phase = 1;
        }
        match (layout, self.status.phase) {
            (1, 1) => {
                if ram.read::<f32>(self.actor + 72)? >= 75.0 {
                    return Ok(Cue::None);
                }
                return self.detach(ram, scene);
            }
            (2, 1) if defeated(ram, self.second)? => {
                scene.signal(ram, 1)?;
                if scene.enter(ram, self.second)? {
                    self.status.phase = 2;
                }
            }
            (1, 2) if ram.read::<f32>(self.second + 72)? < 1.0 => {
                scene.signal(ram, 2)?;
                if scene.enter(ram, self.second)? {
                    self.status.phase = 3;
                }
            }
            (2, 2) if defeated(ram, self.actor)? => {
                scene.signal(ram, 2)?;
                self.enter(ram, scene)?;
            }
            _ => {}
        }
        Ok(Cue::None)
    }

    pub(super) fn reinforcements(&mut self, ram: &mut Memory<'_>, scene: Mission) -> Result<Cue> {
        match self.status.phase {
            0 if scene.index != 2 => self.check_casualties(ram, scene, false)?,
            0 | 1 => {
                retire(ram, scene.actors, 8..14)?;
                self.status.phase = 2;
                return Ok(Cue::Reinforcements);
            }
            2 if scene.index == 2 && ram.read::<u16>(scene.events)? & 1 != 0 => {
                scene.record(ram)?;
                self.status.phase = 3;
            }
            _ => {}
        }
        Ok(Cue::None)
    }

    fn meeting(&mut self, ram: &mut Memory<'_>, scene: Mission) -> Result<()> {
        if self.status.phase == 0 {
            ram.write(scene.events, bytes_of(&0u16))?;
            [self.actor, self.second, self.third] = [0; 3];
            self.status.phase = 1;
        }
        match self.status.phase {
            1 if scene.exposed(ram)? => {
                for i in 0..scene.count(ram)? {
                    let actor = scene.slot(ram, i)?;
                    if actor != 0 && ram.read::<u16>(actor + 376)? == 23 {
                        self.actor = actor;
                        break;
                    }
                }
                if self.actor != 0 {
                    self.status.phase = 2;
                }
            }
            2 => {
                if ram.read::<f32>(self.actor + 72)? >= 1.0 {
                    return Ok(());
                }
                scene.signal(ram, 2)?;
                flags(ram, scene.mission, 2, 0)?;
                self.enter(ram, scene)?;
            }
            3 if ram.read::<u16>(scene.events)? & 4 != 0 => {
                scene.record(ram)?;
                self.status.phase = 4;
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn group(
        &mut self,
        ram: &mut Memory<'_>,
        scene: Mission,
        layout: u32,
    ) -> Result<Cue> {
        let mut cue = Cue::None;
        if layout == 1 {
            self.meeting(ram, scene)?;
        } else {
            match self.status.phase {
                0 => {
                    scene.signal(ram, 15)?;
                    for i in 0..scene.count(ram)? {
                        self.actor = scene.slot(ram, i)?;
                        if self.actor != 0 && ram.read::<u16>(self.actor + 1220)? == 1 {
                            self.status.phase = 1;
                            return Ok(cue);
                        }
                    }
                    self.actor = 0;
                }
                1 if defeated(ram, self.actor)?
                    && ram.read::<u16>(self.actor + 1224)? & 16 != 0 =>
                {
                    flags(ram, scene.mission, 2, 0)?;
                    cue = Cue::Music;
                    self.status.phase = 2;
                }
                2 => {
                    scene.forget(ram, 1)?;
                    self.status.phase = 3;
                }
                3 => self.status.phase = 4,
                4 | 5 => {
                    if self.status.phase == 4 {
                        scene.signal(ram, 14)?;
                        [self.actor, self.second, self.third] = [0; 3];
                        self.status.phase = 5;
                    }
                    for i in 0..scene.count(ram)? {
                        let actor = scene.slot(ram, i)?;
                        if actor != 0 {
                            match ram.read::<u16>(actor + 1220)? {
                                2 => self.actor = actor,
                                5 => self.second = actor,
                                6 => self.third = actor,
                                _ => {}
                            }
                        }
                    }
                    if ![self.actor, self.second, self.third].contains(&0) {
                        self.status.phase = 6;
                    }
                }
                6 => {
                    let mut total = 0;
                    for (actor, bit) in [(self.actor, 2), (self.second, 4), (self.third, 8)] {
                        if ram.read::<f32>(actor + 72)? < 1.0 {
                            scene.forget(ram, bit)?;
                            total += 1;
                        }
                    }
                    if total >= 3 {
                        scene.record(ram)?;
                        self.status.phase = 7;
                    }
                }
                _ => {}
            }
        }
        scene.check_group(ram)?;
        Ok(cue)
    }

    pub(super) fn successive(&mut self, ram: &mut Memory<'_>, scene: Mission) -> Result<()> {
        if self.status.phase == 0 {
            self.status.first = 16;
            self.status.phase = 1;
        }
        if self.status.phase == 2 {
            self.status.phase = 3;
        }
        match self.status.phase {
            1 => self.acquire(ram, scene, self.status.first as u32)?,
            3 if defeated(ram, self.actor)? => match ram.read::<u16>(self.actor + 1222)? {
                8 => {
                    scene.signal(ram, 1)?;
                    if scene.enter(ram, self.actor)? {
                        self.status.first = 17;
                        self.status.phase = 1;
                    }
                }
                9 => {
                    scene.signal(ram, 2)?;
                    self.status.phase = 4;
                }
                _ => {}
            },
            4 => self.enter(ram, scene)?,
            _ => {}
        }
        Ok(())
    }

    pub(super) fn partners(&mut self, ram: &mut Memory<'_>, scene: Mission) -> Result<Cue> {
        match self.status.phase {
            0 if scene.exposed(ram)? => {
                self.actor = find(ram, scene.actors, 21)?;
                self.second = find(ram, scene.actors, 18)?;
                if self.actor != 0 && self.second != 0 {
                    self.status.phase = 1;
                }
            }
            1 if defeated(ram, self.actor)? => {
                scene.signal(ram, 1)?;
                self.status.phase = 2;
                if !defeated(ram, self.second)? && attached(ram, self.second)? {
                    return Ok(Cue::Unregister);
                }
            }
            1 => {
                let health = ram.read::<f32>(self.second + 72)?;
                if health > 1.0 && scene.frame & 3 == 0 {
                    let mut next = health + 1.0;
                    let max = ram.read::<f32>(self.second + 80)?;
                    if next > max {
                        next = max;
                    }
                    ram.write(self.second + 72, bytes_of(&next))?;
                }
            }
            4 if defeated(ram, self.actor)? => {
                scene.signal(ram, 2)?;
                self.status.phase = 5;
            }
            5 => self.enter(ram, scene)?,
            _ => {}
        }
        // The first defeat can hand off both partners and locate their
        // replacement during this same tick.
        if self.status.phase == 2 && scene.enter(ram, self.actor)? {
            scene.enter(ram, self.second)?;
            self.status.phase = 3;
        }
        if self.status.phase == 3 {
            self.actor = find(ram, scene.actors, 15)?;
            if self.actor != 0 {
                self.status.phase = 4;
            }
        }
        Ok(Cue::None)
    }

    pub(super) fn finale<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        scene: Mission,
        layout: u32,
    ) -> Result<Cue> {
        let actor = self.actor;
        if scene.resume == 1 {
            scene.signal(ram, if layout == 1 { 2 } else { 8 })?;
            let frames = if scene.pal() { 25u16 } else { 30 };
            host.graphics.overlay.fade.start(frames.into(), 0);
            ram.write(scene.area_fade, bytes_of(&frames))?;
            self.status.phase += 1;
            self.enter(ram, scene)?;
            return Ok(Cue::None);
        }
        if scene.resume == 2 {
            ram.write(actor + 1224, bytes_of(&8u16))?;
            flags(ram, actor + 1228, 0, 0x8000)?;
            motion::play_action(ram, &host.files.rig, scene.models, actor, 0, 0)?;
            set_action(ram, actor, 0)?;
            ram.write(actor + 800, bytes_of(&0u32))?;
            self.status.phase = 11;
            return Ok(Cue::None);
        }
        match (layout, self.status.phase) {
            (_, 0) => self.acquire(ram, scene, 12)?,
            (1, 1) if ram.read::<f32>(actor + 72)? < 1.0 => return self.detach(ram, scene),
            (1, 2) => self.acquire(ram, scene, 13)?,
            (1, 3) if ram.read::<f32>(actor + 72)? < 1.0 => return Ok(Cue::Begin),
            (1, 4) | (0, 14) => self.enter(ram, scene)?,
            (0, 1) if defeated(ram, actor)? => {
                scene.signal(ram, 1)?;
                self.enter(ram, scene)?;
            }
            (0, 2) if scene.exposed(ram)? => {
                self.acquire(ram, scene, 14)?;
                self.status.second = if scene.pal() { 1500 } else { 1800 };
            }
            (0, 3) => {
                flags(ram, actor + 1228, 0, 2)?;
                let left = self.status.second;
                self.status.second = left.wrapping_sub(1);
                if left <= 0 {
                    scene.signal(ram, 2)?;
                    if scene.enter(ram, actor)? {
                        flags(ram, actor + 1228, 2, 0)?;
                        self.status.phase = 4;
                    }
                }
            }
            (0, 4) => self.acquire(ram, scene, 14)?,
            (0, 5 | 6) => {
                if self.status.phase == 5 {
                    if !defeated(ram, actor)? {
                        return Ok(Cue::None);
                    }
                    if scene.alternate == 1 {
                        scene.signal(ram, 4)?;
                        self.status.phase = 10;
                        return Ok(Cue::None);
                    }
                    self.status.phase = 6;
                }
                scene.signal(ram, 4)?;
                self.enter(ram, scene)?;
            }
            (0, 10) if host.graphics.overlay.fade.complete() => return Ok(Cue::Revive),
            (0, 11 | 12) => {
                // Phase 11 also tests for defeat when the event refuses the handoff.
                if self.status.phase == 11 {
                    self.enter(ram, scene)?;
                }
                if defeated(ram, actor)? {
                    self.status.phase += 1;
                    return Ok(Cue::Begin);
                }
            }
            (0, 13) => return Ok(Cue::Begin),
            _ => {}
        }
        Ok(Cue::None)
    }
}
