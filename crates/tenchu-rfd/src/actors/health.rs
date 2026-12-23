//! Damage is queued once per actor. A second viewer promotes an entry to
//! both screens, including when the first viewer still has it on screen.
pub(crate) mod bars;
mod player;
pub(crate) mod stage;
use crate::host::{Memory, op};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

#[derive(Clone, Copy, Default, Pod, Zeroable)]
#[repr(C)]
struct Entry {
    current: u16,
    previous: u16,
    maximum: u16,
    actor: u16,
    player: i32,
    flags: u16,
    pulse: u16,
    duration: u16,
    intensity: u8,
    delay: u8,
}

#[derive(Clone, Copy, Default, Pod, Zeroable)]
#[repr(C)]
pub(super) struct List {
    count: u32,
    entries: [Entry; 10],
}

#[derive(Clone, Copy, Default, Pod, Zeroable)]
#[repr(C)]
struct Frame {
    count: i8,
    actors: [u8; 4],
    flags: [u8; 4],
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct Queue {
    pending: u32,
    lists: u32,
    record: u32,
    playback: u32,
    players: u32,
    actors: u32,
    pub(super) online: u32,
    host: u32,
    before: u32,
    after: u32,
    pub(super) status: u32,
}

#[derive(Clone, Copy)]
struct Damage {
    actor: u32,
    player: i32,
    extended: bool,
    flags: u32,
}

fn effect(ram: &Memory<'_>, actor: u32, flags: u32) -> Result<u32> {
    Ok(if ram.read::<u8>(actor + 1366)? & 3 != 0 {
        flags | 0x21
    } else {
        flags
    })
}

impl List {
    fn len(&self) -> Result<usize> {
        let n = self.count as usize;
        if n > self.entries.len() {
            return Err("Invalid RFD health display list".into());
        }
        Ok(n)
    }

    fn push(&mut self, ram: &Memory<'_>, damage: Damage) -> Result<()> {
        let n = self.len()?;
        // A full list refuses even a replacement for an existing actor.
        if n == self.entries.len() {
            return Ok(());
        }
        let actor = damage.actor;
        let id = ram.read::<u16>(actor + 1220)?;
        let mut player = damage.player;
        let index = if let Some(i) = self.entries[..n].iter().position(|e| e.actor == id) {
            if self.entries[i].player != player {
                player = 2;
            }
            i
        } else {
            self.count += 1;
            n
        };
        let [current, _, maximum, previous] = ram.read::<[f32; 4]>(actor + 72)?;
        let truncate = |v: f32| v as i32 as u16;
        let entry = &mut self.entries[index];
        entry.previous = truncate(previous);
        entry.current = if damage.extended {
            truncate(current)
        } else {
            0
        };
        entry.maximum = truncate(maximum);
        entry.duration = if damage.extended { 360 } else { 180 };
        entry.actor = id;
        entry.delay = 30;
        entry.intensity = 255;
        entry.player = player;
        if damage.flags & 1 != 0 {
            entry.flags = damage.flags as u16 & 0x21;
            entry.pulse = 0;
        } else {
            entry.flags = 0;
        }
        Ok(())
    }

    fn share(&mut self, visible: &[List; 2]) -> Result<()> {
        let n = self.len()?;
        for entry in &mut self.entries[..n] {
            let other = match entry.player {
                0 => &visible[1],
                1 => &visible[0],
                _ => continue,
            };
            if other.entries[..other.len()?]
                .iter()
                .any(|old| old.actor == entry.actor)
            {
                entry.player = 2;
            }
        }
        Ok(())
    }
}

impl Queue {
    pub(super) fn change(&self, ram: &mut Memory<'_>, actor: u32) -> Result<()> {
        let player = u32::from(ram.read::<u8>(actor + 915)?);
        if crate::arena::is_player(player as u8) {
            ram.write(
                self.after + player * 4,
                bytes_of(&ram.read::<f32>(actor + 72)?),
            )?;
            ram.write(
                self.before + player * 4,
                bytes_of(&ram.read::<f32>(actor + 84)?),
            )?;
        }
        Ok(())
    }

    pub(super) fn restore(&self, ram: &mut Memory<'_>, actor: u32, amount: f32) -> Result<()> {
        let [health, _, maximum] = ram.read::<[f32; 3]>(actor + 72)?;
        ram.write(actor + 84, bytes_of(&health))?;
        let mut total = health + amount;
        if total > maximum {
            total = maximum;
        }
        ram.write(actor + 72, bytes_of(&total))?;
        let mut player = i32::from(ram.read::<u8>(actor + 915)?);
        if crate::arena::is_player(player as u8) {
            self.change(ram, actor)?;
            if self.online == 0 || player > 2 {
                return Ok(());
            }
            player = 1 - player;
        }
        self.queue(ram, actor, player)
    }

    pub(super) fn queue(&self, ram: &mut Memory<'_>, actor: u32, player: i32) -> Result<()> {
        let mut list: List = ram.read(self.pending)?;
        self.enqueue(
            ram,
            &mut list,
            Damage {
                actor,
                player,
                extended: true,
                flags: u32::from(ram.read::<u8>(actor + 1366)? & 3 != 0),
            },
        )?;
        ram.write(self.pending, bytes_of(&list))
    }

    pub(super) fn grapple(
        &self,
        ram: &mut Memory<'_>,
        actor: u32,
        source: u32,
        effect_actor: u32,
    ) -> Result<()> {
        if !super::target::player(ram, actor)?
            || self.online != 0 && source != 0 && super::target::player(ram, source)?
        {
            let effect = ram.read::<u8>(effect_actor + 1366)? & 3 != 0;
            self.display(ram, actor, source, true, u32::from(effect))?;
        }
        Ok(())
    }

    pub(super) fn display(
        &self,
        ram: &mut Memory<'_>,
        actor: u32,
        source: u32,
        extended: bool,
        flags: u32,
    ) -> Result<()> {
        if actor == 0 || source == actor {
            return Ok(());
        }
        let [first, second] = ram.read::<[u32; 2]>(self.players)?;
        let player = if source == 0 {
            2
        } else if source == first {
            0
        } else if source == second {
            1
        } else {
            2
        };
        let mut list: List = ram.read(self.pending)?;
        self.enqueue(
            ram,
            &mut list,
            Damage {
                actor,
                player,
                extended,
                flags: effect(ram, actor, flags)?,
            },
        )?;
        ram.write(self.pending, bytes_of(&list))
    }

    fn record(&self, ram: &mut Memory<'_>, damage: Damage) -> Result<()> {
        if matches!(ram.read::<u8>(damage.actor + 915)?, 3..=9) {
            return Ok(());
        }
        let mut frame: Frame = ram.read(self.record)?;
        let n = frame.count as usize;
        if n >= frame.actors.len() {
            return Ok(());
        }
        frame.actors[n] = match ram.read::<u8>(damage.actor + 915)? {
            0 => 0x80,
            1 => 0x40,
            _ => ram.read::<u16>(damage.actor + 1220)? as u8,
        };
        frame.flags[n] = damage.player as u8
            | (u8::from(damage.extended) << 6)
            | (u8::from(damage.flags != 0) << 7);
        frame.count += 1;
        ram.write(self.record, bytes_of(&frame))
    }

    fn enqueue(&self, ram: &mut Memory<'_>, list: &mut List, damage: Damage) -> Result<()> {
        if self.host != 0 && damage.player == 1 {
            self.record(ram, damage)
        } else {
            list.push(ram, damage)
        }
    }

    fn replay(&self, ram: &mut Memory<'_>, list: &mut List) -> Result<()> {
        let frame: Frame = ram.read(self.playback)?;
        if frame.count > 4 {
            return Err("Invalid RFD health display frame".into());
        }
        for i in 0..frame.count.max(0) as usize {
            let id = frame.actors[i];
            let address = if id & 0x80 != 0 {
                self.players
            } else if id & 0x40 != 0 {
                self.players + 4
            } else {
                self.actors + 4 * u32::from(id & 15)
            };
            let actor = ram.read::<u32>(address)?;
            if actor != 0 {
                let code = frame.flags[i];
                self.enqueue(
                    ram,
                    list,
                    Damage {
                        actor,
                        player: i32::from(code & 15),
                        extended: code & 0x40 != 0,
                        flags: u32::from(code >> 7),
                    },
                )?;
            }
        }
        Ok(())
    }
}

pub(super) fn fallen(ram: &mut Memory<'_>, pending: u32, actor: u32) -> Result<()> {
    let mut list: List = ram.read(pending)?;
    list.push(
        ram,
        Damage {
            actor,
            player: 2,
            extended: true,
            flags: effect(ram, actor, 0)?,
        },
    )?;
    ram.write(pending, bytes_of(&list))
}

pub(crate) fn show_nonplayer(
    ram: &mut Memory<'_>,
    actor: u32,
    holder: u32,
    queue: u32,
) -> Result<()> {
    if !crate::arena::is_player(ram.read::<u8>(actor + 915)?) {
        let health: Queue = ram.read(queue)?;
        let effect = ram.read::<u8>(actor + 1366)? & 3 != 0;
        health.display(ram, actor, holder, true, u32::from(effect))?;
    }
    Ok(())
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    op: u32,
    [address, actor, source, event]: [u32; 4],
) -> Result<()> {
    let queue: Queue = ram.read(address)?;
    let mut list: List = ram.read(queue.pending)?;
    match op {
        op::PlayHealth => queue.replay(ram, &mut list)?,
        op::ShareHealth => list.share(&ram.read(queue.lists)?)?,
        op::RecordHealth | op::QueueHealth | op::DisplayHealth => {
            let [extended, flags] = ram.read::<[u32; 2]>(event)?;
            if op == op::DisplayHealth {
                return queue.display(ram, actor, source, extended != 0, flags);
            }
            let damage = Damage {
                actor,
                player: source as i32,
                extended: extended != 0,
                flags,
            };
            if op == op::RecordHealth {
                return queue.record(ram, damage);
            }
            queue.enqueue(ram, &mut list, damage)?;
        }
        _ => unreachable!(),
    }
    ram.write(queue.pending, bytes_of(&list))
}
