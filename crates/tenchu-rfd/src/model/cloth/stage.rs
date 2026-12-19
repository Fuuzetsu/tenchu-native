//! Stage cloth files contain one or more meshes sharing a texture.
//! Only the first piece retains its name and releases the texture.
use super::*;
use crate::{
    graphics::{Device, Graphics},
    host::{Host, op},
    lighting::model::Model as Lights,
    model::visibility,
};
use std::mem::offset_of;
use tenchu_assets::ReadAt;

const STRIDE: u32 = size_of::<Cloth>() as u32;
const CAPACITY: u32 = 20;

fn filename(stage: u32, file: u32) -> Option<&'static str> {
    Some(match (stage, file) {
        (0 | 16 | 28, 0) => r"cloth\manome01_BGCloth.nu",
        (1, 0) => r"cloth\st01bgcloth.nu",
        (3, 0) => r"cloth\st03fundoshi.nu",
        (6, 0) => r"cloth\st06_06_BGCloth.nu",
        (6, 1) => r"cloth\st06_09_BGCloth.nu",
        (7, 0) => r"cloth\kr_are11_BGCloth.nu",
        (30, 0) => r"cloth\03BGCloth.nu",
        _ => return None,
    })
}

fn load<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [stage, base, state, out]: [u32; 4],
) -> Result<u32> {
    let [first, file] = ram.read::<[u32; 2]>(state)?;
    let Some(name) = filename(stage, file) else {
        return Ok(0);
    };
    let (raw, size) = host.files.legacy_file(ram, &mut host.pool, name)?;
    let count = ram.read::<u32>(raw)?;
    if count == 0
        || count > CAPACITY
        || first > CAPACITY - count
        || size < 4 + count * Cloth::FILE_SIZE + 48
    {
        return Err("Invalid RFD stage cloth file".into());
    }
    let first = base + first * STRIDE;
    let mut cursor = raw + 4;
    for i in 0..count {
        let p = first + i * STRIDE;
        let mut cloth: Cloth = ram.read(p)?;
        cursor += cloth.load(ram, cursor)?;
        ram.write(p, bytes_of(&cloth))?;
    }
    let anchor: [f32; 3] = ram.read(cursor)?;
    let stem: [u8; 32] = ram.read(cursor + 12)?;
    let len = stem
        .iter()
        .position(|&x| x == 0)
        .filter(|&n| n + 5 <= 32)
        .ok_or("Invalid RFD stage cloth texture name")?;
    let addr = first + offset_of!(Cloth, texture_name) as u32;
    ram.write(addr, &stem[..len])?;
    ram.write(addr + len as u32, b".dds\0")?;
    for i in 0..count {
        ram.write(
            first + i * STRIDE + offset_of!(Cloth, anchor) as u32,
            bytes_of(&anchor),
        )?;
    }
    let bytes = ram.read::<u32>(cursor + 44)?;
    let data = cursor + 48;
    if bytes > size - (data - raw) {
        return Err("Truncated RFD stage cloth texture".into());
    }
    ram.write(out, bytes_of(&[raw, data, bytes, count]))?;
    Ok(count)
}

fn release(ram: &mut Memory<'_>, base: u32, count: u32, out: u32) -> Result<u32> {
    let mut n = 0;
    for i in 0..count {
        let p = base + i * STRIDE;
        let slot = p + offset_of!(Cloth, texture) as u32;
        let texture = ram.read::<u32>(slot)?;
        if texture != 0 && ram.read::<u8>(p + offset_of!(Cloth, texture_name) as u32)? != 0 {
            ram.write(out + n * 4, bytes_of(&texture))?;
            ram.write(slot, bytes_of(&0u32))?;
            n += 1;
        }
    }
    Ok(n)
}

impl Cloth {
    fn stage_position(&self) -> Vec3 {
        Vec3::from(self.anchor) + self.position(0)
    }

    fn stage_light(
        &mut self,
        lights: &mut Lights,
        bank: &crate::lighting::bank::Bank,
        mode: u32,
        position: Vec3,
    ) -> Result<()> {
        lights.radius_scale = 2.5;
        lights.light_scale = 2.;
        lights.ambient = [0.3, 0.3, 0.4, 0.8];
        lights.specular = 0.05;
        let mut world = math::IDENTITY;
        world[3] = position.extend(1.).to_array();
        lights.transform(bank, mode, &math::inverse(&world).unwrap_or_default());
        self.shade(
            Vec3::from_slice(&lights.ambient),
            std::array::from_fn(|i| (lights.colors[i], lights.positions[i])),
        )
    }

    pub(super) fn draw(
        &self,
        graphics: &mut Graphics,
        ram: &Memory<'_>,
        address: u32,
        device: &mut Device,
    ) -> Result<()> {
        device.transforms[6] = self.transform;
        device.shader = 0x142;
        graphics.triangles(
            ram,
            device,
            address,
            size_of::<Vertex>() as u32,
            address + offset_of!(Cloth, indices) as u32,
            self.index_len()? as u32,
        )
    }
}

pub(super) fn cloth_states(device: &mut Device) {
    device.render[147] = 0;
    device.render[143] = 1;
    device.render[64] = 1;
    device.render[59] = 1;
    device.render[62] = 0x302;
    device.render[63] = 0x303;
    device.render[60] = 1;
    device.render[102] = 0;
    device.transforms[6] = math::IDENTITY;
}

fn frame<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    base: u32,
    count: u32,
    scene: u32,
    draw: bool,
) -> Result<()> {
    let [device, light, preceding, mode, wind, weapon] = ram.read::<[u32; 6]>(scene)?;
    let camera = visibility::camera(ram, device)?;
    let outside = |p: Vec3| {
        visibility::outside(
            camera,
            (p - Vec3::splat(200.)).to_array(),
            (p + Vec3::splat(200.)).to_array(),
        )
    };
    for i in 0..count {
        let id = base + i * STRIDE;
        let mut cloth: Cloth = ram.read(id)?;
        let p = cloth.stage_position();
        if outside(p) {
            continue;
        }
        let position = Vec3::new(p.x, 0. - cloth.anchor[1] - cloth.mesh[0].position[1], p.z);
        let velocity = host.air.cloth(position, wind != 0, weapon != 0);
        cloth.movement = (Vec3::from(cloth.movement) + velocity * 0.2).to_array();
        cloth.damping = 0.7;
        cloth.gravity = 1.5;
        let [x, y, z] = cloth.anchor;
        let mut world = math::IDENTITY;
        world[3] = [x, y, z + 1., 1.];
        cloth.move_world(&world);
        let before = if i == 0 {
            preceding
        } else {
            id - size_of::<Vertex>() as u32
        };
        cloth.step(Vec3::from_array(ram.read(before)?))?;
        ram.write(id, bytes_of(&cloth))?;
    }
    if draw {
        let mut state: Device = ram.read(device)?;
        cloth_states(&mut state);
        let mut lights: Lights = ram.read(light)?;
        for i in 0..count {
            let id = base + i * STRIDE;
            let mut cloth: Cloth = ram.read(id)?;
            let p = cloth.stage_position();
            if outside(p) {
                continue;
            }
            state.textures[0] = if cloth.texture == 0 {
                0
            } else {
                ram.read(cloth.texture + 4)?
            };
            cloth.stage_light(&mut lights, &host.lights, mode, p)?;
            ram.write(id, bytes_of(&cloth))?;
            cloth.draw(&mut host.graphics, ram, id, &mut state)?;
        }
        ram.write(light, bytes_of(&lights))?;
        ram.write(device, bytes_of(&state))?;
    }
    Ok(())
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    args: [u32; 4],
) -> Result<u32> {
    let [base, count, c, d] = args;
    match op {
        op::LoadStageCloth => return load(host, ram, args),
        op::BindStageCloth => {
            for i in 0..count {
                ram.write(
                    base + i * STRIDE + offset_of!(Cloth, texture) as u32,
                    bytes_of(&c),
                )?;
            }
            host.pool.release(d);
        }
        op::ReleaseStageCloth => return release(ram, base, count, c),
        op::StageCloth => frame(host, ram, base, count, c, d != 0)?,
        _ => unreachable!(),
    }
    Ok(0)
}
