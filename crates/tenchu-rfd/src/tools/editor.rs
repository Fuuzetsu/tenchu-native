//! Mission edits run between logic ticks. The normal roster, event and
//! damage paths take over again on the next update.
use super::{Game, Memory, ReadAt, Result, Tools, op, snapshot::Layout};
use crate::{
    Host,
    actors::{actions, player::hit::credit},
    items,
};
use bytemuck::bytes_of;
use glam::Vec3;

pub(super) enum Edit<'a> {
    Inventory(&'a [u8; 60]),
    Move([f32; 3]),
    Remove,
    Defeat,
    Spawn([f32; 3], f32),
}

impl Layout {
    pub(crate) fn mission(&self, ram: &Memory<'_>) -> Result<Option<u32>> {
        let m = ram.read::<u32>(self.mission)?;
        Ok((m != 0
            && ram.read::<u32>(m)? == crate::tasks::callback(op::RunMission)
            && (3..=7).contains(&ram.read::<u32>(m + 40)?))
        .then_some(m))
    }

    pub(super) fn playing(&self, ram: &Memory<'_>) -> Result<u32> {
        if let Some(m) = self.mission(ram)?
            && ram.read::<u32>(m + 40)? == 5
            && ram.read::<u16>(self.mode)? == 3
        {
            return Ok(m);
        }
        Err("Start a mission and wait for gameplay.".into())
    }

    fn actor(&self, ram: &Memory<'_>, mission: u32, slot: i32) -> Result<u32> {
        let a = match slot {
            -1 => ram.read::<u32>(mission + 60)?,
            -2 if ram.read::<u32>(self.flags)? & 0x04000000 != 0 => ram.read(mission + 64)?,
            0..=127 if slot < i32::from(ram.read::<i16>(self.actors + 704)?) => {
                let actor = ram.read::<u32>(self.actors + 4 * slot as u32)?;
                if actor != 0
                    && ram.read::<u32>(actor)? == self.enemy
                    && ram.read::<u32>(actor + 816)? != 0
                {
                    actor
                } else {
                    0
                }
            }
            _ => 0,
        };
        if a == 0 {
            return Err("This actor is no longer here.".into());
        }
        Ok(a)
    }
}

impl Tools {
    pub(crate) fn clear_inactive_edits(&mut self, ram: &Memory<'_>, layout: Layout) -> Result<()> {
        if !self.modified.is_empty() && layout.mission(ram)?.is_none() {
            self.modified.clear();
            self.pending.clear();
        }
        Ok(())
    }

    pub(crate) fn mark(&mut self, ram: &Memory<'_>, a: u32, pending: bool) -> Result<()> {
        let index = ram.read::<u16>(a + 1220)?;
        if index < 128 {
            self.modified.insert(index, a);
            if pending {
                self.pending.insert(index, a);
            }
        }
        Ok(())
    }

    pub(crate) fn take_spawn(&mut self, ram: &Memory<'_>, a: u32) -> Result<bool> {
        let index = ram.read::<u16>(a + 1220)?;
        if self.pending.get(&index) != Some(&a) {
            return Ok(false);
        }
        self.pending.remove(&index);
        Ok(true)
    }

    // A newly moved model can first appear outside the frustum, before it has
    // any joint transforms for collision height or anchors.
    pub(crate) fn active_model(
        &self,
        ram: &Memory<'_>,
        layout: Layout,
        model: u32,
    ) -> Result<bool> {
        if (!self.tweaks.keep_active && self.modified.is_empty()) || layout.mission(ram)?.is_none()
        {
            return Ok(false);
        }
        let count = ram.read::<i16>(layout.actors + 704)?.clamp(0, 128) as u16;
        for i in 0..count {
            let actor = ram.read::<u32>(layout.actors + 4 * u32::from(i))?;
            if actor != 0
                && (self.tweaks.keep_active || self.modified.get(&i) == Some(&actor))
                && ram.read::<u32>(actor + 544)? == model
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl<S: ReadAt> Game<S> {
    pub(super) fn validate_edit(
        &self,
        position: [f32; 3],
        end: [f32; 3],
        heading: f32,
    ) -> Result<()> {
        if self.failed || self.exited() {
            return Err("The RFD game is no longer running.".into());
        }
        if !position.into_iter().chain(end).all(|x| x.abs() <= 320000.) || !heading.is_finite() {
            return Err("Position outside the mission editor range.".into());
        }
        Ok(())
    }

    fn refresh_edit(&mut self, clear_sight: bool) -> Result<()> {
        self.state = self
            .host
            .inspect(&self.runtime.memory())
            .inspect_err(|_| self.failed = true)?;
        if clear_sight {
            self.host.tools.sightings.clear();
        }
        Ok(())
    }

    pub(crate) fn launch_mission(
        &mut self,
        [hero, stage, layout, difficulty]: [u8; 4],
    ) -> Result<()> {
        self.validate_edit([0.; 3], [0.; 3], 0.)?;
        let l = self.host.layout;
        let mut ram = self.runtime.memory();
        let mut title = None;
        for t in self.host.tasks.ids() {
            if !l.titles[2..].contains(&ram.read::<u32>(t)?) {
                continue;
            }
            title = Some(t);
            break;
        }
        if let Some(t) = title
            && ram.read::<u32>(t + 56)? == 1
            && ram.read::<u16>(l.mode)? == 1
        {
            ram.write(l.ports, bytes_of(&[0i32, -2]))?;
            ram.write(ram.read::<u32>(l.mission)? + 94, &[1])?;
            ram.write(l.layout, bytes_of(&u16::from(hero)))?;
            ram.write(l.stage, bytes_of(&u16::from(stage)))?;
            ram.write(l.enemy_layout, bytes_of(&i16::from(layout)))?;
            ram.write(l.difficulty, &[difficulty])?;
            ram.write(t + 44, bytes_of(&10i32))?;
            ram.write(t + 56, bytes_of(&100i32))?;
            self.refresh_edit(true)?;
            if stage != crate::extra::STAGE {
                self.host.extra_route = None;
            }
            return Ok(());
        }
        Err("Wait for the RFD title prompt.".into())
    }

    pub(super) fn edit(&mut self, slot: i32, edit: Edit<'_>) -> Result<()> {
        let (position, heading) = match edit {
            Edit::Spawn(p, h) => (p, h),
            Edit::Move(p) => (p, 0.),
            _ => ([0.; 3], 0.),
        };
        self.validate_edit(position, [0.; 3], heading)?;
        let mut ram = self.runtime.memory();
        let host = &mut self.host;
        let l = host.layout;
        let m = l.playing(&ram)?;
        let a = l.actor(&ram, m, slot)?;
        if !matches!(edit, Edit::Spawn(..)) && ram.read::<u32>(a + 796)? & 0x2000 != 0 {
            return Err("Wait for the actor's event to finish.".into());
        }
        let point = Vec3::from_array(position).extend(1.).to_array();
        match edit {
            Edit::Inventory(counts) => items::edit_bag(&mut ram, a, counts)?,
            Edit::Move(_) => {
                for offset in [272, 32, 600, 616, 304] {
                    ram.write(a + offset, bytes_of(&point))?;
                }
                ram.write(a + 632, &[0; 16])?;
                if slot >= 0 {
                    host.tools.mark(&ram, a, false)?;
                }
            }
            Edit::Remove => ram.write(a + 1347, &[1])?,
            Edit::Spawn(..) => {
                let actor = host.spawn_copy(&mut ram, a, point, heading)?;
                host.tools.mark(&ram, actor, true)?;
            }
            Edit::Defeat => {
                if ram.read::<f32>(a + 72)? < 1. || slot >= 0 && ram.read::<u16>(a + 1224)? == 16 {
                    return Err("This actor is already defeated.".into());
                }
                if ram.read::<u32>(a + 1180)? != 0 || ram.read::<u8>(a + 1347)? != 0 {
                    return Err("Wait for this actor's action to finish.".into());
                }
                let player = ram.read::<u32>(m + 60)?;
                if slot >= 0 {
                    host.tools.mark(&ram, a, false)?;
                }
                defeat(host, &mut ram, a, player, slot >= 0)?;
            }
        }
        self.refresh_edit(!matches!(edit, Edit::Inventory(_)))
    }
}

fn defeat<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    a: u32,
    player: u32,
    enemy: bool,
) -> Result<()> {
    let combat = ram.read::<u32>(a + 1228)? & !2;
    ram.write(a + 1228, bytes_of(&combat))?;
    host.layout.damage.defeat(host, ram, a, player)?;
    credit::record(ram, a, player, false, host.layout.queue)?;
    ram.write(a + 288, &[0; 4])?;
    ram.write(a + 1780, &[0])?;
    if enemy {
        ram.write(
            a + 948,
            bytes_of(&u32::from(ram.read::<u16>(player + 152)?)),
        )?;
    }
    actions::set(ram, a, 23)?;
    actions::behavior(ram, a, 6)
}
