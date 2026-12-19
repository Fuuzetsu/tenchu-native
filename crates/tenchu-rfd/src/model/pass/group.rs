//! Bind the model streams once per group. A split group replaces
//! stream zero with its first key and installs a second key in stream two.
use super::*;
use material::{Material, groups};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Group {
    indices: i32,
    vertices: i32,
    count: i32,
    buffers: i32,
    variants: u32,
    primary: u32,
    secondary: u32,
    index_buffer: u32,
    keys: [u32; 30],
    textures: [[u32; 30]; 3],
    materials: [Material; 30],
}

impl Group {
    fn len(&self) -> Result<usize> {
        if !(0..=30).contains(&self.count) {
            return Err("Invalid RFD material count".into());
        }
        Ok(self.count as usize)
    }

    fn bind(&self, state: &mut Device) {
        state.stream(0, self.primary, 32);
        state.stream(1, self.secondary, 20);
        state.index_buffer(self.index_buffer, 0);
        state.pixel_shader = 0;
    }

    fn bind_color(
        &self,
        ram: &Memory<'_>,
        state: &mut Device,
        blend: u32,
        shader: u32,
    ) -> Result<()> {
        self.bind(state);
        if self.materials[0].split != 0 {
            let [from, to, weight] = ram.read::<[u32; 3]>(blend)?;
            let weight = f32::from_bits(weight);
            state.constants[17] = [1. - weight, weight, 0., 0.];
            state.shader = 0x1003;
            for (slot, key) in [(0, from), (2, to)] {
                let &buffer = self.keys.get(key as usize).ok_or("Invalid RFD split key")?;
                state.stream(slot, buffer, 32);
            }
        } else {
            state.shader = shader;
        }
        Ok(())
    }

    fn draw(
        &self,
        graphics: &mut Graphics,
        ram: &Memory<'_>,
        state: &mut Device,
        detail: i8,
        texture: Option<i8>,
    ) -> Result<()> {
        for (i, m) in self.materials[..self.len()?].iter().enumerate() {
            if detail != -1 && m.variant != detail {
                continue;
            }
            if m.option == 0 || m.vertices <= 0 || m.primitives == 0 {
                continue;
            }
            state.render[147] = if texture.is_none() {
                COUNTERCLOCKWISE
            } else {
                match m.cull {
                    0 => 0,
                    2 => CLOCKWISE,
                    _ => COUNTERCLOCKWISE,
                }
            };
            if let Some(texture) = texture.filter(|&set| set != -1) {
                let set = self
                    .textures
                    .get(texture as usize)
                    .ok_or("Invalid RFD model texture set")?;
                state.textures[0] = Device::texture(ram, set[i])?;
            }
            primitives(graphics, ram, state, m)?;
        }
        Ok(())
    }
}

fn primitives(
    graphics: &mut Graphics,
    ram: &Memory<'_>,
    state: &Device,
    m: &Material,
) -> Result<()> {
    let kind = match m.strip {
        0 => 5,
        1 => 6,
        _ => return Err("Invalid RFD model primitive".into()),
    };
    graphics.indexed(ram, state, kind, m.first_index.into(), m.primitives.into())
}

fn requested(depth: f32) -> i8 {
    if depth >= 2500. {
        3
    } else if depth >= 1800. {
        2
    } else if depth >= 1000. {
        1
    } else {
        0
    }
}

pub(super) fn detail(
    ram: &mut Memory<'_>,
    mesh: u32,
    world: Matrix,
    view: Matrix,
    scratch: u32,
) -> Result<i8> {
    let transform = math::multiply(world, view);
    let depth = transform[3][2];
    ram.write(scratch, bytes_of(&transform))?;
    ram.write(mesh + 0x50, bytes_of(&depth))?;
    let [enabled, forced, level] = ram.read::<[i8; 3]>(mesh + 0x64)?;
    let mut level = if forced != 0 {
        level
    } else if enabled == 0 {
        0
    } else {
        requested(depth)
    };
    // Stop at the first group with any usable variant, even if a
    // later group offers an exact match.
    for (_, group) in groups(ram, mesh)? {
        let variants = ram.read::<u32>(group + 16)?;
        if let Some(i) = (0..=level)
            .rev()
            .find(|&i| variants & 1u32.wrapping_shl(i as u32) != 0)
        {
            level = i;
            break;
        }
    }
    ram.write(mesh + 0x65, &[0, level as u8])?;
    Ok(level)
}

pub(super) fn color(
    graphics: &mut Graphics,
    ram: &mut Memory<'_>,
    state: &mut Device,
    mesh: u32,
    shader: u32,
    level: i8,
    depth: bool,
) -> Result<()> {
    let set = ram.read::<i8>(mesh + 0x329)?;
    let mut drew = false;
    for (i, address) in groups(ram, mesh)? {
        let group = ram.read::<Group>(address)?;
        group.bind_color(ram, state, mesh + 0x110 + 12 * i, shader)?;
        group.draw(graphics, ram, state, level, Some(set))?;
        drew = true;
    }
    if drew && !depth {
        ram.write(mesh + 0x57, &[1])?;
    }
    Ok(())
}

pub(super) fn camouflage(
    graphics: &mut Graphics,
    ram: &Memory<'_>,
    state: &mut Device,
    mesh: u32,
) -> Result<()> {
    let level = ram.read::<i8>(mesh + 0x66)?;
    for (_, address) in groups(ram, mesh)? {
        let group = ram.read::<Group>(address)?;
        group.bind(state);
        group.draw(graphics, ram, state, level, None)?;
    }
    Ok(())
}

pub(super) fn shadow(
    graphics: &mut Graphics,
    ram: &mut Memory<'_>,
    state: &mut Device,
    mesh: u32,
) -> Result<()> {
    for (_, address) in groups(ram, mesh)? {
        let group: Group = ram.read(address)?;
        let n = group.len()?;
        // The trailing visibility test in the original also inspects
        // the material just past the list when none were hidden.
        let i = group.materials[..n]
            .iter()
            .position(|m| m.hidden != 0)
            .unwrap_or(n);
        let at = address + material::MATERIALS + i as u32 * size_of::<Material>() as u32;
        if ram.read::<i8>(at + 15)? == 0 {
            continue;
        }
        let m: Material = ram.read(at)?;
        state.render[59] = 0;
        state.render[143] = 1;
        state.render[64] = 0;
        state.render[57] = 0x201;
        state.render[144] = 1;
        state.render[70] = 0x207;
        state.render[66] = 0x1d00;
        state.render[67] = 0;
        state.shader = 0x1002;
        state.textures[0] = 0;
        group.bind(state);
        for (operation, cull) in [(0x1e02, CLOCKWISE), (0x1e03, COUNTERCLOCKWISE)] {
            state.render[69] = operation;
            if m.vertices > 0 && m.primitives > 0 {
                state.render[147] = cull;
                primitives(graphics, ram, state, &m)?;
            }
        }
        ram.write(at + 13, &[0])?;
        state.render[57] = 0x203;
        state.render[144] = 0;
        state.render[69] = 0x1e00;
        state.render[66] = 0x1d01;
        state.render[67] = 0x1010101;
        break;
    }
    Ok(())
}

#[test]
fn detail_steps_at_the_exact_view_depth() {
    for (depth, level) in [(1000.0_f32, 1), (1800., 2), (2500., 3)] {
        assert_eq!(requested(depth.next_down()), level - 1);
        assert_eq!(requested(depth), level);
    }
}
