use super::*;
use crate::random::Random;

impl Cloth {
    pub(super) fn move_pins(&mut self, palette: &Matrix) -> Result<()> {
        let n = self.len()?;
        let anchor = Vec3::from_slice(&palette[3]);
        let offset = Vec3::from(self.anchor) - anchor;
        if offset.abs().max_element() > 100. {
            for p in &mut self.mesh[..n] {
                p.position = (Vec3::from(p.position) + offset).into();
            }
        }
        self.anchor = anchor.into();
        for i in 0..n {
            if self.points[i].pinned == 0 {
                continue;
            }
            let [x, y, z] = self.points[i].velocity;
            let [x, y, z, w] = math::transform(palette, [x, y, z, 1.]);
            let p = Vec3::new(x / w, y / w, z / w);
            if self.pins != 0 && self.soft == 0 {
                let delta = p - self.position(i);
                let count = f32::from(self.pins);
                for (v, d) in self.movement.iter_mut().zip(delta.to_array()) {
                    *v += d / count;
                }
            }
            self.mesh[i].position = p.into();
        }
        Ok(())
    }

    pub(super) fn move_world(&mut self, world: &Matrix) {
        let origin = Vec3::from_slice(&self.transform[3]);
        let next = Vec3::from_slice(&world[3]);
        let mut movement = Vec3::from(self.movement) + (next - origin);
        if origin == Vec3::ZERO || movement.abs().max_element() > 30. {
            movement *= 0.;
        }
        self.movement = movement.into();
        self.transform = math::IDENTITY;
        self.transform[3][..3].copy_from_slice(&world[3][..3]);
    }

    pub(super) fn corners(&mut self, left: [f32; 3], right: [f32; 3]) -> Result<()> {
        if self.columns <= 0 {
            return Err("Invalid RFD cloth width".into());
        }
        self.mesh[0].position = left;
        self.mesh[self.columns as usize - 1].position = right;
        Ok(())
    }
}

pub(super) fn attachment_count(ram: &Memory<'_>, model: u32) -> Result<u32> {
    let count = ram.read::<i8>(model + 0x94)?;
    if count > 30 {
        return Err("Invalid RFD attachment count".into());
    }
    Ok(count.max(0) as u32)
}

pub(in crate::model) fn character_wind(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    model: u32,
    scratch: u32,
    wind: Vec3,
    paused: bool,
) -> Result<()> {
    let count = attachment_count(ram, model)?;
    for i in 0..count {
        let address = ram.read::<u32>(model + 0x98 + i * 4)?;
        let at = address + std::mem::offset_of!(Cloth, movement) as u32;
        let movement = Vec3::from_array(ram.read(at)?) + wind;
        ram.write(at, bytes_of(&movement.to_array()))?;
    }
    if paused {
        return Ok(());
    }

    let world: Matrix = ram.read(model + 16)?;
    let floor = ram.read::<f32>(model + 0x84)?;
    for i in 0..count {
        let address = ram.read::<u32>(model + 0x98 + i * 4)?;
        let mut part = ram.read::<Cloth>(address)?;
        part.damping = 0.7;
        part.gravity = 1.5;
        let slot = (part.palette as u32).wrapping_mul(64);
        let palette = ram.read::<Matrix>((model + 0x330).wrapping_add(slot))?;
        let factor = (rng.next() % 100) as f32 / 500.;
        part.movement = part.movement.map(|v| v * factor);
        let mut transform = math::multiply(palette, world);
        for j in 0..3 {
            transform[3][j] -= world[3][j];
        }
        ram.write(scratch, bytes_of(&transform))?;
        part.move_pins(&transform)?;
        part.move_world(&world);
        part.floor = floor - world[3][1];
        let previous = address - size_of::<Vertex>() as u32;
        part.step(Vec3::from_array(ram.read(previous)?))?;
        ram.write(address, bytes_of(&part))?;
    }
    Ok(())
}

pub(crate) fn enable(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    active: u32,
    model: u32,
    enabled: u32,
) -> Result<()> {
    let slots = [active, active + size_of::<Cloth>() as u32];
    let mut free = None;
    for address in slots {
        let owner = address + std::mem::offset_of!(Cloth, owner) as u32;
        let current = ram.read::<u32>(owner)?;
        if current == model {
            ram.write(model + 0x93, &[enabled as u8])?;
            if enabled == 0 {
                ram.write(owner, bytes_of(&0u32))?;
            }
            return Ok(());
        }
        if current == 0 && free.is_none() {
            free = Some(address);
        }
    }
    if let Some(address) = free {
        let mut part = ram.read::<Cloth>(address)?;
        ram.write(model + 0x93, &[enabled as u8])?;
        if enabled != 0 {
            part.owner = model;
        }
        // Taking the empty-slot branch consumes both rolls even on disable.
        part.damping = (rng.next() % 100) as f32 / 1000. + 0.6;
        part.gravity = (rng.next() % 1000) as f32 / 1000. + 0.5;
        ram.write(address, bytes_of(&part))?;
    }
    Ok(())
}
