//! Fixed room lights, carried lights, the campfire and their contact tasks.
use super::{Layers, Source, Task, fixed};
use crate::{
    host::{Host, Memory, op},
    tasks::{Spec, Tasks, callback},
    terrain::Activity,
};
use bytemuck::bytes_of;
use glam::Vec3;
use tenchu_assets::{ReadAt, Result};

fn contact<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    count: i16,
    torches: bool,
) -> Result<()> {
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            label: *b"KA_H",
            size: 172,
            priority: 20000,
            group: 17,
            callback: callback(op::StepFlameContact),
            alternate: callback(op::DrawFlameContact),
        },
    )?;
    host.request(
        ram,
        op::BodyStartFlame,
        [id, count as u32, torches as u32, 0],
    )?;
    host.request(ram, op::BodyActor, [id, 1, 0, 0])?;
    Ok(())
}

// Particle data lives on the task. Keep the original pool allocations as
// the game also uses remaining block counts to choose what it can load.
impl Task {
    fn blocks(&self) -> ([u8; 4], &'static [u32]) {
        match self.layers {
            Layers::Candle(_) => (*b"Cand", &[408, 28, 12, 344]),
            Layers::Torch(_) => (*b"Torc", &[412, 328, 12, 344]),
            Layers::Lantern(_) => (*b"Lant", &[12, 688]),
            Layers::Campfire(_) => (*b"CmpF", &[]),
        }
    }
}

fn start<S: ReadAt>(host: &mut Host<S>, ram: &mut Memory<'_>, batch: fixed::Batch) -> Result<()> {
    let task = Task::new(batch)?;
    let (label, blocks) = task.blocks();
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            label,
            size: 48 + blocks.len() as u32 * 4,
            priority: 23000,
            group: 17,
            callback: callback(op::StepFlames),
            alternate: callback(op::DrawFlames),
        },
    )?;
    ram.write(id + 44, bytes_of(&[batch.count, batch.flags]))?;
    for (i, &size) in blocks.iter().enumerate() {
        host.pool
            .allocate(ram, id + 48 + i as u32 * 4, batch.count as u32 * size)?;
    }
    host.flames.tasks.insert(id, task);
    if batch.contact != 0 {
        contact(host, ram, batch.count, true)?;
    }
    Ok(())
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [id, b, _, _]: [u32; 4],
) -> Result<u32> {
    let room = |stage: u32| {
        host.files
            .rooms
            .get(stage as usize)
            .ok_or("Missing RFD flame stage")
    };
    let campfire = || -> Result<_> {
        let [x, y, z] = room(6)?.campfire.ok_or("Missing RFD campfire")?;
        Ok([x, y, z, 1.])
    };
    match service {
        op::PlaceFlames => {
            let batches = host.flames.place(room(id)?, id, b);
            for batch in batches {
                start(host, ram, batch)?;
            }
        }
        op::VisibleFlames => {
            let visibility: fixed::Visibility = ram.read(id)?;
            if visibility.update(room(visibility.stage)?, &mut host.flames.counts) {
                host.flames.lists.contacts.set(&[campfire()?]);
            }
        }
        op::SetupFlames => {
            let batch = host.flames.lists.setup(ram.read(id)?)?;
            start(host, ram, batch)?;
        }
        op::ReserveFlames => host.flames.lists.reserve_contacts(id as usize)?,
        op::StartFlameContacts => {
            if let Some(capacity) = host.flames.lists.contact_capacity() {
                contact(host, ram, capacity as i16, false)?;
            }
        }
        op::ClearFlames => host.flames.lists.clear(id),
        op::ClearFlameLights => host.flames.lists.clear_lights(),
        op::EquipmentFlames => {
            for batch in host.flames.lists.equipment() {
                start(host, ram, batch)?;
            }
        }
        op::StartCampfire => {
            let point = campfire()?;
            let task = Task::campfire(Vec3::from_slice(&point));
            let id = host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    label: *b"CmpF",
                    size: 3312,
                    priority: 23000,
                    group: 17,
                    callback: callback(op::StepFlames),
                    alternate: callback(op::DrawFlames),
                },
            )?;
            ram.write(id + 32, bytes_of(&point))?;
            host.flames.tasks.insert(id, task);
        }
        _ => unreachable!(),
    }
    Ok(0)
}

pub(crate) fn step<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    service: u32,
) -> Result<()> {
    let end = ram.read::<u32>(host.sky_data.signals)? & 1 != 0;
    if service == op::DrawFlameContact {
        return Ok(());
    }
    if service == op::StepFlameContact {
        if end {
            host.request(ram, op::BodyActor, [id, 0, 0, 0])?;
            return Tasks::destroy(ram, id);
        }
        host.request(ram, op::BodyStepFlame, [id, 0, 0, 0])?;
        return Ok(());
    }
    let update = service == op::StepFlames;
    if end && update {
        if let Some(task) = host.flames.tasks.remove(&id) {
            for i in 0..task.blocks().1.len() {
                host.pool.free(ram, id + 48 + i as u32 * 4)?;
            }
        }
        return Tasks::destroy(ram, id);
    }
    let frame = host.cues.effects(ram, host.layout.flags)?;
    let task = host.flames.tasks.get(&id).ok_or("Missing RFD emitter")?;
    let source = task.source;
    if let Source::Campfire(p) = source {
        if !Activity::sample(host, ram)?.visible(p, &host.terrain, &host.files.regions) {
            return Ok(());
        }
        let eyes = [frame.eye(ram, 0)?, frame.eye(ram, 1)?];
        if !eyes
            .iter()
            .any(|eye| p.distance_squared(Vec3::from_slice(eye)) < 9_000_000.)
        {
            return Ok(());
        }
    }
    let mut lights: &[i16] = &[];
    let positions = match &source {
        Source::Fixed(i) => host
            .flames
            .fixed
            .get(*i)
            .and_then(|batch| batch.get(..host.flames.counts[*i] as usize))
            .ok_or("Invalid RFD fixed flame batch")?,
        Source::List(i, lit) => {
            let group = &host.flames.lists.groups[*i];
            if *lit {
                lights = &group.lights[..group.count];
            }
            &group.positions[..group.count]
        }
        Source::Campfire(p) => std::slice::from_ref(p),
    };
    if positions.is_empty() {
        return Ok(());
    }
    if positions.len() > task.len() {
        return Err(format!(
            "RFD flame count {} exceeds capacity {}",
            positions.len(),
            task.len()
        ));
    }
    let task = host
        .flames
        .tasks
        .get_mut(&id)
        .ok_or("Missing RFD emitter")?;
    if update {
        task.tick(positions, frame.wind(ram)?, &mut host.rng);
    }
    let mut views = vec![frame.view(ram, 0)?];
    if frame.split != 0 {
        views.push(frame.view(ram, 1)?);
    }
    task.draw(
        &mut views,
        positions,
        lights,
        &mut host.lights,
        &mut host.rng,
    );
    for view in &views {
        frame.append(ram, view)?;
    }
    Ok(())
}
